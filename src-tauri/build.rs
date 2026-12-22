fn main() {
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
