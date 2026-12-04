//! Discovers solution modules so nothing has to be registered by hand.
//!
//! Every `src/aocYY/` directory becomes a module, and inside it every `*.rs`
//! file and every sub-directory with a `mod.rs` becomes a child module. The
//! solutions themselves register with the runner through the `aoc!` macro.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = manifest.join("src");
    println!("cargo:rerun-if-changed=src");

    let mut years = sorted_entries(&src)
        .into_iter()
        .filter(|p| p.is_dir() && is_year_dir(p))
        .collect::<Vec<_>>();
    years.sort();

    let mut out = String::new();
    for year in years {
        println!("cargo:rerun-if-changed={}", year.display());
        let name = file_name(&year);
        writeln!(out, "pub mod {name} {{").unwrap();
        for entry in sorted_entries(&year) {
            let module = if entry.is_dir() && entry.join("mod.rs").is_file() {
                Some((file_name(&entry), entry.join("mod.rs")))
            } else if entry.extension().is_some_and(|e| e == "rs") && file_name(&entry) != "mod.rs" {
                Some((entry.file_stem().unwrap().to_string_lossy().into_owned(), entry.clone()))
            } else {
                None
            };
            if let Some((module, path)) = module {
                writeln!(out, "    #[path = {:?}]\n    pub mod {module};", path.display().to_string()).unwrap();
            }
        }
        writeln!(out, "}}").unwrap();
    }

    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("solutions.rs");
    fs::write(dest, out).unwrap();
}

fn is_year_dir(path: &Path) -> bool {
    let name = file_name(path);
    name.len() == 5 && name.starts_with("aoc") && name[3..].chars().all(|c| c.is_ascii_digit())
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

fn sorted_entries(dir: &Path) -> Vec<PathBuf> {
    let mut entries = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect::<Vec<_>>();
    entries.sort();
    entries
}
