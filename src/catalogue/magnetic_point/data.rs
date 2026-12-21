//! The library data of the black-and-white point groups: the time-reversal assignment.
//!
//! A black-and-white group is its crystal class with half of the operations combined with time
//! reversal. Its standard setting is held as a setting of the class, the frame in which the short
//! symbol of ITC Vol. D Table 1.5.2.3 (pp. 111–112), read along ITA's symmetry directions (ITA 2016
//! Table 2.1.3.1, p. 151), describes the group: up to the tetragonal system the frame of the
//! operators the table prints; for the trigonal and hexagonal groups, whose lateral operators it
//! prints without axes, the frame follows from the symbol alone. With the setting, for each of
//! ITA's selected generators of that setting in their order, whether it is combined with time
//! reversal. Dropping time reversal
//! maps the group one to one onto its class, so these generators generate the group, and its
//! operations come in the order of the operations of the class.

use super::BlackWhitePointGroup;
use crate::catalogue::CrystalClass;

/// The time-reversal assignment of a black-and-white group.
#[derive(Debug, Clone, Copy)]
pub(super) struct Assignment {
    /// The crystal class.
    pub(super) class: CrystalClass,
    /// The number of the setting of the class that is the standard setting of the group.
    pub(super) setting: usize,
    /// Whether each of ITA's selected generators of that setting, in their order, is combined
    /// with time reversal.
    pub(super) reversed: &'static [bool],
}

const fn row(class: CrystalClass, setting: usize, reversed: &'static [bool]) -> Assignment {
    Assignment {
        class,
        setting,
        reversed,
    }
}

/// The time-reversal assignment of `group`.
pub(super) const fn assignment(group: BlackWhitePointGroup) -> Assignment {
    use BlackWhitePointGroup as B;
    use CrystalClass as C;
    match group {
        B::Bar1P => row(C::Bar1, 1, &[true]),
        B::_2P => row(C::_2, 1, &[true]),
        B::MP => row(C::M, 1, &[true]),
        B::_2POverMP => row(C::_2OverM, 1, &[true, false]),
        B::_2OverMP => row(C::_2OverM, 1, &[false, true]),
        B::_2POverM => row(C::_2OverM, 1, &[true, true]),
        B::_2P2P2 => row(C::_222, 1, &[false, true]),
        B::MPMP2 => row(C::Mm2, 1, &[false, true]),
        B::_2PMPM => row(C::Mm2, 2, &[true, false]),
        B::MmPMP => row(C::Mmm, 1, &[true, true, false]),
        B::MPMPMP => row(C::Mmm, 1, &[false, false, true]),
        B::MmmP => row(C::Mmm, 1, &[false, true, true]),
        B::_4P => row(C::_4, 1, &[false, true]),
        B::Bar4P => row(C::Bar4, 1, &[false, true]),
        B::_4POverM => row(C::_4OverM, 1, &[false, true, false]),
        B::_4OverMP => row(C::_4OverM, 1, &[false, false, true]),
        B::_4POverMP => row(C::_4OverM, 1, &[false, true, true]),
        B::_4P22P => row(C::_422, 1, &[false, true, false]),
        B::_42P2P => row(C::_422, 1, &[false, false, true]),
        B::_4PMmP => row(C::_4Mm, 1, &[false, true, false]),
        B::_4MPMP => row(C::_4Mm, 1, &[false, false, true]),
        B::Bar4P2MP => row(C::Bar42M, 1, &[false, true, false]),
        B::Bar4PM2P => row(C::Bar42M, 2, &[false, true, false]),
        B::Bar42PMP => row(C::Bar42M, 1, &[false, false, true]),
        B::_4POverMmmP => row(C::_4OverMmm, 1, &[false, true, false, false]),
        B::_4OverMmPMP => row(C::_4OverMmm, 1, &[false, false, true, false]),
        B::_4OverMPMPMP => row(C::_4OverMmm, 1, &[false, false, false, true]),
        B::_4OverMPMm => row(C::_4OverMmm, 1, &[false, false, true, true]),
        B::_4POverMPMPM => row(C::_4OverMmm, 1, &[false, true, false, true]),
        B::Bar3P => row(C::Bar3, 1, &[false, true]),
        B::_32P => row(C::_32, 1, &[false, true]),
        B::_3MP => row(C::_3M, 1, &[false, true]),
        B::Bar3MP => row(C::Bar3M, 1, &[false, true, false]),
        B::Bar3PMP => row(C::Bar3M, 1, &[false, false, true]),
        B::Bar3PM => row(C::Bar3M, 1, &[false, true, true]),
        B::_6P => row(C::_6, 1, &[false, true]),
        B::Bar6P => row(C::Bar6, 1, &[false, true]),
        B::_6POverMP => row(C::_6OverM, 1, &[false, true, false]),
        B::_6OverMP => row(C::_6OverM, 1, &[false, false, true]),
        B::_6POverM => row(C::_6OverM, 1, &[false, true, true]),
        B::_6P22P => row(C::_622, 1, &[false, true, false]),
        B::_62P2P => row(C::_622, 1, &[false, false, true]),
        B::_6PMmP => row(C::_6Mm, 1, &[false, true, false]),
        B::_6MPMP => row(C::_6Mm, 1, &[false, false, true]),
        B::Bar6P2MP => row(C::Bar6M2, 2, &[false, true, false]),
        B::Bar6PM2P => row(C::Bar6M2, 1, &[false, true, false]),
        B::Bar6MP2P => row(C::Bar6M2, 1, &[false, false, true]),
        B::_6POverMPMmP => row(C::_6OverMmm, 1, &[false, true, false, false]),
        B::_6OverMmPMP => row(C::_6OverMmm, 1, &[false, false, true, false]),
        B::_6OverMPMPMP => row(C::_6OverMmm, 1, &[false, false, false, true]),
        B::_6OverMPMm => row(C::_6OverMmm, 1, &[false, false, true, true]),
        B::_6POverMmmP => row(C::_6OverMmm, 1, &[false, true, true, true]),
        B::MPBar3P => row(C::MBar3, 1, &[false, false, false, true]),
        B::_4P32P => row(C::_432, 1, &[false, false, false, true]),
        B::Bar4P3MP => row(C::Bar43M, 1, &[false, false, false, true]),
        B::MBar3MP => row(C::MBar3M, 1, &[false, false, false, true, false]),
        B::MPBar3PMP => row(C::MBar3M, 1, &[false, false, false, false, true]),
        B::MPBar3PM => row(C::MBar3M, 1, &[false, false, false, true, true]),
    }
}
