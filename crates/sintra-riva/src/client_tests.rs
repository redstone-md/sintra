//! The client against an in-process Riva mock over plain HTTP/2.

use super::{RivaAsr, RivaConfig};
use crate::RivaError;
use crate::proto::riva::asr::riva_speech_recognition_server::{
    RivaSpeechRecognition, RivaSpeechRecognitionServer,
};
use crate::proto::riva::asr::{
    RecognizeRequest, RecognizeResponse, RivaSpeechRecognitionConfigRequest,
    RivaSpeechRecognitionConfigResponse, SpeechRecognitionAlternative, SpeechRecognitionResult,
    StreamingRecognizeRequest, StreamingRecognizeResponse,
};
use secrecy::SecretString;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tonic::codegen::tokio_stream::Empty;
use tonic::transport::Server;
use tonic::transport::server::TcpIncoming;
use tonic::{Request, Response, Status, Streaming};

/// What the mock does with a call.
#[derive(Clone)]
enum Behaviour {
    Answer(&'static str),
    Refuse(tonic::Code),
    Stall,
}

/// The headers and config of the last call.
#[derive(Default)]
struct Seen {
    function_id: Option<String>,
    authorization: Option<String>,
    language: String,
    audio_len: usize,
}

struct Mock {
    behaviour: Behaviour,
    seen: Arc<Mutex<Seen>>,
}

#[tonic::async_trait]
impl RivaSpeechRecognition for Mock {
    async fn recognize(
        &self,
        request: Request<RecognizeRequest>,
    ) -> Result<Response<RecognizeResponse>, Status> {
        let header = |name| {
            request
                .metadata()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        {
            let mut seen = self.seen.lock().unwrap();
            seen.function_id = header("function-id");
            seen.authorization = header("authorization");
            seen.language = request.get_ref().config.clone().unwrap().language_code;
            seen.audio_len = request.get_ref().audio.len();
        }
        match self.behaviour {
            Behaviour::Answer(text) => Ok(Response::new(RecognizeResponse {
                results: vec![SpeechRecognitionResult {
                    alternatives: vec![SpeechRecognitionAlternative {
                        transcript: text.into(),
                        confidence: 0.9,
                        ..Default::default()
                    }],
                    ..Default::default()
                }],
                ..Default::default()
            })),
            Behaviour::Refuse(code) => Err(Status::new(code, "refused by the mock")),
            Behaviour::Stall => {
                tokio::time::sleep(Duration::from_secs(10)).await;
                Err(Status::internal("too late"))
            }
        }
    }

    type StreamingRecognizeStream = Empty<Result<StreamingRecognizeResponse, Status>>;

    async fn streaming_recognize(
        &self,
        _: Request<Streaming<StreamingRecognizeRequest>>,
    ) -> Result<Response<Self::StreamingRecognizeStream>, Status> {
        Err(Status::unimplemented("offline only"))
    }

    async fn get_riva_speech_recognition_config(
        &self,
        _: Request<RivaSpeechRecognitionConfigRequest>,
    ) -> Result<Response<RivaSpeechRecognitionConfigResponse>, Status> {
        Err(Status::unimplemented("not needed"))
    }
}

/// Serves the mock on a free port and returns a client for it.
async fn start(behaviour: Behaviour, timeout_ms: u64) -> (RivaAsr, Arc<Mutex<Seen>>) {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let incoming = TcpIncoming::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let addr = incoming.local_addr().unwrap();
    let mock = Mock {
        behaviour,
        seen: seen.clone(),
    };
    tokio::spawn(
        Server::builder()
            .add_service(RivaSpeechRecognitionServer::new(mock))
            .serve_with_incoming(incoming),
    );
    let client = RivaAsr::new(RivaConfig {
        endpoint: format!("http://{addr}"),
        function_id: Some("function-PLACEHOLDER".into()),
        api_key: Some(SecretString::from("nvapi-PLACEHOLDER")),
        timeout: Duration::from_millis(timeout_ms),
    })
    .unwrap();
    (client, seen)
}

#[tokio::test]
async fn sends_the_audio_with_the_routing_and_key_headers() {
    let (client, seen) = start(Behaviour::Answer(" Привет, Синтра. "), 2000).await;
    let transcript = client.recognize(&[0i16; 16_000], "ru").await.unwrap();
    assert_eq!(transcript.text, "Привет, Синтра.");
    let seen = seen.lock().unwrap();
    assert_eq!(seen.function_id.as_deref(), Some("function-PLACEHOLDER"));
    assert_eq!(
        seen.authorization.as_deref(),
        Some("Bearer nvapi-PLACEHOLDER")
    );
    assert_eq!(seen.language, "ru");
    assert_eq!(seen.audio_len, 32_000, "16-bit little-endian samples");
}

#[tokio::test]
async fn a_refused_key_and_the_rate_limit_are_told_apart() {
    let (client, _) = start(Behaviour::Refuse(tonic::Code::Unauthenticated), 2000).await;
    let error = client.recognize(&[0; 160], "en").await.unwrap_err();
    assert!(matches!(error, RivaError::Unauthorized(_)), "{error}");
    let (client, _) = start(Behaviour::Refuse(tonic::Code::ResourceExhausted), 2000).await;
    let error = client.recognize(&[0; 160], "en").await.unwrap_err();
    assert!(matches!(error, RivaError::RateLimited(_)), "{error}");
}

#[tokio::test]
async fn a_slow_server_times_out() {
    let (client, _) = start(Behaviour::Stall, 300).await;
    let started = std::time::Instant::now();
    let error = client.recognize(&[0; 160], "en").await.unwrap_err();
    assert!(matches!(error, RivaError::Timeout), "{error}");
    assert!(started.elapsed() < Duration::from_secs(2));
}
