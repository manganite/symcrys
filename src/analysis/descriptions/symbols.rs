//! The symbols of the operations of the plane and the line, as the blocks "Symmetry operations" of
//! print write them: `4+ 0,0`, `m 1/4,y`, `a x,1/4`, `g(1/2,1/2) x,x`, `t(1/2,1/2)`.

use std::fmt::Write;

use super::{AffineOperationDescription, AffineOperationKind, Sense};
use crate::math::{Rational, Vector};

/// The letters of the basis vectors, each also that of a glide by half its vector (ITA 2016 Table
/// 2.1.2.1, p. 145: the axial glides).
const GLIDE_LETTERS: &str = "abc";

/// The letter of a glide by half a basis vector, `a` for 1/2,0; none for another glide vector.
fn axial_glide<const N: usize>(glide: &Vector<Rational, N>) -> Option<char> {
    let mut entries = glide.components().iter().zip(GLIDE_LETTERS.chars());
    let (_, letter) = entries.find(|(x, _)| (x.numer(), x.denom()) == (1, 2))?;
    let others = glide.components().iter().filter(|x| !x.is_zero()).count();
    (others == 1).then_some(letter)
}

/// The symbol of an operation of the plane or the line: that of its kind, a vector in parentheses
/// where neither the kind nor a letter gives it, and the location of its element.
fn symbol<const N: usize>(d: &AffineOperationDescription<N>) -> String {
    let n = d.linear.n;
    let sense = match d.linear.sense {
        Some(Sense::Plus) => "+",
        Some(Sense::Minus) => "-",
        None => "",
    };
    let vector = d.translation.or(d.intrinsic_translation);
    let letter = vector.as_ref().and_then(axial_glide);
    let (mut text, vector) = match (d.kind, letter) {
        (AffineOperationKind::Identity, _) => ("1".to_string(), None),
        (AffineOperationKind::Translation, _) => ("t".to_string(), vector),
        (AffineOperationKind::Reflection, _) => ("m".to_string(), None),
        (AffineOperationKind::GlideReflection, Some(letter)) => (letter.to_string(), None),
        (AffineOperationKind::GlideReflection, None) => ("g".to_string(), vector),
        (AffineOperationKind::Rotation | AffineOperationKind::ScrewRotation, _) => {
            (format!("{n}{sense}"), vector)
        }
        (AffineOperationKind::Inversion | AffineOperationKind::Rotoinversion, _) => {
            (format!("-{n}{sense}"), vector)
        }
    };
    if let Some(v) = vector {
        let entries = v.components().map(|x| x.to_string());
        write!(text, "({})", entries.join(",")).expect("a text takes every text");
    }
    if let Some(location) = &d.location {
        write!(text, " {location}").expect("a text takes every text");
    }
    text
}

impl AffineOperationDescription<2> {
    /// The symbol of the operation, as the International Tables write it for a plane group: the
    /// kind with the glide or translation vector, then the location of the element, such as
    /// `4+ 0,0`, `m 1/4,y`, `a x,1/4`, `g(1/2,1/2) x,x`, `t(1/2,1/2)`, or `1`.
    ///
    /// The letters `a` and `b` stand for the glides by exactly half of that basis vector; every
    /// other glide is `g` with its vector, `g(3/2,0) x,0`, so that no two operations of a group have
    /// the same symbol. An operation of a frieze group is written alike, `a x,0`, where the tables
    /// of these groups print `g x,0`.
    ///
    /// ```
    /// use symcrys::AffineOp;
    /// use symcrys::plane_groups::PlaneGroup;
    ///
    /// let p4gm = PlaneGroup::P4gm.standard_setting();
    /// let symbols: Vec<String> = p4gm
    ///     .describe_operations()
    ///     .iter()
    ///     .map(|d| d.symbol())
    ///     .collect();
    /// assert_eq!(
    ///     symbols,
    ///     [
    ///         "1", "2 0,0", "4+ 0,0", "4- 0,0",
    ///         "b 1/4,y", "a x,1/4", "g(1/2,1/2) x,x", "m x+1/2,-x"
    ///     ]
    /// );
    ///
    /// // An operation by itself: a rotation about 1/2,0.
    /// let op: AffineOp<2> = "-x+1,-y".parse()?;
    /// assert_eq!(op.describe()?.symbol(), "2 1/2,0");
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Printed source
    ///
    /// ITA 2016 Chapter 2.2 (pp. 176–192), the blocks "Symmetry operations".
    // The glide line of a plane group is `g` in Table 2.1.2.1 (p. 145); the pages of the groups
    // write `a` and `b` for the axial glides. ITC Vol. E (2010) Part 2 (pp. 36, 38) writes `g` for
    // those of the frieze groups.
    #[must_use]
    pub fn symbol(&self) -> String {
        symbol(self)
    }
}

impl AffineOperationDescription<1> {
    /// The symbol of the operation of a line, as print writes it: `1`, `m 0` for the reflection
    /// through the point 0, `m 1/4`, and `t(1/2)` for a translation.
    ///
    /// ```
    /// use symcrys::line_groups::LineGroup;
    ///
    /// let pm = LineGroup::Pm.standard_setting();
    /// assert_eq!(pm.describe_operations()[1].symbol(), "m 0");
    /// ```
    ///
    /// # Printed source
    ///
    /// D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D.
    #[must_use]
    pub fn symbol(&self) -> String {
        symbol(self)
    }
}

#[cfg(test)]
mod tests;
