use pyo3::prelude::*;

/// Return a simple greeting.
#[pyfunction]
fn hello_world() -> &'static str {
    "Hello, world!"
}

#[pymodule]
fn rs_file_operation(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(hello_world, m)?)?;
    Ok(())
}

