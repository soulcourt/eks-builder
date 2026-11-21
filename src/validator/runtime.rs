use std::path::Path;
use crate::binary::metadata::RuntimeInfo;
use crate::validator;

pub fn validate_runtime(runtime: &RuntimeInfo) -> Result<(), String> {
    // The entrypoint names the binary inside the package (copy_wasm writes it there), not a file to read.
    if let Some(entrypoint) = &runtime.entrypoint {
        if !entrypoint.ends_with(".wasm") {
            return Err("`entrypoint` must be a .wasm file".to_string());
        }

        if Path::new(entrypoint).file_name() != Some(entrypoint.as_ref()) {
            return Err(format!("`entrypoint` must be a file name, not a path: {}", entrypoint));
        }
    }

    validator::check(runtime.min_api_version < 1, "`min_api_version` must be >= 1")?;

    Ok(())
}

