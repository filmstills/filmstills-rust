use std::fmt;
use std::time::Duration;

/// Everything that can go wrong in a call.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The API answered with an error.
    Api(Box<ApiError>),
    /// The API could not be reached, or did not answer in time.
    Connection(ConnectionError),
    /// The clip could not be made, or was not ready in time.
    Clip(String),
    /// The client was set up wrong, for example without an API key.
    Configuration(String),
    /// An argument the API would not take, such as an empty id.
    InvalidArgument(String),
}

impl Error {
    /// The answer of the API, when the error is one.
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Error::Api(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api(error) => error.fmt(f),
            Error::Connection(error) => error.fmt(f),
            Error::Clip(message) | Error::Configuration(message) | Error::InvalidArgument(message) => {
                f.write_str(message)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Api(error) => Some(error.as_ref()),
            Error::Connection(error) => Some(error),
            _ => None,
        }
    }
}

/// What kind of error the API answered with, by its HTTP status and code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// 400, 409 or 422: something in the request is wrong; `details["field"]` names it when known.
    InvalidRequest,
    /// 401: no API key, or the key is wrong or revoked.
    Authentication,
    /// 403: the account may not do this.
    PermissionDenied,
    /// 404 or 410: there is no such shot, film, clip or folder, or it was removed.
    NotFound,
    /// 429: too many requests; [`ApiError::retry_after`] says how long to wait.
    RateLimit,
    /// 429 `quota_exceeded`: the plan's calls, searches, downloads or clips are used up until `details["resets_at"]`.
    QuotaExceeded,
    /// 5xx: a problem on our side.
    Server,
    /// Any other answer, such as one that is not JSON.
    Other,
}

/// The API answered with an error: [`code`](ApiError::code) is stable and meant for programs,
/// [`message`](ApiError::message) is for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiError {
    /// The HTTP status.
    pub status: u16,
    /// Stable, for your code: `rate_limited`, `quota_exceeded`, `frame_not_found` and so on.
    pub code: String,
    /// For people; the wording can change.
    pub message: String,
    /// Depends on the code: `field`; `limit`, `used` and `resets_at`; `films`.
    pub details: serde_json::Map<String, serde_json::Value>,
    /// How long to wait before another try, when the API said so.
    pub retry_after: Option<Duration>,
}

impl ApiError {
    pub(crate) fn new(status: u16, body: Option<&serde_json::Value>, retry_after: Option<Duration>) -> Self {
        let error = body.and_then(|body| body.get("error")).and_then(|error| error.as_object());
        let text = |name: &str| error.and_then(|e| e.get(name)).and_then(|v| v.as_str()).map(String::from);
        ApiError {
            status,
            code: text("code").unwrap_or_else(|| "unexpected_response".into()),
            message: text("message").unwrap_or_else(|| format!("The API answered {status}.")),
            details: error.and_then(|e| e.get("details")).and_then(|d| d.as_object()).cloned().unwrap_or_default(),
            retry_after,
        }
    }

    /// What kind of error this is.
    pub fn kind(&self) -> ErrorKind {
        match self.status {
            _ if self.code == "quota_exceeded" => ErrorKind::QuotaExceeded,
            401 => ErrorKind::Authentication,
            403 => ErrorKind::PermissionDenied,
            404 | 410 => ErrorKind::NotFound,
            400 | 409 | 422 => ErrorKind::InvalidRequest,
            429 => ErrorKind::RateLimit,
            500..=599 => ErrorKind::Server,
            _ => ErrorKind::Other,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", self.status, self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

/// The API could not be reached, or did not answer in time.
#[derive(Debug)]
pub struct ConnectionError {
    message: String,
    source: reqwest::Error,
}

impl ConnectionError {
    pub(crate) fn new(what: &str, source: reqwest::Error) -> Self {
        // Without the url: a link to a file is signed.
        let source = source.without_url();
        ConnectionError { message: format!("{what}: {source}"), source }
    }

    /// Whether the time ran out.
    pub fn is_timeout(&self) -> bool {
        self.source.is_timeout()
    }
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConnectionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}
