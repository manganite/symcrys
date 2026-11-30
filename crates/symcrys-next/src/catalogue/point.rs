//! The 32 crystal classes: their settings, their operations from ITA's selected generators, and
//! the properties those operations decide.

#![allow(clippy::used_underscore_items)]

mod data;

use super::symbols;
use super::{Cache, CatalogueKey, Setting, sealed, select};
use crate::error::Result;
use crate::group::{Group, PointLaw};
use crate::lattice::{CoordinateChange, UniqueAxis};
use crate::math::Matrix;
use crate::op::{NonMagnetic, PointOp};
use crate::tolerances::CRYSTAL_CLASS_ORDER;
use data::Source;

/// A crystal class: one of the 32 crystallographic point groups, in the order of ITA 2016 Table
/// 3.2.3.2 (pp. 745–769).
///
/// A variant is named after the short Hermann–Mauguin symbol of the class: an overbar is `Bar`,
/// `/` is `Over`, an identifier that would begin with a digit begins with `_`, and a letter is
/// upper case as the first letter of the symbol and as the first letter after `Bar` or `Over`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum CrystalClass {
    /// `1`
    _1,
    /// `-1`
    Bar1,
    /// `2`
    _2,
    /// `m`
    M,
    /// `2/m`
    _2OverM,
    /// `222`
    _222,
    /// `mm2`
    Mm2,
    /// `mmm`
    Mmm,
    /// `4`
    _4,
    /// `-4`
    Bar4,
    /// `4/m`
    _4OverM,
    /// `422`
    _422,
    /// `4mm`
    _4Mm,
    /// `-42m`
    Bar42M,
    /// `4/mmm`
    _4OverMmm,
    /// `3`
    _3,
    /// `-3`
    Bar3,
    /// `32`
    _32,
    /// `3m`
    _3M,
    /// `-3m`
    Bar3M,
    /// `6`
    _6,
    /// `-6`
    Bar6,
    /// `6/m`
    _6OverM,
    /// `622`
    _622,
    /// `6mm`
    _6Mm,
    /// `-6m2`
    Bar6M2,
    /// `6/mmm`
    _6OverMmm,
    /// `23`
    _23,
    /// `m-3`
    MBar3,
    /// `432`
    _432,
    /// `-43m`
    Bar43M,
    /// `m-3m`
    MBar3M,
}

impl sealed::Key for CrystalClass {}

impl CatalogueKey for CrystalClass {
    const ALL: &'static [Self] = &[
        Self::_1,
        Self::Bar1,
        Self::_2,
        Self::M,
        Self::_2OverM,
        Self::_222,
        Self::Mm2,
        Self::Mmm,
        Self::_4,
        Self::Bar4,
        Self::_4OverM,
        Self::_422,
        Self::_4Mm,
        Self::Bar42M,
        Self::_4OverMmm,
        Self::_3,
        Self::Bar3,
        Self::_32,
        Self::_3M,
        Self::Bar3M,
        Self::_6,
        Self::Bar6,
        Self::_6OverM,
        Self::_622,
        Self::_6Mm,
        Self::Bar6M2,
        Self::_6OverMmm,
        Self::_23,
        Self::MBar3,
        Self::_432,
        Self::Bar43M,
        Self::MBar3M,
    ];

    fn ordinal(self) -> usize {
        self as usize
    }
}

/// A crystal system (ITA 2016 Table 3.2.2.1, p. 738).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum CrystalSystem {
    /// Triclinic.
    Triclinic,
    /// Monoclinic.
    Monoclinic,
    /// Orthorhombic.
    Orthorhombic,
    /// Tetragonal.
    Tetragonal,
    /// Trigonal.
    Trigonal,
    /// Hexagonal.
    Hexagonal,
    /// Cubic.
    Cubic,
}

/// The axes of a setting of a trigonal class (ITA 2016 Table 3.2.3.2, pp. 752–759).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum LatticeAxes {
    /// Hexagonal axes.
    Hexagonal,
    /// Rhombohedral axes.
    Rhombohedral,
}

/// What the catalogue derives for a crystal class, computed on first use.
struct ClassEntry {
    settings: Box<[Setting<CrystalClass>]>,
    groups: Box<[SettingEntry]>,
    system: CrystalSystem,
    centrosymmetric: bool,
    polar: bool,
    enantiomorphic: bool,
    key: Box<str>,
    shubnikov: Box<str>,
}

struct SettingEntry {
    generators: Box<[PointOp<3>]>,
    group: Group<PointLaw<3, NonMagnetic>>,
    unique_axis: Option<UniqueAxis>,
    axes: Option<LatticeAxes>,
    symbol: Box<str>,
    full_symbol: Box<str>,
}

static CLASSES: Cache<CrystalClass, ClassEntry> = Cache::new();

impl CrystalClass {
    fn entry(self) -> &'static ClassEntry {
        CLASSES.get(self, ClassEntry::new)
    }

    /// The settings ITC prints, in the order of their indices.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The ITC default setting, setting 1.
    pub fn default_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            index: 1,
        }
    }

    /// The setting with the 1-based `index`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) where the class has no setting of
    /// that index.
    pub fn setting(self, index: usize) -> Result<Setting<Self>> {
        select(self.settings(), index)
    }

    /// The number of operations.
    #[must_use]
    pub fn order(self) -> usize {
        self.entry().groups[0].group.order()
    }

    /// The crystal system: cubic with more than one threefold axis, hexagonal with a sixfold
    /// axis of rotation or rotoinversion, trigonal with one threefold axis, tetragonal with a
    /// fourfold axis, orthorhombic with three twofold axes (of rotation or normal to a mirror
    /// plane), monoclinic with one, triclinic otherwise.
    pub fn crystal_system(self) -> CrystalSystem {
        self.entry().system
    }

    /// Whether the class contains the inversion.
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.entry().centrosymmetric
    }

    /// Whether a direction is fixed by every operation: the 10 polar classes, which allow a
    /// property vector such as the pyroelectric one (ITA 2016 Table 3.2.2.1, p. 738).
    #[must_use]
    pub fn is_polar(self) -> bool {
        self.entry().polar
    }

    /// Whether every operation is a rotation: the 11 enantiomorphic classes, whose crystals occur
    /// in a right- and a left-handed form (ITA 2016 Table 3.2.2.1, p. 738).
    #[must_use]
    pub fn is_enantiomorphic(self) -> bool {
        self.entry().enantiomorphic
    }

    /// The Laue class: the class of the operations together with their products with the
    /// inversion, the centrosymmetric class of the same crystal system and of that order.
    ///
    /// # Panics
    ///
    /// Where the catalogue lacks that class, a fault of the crate's data.
    pub fn laue_class(self) -> Self {
        let order = if self.is_centrosymmetric() {
            self.order()
        } else {
            2 * self.order()
        };
        let system = self.crystal_system();
        Self::ALL
            .iter()
            .copied()
            .find(|c| c.is_centrosymmetric() && c.crystal_system() == system && c.order() == order)
            .expect("every crystal system holds the centrosymmetric class of each Laue order")
    }

    /// The Schoenflies symbol, subscripts written inline (`C3v`, `D2d`, `Oh`), as ITA 2016 Table
    /// 3.2.3.2 (pp. 745–769) prints it: `C3i` for `-3`. It names no orientation.
    #[must_use]
    pub fn schoenflies(self) -> &'static str {
        data::schoenflies(self)
    }

    /// The Shubnikov symbol of ITC Vol. D Table 1.5.2.3 (pp. 111–112), as print shows it: the
    /// overbar, which marks a rotoreflection (`6̅` is 3̄), as the combining overbar U+0305 after
    /// its digit, `·` for the centred dot (`m·2:m` for `mmm`, `6̅/4` for `m-3m`). It names no
    /// orientation.
    #[must_use]
    pub fn shubnikov(self) -> &'static str {
        &self.entry().shubnikov
    }
}

impl std::fmt::Display for CrystalClass {
    /// The key: the ITC short symbol of the class without the `1` that fixes an orientation
    /// (`32`, `-3m`, `m-3m`; ITC Vol. D Table 1.5.2.3).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.entry().key)
    }
}

impl Setting<CrystalClass> {
    fn entry(self) -> &'static SettingEntry {
        &self.key.entry().groups[usize::from(self.index) - 1]
    }

    /// The unique axis of a setting of a monoclinic class: the basis vector along the twofold
    /// axis of rotation or normal to the mirror plane.
    #[must_use]
    pub fn unique_axis(self) -> Option<UniqueAxis> {
        self.entry().unique_axis
    }

    /// The axes of a setting of a trigonal class: hexagonal where c is the threefold axis,
    /// rhombohedral otherwise.
    #[must_use]
    pub fn axes(self) -> Option<LatticeAxes> {
        self.entry().axes
    }

    /// The operations, as matrices W in the basis of the conventional coordinate system of the
    /// setting: in ITA's order of the general position (ITA 2016 Table 3.2.3.2) for a setting
    /// ITA prints there, in the order of the setting it is derived from for the others.
    #[must_use]
    pub fn operations(self) -> &'static [PointOp<3>] {
        self.entry().group.elements()
    }

    /// ITA's selected generators, in their order: those ITA prints for the setting, or those of
    /// the setting it is derived from, in its basis.
    #[must_use]
    pub fn generators(self) -> &'static [PointOp<3>] {
        &self.entry().generators
    }

    /// The short Hermann–Mauguin symbol, as the headlines of ITA 2016 Table 3.2.3.2 write it, with
    /// the `1` that fixes the orientation (`321`, `31m`, `-3m1`; `32` with rhombohedral axes).
    ///
    /// It is computed from the elements along the symmetry directions of ITA 2016 Table 2.1.3.1
    /// (p. 151): the full symbol without spaces, `2/m` written `m` (in the cubic system also `4/m`);
    /// a monoclinic symbol keeps `2/m` and leaves out its `1`s (`2/m`, `m`).
    #[must_use]
    pub fn symbol(self) -> &'static str {
        &self.entry().symbol
    }

    /// The full Hermann–Mauguin symbol: one entry per symmetry direction of ITA 2016 Table 2.1.3.1
    /// (p. 151), separated by single spaces, `1` for a direction without symmetry (`-3 2/m 1`,
    /// `1 2 1`, `4/m -3 2/m`). An entry is `n/m` for an even axis n with a mirror normal to it,
    /// `-6` for a threefold axis with a mirror normal to it, otherwise `m`, `-3`, `-4`, `n` or `1`;
    /// a symbol whose further entries are all `1` is its first (`4`, `-3`, `6/m`), except in the
    /// monoclinic system, and a cubic symbol leaves out a last `1` (`2 3`).
    #[must_use]
    pub fn full_symbol(self) -> &'static str {
        &self.entry().full_symbol
    }
}

impl ClassEntry {
    fn new(class: CrystalClass) -> Self {
        let data = data::settings(class);
        let mut generators: Vec<Box<[PointOp<3>]>> = Vec::with_capacity(data.len());
        for setting in data {
            let list = match *setting {
                Source::Printed(matrices) => matrices.iter().map(|&w| operation(w)).collect(),
                Source::Changed { from, basis } => {
                    let change = CoordinateChange::of_basis(
                        basis
                            .basis()
                            .to_rational()
                            .expect("a setting basis has entries ±1"),
                    )
                    .expect("a setting basis is invertible");
                    generators[from - 1]
                        .iter()
                        .map(|g| {
                            let changed = g
                                .transformed(&change)
                                .expect("a setting basis keeps the lattice of a class");
                            operation(*changed.linear_part())
                        })
                        .collect()
                }
            };
            generators.push(list);
        }
        let groups: Box<[SettingEntry]> = generators
            .into_iter()
            .map(|generators| {
                let group =
                    Group::from_generators(PointLaw::default(), &generators, CRYSTAL_CLASS_ORDER)
                        .expect("ITA's selected generators generate a crystal class");
                let system = crystal_system(group.elements());
                let axes = (system == CrystalSystem::Trigonal).then(|| axes(group.elements()));
                let positions = symbols::positions(
                    &symbols::elements(group.elements()),
                    system,
                    axes == Some(LatticeAxes::Rhombohedral),
                );
                SettingEntry {
                    unique_axis: (system == CrystalSystem::Monoclinic)
                        .then(|| unique_axis(group.elements())),
                    axes,
                    symbol: symbols::short(&positions, system).into(),
                    full_symbol: symbols::full(&positions).into(),
                    group,
                    generators,
                }
            })
            .collect();
        let settings = (1..=groups.len())
            .map(|index| Setting {
                key: class,
                index: u8::try_from(index).expect("a class has at most three settings"),
            })
            .collect();
        let operations = groups[0].group.elements();
        let system = crystal_system(operations);
        let elements = symbols::elements(operations);
        Self {
            settings,
            system,
            key: symbols::key(&symbols::positions(&elements, system, false), system).into(),
            shubnikov: symbols::shubnikov(&elements).into(),
            centrosymmetric: operations
                .iter()
                .any(|op| op.linear_part().rows() == &[[-1, 0, 0], [0, -1, 0], [0, 0, -1]]),
            polar: is_polar(operations),
            enantiomorphic: operations.iter().all(|op| op.linear_part().det() == Ok(1)),
            groups,
        }
    }
}

fn operation(w: Matrix<i64, 3>) -> PointOp<3> {
    PointOp::new(w, (), NonMagnetic).expect("the generators of a class are unimodular")
}

/// The rotation det(W)·W of an operation W of a class.
fn rotation(w: &Matrix<i64, 3>) -> Matrix<i64, 3> {
    let det = w.det().expect("an operation of a class has determinant ±1");
    w.map(|x| det * x)
}

/// The order of a crystallographic rotation, from its trace.
fn rotation_order(r: &Matrix<i64, 3>) -> u8 {
    match r
        .trace()
        .expect("an operation of a class has a small trace")
    {
        3 => 1,
        -1 => 2,
        0 => 3,
        1 => 4,
        2 => 6,
        _ => unreachable!("a crystallographic rotation has trace -1, 0, 1, 2 or 3"),
    }
}

/// The crystal system from the distinct rotations det(W)·W of the operations: a rotoinversion
/// counts as its rotation, a reflection as the twofold rotation about its normal.
fn crystal_system(operations: &[PointOp<3>]) -> CrystalSystem {
    let mut rotations: Vec<Matrix<i64, 3>> = Vec::with_capacity(operations.len());
    for op in operations {
        let r = rotation(op.linear_part());
        if !rotations.contains(&r) {
            rotations.push(r);
        }
    }
    let count = |n: u8| rotations.iter().filter(|r| rotation_order(r) == n).count();
    if count(3) > 2 {
        CrystalSystem::Cubic
    } else if count(6) > 0 {
        CrystalSystem::Hexagonal
    } else if count(3) > 0 {
        CrystalSystem::Trigonal
    } else if count(4) > 0 {
        CrystalSystem::Tetragonal
    } else if count(2) >= 3 {
        CrystalSystem::Orthorhombic
    } else if count(2) > 0 {
        CrystalSystem::Monoclinic
    } else {
        CrystalSystem::Triclinic
    }
}

/// The basis vector that the rotation det(W)·W of every operation of a monoclinic class keeps.
fn unique_axis(operations: &[PointOp<3>]) -> UniqueAxis {
    let fixed = |i: usize| {
        operations
            .iter()
            .all(|op| rotation(op.linear_part()).column(i).components()[i] == 1)
    };
    match (fixed(0), fixed(1), fixed(2)) {
        (true, false, false) => UniqueAxis::A,
        (false, true, false) => UniqueAxis::B,
        (false, false, true) => UniqueAxis::C,
        _ => unreachable!("a monoclinic class keeps one basis vector"),
    }
}

/// Hexagonal axes where the threefold rotations of a trigonal class keep c, rhombohedral
/// otherwise.
fn axes(operations: &[PointOp<3>]) -> LatticeAxes {
    let keeps_c = operations
        .iter()
        .map(|op| rotation(op.linear_part()))
        .filter(|r| rotation_order(r) == 3)
        .all(|r| r.column(2).components() == &[0, 0, 1]);
    if keeps_c {
        LatticeAxes::Hexagonal
    } else {
        LatticeAxes::Rhombohedral
    }
}

/// Whether the sum of the matrices, |G| times the projection onto the directions every
/// operation fixes, is not zero.
fn is_polar(operations: &[PointOp<3>]) -> bool {
    let mut sum = [[0_i64; 3]; 3];
    for op in operations {
        for (i, row) in op.linear_part().rows().iter().enumerate() {
            for (j, x) in row.iter().enumerate() {
                sum[i][j] += x;
            }
        }
    }
    sum.iter().flatten().any(|&x| x != 0)
}

#[cfg(test)]
mod tests;
