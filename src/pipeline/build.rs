use std::path::{Path, PathBuf};
use std::process::Command;
use crate::binary::metadata::ExtensionMetadata;
use crate::binary::generate;
use crate::lock::{reader, manager, writer};
use crate::util::typealias::MetadataLock;

/// Builds a new extension, a bumped version, one whose `.eks` is missing, or anything with `force`.
/// A new extension gets its lock entry (and id) here; a bump is recorded once it built.
pub(crate) fn should_build(
    metadata: &ExtensionMetadata,
    project_root: &Path,
    lock: &mut MetadataLock,
    force: bool,
) -> bool {
    let slug = &metadata.extension.slug;
    if !lock.contains_key(slug) {
        manager::add(lock, metadata);
        writer::save(lock, project_root);
        return true;
    }

    let built = reader::get_id(lock, slug).is_some_and(|id| generate::output_eks(project_root, &id).exists());
    force || !built || reader::requires_build(metadata, lock)
}

pub(crate) fn build_extension(extension_path: &PathBuf) -> bool {
    let manifest = extension_path.join("Cargo.toml");
    let target_dir = extension_path.join("target");

    let status = Command::new("cargo")
        .arg("+nightly")
        .arg("build")
        .arg("--release")
        .arg("--target")
        .arg("wasm32-unknown-unknown")
        .arg("--manifest-path")
        .arg(&manifest)
        .env("CARGO_TARGET_DIR", &target_dir)
        .status()
        .expect("Failed to run cargo build");

    status.success()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary::metadata::{ApiInfo, ExtensionInfo, RuntimeInfo};
    use std::fs;

    fn metadata(version_code: u32) -> ExtensionMetadata {
        ExtensionMetadata {
            extension: ExtensionInfo {
                name: "Ext".into(),
                slug: "en.ext".into(),
                base_url: "https://ext.example".into(),
                version_code,
                version_name: "1.0.0".into(),
                language: "en".into(),
            },
            api: ApiInfo { version: 1 },
            runtime: RuntimeInfo { entrypoint: None, min_api_version: 1 },
        }
    }

    fn project(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("eks-builder-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    /// A project where version 1 was built: in the lock, with its `.eks` on disk.
    fn built(name: &str) -> (PathBuf, MetadataLock) {
        let root = project(name);
        let mut lock = MetadataLock::new();
        assert!(should_build(&metadata(1), &root, &mut lock, false), "a new extension builds");
        let id = reader::get_id(&lock, "en.ext").unwrap();
        let eks = generate::output_eks(&root, &id);
        fs::create_dir_all(eks.parent().unwrap()).unwrap();
        fs::write(&eks, b"zip").unwrap();
        (root, lock)
    }

    #[test]
    fn an_unchanged_built_extension_is_skipped_unless_forced() {
        let (root, mut lock) = built("unchanged");
        assert!(!should_build(&metadata(1), &root, &mut lock, false));
        assert!(should_build(&metadata(1), &root, &mut lock, true));
    }

    #[test]
    fn a_bump_builds_and_stays_unrecorded_until_it_built() {
        let (root, mut lock) = built("bump");
        assert!(should_build(&metadata(2), &root, &mut lock, false));
        assert!(should_build(&metadata(2), &root, &mut lock, false), "still pending: the lock keeps version 1");
    }

    #[test]
    fn a_missing_binary_builds() {
        let (root, mut lock) = built("missing");
        fs::remove_dir_all(root.join("extensions")).unwrap();
        assert!(should_build(&metadata(1), &root, &mut lock, false));
    }
}
