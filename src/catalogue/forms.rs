//! The types of crystal forms, vocabulary: the 47 of three dimensions with their usual English
//! names, numbers of faces and eigensymmetries, which define the names (ITA 2016 Table 3.2.1.3,
//! pp. 724–726); the ten edge forms of the plane with their names and numbers of edges (ITA 2016
//! Table 3.2.3.1, pp. 742–744) and the eigensymmetry each name states; the pedion and the pinacoid
//! of one dimension, named by the crate (`docs/conventions.md`, "Groups of one dimension").

mod text;

use std::convert::Infallible;

use super::{CrystalClass, LinePointGroup, PlanePointGroup};
use crate::analysis::forms::FormTypeData;

/// Which of two cubic forms on the faces (hhl) a type is: the two have the same indices and differ
/// in which of |h| and |l| is the larger.
///
/// With |h| < |l| the faces (hhl) of `m-3m` form a tetragon-trioctahedron, with |h| > |l| a
/// trigon-trioctahedron. Given by [`CrystalFormType::hhl_condition`]; its text is `|h|<|l|` or
/// `|h|>|l|`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum HhlCondition {
    /// |h| < |l|.
    HSmaller,
    /// |h| > |l|.
    HLarger,
}

impl HhlCondition {
    /// The two conditions: |h| < |l|, then |h| > |l|.
    ///
    /// ```
    /// use symcrys::crystal_classes::HhlCondition;
    ///
    /// assert_eq!(HhlCondition::ALL.len(), 2);
    /// assert_eq!(HhlCondition::ALL[0], HhlCondition::HSmaller);
    /// ```
    pub const ALL: [Self; 2] = [Self::HSmaller, Self::HLarger];
}

/// The eigensymmetry of a type of crystal form: the symmetry of the form as a body of its own,
/// whatever group generates it.
///
/// A cube has `m-3m`, also as a form of `23`. The pedion and the pinacoid have infinitely many
/// symmetry operations, those of a cone and of a cylinder; every other type has the symmetry of a
/// crystal class. Given by [`CrystalFormType::eigensymmetry`].
// ITA 2016 § 3.2.1.2.4 (p. 723). The class is that of the eigensymmetry in whatever orientation
// Table 3.2.1.3 writes it (`-62m` is the class `-6m2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum Eigensymmetry {
    /// The symmetry of a crystal class.
    Class(CrystalClass),
    /// ∞m, the symmetry of a cone: that of the pedion.
    Cone,
    /// ∞/mm, the symmetry of a cylinder: that of the pinacoid.
    Cylinder,
}

mod sealed {
    pub trait FormTypes {}
}

/// The dimension `N` as a type, which names the types of its crystal forms: [`FormTypes::FormType`]
/// is a [`CrystalFormType`] in space, a [`PlaneCrystalFormType`] in the plane and a
/// [`LineCrystalFormType`] on the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CrystalFormTypes<const N: usize>;

/// Names the types of the crystal forms of a dimension.
///
/// Implemented by [`CrystalFormTypes<N>`](CrystalFormTypes) for the dimensions 1, 2 and 3. The
/// trait is sealed: these types alone have it.
pub trait FormTypes: sealed::FormTypes {
    /// The type of a crystal form of the dimension.
    type FormType: Copy
        + Eq
        + std::hash::Hash
        + std::fmt::Debug
        + std::fmt::Display
        + std::str::FromStr<Err = crate::error::Error>;
}

impl sealed::FormTypes for CrystalFormTypes<3> {}

impl FormTypes for CrystalFormTypes<3> {
    type FormType = CrystalFormType;
}

impl sealed::FormTypes for CrystalFormTypes<2> {}

impl FormTypes for CrystalFormTypes<2> {
    type FormType = PlaneCrystalFormType;
}

impl sealed::FormTypes for CrystalFormTypes<1> {}

impl FormTypes for CrystalFormTypes<1> {
    type FormType = LineCrystalFormType;
}

/// A type of crystal form of a one-dimensional crystal, whose faces are points of the line: the
/// pedion, one face, or the pinacoid, two.
///
/// Made from its name, `"pinacoid".parse()`.
// Named after the forms of space with one face and with two parallel ones (ITA 2016 Table 3.2.1.3,
// pp. 724–726); print names none in one dimension (`docs/conventions.md`, "Crystal forms").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum LineCrystalFormType {
    /// One face, of the symmetry `1`.
    Pedion,
    /// Two faces, of the symmetry `m`.
    Pinacoid,
}

impl LineCrystalFormType {
    /// The two types: the pedion, then the pinacoid.
    pub const ALL: [Self; 2] = [Self::Pedion, Self::Pinacoid];

    /// The names of the type in lower case, one for each, such as `pedion`.
    #[must_use]
    pub const fn names(self) -> &'static [&'static str] {
        match self {
            Self::Pedion => &["pedion"],
            Self::Pinacoid => &["pinacoid"],
        }
    }

    /// The number of faces.
    #[must_use]
    pub const fn faces(self) -> usize {
        match self {
            Self::Pedion => 1,
            Self::Pinacoid => 2,
        }
    }

    /// The eigensymmetry: the symmetry of the form as a figure of its own, `1` or `m`.
    pub const fn eigensymmetry(self) -> LinePointGroup {
        match self {
            Self::Pedion => LinePointGroup::_1,
            Self::Pinacoid => LinePointGroup::M,
        }
    }
}

/// One of the ten types of edge form, the crystal forms of a two-dimensional crystal, such as the
/// square or the ditrigon.
///
/// A type has a number of edges and a symmetry as a figure of its own
/// ([`eigensymmetry`](Self::eigensymmetry)). Made from its name, `"pair of edges".parse()`;
/// [`ALL`](Self::ALL) lists the types.
///
/// # Printed source
///
/// ITA 2016 Table 3.2.3.1 (pp. 742–744), which gives the names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum PlaneCrystalFormType {
    /// One edge, of the symmetry `m`.
    SingleEdge,
    /// Two parallel edges, of the symmetry `2mm`.
    PairOfParallelEdges,
    /// Two edges that are not parallel, of the symmetry `m`.
    PairOfEdges,
    /// Four edges, of the symmetry `2mm`.
    Rhomb,
    /// Four edges, of the symmetry `4mm`.
    Square,
    /// Eight edges, of the symmetry `4mm`.
    Ditetragon,
    /// Three edges, of the symmetry `3m`.
    Trigon,
    /// Six edges, of the symmetry `3m`.
    Ditrigon,
    /// Six edges, of the symmetry `6mm`.
    Hexagon,
    /// Twelve edges, of the symmetry `6mm`.
    Dihexagon,
}

impl PlaneCrystalFormType {
    /// The ten types, from the single edge to the dihexagon, in the order in which they first occur
    /// among the plane point groups.
    pub const ALL: [Self; 10] = [
        Self::SingleEdge,
        Self::PairOfParallelEdges,
        Self::PairOfEdges,
        Self::Rhomb,
        Self::Square,
        Self::Ditetragon,
        Self::Trigon,
        Self::Ditrigon,
        Self::Hexagon,
        Self::Dihexagon,
    ];

    /// The name, the number of edges and the eigensymmetry.
    const fn entry(self) -> (&'static [&'static str], usize, PlanePointGroup) {
        use PlanePointGroup as P;
        match self {
            Self::SingleEdge => (&["single edge"], 1, P::M),
            Self::PairOfParallelEdges => (&["pair of parallel edges"], 2, P::_2Mm),
            Self::PairOfEdges => (&["pair of edges"], 2, P::M),
            Self::Rhomb => (&["rhomb"], 4, P::_2Mm),
            Self::Square => (&["square"], 4, P::_4Mm),
            Self::Ditetragon => (&["ditetragon"], 8, P::_4Mm),
            Self::Trigon => (&["trigon"], 3, P::_3M),
            Self::Ditrigon => (&["ditrigon"], 6, P::_3M),
            Self::Hexagon => (&["hexagon"], 6, P::_6Mm),
            Self::Dihexagon => (&["dihexagon"], 12, P::_6Mm),
        }
    }

    /// The names of the type in lower case, one for each, such as `pair of parallel edges`.
    #[must_use]
    pub const fn names(self) -> &'static [&'static str] {
        self.entry().0
    }

    /// The number of edges.
    #[must_use]
    pub const fn edges(self) -> usize {
        self.entry().1
    }

    /// The eigensymmetry: the symmetry of the form as a figure of its own, whatever group generates
    /// it, such as `4mm` of a square and `3m` of a ditrigon.
    pub const fn eigensymmetry(self) -> PlanePointGroup {
        self.entry().2
    }
}

/// One of the 47 types of crystal form, such as the cube, the rhombohedron or the tetragonal prism.
///
/// A type has a number of faces and a symmetry as a body of its own
/// ([`eigensymmetry`](Self::eigensymmetry)). Made from any of its [`names`](Self::names),
/// `"hexahedron".parse()`; [`ALL`](Self::ALL) lists the types.
///
/// # Printed source
///
/// ITA 2016 Table 3.2.1.3 (pp. 724–726), which numbers the types as [`ALL`](Self::ALL) lists them,
/// from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum CrystalFormType {
    /// The pedion or monohedron.
    Pedion,
    /// The pinacoid or parallelohedron.
    Pinacoid,
    /// The sphenoid, dome or dihedron.
    Sphenoid,
    /// The rhombic disphenoid or rhombic tetrahedron.
    RhombicDisphenoid,
    /// The rhombic pyramid.
    RhombicPyramid,
    /// The rhombic prism.
    RhombicPrism,
    /// The rhombic dipyramid.
    RhombicDipyramid,
    /// The tetragonal pyramid.
    TetragonalPyramid,
    /// The tetragonal disphenoid or tetragonal tetrahedron.
    TetragonalDisphenoid,
    /// The tetragonal prism.
    TetragonalPrism,
    /// The tetragonal trapezohedron.
    TetragonalTrapezohedron,
    /// The ditetragonal pyramid.
    DitetragonalPyramid,
    /// The tetragonal scalenohedron.
    TetragonalScalenohedron,
    /// The tetragonal dipyramid.
    TetragonalDipyramid,
    /// The ditetragonal prism.
    DitetragonalPrism,
    /// The ditetragonal dipyramid.
    DitetragonalDipyramid,
    /// The trigonal pyramid.
    TrigonalPyramid,
    /// The trigonal prism.
    TrigonalPrism,
    /// The trigonal trapezohedron.
    TrigonalTrapezohedron,
    /// The ditrigonal pyramid.
    DitrigonalPyramid,
    /// The rhombohedron.
    Rhombohedron,
    /// The ditrigonal prism.
    DitrigonalPrism,
    /// The hexagonal pyramid.
    HexagonalPyramid,
    /// The trigonal dipyramid.
    TrigonalDipyramid,
    /// The hexagonal prism.
    HexagonalPrism,
    /// The ditrigonal scalenohedron or hexagonal scalenohedron.
    DitrigonalScalenohedron,
    /// The hexagonal trapezohedron.
    HexagonalTrapezohedron,
    /// The dihexagonal pyramid.
    DihexagonalPyramid,
    /// The ditrigonal dipyramid.
    DitrigonalDipyramid,
    /// The dihexagonal prism.
    DihexagonalPrism,
    /// The hexagonal dipyramid.
    HexagonalDipyramid,
    /// The dihexagonal dipyramid.
    DihexagonalDipyramid,
    /// The tetrahedron.
    Tetrahedron,
    /// The cube or hexahedron.
    Cube,
    /// The octahedron.
    Octahedron,
    /// The pentagon-tritetrahedron, tetartoid or tetrahedral pentagon-dodecahedron.
    PentagonTritetrahedron,
    /// The pentagon-dodecahedron, dihexahedron or pyritohedron.
    PentagonDodecahedron,
    /// The tetragon-tritetrahedron, deltohedron or deltoid-dodecahedron.
    TetragonTritetrahedron,
    /// The trigon-tritetrahedron or tristetrahedron.
    TrigonTritetrahedron,
    /// The rhomb-dodecahedron.
    RhombDodecahedron,
    /// The didodecahedron, diploid or dyakisdodecahedron.
    Didodecahedron,
    /// The trigon-trioctahedron or trisoctahedron.
    TrigonTrioctahedron,
    /// The tetragon-trioctahedron, trapezohedron or deltoid-icositetrahedron.
    TetragonTrioctahedron,
    /// The pentagon-trioctahedron or gyroid.
    PentagonTrioctahedron,
    /// The hexatetrahedron or hexakistetrahedron.
    Hexatetrahedron,
    /// The tetrahexahedron or tetrakishexahedron.
    Tetrahexahedron,
    /// The hexaoctahedron or hexakisoctahedron.
    Hexaoctahedron,
}

/// One type as vocabulary: its names, number of faces and eigensymmetry.
struct Entry {
    names: &'static [&'static str],
    faces: usize,
    eigensymmetry: Eigensymmetry,
}

const fn entry(
    names: &'static [&'static str],
    faces: usize,
    eigensymmetry: Eigensymmetry,
) -> Entry {
    Entry {
        names,
        faces,
        eigensymmetry,
    }
}

const fn class(c: CrystalClass) -> Eigensymmetry {
    Eigensymmetry::Class(c)
}

impl CrystalFormType {
    /// The 47 types, those of the triclinic to hexagonal groups, from the pedion on, before those
    /// of the cubic groups, from the tetrahedron to the hexaoctahedron.
    pub const ALL: [Self; 47] = [
        Self::Pedion,
        Self::Pinacoid,
        Self::Sphenoid,
        Self::RhombicDisphenoid,
        Self::RhombicPyramid,
        Self::RhombicPrism,
        Self::RhombicDipyramid,
        Self::TetragonalPyramid,
        Self::TetragonalDisphenoid,
        Self::TetragonalPrism,
        Self::TetragonalTrapezohedron,
        Self::DitetragonalPyramid,
        Self::TetragonalScalenohedron,
        Self::TetragonalDipyramid,
        Self::DitetragonalPrism,
        Self::DitetragonalDipyramid,
        Self::TrigonalPyramid,
        Self::TrigonalPrism,
        Self::TrigonalTrapezohedron,
        Self::DitrigonalPyramid,
        Self::Rhombohedron,
        Self::DitrigonalPrism,
        Self::HexagonalPyramid,
        Self::TrigonalDipyramid,
        Self::HexagonalPrism,
        Self::DitrigonalScalenohedron,
        Self::HexagonalTrapezohedron,
        Self::DihexagonalPyramid,
        Self::DitrigonalDipyramid,
        Self::DihexagonalPrism,
        Self::HexagonalDipyramid,
        Self::DihexagonalDipyramid,
        Self::Tetrahedron,
        Self::Cube,
        Self::Octahedron,
        Self::PentagonTritetrahedron,
        Self::PentagonDodecahedron,
        Self::TetragonTritetrahedron,
        Self::TrigonTritetrahedron,
        Self::RhombDodecahedron,
        Self::Didodecahedron,
        Self::TrigonTrioctahedron,
        Self::TetragonTrioctahedron,
        Self::PentagonTrioctahedron,
        Self::Hexatetrahedron,
        Self::Tetrahexahedron,
        Self::Hexaoctahedron,
    ];

    #[allow(clippy::too_many_lines)]
    const fn entry(self) -> Entry {
        use CrystalClass as C;
        use Eigensymmetry::{Cone, Cylinder};
        match self {
            Self::Pedion => entry(&["pedion", "monohedron"], 1, Cone),
            Self::Pinacoid => entry(&["pinacoid", "parallelohedron"], 2, Cylinder),
            Self::Sphenoid => entry(&["sphenoid", "dome", "dihedron"], 2, class(C::Mm2)),
            Self::RhombicDisphenoid => entry(
                &["rhombic disphenoid", "rhombic tetrahedron"],
                4,
                class(C::_222),
            ),
            Self::RhombicPyramid => entry(&["rhombic pyramid"], 4, class(C::Mm2)),
            Self::RhombicPrism => entry(&["rhombic prism"], 4, class(C::Mmm)),
            Self::RhombicDipyramid => entry(&["rhombic dipyramid"], 8, class(C::Mmm)),
            Self::TetragonalPyramid => entry(&["tetragonal pyramid"], 4, class(C::_4Mm)),
            Self::TetragonalDisphenoid => entry(
                &["tetragonal disphenoid", "tetragonal tetrahedron"],
                4,
                class(C::Bar42M),
            ),
            Self::TetragonalPrism => entry(&["tetragonal prism"], 4, class(C::_4OverMmm)),
            Self::TetragonalTrapezohedron => {
                entry(&["tetragonal trapezohedron"], 8, class(C::_422))
            }
            Self::DitetragonalPyramid => entry(&["ditetragonal pyramid"], 8, class(C::_4Mm)),
            Self::TetragonalScalenohedron => {
                entry(&["tetragonal scalenohedron"], 8, class(C::Bar42M))
            }
            Self::TetragonalDipyramid => entry(&["tetragonal dipyramid"], 8, class(C::_4OverMmm)),
            Self::DitetragonalPrism => entry(&["ditetragonal prism"], 8, class(C::_4OverMmm)),
            Self::DitetragonalDipyramid => {
                entry(&["ditetragonal dipyramid"], 16, class(C::_4OverMmm))
            }
            Self::TrigonalPyramid => entry(&["trigonal pyramid"], 3, class(C::_3M)),
            Self::TrigonalPrism => entry(&["trigonal prism"], 3, class(C::Bar6M2)),
            Self::TrigonalTrapezohedron => entry(&["trigonal trapezohedron"], 6, class(C::_32)),
            Self::DitrigonalPyramid => entry(&["ditrigonal pyramid"], 6, class(C::_3M)),
            Self::Rhombohedron => entry(&["rhombohedron"], 6, class(C::Bar3M)),
            Self::DitrigonalPrism => entry(&["ditrigonal prism"], 6, class(C::Bar6M2)),
            Self::HexagonalPyramid => entry(&["hexagonal pyramid"], 6, class(C::_6Mm)),
            Self::TrigonalDipyramid => entry(&["trigonal dipyramid"], 6, class(C::Bar6M2)),
            Self::HexagonalPrism => entry(&["hexagonal prism"], 6, class(C::_6OverMmm)),
            Self::DitrigonalScalenohedron => entry(
                &["ditrigonal scalenohedron", "hexagonal scalenohedron"],
                12,
                class(C::Bar3M),
            ),
            Self::HexagonalTrapezohedron => entry(&["hexagonal trapezohedron"], 12, class(C::_622)),
            Self::DihexagonalPyramid => entry(&["dihexagonal pyramid"], 12, class(C::_6Mm)),
            Self::DitrigonalDipyramid => entry(&["ditrigonal dipyramid"], 12, class(C::Bar6M2)),
            Self::DihexagonalPrism => entry(&["dihexagonal prism"], 12, class(C::_6OverMmm)),
            Self::HexagonalDipyramid => entry(&["hexagonal dipyramid"], 12, class(C::_6OverMmm)),
            Self::DihexagonalDipyramid => {
                entry(&["dihexagonal dipyramid"], 24, class(C::_6OverMmm))
            }
            Self::Tetrahedron => entry(&["tetrahedron"], 4, class(C::Bar43M)),
            Self::Cube => entry(&["cube", "hexahedron"], 6, class(C::MBar3M)),
            Self::Octahedron => entry(&["octahedron"], 8, class(C::MBar3M)),
            Self::PentagonTritetrahedron => entry(
                &[
                    "pentagon-tritetrahedron",
                    "tetartoid",
                    "tetrahedral pentagon-dodecahedron",
                ],
                12,
                class(C::_23),
            ),
            Self::PentagonDodecahedron => entry(
                &["pentagon-dodecahedron", "dihexahedron", "pyritohedron"],
                12,
                class(C::MBar3),
            ),
            Self::TetragonTritetrahedron => entry(
                &[
                    "tetragon-tritetrahedron",
                    "deltohedron",
                    "deltoid-dodecahedron",
                ],
                12,
                class(C::Bar43M),
            ),
            Self::TrigonTritetrahedron => entry(
                &["trigon-tritetrahedron", "tristetrahedron"],
                12,
                class(C::Bar43M),
            ),
            Self::RhombDodecahedron => entry(&["rhomb-dodecahedron"], 12, class(C::MBar3M)),
            Self::Didodecahedron => entry(
                &["didodecahedron", "diploid", "dyakisdodecahedron"],
                24,
                class(C::MBar3),
            ),
            Self::TrigonTrioctahedron => entry(
                &["trigon-trioctahedron", "trisoctahedron"],
                24,
                class(C::MBar3M),
            ),
            Self::TetragonTrioctahedron => entry(
                &[
                    "tetragon-trioctahedron",
                    "trapezohedron",
                    "deltoid-icositetrahedron",
                ],
                24,
                class(C::MBar3M),
            ),
            Self::PentagonTrioctahedron => {
                entry(&["pentagon-trioctahedron", "gyroid"], 24, class(C::_432))
            }
            Self::Hexatetrahedron => entry(
                &["hexatetrahedron", "hexakistetrahedron"],
                24,
                class(C::Bar43M),
            ),
            Self::Tetrahexahedron => entry(
                &["tetrahexahedron", "tetrakishexahedron"],
                24,
                class(C::MBar3M),
            ),
            Self::Hexaoctahedron => entry(
                &["hexaoctahedron", "hexakisoctahedron"],
                48,
                class(C::MBar3M),
            ),
        }
    }

    /// The usual names of the type in lower case, such as `cube` and `hexahedron`; the first is the
    /// one that its text has.
    #[must_use]
    pub const fn names(self) -> &'static [&'static str] {
        self.entry().names
    }

    /// Vocabulary: a name that is only read, never written, and none of [`names`](Self::names): the
    /// third name of the form of the class 432 in ITA 2016 Table 3.2.3.2 (p. 767), the only one of
    /// that table that Table 3.2.1.3 (pp. 724–726) does not print.
    const READ_NAMES: &'static [(&'static str, Self)] =
        &[("pentagon-icositetrahedron", Self::PentagonTrioctahedron)];

    /// The number of faces.
    #[must_use]
    pub const fn faces(self) -> usize {
        self.entry().faces
    }

    /// The eigensymmetry: the symmetry of the form as a body of its own, whatever group generates
    /// it.
    ///
    /// Most types are told apart by it and by the number of faces; some only by the arrangement of
    /// the faces, such as the tetragonal dipyramid and the ditetragonal prism, both with 8 faces
    /// and `4/mmm`.
    pub const fn eigensymmetry(self) -> Eigensymmetry {
        self.entry().eigensymmetry
    }

    /// Which of |h| and |l| is the larger on the faces (hhl) of the four cubic types that share
    /// these indices with another; `None` for every other type.
    ///
    /// It is |h| > |l| for the trigon-trioctahedron and the tetragon-tritetrahedron, |h| < |l| for
    /// the tetragon-trioctahedron and the trigon-tritetrahedron.
    #[must_use]
    pub const fn hhl_condition(self) -> Option<HhlCondition> {
        self.distinction().1
    }

    /// The order of the rotation of the eigensymmetry about the normal of a mirror through the
    /// first face, where it tells two types of equal number of faces and eigensymmetry apart (a
    /// prism from a dipyramid: the mirror normal to the axis of a prism); none for every other
    /// type.
    pub(crate) const fn mirror_axis(self) -> Option<u8> {
        self.distinction().0
    }

    /// Vocabulary, part of the definition of the types (ITA 2016 Table 3.2.1.3, pp. 724–726): the
    /// geometry that tells apart two types of equal number of faces and eigensymmetry.
    const fn distinction(self) -> (Option<u8>, Option<HhlCondition>) {
        match self {
            Self::DitetragonalPrism | Self::Tetrahexahedron => (Some(4), None),
            Self::TetragonalDipyramid | Self::HexagonalDipyramid => (Some(2), None),
            Self::DitrigonalPrism => (Some(3), None),
            Self::TrigonalDipyramid => (Some(1), None),
            Self::DihexagonalPrism => (Some(6), None),
            Self::TrigonTrioctahedron => (Some(2), Some(HhlCondition::HLarger)),
            Self::TetragonTrioctahedron => (Some(2), Some(HhlCondition::HSmaller)),
            Self::TrigonTritetrahedron => (None, Some(HhlCondition::HSmaller)),
            Self::TetragonTritetrahedron => (None, Some(HhlCondition::HLarger)),
            _ => (None, None),
        }
    }
}

impl FormTypeData<3> for CrystalFormType {
    type Group = CrystalClass;

    const ALL: &'static [Self] = &Self::ALL;

    fn faces(self) -> usize {
        self.faces()
    }

    fn eigensymmetry_group(self) -> Option<CrystalClass> {
        match self.eigensymmetry() {
            Eigensymmetry::Class(class) => Some(class),
            Eigensymmetry::Cone | Eigensymmetry::Cylinder => None,
        }
    }

    fn mirror_axis(self) -> Option<u8> {
        self.mirror_axis()
    }

    type Condition = HhlCondition;

    fn condition(self) -> Option<HhlCondition> {
        self.hhl_condition()
    }

    /// Print lists the form with |h| < |l| first.
    fn place(self) -> u8 {
        u8::from(self.hhl_condition() == Some(HhlCondition::HLarger))
    }
}

impl FormTypeData<2> for PlaneCrystalFormType {
    type Group = PlanePointGroup;
    type Condition = Infallible;

    const ALL: &'static [Self] = &Self::ALL;

    fn faces(self) -> usize {
        self.edges()
    }

    fn eigensymmetry_group(self) -> Option<PlanePointGroup> {
        Some(self.eigensymmetry())
    }
}

impl FormTypeData<1> for LineCrystalFormType {
    type Group = LinePointGroup;
    type Condition = Infallible;

    const ALL: &'static [Self] = &Self::ALL;

    fn faces(self) -> usize {
        self.faces()
    }

    fn eigensymmetry_group(self) -> Option<LinePointGroup> {
        Some(self.eigensymmetry())
    }
}
