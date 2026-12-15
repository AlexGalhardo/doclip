#[cfg(not(target_os = "android"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("memevault-mobile-preview.sqlite"));
    app::preview(path)
}

#[cfg(target_os = "android")]
fn main() {}
