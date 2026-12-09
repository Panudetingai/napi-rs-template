fn main() {
  napi_build::setup();

  // `cargo test` builds a plain executable without Node, so N-API symbols are unresolved.
  // Unit tests never call them; let the linker leave them undefined.
  match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
    Ok("macos") => println!("cargo:rustc-link-arg=-Wl,-undefined,dynamic_lookup"),
    Ok("linux") => println!("cargo:rustc-link-arg=-Wl,--unresolved-symbols=ignore-all"),
    _ => {}
  }
}
