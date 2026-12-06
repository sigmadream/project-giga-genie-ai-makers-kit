use std::path::Path;

fn main() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib_dir = manifest_dir.join("..").join("lib");

    if !lib_dir.join("libvosk.so").exists() {
        panic!(
            "libvosk.so not found in {}. See README for how to obtain it.",
            lib_dir.display()
        );
    }

    let lib_dir = lib_dir.canonicalize().unwrap_or(lib_dir);
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=dylib=vosk");

    // $ORIGIN is the directory of the executable. The default build output is
    // rust/target/{debug,release}/aimk, where ../../../lib is <project>/lib.
    // A deployment keeps the binary in <deploy>/bin/aimk with <deploy>/lib,
    // so /../lib is added as well.
    let origin = "$ORIGIN";
    println!("cargo:rustc-link-arg=-Wl,-rpath,{origin}/../../../lib");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{origin}/../lib");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{origin}/../../lib");

    println!("cargo:rerun-if-changed=../lib/libvosk.so");
}
