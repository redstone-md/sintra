//! Offline recognition of one utterance on a Riva server.

use crate::error::RivaError;
use crate::proto::riva::AudioEncoding;
use crate::proto::riva::asr::riva_speech_recognition_client::RivaSpeechRecognitionClient;
use crate::proto::riva::asr::{RecognitionConfig, RecognizeRequest};
use secrecy::{ExposeSecret, SecretString};
use std::time::Duration;
use tonic::metadata::{AsciiMetadataValue, MetadataMap};
use tonic::transport::{Channel, ClientTlsConfig, Endpoint};

/// Where and how to reach a Riva server.
#[derive(Debug, Clone)]
pub struct RivaConfig {
    /// `https://host:port` for TLS (the hosted API), `http://host:port` for a
    /// server in the LAN.
    pub endpoint: String,
    /// The hosted model to route to, sent as the `function-id` header.
    pub function_id: Option<String>,
    /// Sent as `authorization: Bearer <key>`.
    pub api_key: Option<SecretString>,
    /// Limit for one call, connecting included.
    pub timeout: Duration,
}

/// The recognized text of one utterance.
#[derive(Debug, Clone, PartialEq)]
pub struct Transcript {
    /// The best alternative of every result, joined; empty when nothing was heard.
    pub text: String,
    /// The server's confidence for the first result, 0 when it gives none.
    pub confidence: f32,
}

/// A Riva ASR client. The connection opens on the first call and is reused;
/// cloning shares it.
#[derive(Debug, Clone)]
pub struct RivaAsr {
    client: RivaSpeechRecognitionClient<Channel>,
    headers: MetadataMap,
    timeout: Duration,
}

impl RivaAsr {
    /// Sample rate of the audio [`Self::recognize`] takes.
    pub const SAMPLE_RATE: u32 = 16_000;

    /// A client for `config`. Nothing is sent until the first call.
    pub fn new(config: RivaConfig) -> Result<Self, RivaError> {
        let mut endpoint = Endpoint::from_shared(config.endpoint.clone())
            .map_err(|e| RivaError::Config(format!("endpoint {:?}: {e}", config.endpoint)))?
            .connect_timeout(config.timeout);
        if config.endpoint.starts_with("https://") {
            let tls = ClientTlsConfig::new().with_webpki_roots();
            endpoint = endpoint
                .tls_config(tls)
                .map_err(|e| RivaError::Config(e.to_string()))?;
        }
        let mut headers = MetadataMap::new();
        if let Some(id) = &config.function_id {
            headers.insert("function-id", header(id, false)?);
        }
        if let Some(key) = &config.api_key {
            let value = format!("Bearer {}", key.expose_secret());
            headers.insert("authorization", header(&value, true)?);
        }
        Ok(Self {
            client: RivaSpeechRecognitionClient::new(endpoint.connect_lazy()),
            headers,
            timeout: config.timeout,
        })
    }

    /// Recognizes 16 kHz mono PCM in `language` (`ru`, `en`, `multi` for
    /// detection, or any code the model knows).
    pub async fn recognize(&self, pcm: &[i16], language: &str) -> Result<Transcript, RivaError> {
        let audio = pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
        let config = RecognitionConfig {
            encoding: AudioEncoding::LinearPcm.into(),
            sample_rate_hertz: Self::SAMPLE_RATE as i32,
            language_code: language.to_owned(),
            max_alternatives: 1,
            audio_channel_count: 1,
            enable_automatic_punctuation: true,
            ..RecognitionConfig::default()
        };
        let mut request = tonic::Request::new(RecognizeRequest {
            config: Some(config),
            audio,
            id: None,
        });
        *request.metadata_mut() = self.headers.clone();
        request.set_timeout(self.timeout);
        // The client is a cheap handle over the shared channel; `recognize`
        // needs it mutable.
        let mut client = self.client.clone();
        let response = tokio::time::timeout(self.timeout, client.recognize(request))
            .await
            .map_err(|_| RivaError::Timeout)??
            .into_inner();
        let mut best = response
            .results
            .iter()
            .filter_map(|r| r.alternatives.first());
        let confidence = best.clone().next().map_or(0.0, |a| a.confidence);
        let text = best
            .by_ref()
            .map(|a| a.transcript.trim())
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        Ok(Transcript { text, confidence })
    }
}

/// A header value; a sensitive one is hidden from `Debug` output.
fn header(value: &str, sensitive: bool) -> Result<AsciiMetadataValue, RivaError> {
    let mut value = AsciiMetadataValue::try_from(value)
        .map_err(|_| RivaError::Config("a header value is not printable ASCII".into()))?;
    value.set_sensitive(sensitive);
    Ok(value)
}

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
