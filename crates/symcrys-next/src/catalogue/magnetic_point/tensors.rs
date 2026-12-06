//! The magnetic point groups: what they give the tensor forms of their settings and the
//! properties they allow.

use super::MagneticPointGroup;
use crate::catalogue::Cache;
use crate::op::Magnetic;
use crate::tensor::family::TensorForms;
use crate::tensor::{Forms, MagneticTensorProperty, TensorFamily};

static FORMS: Cache<MagneticPointGroup, Forms> = Cache::new();
static PROPERTIES: Cache<MagneticPointGroup, Box<[MagneticTensorProperty]>> = Cache::new();

impl TensorFamily<Magnetic> for MagneticPointGroup {
    fn forms() -> &'static Cache<Self, Forms> {
        &FORMS
    }

    fn properties() -> &'static Cache<Self, Box<[MagneticTensorProperty]>> {
        &PROPERTIES
    }
}

impl MagneticPointGroup {
    /// Whether the group allows the property. It does not depend on the setting.
    #[must_use]
    pub fn allows_property(self, property: MagneticTensorProperty) -> bool {
        self.allowed_properties().contains(&property)
    }

    /// The properties the group allows, in the order of [`MagneticTensorProperty::ALL`]; computed
    /// once.
    #[must_use]
    pub fn allowed_properties(self) -> &'static [MagneticTensorProperty] {
        Self::allowed_properties_of(self)
    }
}
