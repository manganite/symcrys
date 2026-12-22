//! The crystal classes: what they give the tensor forms of their settings and the properties they
//! allow.

use super::CrystalClass;
use crate::catalogue::Cache;
use crate::op::NonMagnetic;
use crate::tensor::family::TensorForms;
use crate::tensor::{Forms, TensorFamily, TensorProperty};

static FORMS: Cache<CrystalClass, Forms> = Cache::new();
static PROPERTIES: Cache<CrystalClass, Box<[TensorProperty]>> = Cache::new();

impl TensorFamily<NonMagnetic> for CrystalClass {
    fn forms() -> &'static Cache<Self, Forms> {
        &FORMS
    }

    fn properties() -> &'static Cache<Self, Box<[TensorProperty]>> {
        &PROPERTIES
    }
}

impl CrystalClass {
    /// Whether a crystal of the class can have the property, such as piezoelectricity: whether its
    /// symmetry leaves a component of the tensor of the property different from zero. It is the
    /// same in every setting.
    #[must_use]
    pub fn allows_property(self, property: TensorProperty) -> bool {
        self.allowed_properties().contains(&property)
    }

    /// The tensor properties that a crystal of the class can have, in the order of
    /// [`TensorProperty::ALL`].
    #[must_use]
    pub fn allowed_properties(self) -> &'static [TensorProperty] {
        Self::allowed_properties_of(self)
    }
}
