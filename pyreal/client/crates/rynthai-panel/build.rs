//! Writes the panel's stamp: what a panel built apart must share with its host to be loaded in
//! its place (the compiler, the target, the build's settings, and the text of the kit, the
//! overlay contract, the primitives and the panel's interface, and the versions in `Cargo.lock`).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let crates = manifest.parent().map(Path::to_path_buf).unwrap_or_default();
    let root = crates
        .ancestors()
        .nth(3)
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let mut stamp = String::new();
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    if let Ok(out) = std::process::Command::new(rustc).arg("-vV").output() {
        stamp.push_str(&String::from_utf8_lossy(&out.stdout));
    }
    for var in [
        "TARGET",
        "PROFILE",
        "OPT_LEVEL",
        "DEBUG",
        "CARGO_CFG_PANIC",
        "CARGO_CFG_DEBUG_ASSERTIONS",
        "CARGO_CFG_OVERFLOW_CHECKS",
    ] {
        let _ = writeln!(stamp, "{var}={}", std::env::var(var).unwrap_or_default());
    }
    let sources = [
        crates.join("ui-kit").join("src"),
        root.join("core").join("client-contract").join("src"),
        root.join("core").join("primitives").join("src"),
    ];
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            hash ^= u64::from(*b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    };
    for dir in &sources {
        println!("cargo:rerun-if-changed={}", dir.display());
        let mut files = Vec::new();
        walk(dir, &mut files);
        files.sort();
        for f in files {
            feed(
                f.strip_prefix(&root)
                    .unwrap_or(&f)
                    .to_string_lossy()
                    .as_bytes(),
            );
            feed(&std::fs::read(&f).unwrap_or_default());
        }
    }
    // The versions of every crate both sides are built from.
    let lock = root.join("Cargo.lock");
    println!("cargo:rerun-if-changed={}", lock.display());
    feed(&std::fs::read(&lock).unwrap_or_default());
    let interface = manifest.join("src").join("interface.rs");
    println!("cargo:rerun-if-changed={}", interface.display());
    feed(&std::fs::read(&interface).unwrap_or_default());
    let _ = write!(stamp, "sources={hash:016x}");
    println!(
        "cargo:rustc-env=PYREAL_RYNTHAI_STAMP={}",
        stamp.replace(['\n', '\r'], ";")
    );
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}
