//! Official client for the [filmstills](https://filmstills.io/?utm_source=crates) API: search reference shots
//! from real films by description, by image or by a line of dialogue, and get stills and short clips.
//!
//! Create an API key at [filmstills.io/account/api](https://filmstills.io/account/api?utm_source=crates);
//! the free plan includes the API.
//!
//! ```no_run
//! use filmstills::{Filmstills, SearchOptions};
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let client = Filmstills::new()?; // reads FILMSTILLS_API_KEY, or Filmstills::with_api_key("fs_…")
//!
//! let found = client.search("neon rain at night", SearchOptions::new().shot("wide").light("low_key").limit(10)).await?;
//! for shot in &found.data {
//!     println!("{:?} {} {}", shot.film.as_ref().and_then(|f| f.title.as_deref()), shot.timecode, shot.url);
//! }
//!
//! // Save the first one, 1280 px wide
//! let link = client.image(&found.data[0].id, Some(1280)).await?;
//! std::fs::write("shot.webp", client.download(&link.url).await?)?;
//! # Ok(()) }
//! ```
//!
//! Describe in English what one frame shows: people, objects, place, light, framing.
//! Answers have the fields of the [API reference](https://filmstills.io/docs/api?utm_source=crates).
//!
//! When the API is busy or the connection breaks, the client tries again, twice by default:
//! [`Builder::max_retries`] changes this. Errors are [`Error`]; the API's own are [`Error::Api`], with a
//! [`kind`](ApiError::kind) and a stable [`code`](ApiError::code).
//!
//! TLS is by rustls; the feature `native-tls` (with `default-features = false`) uses the system library instead.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod client;
mod error;
#[rustfmt::skip]
mod types;

pub use client::{Builder, Filmstills, ImageInput, USER_AGENT_VALUE};
pub use error::{ApiError, ConnectionError, Error, ErrorKind};
pub use types::*;
