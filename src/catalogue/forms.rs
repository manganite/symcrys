//! The types of crystal forms, vocabulary: the 47 of three dimensions with their usual English
//! names, numbers of faces and eigensymmetries, which define the names (ITA 2016 Table 3.2.1.3,
//! pp. 724–726); the ten edge forms of the plane with their names and numbers of edges (ITA 2016
//! Table 3.2.3.1, pp. 742–744) and the eigensymmetry each name states; the pedion and the pinacoid
//! of one dimension, named by the crate (`docs/conventions.md`, "Groups of one dimension").

mod text;

use std::convert::Infallible;

use super::{CrystalClass, LinePointGroup, PlanePointGroup};
use crate::analysis::forms::FormTypeData;

/// Which of the two cubic forms on the faces (hhl) of one position a form is, as ITA prints it
/// with the name (Table 3.2.3.2, pp. 762–769): a trigon- or a tetragon-trioctahedron, a trigon- or
/// a tetragon-tritetrahedron ([`CrystalFormType::hhl_condition`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum HhlCondition {
    /// |h| < |l|.
    HSmaller,
    /// |h| > |l|.
    HLarger,
}

impl HhlCondition {
    /// The two conditions, |h| < |l| first, as print lists the forms.
    ///
    /// ```
    /// use symcrys::crystal_classes::HhlCondition;
    ///
    /// assert_eq!(HhlCondition::ALL.len(), 2);
    /// assert_eq!(HhlCondition::ALL[0], HhlCondition::HSmaller);
    /// ```
    pub const ALL: [Self; 2] = [Self::HSmaller, Self::HLarger];
}

/// The eigensymmetry of a type of crystal form: the point group of the form as a figure of its
/// own (ITA 2016 § 3.2.1.2.4, p. 723). Pedion and pinacoid have a non-crystallographic one, that of
/// a cone or of a cylinder (a Curie group); every other type that of a crystal class, whatever the
/// orientation ITA writes it in (`-62m` is the class `-6m2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum Eigensymmetry {
    /// The eigensymmetry of a crystal class.
    Class(CrystalClass),
    /// ∞m, the symmetry of a cone: the pedion.
    Cone,
    /// ∞/mm, the symmetry of a cylinder: the pinacoid.
    Cylinder,
}

mod sealed {
    pub trait FormTypes {}
}

/// The crystal form types of the dimension `N`, a marker type named as
/// [`CrystalForm<N>`](crate::CrystalForm) is: its [`FormTypes::FormType`] holds the types of
/// crystal forms of that dimension, [`CrystalFormType`], [`PlaneCrystalFormType`] or
/// [`LineCrystalFormType`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CrystalFormTypes<const N: usize>;

/// The types of crystal forms of a dimension: [`CrystalFormType`] in three dimensions,
/// [`PlaneCrystalFormType`] in the plane, [`LineCrystalFormType`] on the line.
///
/// The trait is sealed: the dimensions are those of the crate.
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

/// A type of crystal form of a one-dimensional crystal, whose faces are points of the line: one
/// face or two, as ITA defines the pedion (monohedron) and the pinacoid (parallelohedron) by the
/// number of their faces and their parallelism (Table 3.2.1.3, pp. 724–726), named so by the crate
/// as print names none in one dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum LineCrystalFormType {
    /// One face, of the eigensymmetry `1`.
    Pedion,
    /// Two faces, of the eigensymmetry `m` (≡ `-1`).
    Pinacoid,
}

impl LineCrystalFormType {
    /// Every type.
    pub const ALL: [Self; 2] = [Self::Pedion, Self::Pinacoid];

    /// The key, the name, as `Display` writes it.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Pedion => "pedion",
            Self::Pinacoid => "pinacoid",
        }
    }

    /// The names, in lower case, one per type (`["pedion"]`).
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

    /// The eigensymmetry, the point group of the form as a figure of its own, which with the
    /// number of faces defines the type.
    pub const fn eigensymmetry(self) -> LinePointGroup {
        match self {
            Self::Pedion => LinePointGroup::_1,
            Self::Pinacoid => LinePointGroup::M,
        }
    }
}

/// A type of edge form, the crystal form of a two-dimensional crystal, one of the ten of ITA 2016
/// Table 3.2.3.1 (pp. 742–744), named after its usual name. [`ALL`](Self::ALL) holds them in the
/// order in which they first occur among the plane point groups.
///
/// A type follows from its number of edges and its eigensymmetry, the plane point group of the
/// form as a figure of its own, which its name states ([`eigensymmetry`](Self::eigensymmetry)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum PlaneCrystalFormType {
    /// One edge, of the eigensymmetry `m`.
    SingleEdge,
    /// Two parallel edges, of the eigensymmetry `2mm`.
    PairOfParallelEdges,
    /// Two edges that are not parallel, of the eigensymmetry `m`.
    PairOfEdges,
    /// Four edges of the eigensymmetry `2mm`.
    Rhomb,
    /// Four edges of the eigensymmetry `4mm`.
    Square,
    /// Eight edges, of the eigensymmetry `4mm`.
    Ditetragon,
    /// Three edges, of the eigensymmetry `3m`.
    Trigon,
    /// Six edges of the eigensymmetry `3m`.
    Ditrigon,
    /// Six edges of the eigensymmetry `6mm`.
    Hexagon,
    /// Twelve edges, of the eigensymmetry `6mm`.
    Dihexagon,
}

impl PlaneCrystalFormType {
    /// Every type, in the order in which they first occur among the plane point groups.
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

    /// The key, the name with its words joined by `-`, the number of edges and the eigensymmetry.
    const fn entry(
        self,
    ) -> (
        &'static str,
        &'static [&'static str],
        usize,
        PlanePointGroup,
    ) {
        use PlanePointGroup as P;
        match self {
            Self::SingleEdge => ("single-edge", &["single edge"], 1, P::M),
            Self::PairOfParallelEdges => (
                "pair-of-parallel-edges",
                &["pair of parallel edges"],
                2,
                P::_2Mm,
            ),
            Self::PairOfEdges => ("pair-of-edges", &["pair of edges"], 2, P::M),
            Self::Rhomb => ("rhomb", &["rhomb"], 4, P::_2Mm),
            Self::Square => ("square", &["square"], 4, P::_4Mm),
            Self::Ditetragon => ("ditetragon", &["ditetragon"], 8, P::_4Mm),
            Self::Trigon => ("trigon", &["trigon"], 3, P::_3M),
            Self::Ditrigon => ("ditrigon", &["ditrigon"], 6, P::_3M),
            Self::Hexagon => ("hexagon", &["hexagon"], 6, P::_6Mm),
            Self::Dihexagon => ("dihexagon", &["dihexagon"], 12, P::_6Mm),
        }
    }

    /// The key, the name with its words joined by `-` (`pair-of-parallel-edges`), as `Display`
    /// writes it.
    pub(crate) const fn key(self) -> &'static str {
        self.entry().0
    }

    /// The usual English names (ITA 2016 Table 3.2.3.1, pp. 742–744), in lower case: one per type
    /// (`["pair of parallel edges"]`).
    #[must_use]
    pub const fn names(self) -> &'static [&'static str] {
        self.entry().1
    }

    /// The number of edges.
    #[must_use]
    pub const fn edges(self) -> usize {
        self.entry().2
    }

    /// The eigensymmetry, the plane point group of the form as a figure of its own, which with the
    /// number of edges defines the type: the symmetry of the figure the name states (a square
    /// `4mm`, a ditrigon `3m`).
    pub const fn eigensymmetry(self) -> PlanePointGroup {
        self.entry().3
    }
}

/// A type of crystal form, one of the 47 (ITA 2016 Table 3.2.1.3, pp. 724–726), named after the
/// first of its usual names. [`ALL`](Self::ALL) holds them in ITA's order, so that the 1-based
/// position of a type is its number in the table.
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

/// One type as vocabulary: its key, names, number of faces and eigensymmetry.
struct Entry {
    key: &'static str,
    names: &'static [&'static str],
    faces: usize,
    eigensymmetry: Eigensymmetry,
}

const fn entry(
    key: &'static str,
    names: &'static [&'static str],
    faces: usize,
    eigensymmetry: Eigensymmetry,
) -> Entry {
    Entry {
        key,
        names,
        faces,
        eigensymmetry,
    }
}

const fn class(c: CrystalClass) -> Eigensymmetry {
    Eigensymmetry::Class(c)
}

impl CrystalFormType {
    /// Every type, in ITA's order.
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
            Self::Pedion => entry("pedion", &["pedion", "monohedron"], 1, Cone),
            Self::Pinacoid => entry("pinacoid", &["pinacoid", "parallelohedron"], 2, Cylinder),
            Self::Sphenoid => entry(
                "sphenoid",
                &["sphenoid", "dome", "dihedron"],
                2,
                class(C::Mm2),
            ),
            Self::RhombicDisphenoid => entry(
                "rhombic-disphenoid",
                &["rhombic disphenoid", "rhombic tetrahedron"],
                4,
                class(C::_222),
            ),
            Self::RhombicPyramid => {
                entry("rhombic-pyramid", &["rhombic pyramid"], 4, class(C::Mm2))
            }
            Self::RhombicPrism => entry("rhombic-prism", &["rhombic prism"], 4, class(C::Mmm)),
            Self::RhombicDipyramid => entry(
                "rhombic-dipyramid",
                &["rhombic dipyramid"],
                8,
                class(C::Mmm),
            ),
            Self::TetragonalPyramid => entry(
                "tetragonal-pyramid",
                &["tetragonal pyramid"],
                4,
                class(C::_4Mm),
            ),
            Self::TetragonalDisphenoid => entry(
                "tetragonal-disphenoid",
                &["tetragonal disphenoid", "tetragonal tetrahedron"],
                4,
                class(C::Bar42M),
            ),
            Self::TetragonalPrism => entry(
                "tetragonal-prism",
                &["tetragonal prism"],
                4,
                class(C::_4OverMmm),
            ),
            Self::TetragonalTrapezohedron => entry(
                "tetragonal-trapezohedron",
                &["tetragonal trapezohedron"],
                8,
                class(C::_422),
            ),
            Self::DitetragonalPyramid => entry(
                "ditetragonal-pyramid",
                &["ditetragonal pyramid"],
                8,
                class(C::_4Mm),
            ),
            Self::TetragonalScalenohedron => entry(
                "tetragonal-scalenohedron",
                &["tetragonal scalenohedron"],
                8,
                class(C::Bar42M),
            ),
            Self::TetragonalDipyramid => entry(
                "tetragonal-dipyramid",
                &["tetragonal dipyramid"],
                8,
                class(C::_4OverMmm),
            ),
            Self::DitetragonalPrism => entry(
                "ditetragonal-prism",
                &["ditetragonal prism"],
                8,
                class(C::_4OverMmm),
            ),
            Self::DitetragonalDipyramid => entry(
                "ditetragonal-dipyramid",
                &["ditetragonal dipyramid"],
                16,
                class(C::_4OverMmm),
            ),
            Self::TrigonalPyramid => {
                entry("trigonal-pyramid", &["trigonal pyramid"], 3, class(C::_3M))
            }
            Self::TrigonalPrism => {
                entry("trigonal-prism", &["trigonal prism"], 3, class(C::Bar6M2))
            }
            Self::TrigonalTrapezohedron => entry(
                "trigonal-trapezohedron",
                &["trigonal trapezohedron"],
                6,
                class(C::_32),
            ),
            Self::DitrigonalPyramid => entry(
                "ditrigonal-pyramid",
                &["ditrigonal pyramid"],
                6,
                class(C::_3M),
            ),
            Self::Rhombohedron => entry("rhombohedron", &["rhombohedron"], 6, class(C::Bar3M)),
            Self::DitrigonalPrism => entry(
                "ditrigonal-prism",
                &["ditrigonal prism"],
                6,
                class(C::Bar6M2),
            ),
            Self::HexagonalPyramid => entry(
                "hexagonal-pyramid",
                &["hexagonal pyramid"],
                6,
                class(C::_6Mm),
            ),
            Self::TrigonalDipyramid => entry(
                "trigonal-dipyramid",
                &["trigonal dipyramid"],
                6,
                class(C::Bar6M2),
            ),
            Self::HexagonalPrism => entry(
                "hexagonal-prism",
                &["hexagonal prism"],
                6,
                class(C::_6OverMmm),
            ),
            Self::DitrigonalScalenohedron => entry(
                "ditrigonal-scalenohedron",
                &["ditrigonal scalenohedron", "hexagonal scalenohedron"],
                12,
                class(C::Bar3M),
            ),
            Self::HexagonalTrapezohedron => entry(
                "hexagonal-trapezohedron",
                &["hexagonal trapezohedron"],
                12,
                class(C::_622),
            ),
            Self::DihexagonalPyramid => entry(
                "dihexagonal-pyramid",
                &["dihexagonal pyramid"],
                12,
                class(C::_6Mm),
            ),
            Self::DitrigonalDipyramid => entry(
                "ditrigonal-dipyramid",
                &["ditrigonal dipyramid"],
                12,
                class(C::Bar6M2),
            ),
            Self::DihexagonalPrism => entry(
                "dihexagonal-prism",
                &["dihexagonal prism"],
                12,
                class(C::_6OverMmm),
            ),
            Self::HexagonalDipyramid => entry(
                "hexagonal-dipyramid",
                &["hexagonal dipyramid"],
                12,
                class(C::_6OverMmm),
            ),
            Self::DihexagonalDipyramid => entry(
                "dihexagonal-dipyramid",
                &["dihexagonal dipyramid"],
                24,
                class(C::_6OverMmm),
            ),
            Self::Tetrahedron => entry("tetrahedron", &["tetrahedron"], 4, class(C::Bar43M)),
            Self::Cube => entry("cube", &["cube", "hexahedron"], 6, class(C::MBar3M)),
            Self::Octahedron => entry("octahedron", &["octahedron"], 8, class(C::MBar3M)),
            Self::PentagonTritetrahedron => entry(
                "pentagon-tritetrahedron",
                &[
                    "pentagon-tritetrahedron",
                    "tetartoid",
                    "tetrahedral pentagon-dodecahedron",
                ],
                12,
                class(C::_23),
            ),
            Self::PentagonDodecahedron => entry(
                "pentagon-dodecahedron",
                &["pentagon-dodecahedron", "dihexahedron", "pyritohedron"],
                12,
                class(C::MBar3),
            ),
            Self::TetragonTritetrahedron => entry(
                "tetragon-tritetrahedron",
                &[
                    "tetragon-tritetrahedron",
                    "deltohedron",
                    "deltoid-dodecahedron",
                ],
                12,
                class(C::Bar43M),
            ),
            Self::TrigonTritetrahedron => entry(
                "trigon-tritetrahedron",
                &["trigon-tritetrahedron", "tristetrahedron"],
                12,
                class(C::Bar43M),
            ),
            Self::RhombDodecahedron => entry(
                "rhomb-dodecahedron",
                &["rhomb-dodecahedron"],
                12,
                class(C::MBar3M),
            ),
            Self::Didodecahedron => entry(
                "didodecahedron",
                &["didodecahedron", "diploid", "dyakisdodecahedron"],
                24,
                class(C::MBar3),
            ),
            Self::TrigonTrioctahedron => entry(
                "trigon-trioctahedron",
                &["trigon-trioctahedron", "trisoctahedron"],
                24,
                class(C::MBar3M),
            ),
            Self::TetragonTrioctahedron => entry(
                "tetragon-trioctahedron",
                &[
                    "tetragon-trioctahedron",
                    "trapezohedron",
                    "deltoid-icositetrahedron",
                ],
                24,
                class(C::MBar3M),
            ),
            Self::PentagonTrioctahedron => entry(
                "pentagon-trioctahedron",
                &["pentagon-trioctahedron", "gyroid"],
                24,
                class(C::_432),
            ),
            Self::Hexatetrahedron => entry(
                "hexatetrahedron",
                &["hexatetrahedron", "hexakistetrahedron"],
                24,
                class(C::Bar43M),
            ),
            Self::Tetrahexahedron => entry(
                "tetrahexahedron",
                &["tetrahexahedron", "tetrakishexahedron"],
                24,
                class(C::MBar3M),
            ),
            Self::Hexaoctahedron => entry(
                "hexaoctahedron",
                &["hexaoctahedron", "hexakisoctahedron"],
                48,
                class(C::MBar3M),
            ),
        }
    }

    /// The key, the first name with its words joined by `-` (`tetragonal-prism`), as `Display`
    /// writes it.
    pub(crate) const fn key(self) -> &'static str {
        self.entry().key
    }

    /// The usual English names, in lower case, in ITA's order: the first is the one the type is
    /// named after (`["sphenoid", "dome", "dihedron"]`).
    #[must_use]
    pub const fn names(self) -> &'static [&'static str] {
        self.entry().names
    }

    /// The number of faces.
    #[must_use]
    pub const fn faces(self) -> usize {
        self.entry().faces
    }

    /// The eigensymmetry, which with the number of faces defines the type, except for the pairs
    /// that differ only in the arrangement of their faces (the tetragonal dipyramid and the
    /// ditetragonal prism, both with 8 faces and the eigensymmetry `4/mmm`).
    pub const fn eigensymmetry(self) -> Eigensymmetry {
        self.entry().eigensymmetry
    }

    /// The condition on the faces (hhl) of the two cubic forms that share them, part of the name
    /// (ITA 2016 Table 3.2.3.2, pp. 762–769): |h| > |l| for the trigon-trioctahedron and the
    /// tetragon-tritetrahedron, |h| < |l| for the tetragon-trioctahedron and the
    /// trigon-tritetrahedron; none for every other type.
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
