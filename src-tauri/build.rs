//! Embute os manifestos de `../tools/*.json` no binário: ferramenta nova = um arquivo novo nessa pasta.
use std::{env, fs, path::PathBuf};

fn main() {
    let tools_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("..").join("tools");
    println!("cargo:rerun-if-changed={}", tools_dir.display());
    let mut manifests: Vec<PathBuf> = fs::read_dir(&tools_dir)
        .expect("pasta tools/ não encontrada")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.ends_with(".json") && !name.ends_with(".schema.json")
        })
        .collect();
    manifests.sort();
    let mut code = String::from("pub const EMBEDDED: &[(&str, &str)] = &[\n");
    for path in manifests {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let abs = fs::canonicalize(&path).unwrap();
        code.push_str(&format!("    ({name:?}, include_str!({:?})),\n", abs.to_string_lossy()));
    }
    code.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("tools.rs"), code).unwrap();
    tauri_build::build()
}
