//! Lets `sintra-speech` find `libsherpa-onnx-c-api.so` and `libonnxruntime.so`
//! in its own directory. The sherpa-onnx-sys build script sets an rpath only
//! for its own crate, and link arguments do not propagate to dependents.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
    }
}
