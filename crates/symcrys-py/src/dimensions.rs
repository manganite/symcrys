//! Values of the crate of the dimension 1, 2 or 3 held by one class of the package
//! (`crates/MAPPING.md`, decision 2): the dimension is the length of the data, and a class holds
//! the crate's value of its dimension as a variant of an enum of the three.

/// The enum `$any` of the crate's type `$ty` of the dimensions 1, 2 and 3, with the conversion of
/// each into it and [`Pick`] of each from it.
macro_rules! dimensional {
    ($(#[$attr:meta])* $any:ident($ty:ident)) => {
        $(#[$attr])*
        pub(crate) enum $any {
            One($ty<1>),
            Two($ty<2>),
            Three($ty<3>),
        }

        impl $any {
            /// The dimension of the value.
            #[allow(dead_code)]
            pub(crate) const fn dimension(&self) -> usize {
                match self {
                    Self::One(_) => 1,
                    Self::Two(_) => 2,
                    Self::Three(_) => 3,
                }
            }
        }

        $crate::dimensions::dimensional!(@of $any, $ty, 1, One);
        $crate::dimensions::dimensional!(@of $any, $ty, 2, Two);
        $crate::dimensions::dimensional!(@of $any, $ty, 3, Three);
    };
    (@of $any:ident, $ty:ident, $n:literal, $v:ident) => {
        impl From<$ty<$n>> for $any {
            fn from(value: $ty<$n>) -> Self {
                Self::$v(value)
            }
        }

        impl $crate::dimensions::Pick<$any> for $ty<$n> {
            fn pick(any: &$any) -> Option<&Self> {
                match any {
                    $any::$v(value) => Some(value),
                    #[allow(unreachable_patterns)]
                    _ => None,
                }
            }
        }
    };
}
pub(crate) use dimensional;

/// A value of the crate of one dimension, picked from the enum `Any` of its dimensions.
pub(crate) trait Pick<Any>: Sized {
    /// The value of `any` where it is of the dimension of this type.
    fn pick(any: &Any) -> Option<&Self>;
}

/// Evaluates `$body` with `$x` the value of the enum `$any` of its dimension, the body written
/// once for every dimension.
macro_rules! with_dimension {
    ($value:expr, $any:ident, |$x:ident| $body:expr) => {
        match $value {
            $any::One($x) => $body,
            $any::Two($x) => $body,
            $any::Three($x) => $body,
        }
    };
}
pub(crate) use with_dimension;
