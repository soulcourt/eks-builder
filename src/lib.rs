use std::path::Path;
use std::io;

mod binary;
pub mod cli;
mod lock;
mod pipeline;
mod server;
pub mod util;
mod validator;

pub fn run(project_root: &Path, force: bool) -> Result<(), io::Error> {
    let extensions_src_dir = project_root.join("src");

    if !extensions_src_dir.exists() {
        util::exit(1, "Extensions source directory does not exist.");
    }

    let mut lock = match lock::reader::content(project_root) {
        Ok(metadata) => metadata,
        Err(_) => util::exit(1, "Error loading metadata lock"),
    };

    let mut all_metadata = Vec::new();

    let ok = pipeline::discover::process_languages(
        &extensions_src_dir,
        project_root,
        &mut lock,
        &mut all_metadata,
        force,
    );

    let stale = lock::reader::find_missing_extensions(&lock, &extensions_src_dir);
    if !stale.is_empty() {
        lock::manager::remove_stale(&mut lock, &stale);
        lock::writer::save(&lock, project_root);
    }

    // The last good index still matches the binaries on disk; one listing a failed extension wouldn't.
    if !ok {
        return Err(io::Error::other("some extensions failed; index left unchanged"));
    }

    server::index::generate_server_index(project_root, &all_metadata, &lock);

    Ok(())
}

pub fn serve(project_root: &Path, port: u16) -> io::Result<()> {
    server::http::ensure_index_exists(project_root)?;

    println!(
        "Serving {} on http://0.0.0.0:{}/",
        project_root.display(),
        port
    );

    let server = server::http::start_server(port)?;

    for request in server.incoming_requests() {
        server::http::handle_request(request, project_root);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    #[test]
    fn a_failed_extension_fails_the_run_and_keeps_the_last_index() {
        let root = std::env::temp_dir().join(format!("eks-run-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let ext = root.join("src/en/ext");
        fs::create_dir_all(ext.join("res")).unwrap();
        fs::write(ext.join("Cargo.toml"), "").unwrap();
        // Invalid metadata stands in for any failure: it fails before cargo runs.
        fs::write(ext.join("res/metadata.toml"), "not toml").unwrap();
        fs::write(root.join("metadata-lock.toml"), "").unwrap();
        fs::write(root.join("index.json"), "last good").unwrap();

        assert!(super::run(&root, false).is_err());
        assert_eq!(fs::read_to_string(root.join("index.json")).unwrap(), "last good");

        fs::remove_dir_all(&root).unwrap();
    }
}
