use std::time::{Duration, Instant};

use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER};
use reqwest::{Method, Url};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::error::{ApiError, ConnectionError, Error};
use crate::types::*;

/// What the client says it is.
pub const USER_AGENT_VALUE: &str = concat!("filmstills-rust/", env!("CARGO_PKG_VERSION"));

const DEFAULT_BASE_URL: &str = "https://filmstills.io/api/v1";

// Worth another try: the request was refused before any work was done.
const RETRY_CODES: [&str; 3] = ["rate_limited", "too_many_at_once", "busy"];

/// Client of the filmstills API. Cheap to clone: clones share one connection pool.
///
/// ```no_run
/// # async fn run() -> Result<(), filmstills::Error> {
/// let client = filmstills::Filmstills::new()?; // reads FILMSTILLS_API_KEY
/// let found = client.search("neon rain at night", Default::default()).await?;
/// # Ok(()) }
/// ```
#[derive(Debug, Clone)]
pub struct Filmstills {
    http: reqwest::Client,
    // For files: without the API key.
    plain: reqwest::Client,
    base_url: String,
    max_retries: u32,
    max_retry_wait: Duration,
}

/// Settings of a [`Filmstills`] client: `Filmstills::builder().api_key("fs_…").build()`.
#[derive(Debug, Clone)]
pub struct Builder {
    api_key: Option<String>,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    max_retry_wait: Duration,
}

impl Default for Builder {
    fn default() -> Self {
        Builder {
            api_key: None,
            base_url: DEFAULT_BASE_URL.into(),
            timeout: Duration::from_secs(30),
            max_retries: 2,
            max_retry_wait: Duration::from_secs(60),
        }
    }
}

impl Builder {
    /// The API key. Without it, the `FILMSTILLS_API_KEY` environment variable.
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Another address of the API, for tests and proxies.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// How long to wait for an answer. Default 30 s.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// How many times to repeat a request when the API is busy or the connection breaks. Default 2; 0 turns it off.
    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    /// The longest wait before a repeat; when the API asks for more, the error is returned. Default 60 s.
    pub fn max_retry_wait(mut self, wait: Duration) -> Self {
        self.max_retry_wait = wait;
        self
    }

    /// The client.
    pub fn build(self) -> Result<Filmstills, Error> {
        let key =
            self.api_key.filter(|key| !key.trim().is_empty()).or_else(|| std::env::var("FILMSTILLS_API_KEY").ok());
        let key = check_key(key.as_deref().unwrap_or(""))?;
        let mut auth = HeaderValue::from_str(&format!("Bearer {key}")).map_err(|_| bad_key())?;
        auth.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(AUTHORIZATION, auth);
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT_VALUE)
            .default_headers(headers)
            .timeout(self.timeout)
            .build()
            .map_err(|e| Error::Configuration(format!("The HTTP client could not be made: {e}")))?;
        let plain = reqwest::Client::builder()
            .user_agent(USER_AGENT_VALUE)
            .timeout(self.timeout)
            .build()
            .map_err(|e| Error::Configuration(format!("The HTTP client could not be made: {e}")))?;
        let base_url = self.base_url.trim_end_matches('/').to_string();
        Url::parse(&base_url).map_err(|e| Error::Configuration(format!("Not a valid base url: {e}")))?;
        Ok(Filmstills { http, plain, base_url, max_retries: self.max_retries, max_retry_wait: self.max_retry_wait })
    }
}

fn bad_key() -> Error {
    Error::Configuration(
        "The API key has characters that no key has, such as a line break inside it or a letter that is not \
         Latin. Check the key or FILMSTILLS_API_KEY."
            .into(),
    )
}

/// The key, fit for a header. Never put into an error: it would get into logs.
fn check_key(value: &str) -> Result<&str, Error> {
    let key = value.trim();
    if key.is_empty() {
        return Err(Error::Configuration(
            "No API key: pass api_key or set FILMSTILLS_API_KEY. Get a key at https://filmstills.io/account/api".into(),
        ));
    }
    if !key.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        return Err(bad_key());
    }
    Ok(key)
}

/// One part of a path. Never lets an id reach another endpoint.
fn segment(value: &str) -> Result<String, Error> {
    if value.chars().all(|c| c == '.') {
        return Err(Error::InvalidArgument(format!("not a valid id: {value:?}")));
    }
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    Ok(out)
}

/// Set values only, as text.
fn fields(options: &impl Serialize) -> Vec<(String, String)> {
    let Ok(Value::Object(map)) = serde_json::to_value(options) else { return Vec::new() };
    map.into_iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(name, value)| {
            let text = match value {
                Value::String(text) => text,
                other => other.to_string(),
            };
            (name, text)
        })
        .collect()
}

/// A JPEG, PNG or WebP file to search by, or a public link to one.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImageInput {
    /// The file itself, up to 5 MB.
    Bytes(Vec<u8>),
    /// A public link to the image, or to a shot on filmstills.io.
    Url(String),
}

impl ImageInput {
    /// The file itself: `ImageInput::bytes(std::fs::read("reference.jpg")?)`.
    pub fn bytes(file: impl Into<Vec<u8>>) -> Self {
        ImageInput::Bytes(file.into())
    }

    /// A public link to the image.
    pub fn url(url: impl Into<String>) -> Self {
        ImageInput::Url(url.into())
    }
}

enum Body {
    None,
    Json(Value),
    Form(Vec<(String, String)>, Vec<u8>),
}

fn mime(file: &[u8]) -> &'static str {
    match file {
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        _ => "application/octet-stream",
    }
}

/// A little randomness for waits, without another dependency.
fn jitter() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u64(0);
    (hasher.finish() % 1000) as f64 / 1000.0
}

impl Filmstills {
    /// A client with the key from the `FILMSTILLS_API_KEY` environment variable and default settings.
    pub fn new() -> Result<Self, Error> {
        Builder::default().build()
    }

    /// A client with this API key and default settings.
    pub fn with_api_key(key: impl Into<String>) -> Result<Self, Error> {
        Builder::default().api_key(key).build()
    }

    /// Settings of a client.
    pub fn builder() -> Builder {
        Builder::default()
    }

    // Search

    /// Finds shots by a description in English of what one frame shows.
    pub async fn search(&self, q: &str, options: SearchOptions) -> Result<SearchResults, Error> {
        let mut query = fields(&options);
        query.push(("q".into(), q.into()));
        self.call(Method::GET, "/search".into(), query, Body::None).await
    }

    /// Finds shots that look like an image: a JPEG, PNG or WebP file up to 5 MB, or a public link to one.
    pub async fn search_by_image(
        &self,
        image: ImageInput,
        options: ImageSearchOptions,
    ) -> Result<ImageSearchResults, Error> {
        let body = match image {
            ImageInput::Url(url) => {
                let mut json = serde_json::to_value(&options).unwrap_or_default();
                json["url"] = Value::String(url);
                Body::Json(json)
            }
            ImageInput::Bytes(file) => Body::Form(fields(&options), file),
        };
        self.call(Method::POST, "/search/image".into(), Vec::new(), body).await
    }

    /// Finds where a line of dialogue is spoken, in English, and the shot on screen.
    ///
    /// No clean shot at that line: its frame has `placeholder: Some(true)`, and the id of that frame opens nothing.
    pub async fn lines(&self, q: &str, options: LinesOptions) -> Result<Lines, Error> {
        let mut query = fields(&options);
        query.push(("q".into(), q.into()));
        self.call(Method::GET, "/lines".into(), query, Body::None).await
    }

    /// Shots that look like this one, from any film.
    pub async fn similar(&self, frame_id: &str, options: SimilarOptions) -> Result<SimilarShots, Error> {
        let path = format!("/frames/{}/similar", segment(frame_id)?);
        self.call(Method::GET, path, fields(&options), Body::None).await
    }

    // Shots and clips

    /// One shot with its film and its neighbours. Lists already carry each shot: do not fetch them one by one.
    pub async fn frame(&self, frame_id: &str) -> Result<ShotDetails, Error> {
        self.frame_with(frame_id, FrameOptions::new()).await
    }

    /// The same as [`frame`](Self::frame), with the people in the shot: `faces` adds where each face is, `names` also
    /// the actor and the character. Names have a daily limit, and `people_note` says when it is used up.
    pub async fn frame_with(&self, frame_id: &str, options: FrameOptions) -> Result<ShotDetails, Error> {
        let path = format!("/frames/{}", segment(frame_id)?);
        self.call(Method::GET, path, fields(&options), Body::None).await
    }

    /// A link to the image: 480, 960 (default with `None`), 1280 or 1920 px wide.
    /// Above 480 px it counts as a download.
    pub async fn image(&self, frame_id: &str, width: Option<u32>) -> Result<ImageLink, Error> {
        let path = format!("/frames/{}/image", segment(frame_id)?);
        let query = width.map(|w| vec![("w".to_string(), w.to_string())]).unwrap_or_default();
        self.call(Method::GET, path, query, Body::None).await
    }

    /// Orders a clip of the shot; for a line of dialogue set its `time` and `end`. It may not be ready yet.
    pub async fn order_clip(&self, frame_id: &str, options: ClipOptions) -> Result<Clip, Error> {
        let path = format!("/frames/{}/clips", segment(frame_id)?);
        let body = Body::Json(serde_json::to_value(&options).unwrap_or_default());
        Ok(self.call::<ClipAnswer>(Method::POST, path, Vec::new(), body).await?.clip)
    }

    /// The state of an ordered clip. Asking about a clip that is not ready is free.
    pub async fn clip(&self, clip_id: &str) -> Result<Clip, Error> {
        let path = format!("/clips/{}", segment(clip_id)?);
        Ok(self.call::<ClipAnswer>(Method::GET, path, Vec::new(), Body::None).await?.clip)
    }

    /// Waits up to 2 minutes until the clip is ready and returns it with its url.
    /// [`Error::Clip`] if it failed or took too long.
    pub async fn wait_for_clip(&self, clip_id: &str) -> Result<Clip, Error> {
        self.wait_for_clip_with(clip_id, Duration::from_secs(120), Duration::from_secs(2)).await
    }

    /// [`wait_for_clip`](Self::wait_for_clip), asking every `interval` for up to `timeout`.
    pub async fn wait_for_clip_with(
        &self,
        clip_id: &str,
        timeout: Duration,
        interval: Duration,
    ) -> Result<Clip, Error> {
        let deadline = Instant::now() + timeout;
        loop {
            let clip = self.clip(clip_id).await?;
            match clip.status.as_str() {
                "done" => return Ok(clip),
                "failed" => {
                    return Err(Error::Clip(clip.error.unwrap_or_else(|| "The clip could not be made.".into())));
                }
                _ => {}
            }
            if Instant::now() + interval > deadline {
                return Err(Error::Clip(format!(
                    "Clip {clip_id} is not ready after {} s; ask again later with clip().",
                    timeout.as_secs()
                )));
            }
            tokio::time::sleep(interval).await;
        }
    }

    /// The file behind a link from [`image`](Self::image), a clip, a thumbnail or a preview. The API key is not sent.
    /// A download that was refused because too many run at once, or broke off, is repeated like any other request.
    pub async fn download(&self, url: &str) -> Result<Vec<u8>, Error> {
        let mut attempt = 0;
        loop {
            let error = match self.fetch(url).await {
                Ok(file) => return Ok(file),
                Err(error) => error,
            };
            self.wait_to_retry(error, &Method::GET, attempt).await?;
            attempt += 1;
        }
    }

    async fn fetch(&self, url: &str) -> Result<Vec<u8>, Error> {
        let connection = |e| Error::Connection(ConnectionError::new("The download failed", e));
        let response = self.plain.get(url).send().await.map_err(connection)?;
        let status = response.status();
        let retry_after = retry_after(&response);
        let file = response.bytes().await.map_err(connection)?;
        if !status.is_success() {
            let answer: Option<Value> = serde_json::from_slice(&file).ok();
            return Err(Error::Api(Box::new(ApiError::new(status.as_u16(), answer.as_ref(), retry_after))));
        }
        Ok(file.to_vec())
    }

    // Films

    /// The catalog.
    pub async fn films(&self, options: FilmsOptions) -> Result<Films, Error> {
        self.call(Method::GET, "/films".into(), fields(&options), Body::None).await
    }

    /// A film and its numbers: shot length, aspect ratio, palette and more.
    pub async fn film(&self, slug: &str) -> Result<Film, Error> {
        let path = format!("/films/{}", segment(slug)?);
        self.call(Method::GET, path, Vec::new(), Body::None).await
    }

    /// The best shots of a film; with `actor`, all shots of this actor in it.
    pub async fn film_frames(&self, slug: &str, options: FilmFramesOptions) -> Result<FilmShots, Error> {
        let path = format!("/films/{}/frames", segment(slug)?);
        self.call(Method::GET, path, fields(&options), Body::None).await
    }

    // Saved shots and folders

    /// Your saved shots, newest first; with `folder`, only the shots of that folder.
    pub async fn saved(&self, options: SavedOptions) -> Result<SavedShots, Error> {
        self.call(Method::GET, "/saved".into(), fields(&options), Body::None).await
    }

    /// Saves a shot. With `Some(folders)`, puts it in exactly these folders; with `None`, its folders stay as they are.
    pub async fn save(&self, frame_id: &str, folders: Option<&[i64]>) -> Result<SavedShot, Error> {
        let path = format!("/saved/{}", segment(frame_id)?);
        let body = match folders {
            Some(folders) => serde_json::json!({ "folders": folders }),
            None => serde_json::json!({}),
        };
        self.call(Method::PUT, path, Vec::new(), Body::Json(body)).await
    }

    /// Takes a shot out of your saved shots and every folder.
    pub async fn unsave(&self, frame_id: &str) -> Result<RemovedShot, Error> {
        let path = format!("/saved/{}", segment(frame_id)?);
        self.call(Method::DELETE, path, Vec::new(), Body::None).await
    }

    /// Your folders.
    pub async fn folders(&self) -> Result<Vec<Folder>, Error> {
        Ok(self.call::<Folders>(Method::GET, "/folders".into(), Vec::new(), Body::None).await?.data)
    }

    /// Creates a folder, or returns the one you already have with this name.
    pub async fn create_folder(&self, name: &str) -> Result<Folder, Error> {
        let body = Body::Json(serde_json::json!({ "name": name }));
        self.call(Method::POST, "/folders".into(), Vec::new(), body).await
    }

    /// Renames a folder.
    pub async fn rename_folder(&self, folder_id: i64, name: &str) -> Result<Folder, Error> {
        let body = Body::Json(serde_json::json!({ "name": name }));
        self.call(Method::PATCH, format!("/folders/{folder_id}"), Vec::new(), body).await
    }

    /// Deletes a folder; its shots stay saved.
    pub async fn delete_folder(&self, folder_id: i64) -> Result<DeletedFolder, Error> {
        self.call(Method::DELETE, format!("/folders/{folder_id}"), Vec::new(), Body::None).await
    }

    /// Adds a shot to a folder, saving it if needed.
    pub async fn add_to_folder(&self, folder_id: i64, frame_id: &str) -> Result<SavedShot, Error> {
        let path = format!("/folders/{folder_id}/frames/{}", segment(frame_id)?);
        self.call(Method::PUT, path, Vec::new(), Body::None).await
    }

    /// Takes a shot out of a folder; it stays saved.
    pub async fn remove_from_folder(&self, folder_id: i64, frame_id: &str) -> Result<SavedShot, Error> {
        let path = format!("/folders/{folder_id}/frames/{}", segment(frame_id)?);
        self.call(Method::DELETE, path, Vec::new(), Body::None).await
    }

    // Account

    /// What your account has left: calls, searches, downloads and clips, and when each resets.
    ///
    /// Free, and works when the quota is used up. In `limit`, `None` means no limit and 0 means not in your plan.
    pub async fn limits(&self) -> Result<AccountLimits, Error> {
        self.call(Method::GET, "/limits".into(), Vec::new(), Body::None).await
    }

    // Requests

    async fn call<Answer: DeserializeOwned>(
        &self,
        method: Method,
        path: String,
        query: Vec<(String, String)>,
        body: Body,
    ) -> Result<Answer, Error> {
        let mut url = Url::parse(&(self.base_url.clone() + &path))
            .map_err(|e| Error::InvalidArgument(format!("Not a valid address: {e}")))?;
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(&query);
        }
        let mut attempt = 0;
        loop {
            let mut request = self.http.request(method.clone(), url.clone());
            request = match &body {
                Body::None => request,
                Body::Json(json) => {
                    request.header(CONTENT_TYPE, "application/json").body(serde_json::to_vec(json).unwrap_or_default())
                }
                Body::Form(fields, file) => {
                    let mut form = reqwest::multipart::Form::new();
                    for (name, value) in fields {
                        form = form.text(name.clone(), value.clone());
                    }
                    let part = reqwest::multipart::Part::bytes(file.clone())
                        .file_name("image")
                        .mime_str(mime(file))
                        .expect("a valid mime type");
                    request.multipart(form.part("image", part))
                }
            };
            let error = match self.send::<Answer>(request).await {
                Ok(answer) => return Ok(answer),
                Err(error) => error,
            };
            self.wait_to_retry(error, &method, attempt).await?;
            attempt += 1;
        }
    }

    /// Waits before another try; gives the error back when there should be none.
    async fn wait_to_retry(&self, error: Error, method: &Method, attempt: u32) -> Result<(), Error> {
        let delay = if attempt < self.max_retries { self.retry_delay(&error, method, attempt) } else { None };
        let Some(delay) = delay else { return Err(error) };
        tokio::time::sleep(delay).await;
        Ok(())
    }

    async fn send<Answer: DeserializeOwned>(&self, request: reqwest::RequestBuilder) -> Result<Answer, Error> {
        let connection = |e| Error::Connection(ConnectionError::new("Could not reach the filmstills API", e));
        let response = request.send().await.map_err(connection)?;
        let status = response.status();
        let retry_after = retry_after(&response);
        let text = response.bytes().await.map_err(connection)?;
        let answer: Option<Value> = serde_json::from_slice(&text).ok();
        match answer {
            Some(answer) if status.is_success() => serde_json::from_value(answer).map_err(|e| {
                let mut error = ApiError::new(status.as_u16(), None, None);
                error.message = format!("The answer does not fit this client: {e}. Update the filmstills crate.");
                Error::Api(Box::new(error))
            }),
            answer => Err(Error::Api(Box::new(ApiError::new(status.as_u16(), answer.as_ref(), retry_after)))),
        }
    }

    /// How long to wait before another try, or `None` when there should be none.
    fn retry_delay(&self, error: &Error, method: &Method, attempt: u32) -> Option<Duration> {
        let safe = method != Method::POST; // a POST may have worked before the connection broke
        let again = match error {
            Error::Api(e) => RETRY_CODES.contains(&e.code.as_str()) || (safe && matches!(e.status, 502..=504)),
            Error::Connection(_) => safe,
            _ => false,
        };
        if !again {
            return None;
        }
        if let Some(wait) = error.api().and_then(|e| e.retry_after) {
            return (wait <= self.max_retry_wait).then_some(wait);
        }
        let wait = 0.5 * 2f64.powi(attempt as i32) * (1.0 + jitter() / 4.0);
        Some(Duration::from_secs_f64(wait).min(self.max_retry_wait))
    }
}

/// How long the API asks to wait, when it says so.
fn retry_after(response: &reqwest::Response) -> Option<Duration> {
    response
        .headers()
        .get(RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(Duration::from_secs_f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments() {
        assert_eq!(segment("a/b?c").unwrap(), "a%2Fb%3Fc");
        assert!(segment("..").is_err());
        assert!(segment("").is_err());
    }

    #[test]
    fn mime_types() {
        assert_eq!(mime(&[0xff, 0xd8, 0xff, 0xe0]), "image/jpeg");
        assert_eq!(mime(b"RIFF1234WEBPVP8 "), "image/webp");
    }
}
