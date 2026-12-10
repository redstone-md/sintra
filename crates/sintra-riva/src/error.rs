//! Why a recognition failed, grouped by what the caller should do about it.

use tonic::Code;

/// A failed recognition.
#[derive(Debug, thiserror::Error)]
pub enum RivaError {
    /// The configuration cannot work: a malformed endpoint or header value.
    #[error("invalid Riva settings: {0}")]
    Config(String),
    /// The key is missing, wrong or not allowed to call the function.
    #[error("the server refused the API key ({0})")]
    Unauthorized(String),
    /// The server's rate limit was hit.
    #[error("rate limited ({0})")]
    RateLimited(String),
    /// No answer within the time limit.
    #[error("no answer in time")]
    Timeout,
    /// The server could not be reached or is overloaded.
    #[error("server unavailable ({0})")]
    Unavailable(String),
    /// The server answered with any other error.
    #[error("recognition failed: {code:?} {message}")]
    Failed {
        /// gRPC status code.
        code: Code,
        /// The server's message.
        message: String,
    },
}

impl From<tonic::Status> for RivaError {
    fn from(status: tonic::Status) -> Self {
        let message = status.message().to_owned();
        match status.code() {
            Code::Unauthenticated | Code::PermissionDenied => Self::Unauthorized(message),
            Code::ResourceExhausted => Self::RateLimited(message),
            // tonic reports a deadline it enforces itself as `Cancelled`.
            Code::DeadlineExceeded | Code::Cancelled => Self::Timeout,
            Code::Unavailable => Self::Unavailable(message),
            code => Self::Failed { code, message },
        }
    }
}
