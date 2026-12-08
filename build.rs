use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn paths(board: &Path, list: &str) -> Vec<PathBuf> {
    let file = board.join(list);
    match fs::read_to_string(&file) {
        Ok(text) => text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| board.join(line))
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("{}: {e}", file.display()),
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=UGFX_BOARD_DIR");
    let rust_driver = env::var_os("CARGO_FEATURE_RUST_DRIVER").is_some();
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let board = match env::var_os("UGFX_BOARD_DIR") {
        Some(p) => {
            let p = PathBuf::from(p);
            assert!(
                p.is_absolute(),
                "UGFX_BOARD_DIR must be absolute (use relative = true in Cargo config)"
            );
            p
        }
        None if rust_driver && matches!(os.as_str(), "windows" | "linux") => {
            root.join("examples/host-board")
        }
        None => panic!("Set UGFX_BOARD_DIR to the directory containing your board's gfxconf.h"),
    };
    let config = board.join("gfxconf.h");
    assert!(config.is_file(), "Missing {}", config.display());
    let header = format!("\"{}\"", config.display().to_string().replace('\\', "/"));
    let ugfx = root.join("vendor/UGFX");
    let mut build = cc::Build::new();
    if build.get_compiler().is_like_msvc() {
        build.std("c11");
    } else {
        build.std("gnu11");
    }
    build
        .warnings(false)
        .define("UGFX_GUI_CONFIG_HEADER", header.as_str())
        .file("native/core.c")
        .file("native/widgets.c");
    if rust_driver {
        build
            .include("native/rust-driver")
            .file("native/rust-driver/display.c");
    }
    build.include(&board);
    for dir in paths(&board, "includes.txt") {
        assert!(dir.is_dir(), "Missing include directory {}", dir.display());
        println!("cargo:rerun-if-changed={}", dir.display());
        build.include(dir);
    }
    for file in paths(&board, "sources.txt") {
        assert!(file.is_file(), "Missing C source {}", file.display());
        println!("cargo:rerun-if-changed={}", file.display());
        build.file(file);
    }
    build
        .include(ugfx.join("ugfx_2.9"))
        .include(ugfx.join("ugfx_2.9/3rdparty/tinygl-0.4-ugfx/include"))
        .include(ugfx.join("Extended"))
        .compile("ugfx");
    for dir in [&board, &ugfx, &root.join("native")] {
        println!("cargo:rerun-if-changed={}", dir.display());
    }
    println!("cargo:rerun-if-changed=build.rs");
    if os == "linux" {
        println!("cargo:rustc-link-lib=pthread");
        println!("cargo:rustc-link-lib=m");
    }
}
