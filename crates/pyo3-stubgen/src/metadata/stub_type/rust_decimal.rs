// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use ::pyo3::prelude::*;

use super::{PyStubType, TypeInfo};
use crate::runtime::PyRuntimeType;

impl PyStubType for rust_decimal::Decimal {
    fn type_output() -> TypeInfo {
        TypeInfo::with_module("decimal.Decimal", "decimal".into())
    }
}

impl PyRuntimeType for rust_decimal::Decimal {
    fn runtime_type_object(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let decimal = py.import("decimal")?;
        decimal.getattr("Decimal")
    }
}
