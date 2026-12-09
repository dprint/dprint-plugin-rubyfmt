fn main() {
  println!("cargo:rerun-if-changed=wasm-libc");
  if std::env::var("TARGET").as_deref() == Ok("wasm32-unknown-unknown") {
    // wasm32-unknown-unknown has no libc, so build the parts Prism uses. The
    // headers reach Prism's own build through `C_INCLUDE_PATH` in .cargo/config.toml
    cc::Build::new()
      .file("wasm-libc/libc.c")
      .include("wasm-libc/include")
      .flag("-std=c11")
      .compile("dprint_plugin_rubyfmt_libc");

    // Prism's parser and rubyfmt are recursive. With 8 MiB, Prism ran out of
    // stack just before its own limit of 10,000 levels of nesting, which trapped
    // instead of reporting "nesting too deep"
    println!("cargo:rustc-link-arg-cdylib=-zstack-size=16777216");
  }
}
