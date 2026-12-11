//! ONNX Runtime sessions for networks sherpa-onnx does not run: the
//! RUAccent stress models and the Vosk voices (ADR 0013).
//!
//! `ort` loads the `libonnxruntime` that sherpa-onnx ships next to the
//! binary, so one runtime serves both and nothing new is linked.

use ort::session::Session;
use ort::value::{DynValue, Tensor};
use std::path::Path;
use std::sync::{Mutex, OnceLock, PoisonError};

#[cfg(target_os = "macos")]
const LIBRARY: &str = "libonnxruntime.dylib";
#[cfg(target_os = "windows")]
const LIBRARY: &str = "onnxruntime.dll";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const LIBRARY: &str = "libonnxruntime.so";

/// Binds `ort` to the runtime library once per process.
fn runtime() -> Result<(), String> {
    static READY: OnceLock<Result<(), String>> = OnceLock::new();
    READY
        .get_or_init(|| {
            let builder = ort::init_from(LIBRARY).map_err(|e| e.to_string())?;
            builder.with_name("sintra-speech").commit();
            Ok(())
        })
        .clone()
}

/// One network. Runs take `&mut` in `ort`, so a lock serialises them; each
/// voice and the front-end hold their own.
pub struct Net {
    session: Mutex<Session>,
}

/// A network's first output: its shape and values.
pub struct Output {
    /// Dimensions, outermost first.
    pub shape: Vec<usize>,
    /// Values in row-major order.
    pub values: Vec<f32>,
}

impl Net {
    /// Loads a network with `threads` intra-op threads.
    pub fn load(path: &Path, threads: usize) -> Result<Self, String> {
        runtime()?;
        let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let session = Session::builder()
            .map_err(|e| fail(&e))?
            .with_intra_threads(threads.max(1))
            .map_err(|e| fail(&e))?
            .commit_from_file(path)
            .map_err(|e| fail(&e))?;
        Ok(Self {
            session: Mutex::new(session),
        })
    }

    /// Runs the network on named inputs and returns its first output.
    pub fn run(&self, inputs: Vec<(&'static str, DynValue)>) -> Result<Output, String> {
        let mut session = self.session.lock().unwrap_or_else(PoisonError::into_inner);
        let outputs = session.run(inputs).map_err(|e| e.to_string())?;
        let (shape, values) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| e.to_string())?;
        Ok(Output {
            shape: shape
                .iter()
                .map(|&d| usize::try_from(d).unwrap_or(0))
                .collect(),
            values: values.to_vec(),
        })
    }
}

/// A batch of one row of integers: token ids, masks.
pub fn row(values: Vec<i64>) -> Result<DynValue, String> {
    ints(vec![1, values.len()], values)
}

/// A tensor of floats with any shape.
pub fn floats(shape: Vec<usize>, values: Vec<f32>) -> Result<DynValue, String> {
    Tensor::from_array((shape, values))
        .map(Tensor::into_dyn)
        .map_err(|e| e.to_string())
}

/// A tensor of integers with any shape.
pub fn ints(shape: Vec<usize>, values: Vec<i64>) -> Result<DynValue, String> {
    Tensor::from_array((shape, values))
        .map(Tensor::into_dyn)
        .map_err(|e| e.to_string())
}

/// Softmax of one row of logits.
pub fn softmax(logits: &[f32]) -> Vec<f32> {
    let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let exp: Vec<f32> = logits.iter().map(|l| (l - max).exp()).collect();
    let sum: f32 = exp.iter().sum();
    exp.iter().map(|e| e / sum).collect()
}
