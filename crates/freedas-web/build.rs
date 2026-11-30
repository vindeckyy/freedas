use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;

use flate2::Compression;
use flate2::write::GzEncoder;

fn main() {
    println!("cargo:rerun-if-changed=assets/index.html");

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let src_path = Path::new(&manifest_dir).join("assets/index.html");
    let html = fs::read(&src_path).expect("read assets/index.html");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR");
    let dst_path = Path::new(&out_dir).join("index.html.gz");

    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&html).expect("compress index.html");
    let gz = encoder.finish().expect("finish gzip stream");
    fs::write(&dst_path, gz).expect("write index.html.gz");
}
