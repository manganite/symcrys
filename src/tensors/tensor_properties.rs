//! Querying named tensor properties (`allows_property`, `allowed_properties`).

use crate::error::Result;
use crate::operations::RawCartesianOperation;
use crate::point_groups::core::{SettingOptions, operations_raw};
use crate::point_groups::keys::MagneticPointGroupKey;
use crate::tensors::property_table::{
    MAGNETIC_TENSOR_PROPERTY_NAMES, MagneticTensorPropertyName, TENSOR_PROPERTY_NAMES,
    TensorPropertyName,
};
use crate::tensors::tensor_form::{allows_tensor, caller_validated_group, check_spec};
use crate::tolerances::ToleranceOptions;

pub(crate) fn allows_property_raw(
    key: MagneticPointGroupKey,
    prop: MagneticTensorPropertyName,
) -> Result<bool> {
    let spec = prop.raw_spec();
    let perms = check_spec(spec)?;
    let ops = operations_raw(key, &SettingOptions::default().with_index(1))?;
    let raw: Vec<RawCartesianOperation> = ops
        .into_iter()
        .map(|o| RawCartesianOperation::magnetic(o.cartesian, o.time_reversal))
        .collect();
    Ok(allows_tensor(&raw, spec, &perms))
}

pub(crate) fn allows_property_of_raw(
    operations: &[RawCartesianOperation],
    prop: MagneticTensorPropertyName,
    options: ToleranceOptions,
) -> Result<bool> {
    let spec = prop.raw_spec();
    let perms = check_spec(spec)?;
    let group = caller_validated_group(operations, options)?;
    Ok(allows_tensor(group.operations(), spec, &perms))
}

pub(crate) fn allowed_properties_class_raw(
    key: MagneticPointGroupKey,
) -> Result<Vec<TensorPropertyName>> {
    let mut out = Vec::new();
    for &p in &TENSOR_PROPERTY_NAMES {
        if allows_property_raw(key, p.into())? {
            out.push(p);
        }
    }
    Ok(out)
}

pub(crate) fn allowed_properties_magnetic_raw(
    key: MagneticPointGroupKey,
) -> Result<Vec<MagneticTensorPropertyName>> {
    let mut out = Vec::new();
    for &p in &MAGNETIC_TENSOR_PROPERTY_NAMES {
        if allows_property_raw(key, p)? {
            out.push(p);
        }
    }
    Ok(out)
}

pub(crate) fn allowed_properties_class_of_raw(
    operations: &[RawCartesianOperation],
    options: ToleranceOptions,
) -> Result<Vec<TensorPropertyName>> {
    let group = caller_validated_group(operations, options)?;
    let mut out = Vec::new();
    for &p in &TENSOR_PROPERTY_NAMES {
        let mp: MagneticTensorPropertyName = p.into();
        let spec = mp.raw_spec();
        let perms = check_spec(spec)?;
        if allows_tensor(group.operations(), spec, &perms) {
            out.push(p);
        }
    }
    Ok(out)
}

pub(crate) fn allowed_properties_magnetic_of_raw(
    operations: &[RawCartesianOperation],
    options: ToleranceOptions,
) -> Result<Vec<MagneticTensorPropertyName>> {
    let group = caller_validated_group(operations, options)?;
    let mut out = Vec::new();
    for &p in &MAGNETIC_TENSOR_PROPERTY_NAMES {
        let spec = p.raw_spec();
        let perms = check_spec(spec)?;
        if allows_tensor(group.operations(), spec, &perms) {
            out.push(p);
        }
    }
    Ok(out)
}
