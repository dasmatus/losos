//! Tells rustc that `target_os = "solana"` is a known cfg: `cargo build-sbf`
//! sets it, the host toolchain does not know the value.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(target_os, values(\"solana\"))");
}
