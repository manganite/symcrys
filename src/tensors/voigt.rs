//! Voigt's contracted two-index notation (`to_voigt` and `from_voigt`).

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::clean_zero;
use crate::tensors::property_table::MagneticTensorPropertyName;
use crate::tensors::tensor_form::{
    IntrinsicSymmetry, RawTensorSpec, SignedPermutation, TensorRank, ValidatedTensorSpec,
};
use crate::tolerances::{ToleranceKind, ToleranceOptions};

/// Voigt factor for contracted off-diagonal pairs (`alpha = 4, 5, 6`): `One` (`1`) or `Two` (`2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum VoigtFactor {
    /// Contracted Voigt entry equals one tensor component (e.g. stress, `e`, `c`, SHG).
    One = 1,
    /// Contracted Voigt entry sums both symmetric partners (`2 * t_ij`, e.g. strain, `d`, `s`, `Λ`).
    Two = 2,
}

impl VoigtFactor {
    #[must_use]
    const fn as_f64(self) -> f64 {
        match self {
            Self::One => 1.0,
            Self::Two => 2.0,
        }
    }
}

/// Options for [`crate::to_voigt_with`] and [`crate::from_voigt_with`].
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VoigtOptions {
    /// Contracted pair factors (`One` or `Two`), one per contracted index pair.
    pub factors: Option<Vec<VoigtFactor>>,
    /// Relative tolerance for checking intrinsic tensor symmetry (defaults to [`crate::EPSILON`]).
    pub tolerance: Option<f64>,
}

impl VoigtOptions {
    /// Creates default Voigt options.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            factors: None,
            tolerance: None,
        }
    }

    /// Sets `factors`.
    #[must_use]
    pub fn with_factors(mut self, factors: Vec<VoigtFactor>) -> Self {
        self.factors = Some(factors);
        self
    }

    /// Sets `tolerance`.
    #[must_use]
    pub const fn with_tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = Some(tolerance);
        self
    }
}

/// Voigt representation returned by `to_voigt` and accepted by `from_voigt`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum VoigtArray {
    /// Rank-2 symmetric tensor (`6` Voigt components).
    Rank2([f64; 6]),
    /// Rank-3 tensor symmetric in its last pair (`3 × 6`, e.g. piezoelectric `d_iα`).
    Rank3Last([[f64; 6]; 3]),
    /// Rank-3 tensor symmetric in its first pair (`6 × 3`, e.g. `e_αk`).
    Rank3First([[f64; 3]; 6]),
    /// Rank-4 tensor with two symmetric pairs (`6 × 6`, e.g. `c_αβ`, `s_αβ`).
    Rank4([[f64; 6]; 6]),
}

impl VoigtArray {
    /// Extracts the 6-vector if this is [`VoigtArray::Rank2`].
    #[must_use]
    pub const fn as_rank2(&self) -> Option<&[f64; 6]> {
        match self {
            Self::Rank2(v) => Some(v),
            _ => None,
        }
    }

    /// Extracts the `3 × 6` array if this is [`VoigtArray::Rank3Last`].
    #[must_use]
    pub const fn as_rank3_last(&self) -> Option<&[[f64; 6]; 3]> {
        match self {
            Self::Rank3Last(v) => Some(v),
            _ => None,
        }
    }

    /// Extracts the `6 × 3` array if this is [`VoigtArray::Rank3First`].
    #[must_use]
    pub const fn as_rank3_first(&self) -> Option<&[[f64; 3]; 6]> {
        match self {
            Self::Rank3First(v) => Some(v),
            _ => None,
        }
    }

    /// Extracts the `6 × 6` array if this is [`VoigtArray::Rank4`].
    #[must_use]
    pub const fn as_rank4(&self) -> Option<&[[f64; 6]; 6]> {
        match self {
            Self::Rank4(v) => Some(v),
            _ => None,
        }
    }
}

const PAIR: [[usize; 2]; 6] = [[0, 0], [1, 1], [2, 2], [1, 2], [2, 0], [0, 1]];
const ALPHA: [[usize; 3]; 3] = [[0, 5, 4], [5, 1, 3], [4, 3, 2]];

#[derive(Debug, Clone, Copy)]
enum VoigtShape {
    Vec6,
    Mat3x6,
    Mat6x3,
    Mat6x6,
}

#[derive(Debug, Clone, Copy)]
struct Layout {
    rank: usize,
    pairs: &'static [usize],
    shape: VoigtShape,
}

fn layout_of(spec: &ValidatedTensorSpec, who: &str) -> Result<Layout> {
    match (spec.rank, spec.intrinsic) {
        (
            TensorRank::Two,
            IntrinsicSymmetry::SymmetricFirstPair
            | IntrinsicSymmetry::SymmetricLastPair
            | IntrinsicSymmetry::TotallySymmetric,
        ) => Ok(Layout {
            rank: 2,
            pairs: &[0],
            shape: VoigtShape::Vec6,
        }),
        (
            TensorRank::Three,
            IntrinsicSymmetry::SymmetricLastPair | IntrinsicSymmetry::TotallySymmetric,
        ) => Ok(Layout {
            rank: 3,
            pairs: &[1],
            shape: VoigtShape::Mat3x6,
        }),
        (TensorRank::Three, IntrinsicSymmetry::SymmetricFirstPair) => Ok(Layout {
            rank: 3,
            pairs: &[0],
            shape: VoigtShape::Mat6x3,
        }),
        (
            TensorRank::Four,
            IntrinsicSymmetry::SymmetricPairs
            | IntrinsicSymmetry::SymmetricPairsExchangeable
            | IntrinsicSymmetry::TotallySymmetric,
        ) => Ok(Layout {
            rank: 4,
            pairs: &[0, 2],
            shape: VoigtShape::Mat6x6,
        }),
        _ => Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{who}: Voigt notation requires a symmetric index pair, not rank {} {:?}",
                spec.rank, spec.intrinsic
            ),
        )),
    }
}

fn factors_of(
    prop: Option<MagneticTensorPropertyName>,
    layout: Layout,
    options: &VoigtOptions,
    who: &str,
) -> Result<Vec<VoigtFactor>> {
    let default_factors = match prop {
        Some(MagneticTensorPropertyName::Piezomagnetic) => Some(vec![VoigtFactor::Two]),
        _ => None,
    };
    let factors = match (&options.factors, default_factors) {
        (Some(f), _) => f.clone(),
        (None, Some(f)) => f,
        (None, None) => {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!(
                    "{who}: provide Voigt factors (1 or 2), one per contracted index pair ({} needed)",
                    layout.pairs.len()
                ),
            ));
        }
    };
    if factors.len() != layout.pairs.len() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{who}: factors must have length {}, not {}",
                layout.pairs.len(),
                factors.len()
            ),
        ));
    }
    Ok(factors)
}

fn digits_of(mut flat: usize, rank: usize) -> Vec<usize> {
    let mut d = vec![0_usize; rank];
    for k in (0..rank).rev() {
        d[k] = flat % 3;
        flat /= 3;
    }
    d
}

fn flat_of(digits: &[usize]) -> usize {
    digits.iter().fold(0_usize, |acc, &d| acc * 3 + d)
}

fn check_symmetry(
    t: &[f64],
    rank: usize,
    perms: &[SignedPermutation],
    tolerance: f64,
    who: &str,
) -> Result<()> {
    let scale = t.iter().fold(0.0_f64, |acc, &x| acc.max(x.abs()));
    for (o, &val) in t.iter().enumerate() {
        let d = digits_of(o, rank);
        for p in perms {
            let mut partner_digits = vec![0_usize; rank];
            for k in 0..rank {
                partner_digits[k] = d[p.perm[k]];
            }
            let other = flat_of(&partner_digits);
            let diff = (val - p.sign * t[other]).abs();
            if diff != 0.0 && diff >= tolerance * scale {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "{who}: tensor lacks the intrinsic symmetry of its specification (component {o} is {val}, partner {other} is {})",
                        t[other]
                    ),
                ));
            }
        }
    }
    Ok(())
}

fn voigt_index(flat: usize, layout: Layout, factors: &[VoigtFactor]) -> ([usize; 2], usize, f64) {
    let d = digits_of(flat, layout.rank);
    let mut idx = [0_usize; 2];
    let mut len = 0_usize;
    let mut factor = 1.0_f64;
    let mut k = 0_usize;
    for (&first, &fac) in layout.pairs.iter().zip(factors) {
        while k < first {
            idx[len] = d[k];
            len += 1;
            k += 1;
        }
        let alpha = ALPHA[d[first]][d[first + 1]];
        idx[len] = alpha;
        len += 1;
        if alpha >= 3 {
            factor *= fac.as_f64();
        }
        k = first + 2;
    }
    while k < layout.rank {
        idx[len] = d[k];
        len += 1;
        k += 1;
    }
    (idx, len, factor)
}

pub(crate) fn to_voigt_raw(
    tensor: &[f64],
    spec: RawTensorSpec,
    prop: Option<MagneticTensorPropertyName>,
    options: &VoigtOptions,
) -> Result<VoigtArray> {
    let who = "to_voigt";
    let spec = spec.validate()?;
    let layout = layout_of(&spec, who)?;
    let factors = factors_of(prop, layout, options, who)?;
    let tolerance = ToleranceOptions {
        tolerance: options.tolerance,
    }
    .resolve(ToleranceKind::Metric)?;

    let dim = spec.rank.dimension();
    if tensor.len() != dim || !tensor.iter().all(|x| x.is_finite()) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{who}: tensor of rank {} must have {dim} finite numbers",
                spec.rank
            ),
        ));
    }
    check_symmetry(tensor, layout.rank, spec.permutations(), tolerance, who)?;

    let mut out = match layout.shape {
        VoigtShape::Vec6 => VoigtArray::Rank2([0.0; 6]),
        VoigtShape::Mat3x6 => VoigtArray::Rank3Last([[0.0; 6]; 3]),
        VoigtShape::Mat6x3 => VoigtArray::Rank3First([[0.0; 3]; 6]),
        VoigtShape::Mat6x6 => VoigtArray::Rank4([[0.0; 6]; 6]),
    };

    for (o, &raw_val) in tensor.iter().enumerate() {
        let d = digits_of(o, layout.rank);
        let canonical = layout.pairs.iter().all(|&first| {
            let alpha = ALPHA[d[first]][d[first + 1]];
            PAIR[alpha][0] == d[first] && PAIR[alpha][1] == d[first + 1]
        });
        if !canonical {
            continue;
        }
        let (idx, _, factor) = voigt_index(o, layout, &factors);
        let scaled = factor * raw_val;
        if !scaled.is_finite() {
            return Err(SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                format!("{who}: scaled Voigt component overflows finite floating-point range"),
            ));
        }
        let val = clean_zero(scaled);
        match &mut out {
            VoigtArray::Rank2(arr) => arr[idx[0]] = val,
            VoigtArray::Rank3Last(arr) => arr[idx[0]][idx[1]] = val,
            VoigtArray::Rank3First(arr) => arr[idx[0]][idx[1]] = val,
            VoigtArray::Rank4(arr) => arr[idx[0]][idx[1]] = val,
        }
    }

    Ok(out)
}

pub(crate) fn from_voigt_raw(
    voigt: &VoigtArray,
    spec: RawTensorSpec,
    prop: Option<MagneticTensorPropertyName>,
    options: &VoigtOptions,
) -> Result<Vec<f64>> {
    let who = "from_voigt";
    let spec = spec.validate()?;
    let layout = layout_of(&spec, who)?;
    let factors = factors_of(prop, layout, options, who)?;
    let tolerance = ToleranceOptions {
        tolerance: options.tolerance,
    }
    .resolve(ToleranceKind::Metric)?;

    let valid_shape = matches!(
        (layout.shape, voigt),
        (VoigtShape::Vec6, VoigtArray::Rank2(_))
            | (VoigtShape::Mat3x6, VoigtArray::Rank3Last(_))
            | (VoigtShape::Mat6x3, VoigtArray::Rank3First(_))
            | (VoigtShape::Mat6x6, VoigtArray::Rank4(_))
    );
    if !valid_shape {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{who}: Voigt array shape does not match rank {} {:?}",
                spec.rank, spec.intrinsic
            ),
        ));
    }

    let check_finite = match voigt {
        VoigtArray::Rank2(a) => a.iter().all(|x| x.is_finite()),
        VoigtArray::Rank3Last(a) => a.iter().flat_map(|r| r.iter()).all(|x| x.is_finite()),
        VoigtArray::Rank3First(a) => a.iter().flat_map(|r| r.iter()).all(|x| x.is_finite()),
        VoigtArray::Rank4(a) => a.iter().flat_map(|r| r.iter()).all(|x| x.is_finite()),
    };
    if !check_finite {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{who}: Voigt array entries must all be finite"),
        ));
    }

    let dim = spec.rank.dimension();
    let mut out = vec![0.0_f64; dim];
    for (o, slot) in out.iter_mut().enumerate() {
        let (idx, _, factor) = voigt_index(o, layout, &factors);
        let v = match voigt {
            VoigtArray::Rank2(a) => a[idx[0]],
            VoigtArray::Rank3Last(a) => a[idx[0]][idx[1]],
            VoigtArray::Rank3First(a) => a[idx[0]][idx[1]],
            VoigtArray::Rank4(a) => a[idx[0]][idx[1]],
        };
        *slot = clean_zero(v / factor);
    }

    check_symmetry(&out, layout.rank, spec.permutations(), tolerance, who)?;
    Ok(out)
}
