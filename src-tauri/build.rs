use std::{env, fs, io::Write, path::Path};

/// Junta los escaladores en un solo archivo comprimido, que ocupa la cuarta parte.
fn pack_shaders() {
    let dir = Path::new("src/player/shaders");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort();
    let (mut list, mut text) = (vec![], vec![]);
    for file in files
        .iter()
        .filter(|f| f.extension().is_some_and(|e| e == "glsl"))
    {
        println!("cargo:rerun-if-changed={}", file.display());
        let data = fs::read(file).unwrap();
        list.push((file.file_name().unwrap().to_str().unwrap(), data.len()));
        text.extend(data);
    }
    // Comprimir al máximo solo compensa en la versión que se distribuye
    let quality = if env::var("PROFILE").is_ok_and(|p| p == "release") {
        11
    } else {
        4
    };
    let mut packed = vec![];
    brotli::CompressorWriter::new(&mut packed, 1 << 16, quality, 24)
        .write_all(&text)
        .unwrap();
    let out = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out).join("shaders.br"), packed).unwrap();
    fs::write(Path::new(&out).join("shaders.rs"), format!("&{list:?}")).unwrap();
}

fn main() {
    pack_shaders();
    // MinGW 16 inyecta su propio manifiesto. Conservamos el de Tauri, que
    // activa Common Controls 6, con una especificación local a este enlace.
    if std::env::var("TARGET").is_ok_and(|t| t.ends_with("windows-gnu")) {
        if let Ok(specs) = std::process::Command::new("gcc").arg("-dumpspecs").output() {
            let specs = String::from_utf8_lossy(&specs.stdout);
            let token = "%{!shared:%:if-exists(default-manifest.o%s)}";
            let mut lines = specs.lines();
            if lines.any(|l| l == "*endfile:") {
                if let Some(line) = lines.next().filter(|s| s.contains(token)) {
                    let file = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
                        .join("candyplay.specs");
                    std::fs::write(&file, format!("*endfile:\n{}\n\n", line.replace(token, "")))
                        .unwrap();
                    println!("cargo:rustc-link-arg=-specs={}", file.display());
                }
            }
        }
    }
    tauri_build::build()
}
