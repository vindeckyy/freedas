use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;

use flate2::Compression;
use flate2::write::GzEncoder;

const COMPLETION_FILES: &[&str] = &[
    "freedas.bash",
    "freedas.zsh",
    "freedas.fish",
    "freedas.ps1",
    "freedas.elv",
];

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR");

    for file in COMPLETION_FILES {
        println!("cargo:rerun-if-changed=completions/{file}");
        let src_path = Path::new(&manifest_dir).join("completions").join(file);
        let raw =
            fs::read(&src_path).unwrap_or_else(|e| panic!("read {}: {e}", src_path.display()));

        let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
        encoder
            .write_all(&raw)
            .unwrap_or_else(|e| panic!("compress {file}: {e}"));
        let gz = encoder
            .finish()
            .unwrap_or_else(|e| panic!("finish gzip {file}: {e}"));

        let dst_path = Path::new(&out_dir).join(format!("{file}.gz"));
        fs::write(&dst_path, gz).unwrap_or_else(|e| panic!("write {}: {e}", dst_path.display()));
    }
}
