// The browser target has no C library: c/printf.c gives the C code linked into the page its snprintf.
fn main() {
    println!("cargo::rerun-if-changed=c/printf.c");
    if std::env::var("CARGO_CFG_TARGET_FAMILY").is_ok_and(|family| family.split(',').any(|family| family == "wasm")) {
        cc::Build::new().file("c/printf.c").compile("rscode_web_c");
    }
}
