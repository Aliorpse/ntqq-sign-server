fn main() {
    println!("cargo:rustc-link-arg=-Wl,--export-dynamic-symbol=qq_magic_napi_register");
}
