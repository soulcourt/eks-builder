#[cfg(target_arch = "wasm32")]
compile_error!("eks-builder is a native-only tool");

use clap::{Parser};
use eks_builder::{cli, cli::{Commands}, util};

fn main() {
	let args = cli::Args::parse();

	// `-v` wins, an existing RUST_LOG comes next, info otherwise. Set before the logger reads it.
	let level = match args.verbose {
		0 => std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
		1 => "debug".into(),
		_ => "trace".into(),
	};
	unsafe {
		std::env::set_var("RUST_LOG", level);
	}
	env_logger::init();

	if let Err(e) = match args.command {
		Commands::Build { path, force } => eks_builder::run(&path, force),
		Commands::Serve { path, port } => eks_builder::serve(&path, port),
	} {
		util::exit(1, &format!("Error: {}", e));
	}
}
