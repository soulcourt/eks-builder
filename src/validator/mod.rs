use std::path::Path;
use crate::binary::metadata::ExtensionMetadata;
use crate::validator::api::validate_api;
use crate::validator::extension::validate_extension;
use crate::validator::runtime::validate_runtime;

mod extension;
mod api;
mod runtime;

pub(crate) fn validate_metadata(ext_path: &Path, project_root: &Path) -> Option<ExtensionMetadata> {
    let display_path = ext_path.strip_prefix(project_root.join("src")).unwrap();

    let metadata = match ExtensionMetadata::load(&ext_path.join("res/metadata.toml")) {
        Ok(m) => m,
        Err(err) => {
            log::warn!("Skipping {:?}: failed to load metadata: {}", display_path, err);
            return None;
        }
    };

    if let Err(err) = validate_extension(&metadata.extension) {
        log::warn!("Skipping {:?}: invalid extension info: {}", display_path, err);
        return None;
    }

    // The lock finds an extension's folder from its slug, so they must agree.
    let expected_slug = display_path.iter().map(|c| c.to_string_lossy()).collect::<Vec<_>>().join(".");
    if metadata.extension.slug != expected_slug {
        log::warn!("Skipping {:?}: slug `{}` must be `{}`", display_path, metadata.extension.slug, expected_slug);
        return None;
    }

    if let Err(err) = validate_api(&metadata.api) {
        log::warn!("Skipping {:?}: invalid api info: {}", display_path, err);
        return None;
    }

    if let Err(err) = validate_runtime(&metadata.runtime) {
        log::warn!("Skipping {:?}: invalid runtime info: {}", display_path, err);
        return None;
    }

    Some(metadata)
}

pub(crate) fn check(condition: bool, message: &str) -> Result<(), String> {
    if condition {
        return Err(message.to_string());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::validate_metadata;
    use std::fs;
    use std::path::PathBuf;

    /// A project with `src/en/ext/res/metadata.toml` declaring [slug]; returns (root, extension dir).
    fn project(name: &str, slug: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("eks-validator-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let ext = root.join("src/en/ext");
        fs::create_dir_all(ext.join("res")).unwrap();
        fs::write(
            ext.join("res/metadata.toml"),
            format!(
                "[extension]\nname = \"Ext\"\nslug = \"{slug}\"\nbase_url = \"https://ext.example\"\n\
                 version_code = 1\nversion_name = \"1.0.0\"\nlanguage = \"en\"\n\
                 [api]\nversion = 1\n[runtime]\nmin_api_version = 1\n"
            ),
        )
        .unwrap();
        (root, ext)
    }

    #[test]
    fn the_slug_must_name_the_extension_folder() {
        let (root, ext) = project("match", "en.ext");
        assert!(validate_metadata(&ext, &root).is_some());

        let (root, ext) = project("mismatch", "en.other");
        assert!(validate_metadata(&ext, &root).is_none());
    }
}
