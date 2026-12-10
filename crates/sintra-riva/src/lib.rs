//! A client for NVIDIA Riva speech recognition over gRPC.
//!
//! Riva serves both self-hosted ASR models and NVIDIA's hosted ones on
//! build.nvidia.com, where `grpc.nvcf.nvidia.com` routes each call to a model
//! by its `function-id` header. Only offline recognition (`Recognize`) is
//! used: Sintra recognizes speech locally while it is spoken and sends a whole
//! utterance once its turn has ended (ADR 0009).

mod client;
mod error;

pub use client::{RivaAsr, RivaConfig, Transcript};
pub use error::RivaError;

/// Code generated from the vendored Riva protos (MIT, NVIDIA) at build time.
#[allow(missing_docs, clippy::all, clippy::pedantic)]
pub mod proto {
    /// `nvidia.riva`: audio encodings and request ids.
    pub mod riva {
        tonic::include_proto!("nvidia.riva");

        /// `nvidia.riva.asr`: the speech recognition service.
        pub mod asr {
            tonic::include_proto!("nvidia.riva.asr");
        }
    }
}
