// Types of the filmstills API. Generated from openapi.json by tests/openapi.rs: do not edit.

// Fields without a description in openapi.json have no doc here either.
#![allow(missing_docs)]

use serde::{Deserialize, Serialize};

/// The version of the API this client was made for.
pub const API_VERSION: &str = "1.10.1";

/// Options of [`Filmstills::search`](crate::Filmstills::search): `SearchOptions::new().limit(10)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SearchOptions {
    /// Shot size, by faces in the frame. One of: `closeup`, `medium`, `wide`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot: Option<String>,
    /// low_key — dark, high_key — bright. One of: `low_key`, `normal`, `high_key`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<String>,
    /// Color in the shot: red, orange, yellow, green, teal, blue, purple, pink or brown — or two joined by a comma ("teal,orange"), and the shot has both. bw — black and white (almost no color), alone. The whole catalog is searched in that color; only shots close enough to the query come back, so a rare color with a narrow query can still return few.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Exactly this many faces in the frame (3+ — three or more). A strict filter: set it only when the number of people matters. One of: `0`, `1`, `2`, `3+`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faces: Option<String>,
    /// Aspect ratio. One of: `1.33`, `1.66`, `1.78`, `1.85`, `2.0`, `2.39`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect: Option<String>,
    /// film — live action, animation — animated, series — TV series of both kinds. One of: `film`, `animation`, `series`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Decade of release, 1930 … 2020. One of: `1930`, `1940`, `1950`, `1960`, `1970`, `1980`, `1990`, `2000`, `2010`, `2020`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decade: Option<String>,
    /// Film slug: search inside one film.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub film: Option<String>,
    /// Only shots with this actor in them; with film — only their shots in that film. Name or slug: ryan-gosling. Pro ×10 only, otherwise 403 actor_filter_not_in_plan. Each new actor + film pair counts once in the daily limit of actor names; when it ends, shots of new pairs are left out and actor_note says how many.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    /// Results per page, 1–60. Default 40.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// next_cursor from the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl SearchOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shot size, by faces in the frame. One of: `closeup`, `medium`, `wide`.
    pub fn shot(mut self, value: impl Into<String>) -> Self {
        self.shot = Some(value.into());
        self
    }

    /// low_key — dark, high_key — bright. One of: `low_key`, `normal`, `high_key`.
    pub fn light(mut self, value: impl Into<String>) -> Self {
        self.light = Some(value.into());
        self
    }

    /// Color in the shot: red, orange, yellow, green, teal, blue, purple, pink or brown — or two joined by a comma ("teal,orange"), and the shot has both. bw — black and white (almost no color), alone. The whole catalog is searched in that color; only shots close enough to the query come back, so a rare color with a narrow query can still return few.
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }

    /// Exactly this many faces in the frame (3+ — three or more). A strict filter: set it only when the number of people matters. One of: `0`, `1`, `2`, `3+`.
    pub fn faces(mut self, value: impl Into<String>) -> Self {
        self.faces = Some(value.into());
        self
    }

    /// Aspect ratio. One of: `1.33`, `1.66`, `1.78`, `1.85`, `2.0`, `2.39`.
    pub fn aspect(mut self, value: impl Into<String>) -> Self {
        self.aspect = Some(value.into());
        self
    }

    /// film — live action, animation — animated, series — TV series of both kinds. One of: `film`, `animation`, `series`.
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    /// Decade of release, 1930 … 2020. One of: `1930`, `1940`, `1950`, `1960`, `1970`, `1980`, `1990`, `2000`, `2010`, `2020`.
    pub fn decade(mut self, value: impl Into<String>) -> Self {
        self.decade = Some(value.into());
        self
    }

    /// Film slug: search inside one film.
    pub fn film(mut self, value: impl Into<String>) -> Self {
        self.film = Some(value.into());
        self
    }

    /// Only shots with this actor in them; with film — only their shots in that film. Name or slug: ryan-gosling. Pro ×10 only, otherwise 403 actor_filter_not_in_plan. Each new actor + film pair counts once in the daily limit of actor names; when it ends, shots of new pairs are left out and actor_note says how many.
    pub fn actor(mut self, value: impl Into<String>) -> Self {
        self.actor = Some(value.into());
        self
    }

    /// Results per page, 1–60. Default 40.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// next_cursor from the previous page.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Options of [`Filmstills::search_by_image`](crate::Filmstills::search_by_image): `ImageSearchOptions::new().limit(10)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ImageSearchOptions {
    /// Shot size, by faces in the frame. One of: `closeup`, `medium`, `wide`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot: Option<String>,
    /// low_key — dark, high_key — bright. One of: `low_key`, `normal`, `high_key`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<String>,
    /// Color in the shot: red, orange, yellow, green, teal, blue, purple, pink or brown — or two joined by a comma ("teal,orange"), and the shot has both. bw — black and white (almost no color), alone. The whole catalog is searched in that color; only shots close enough to the query come back, so a rare color with a narrow query can still return few.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Exactly this many faces in the frame (3+ — three or more). A strict filter: set it only when the number of people matters. One of: `0`, `1`, `2`, `3+`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faces: Option<String>,
    /// Aspect ratio. One of: `1.33`, `1.66`, `1.78`, `1.85`, `2.0`, `2.39`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect: Option<String>,
    /// film — live action, animation — animated, series — TV series of both kinds. One of: `film`, `animation`, `series`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Decade of release, 1930 … 2020. One of: `1930`, `1940`, `1950`, `1960`, `1970`, `1980`, `1990`, `2000`, `2010`, `2020`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decade: Option<String>,
    /// Film slug: search inside one film.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub film: Option<String>,
    /// 1–120. Default 40.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl ImageSearchOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shot size, by faces in the frame. One of: `closeup`, `medium`, `wide`.
    pub fn shot(mut self, value: impl Into<String>) -> Self {
        self.shot = Some(value.into());
        self
    }

    /// low_key — dark, high_key — bright. One of: `low_key`, `normal`, `high_key`.
    pub fn light(mut self, value: impl Into<String>) -> Self {
        self.light = Some(value.into());
        self
    }

    /// Color in the shot: red, orange, yellow, green, teal, blue, purple, pink or brown — or two joined by a comma ("teal,orange"), and the shot has both. bw — black and white (almost no color), alone. The whole catalog is searched in that color; only shots close enough to the query come back, so a rare color with a narrow query can still return few.
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }

    /// Exactly this many faces in the frame (3+ — three or more). A strict filter: set it only when the number of people matters. One of: `0`, `1`, `2`, `3+`.
    pub fn faces(mut self, value: impl Into<String>) -> Self {
        self.faces = Some(value.into());
        self
    }

    /// Aspect ratio. One of: `1.33`, `1.66`, `1.78`, `1.85`, `2.0`, `2.39`.
    pub fn aspect(mut self, value: impl Into<String>) -> Self {
        self.aspect = Some(value.into());
        self
    }

    /// film — live action, animation — animated, series — TV series of both kinds. One of: `film`, `animation`, `series`.
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    /// Decade of release, 1930 … 2020. One of: `1930`, `1940`, `1950`, `1960`, `1970`, `1980`, `1990`, `2000`, `2010`, `2020`.
    pub fn decade(mut self, value: impl Into<String>) -> Self {
        self.decade = Some(value.into());
        self
    }

    /// Film slug: search inside one film.
    pub fn film(mut self, value: impl Into<String>) -> Self {
        self.film = Some(value.into());
        self
    }

    /// 1–120. Default 40.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

/// Options of [`Filmstills::lines`](crate::Filmstills::lines): `LinesOptions::new().limit(10)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct LinesOptions {
    /// Film slug: search inside one film.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub film: Option<String>,
    /// Results per page, 1–50. Default 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// next_cursor from the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl LinesOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// Film slug: search inside one film.
    pub fn film(mut self, value: impl Into<String>) -> Self {
        self.film = Some(value.into());
        self
    }

    /// Results per page, 1–50. Default 20.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// next_cursor from the previous page.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Options of [`Filmstills::similar`](crate::Filmstills::similar): `SimilarOptions::new().limit(10)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SimilarOptions {
    /// Shot size, by faces in the frame. One of: `closeup`, `medium`, `wide`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot: Option<String>,
    /// low_key — dark, high_key — bright. One of: `low_key`, `normal`, `high_key`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<String>,
    /// Color in the shot: red, orange, yellow, green, teal, blue, purple, pink or brown — or two joined by a comma ("teal,orange"), and the shot has both. bw — black and white (almost no color), alone. The whole catalog is searched in that color; only shots close enough to the query come back, so a rare color with a narrow query can still return few.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Exactly this many faces in the frame (3+ — three or more). A strict filter: set it only when the number of people matters. One of: `0`, `1`, `2`, `3+`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faces: Option<String>,
    /// Aspect ratio. One of: `1.33`, `1.66`, `1.78`, `1.85`, `2.0`, `2.39`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect: Option<String>,
    /// film — live action, animation — animated, series — TV series of both kinds. One of: `film`, `animation`, `series`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Decade of release, 1930 … 2020. One of: `1930`, `1940`, `1950`, `1960`, `1970`, `1980`, `1990`, `2000`, `2010`, `2020`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decade: Option<String>,
    /// Film slug: search inside one film.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub film: Option<String>,
    /// Results, 1–60. Default 24.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl SimilarOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shot size, by faces in the frame. One of: `closeup`, `medium`, `wide`.
    pub fn shot(mut self, value: impl Into<String>) -> Self {
        self.shot = Some(value.into());
        self
    }

    /// low_key — dark, high_key — bright. One of: `low_key`, `normal`, `high_key`.
    pub fn light(mut self, value: impl Into<String>) -> Self {
        self.light = Some(value.into());
        self
    }

    /// Color in the shot: red, orange, yellow, green, teal, blue, purple, pink or brown — or two joined by a comma ("teal,orange"), and the shot has both. bw — black and white (almost no color), alone. The whole catalog is searched in that color; only shots close enough to the query come back, so a rare color with a narrow query can still return few.
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }

    /// Exactly this many faces in the frame (3+ — three or more). A strict filter: set it only when the number of people matters. One of: `0`, `1`, `2`, `3+`.
    pub fn faces(mut self, value: impl Into<String>) -> Self {
        self.faces = Some(value.into());
        self
    }

    /// Aspect ratio. One of: `1.33`, `1.66`, `1.78`, `1.85`, `2.0`, `2.39`.
    pub fn aspect(mut self, value: impl Into<String>) -> Self {
        self.aspect = Some(value.into());
        self
    }

    /// film — live action, animation — animated, series — TV series of both kinds. One of: `film`, `animation`, `series`.
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    /// Decade of release, 1930 … 2020. One of: `1930`, `1940`, `1950`, `1960`, `1970`, `1980`, `1990`, `2000`, `2010`, `2020`.
    pub fn decade(mut self, value: impl Into<String>) -> Self {
        self.decade = Some(value.into());
        self
    }

    /// Film slug: search inside one film.
    pub fn film(mut self, value: impl Into<String>) -> Self {
        self.film = Some(value.into());
        self
    }

    /// Results, 1–60. Default 24.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

/// Options of [`Filmstills::frame_with`](crate::Filmstills::frame_with): `FrameOptions::new().names(true)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct FrameOptions {
    /// Set to 1 to add people: where each face is — box (fractions of the image: x, y, w, h) and named (whether we know the name). No limit besides the call itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faces: Option<bool>,
    /// Set to 1 to add people with names: person (the actor) and character for each face. A daily limit of new actors per film: past it the boxes still come, person is null with named true, and people_note says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub names: Option<bool>,
}

impl FrameOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set to 1 to add people: where each face is — box (fractions of the image: x, y, w, h) and named (whether we know the name). No limit besides the call itself.
    pub fn faces(mut self, value: bool) -> Self {
        self.faces = Some(value);
        self
    }

    /// Set to 1 to add people with names: person (the actor) and character for each face. A daily limit of new actors per film: past it the boxes still come, person is null with named true, and people_note says so.
    pub fn names(mut self, value: bool) -> Self {
        self.names = Some(value);
        self
    }
}

/// Options of [`Filmstills::order_clip`](crate::Filmstills::order_clip): `ClipOptions::new().limit(10)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ClipOptions {
    /// mp4 (best for editing), gif or webm. One of: `mp4`, `gif`, `webm`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Start of a line in seconds, from GET /lines (with end).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<f64>,
    /// End of the line in seconds, from GET /lines (with time).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<f64>,
}

impl ClipOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// mp4 (best for editing), gif or webm. One of: `mp4`, `gif`, `webm`.
    pub fn format(mut self, value: impl Into<String>) -> Self {
        self.format = Some(value.into());
        self
    }

    /// Start of a line in seconds, from GET /lines (with end).
    pub fn time(mut self, value: f64) -> Self {
        self.time = Some(value);
        self
    }

    /// End of the line in seconds, from GET /lines (with time).
    pub fn end(mut self, value: f64) -> Self {
        self.end = Some(value);
        self
    }
}

/// Options of [`Filmstills::films`](crate::Filmstills::films): `FilmsOptions::new().limit(10)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct FilmsOptions {
    /// First letter of the English title without "The", "A", "An": A–Z, or # for digits and other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letter: Option<String>,
    /// 1900 … 2020.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decade: Option<i64>,
    /// film — live action, animation — animated, series — TV series of both kinds (a series is in film or animation too). One of: `film`, `animation`, `series`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// title (default), frames (most shots first) or year (newest first). One of: `title`, `frames`, `year`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Results per page, 1–100. Default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// next_cursor from the previous page; use the same filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl FilmsOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// First letter of the English title without "The", "A", "An": A–Z, or # for digits and other.
    pub fn letter(mut self, value: impl Into<String>) -> Self {
        self.letter = Some(value.into());
        self
    }

    /// 1900 … 2020.
    pub fn decade(mut self, value: i64) -> Self {
        self.decade = Some(value);
        self
    }

    /// film — live action, animation — animated, series — TV series of both kinds (a series is in film or animation too). One of: `film`, `animation`, `series`.
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    /// title (default), frames (most shots first) or year (newest first). One of: `title`, `frames`, `year`.
    pub fn sort(mut self, value: impl Into<String>) -> Self {
        self.sort = Some(value.into());
        self
    }

    /// Results per page, 1–100. Default 50.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// next_cursor from the previous page; use the same filters.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Options of [`Filmstills::film_frames`](crate::Filmstills::film_frames): `FilmFramesOptions::new().limit(10)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct FilmFramesOptions {
    /// All shots of this actor in the film, in story order, instead of the best shots; total says how many. Name or slug: ryan-gosling. Pro ×10 only, otherwise 403 actor_filter_not_in_plan. Each new actor + film pair counts once in the daily limit of actor names; when it ends, shots of new pairs are left out and actor_note says how many.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    /// Results per page, 1–100. Default 24.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// next_cursor from the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl FilmFramesOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// All shots of this actor in the film, in story order, instead of the best shots; total says how many. Name or slug: ryan-gosling. Pro ×10 only, otherwise 403 actor_filter_not_in_plan. Each new actor + film pair counts once in the daily limit of actor names; when it ends, shots of new pairs are left out and actor_note says how many.
    pub fn actor(mut self, value: impl Into<String>) -> Self {
        self.actor = Some(value.into());
        self
    }

    /// Results per page, 1–100. Default 24.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// next_cursor from the previous page.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// Options of [`Filmstills::saved`](crate::Filmstills::saved): `SavedOptions::new().limit(10)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SavedOptions {
    /// Folder id: only this folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<i64>,
    /// Results per page, 1–100. Default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// next_cursor from the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl SavedOptions {
    /// No options: what the API does by default.
    pub fn new() -> Self {
        Self::default()
    }

    /// Folder id: only this folder.
    pub fn folder(mut self, value: i64) -> Self {
        self.folder = Some(value);
        self
    }

    /// Results per page, 1–100. Default 50.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// next_cursor from the previous page.
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }
}

/// `Episode` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Episode {
    pub season: i64,
    pub episode: i64,
}

/// `ShotFilm` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShotFilm {
    pub id: String,
    /// Use it in /films/{slug} and in the film filter. Can change when a title is corrected; the old slug keeps working.
    pub slug: String,
    /// English title.
    pub title: Option<String>,
    pub original_title: Option<String>,
    pub year: Option<i64>,
    pub directors: Vec<String>,
    pub cinematographers: Vec<String>,
    /// Film page on filmstills.io.
    pub url: String,
}

/// `Shot` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Shot {
    /// 26 characters.
    pub id: String,
    /// Second of the film (of the episode, in a series).
    pub time: f64,
    /// HH:MM:SS.
    pub timecode: String,
    pub episode: Option<Episode>,
    pub width: i64,
    /// Without letterbox bars.
    pub height: i64,
    pub aspect: f64,
    /// Known values: `closeup`, `medium`, `wide`, `unknown`; others may come.
    pub shot: String,
    /// Known values: `low_key`, `normal`, `high_key`, `unknown`; others may come.
    pub light: String,
    /// null — not computed yet. Known values: `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`, `pink`, `brown`, `bw`; others may come.
    pub colors: Option<Vec<String>>,
    /// 0–9, where 9 is nine or more.
    pub faces: i64,
    /// Whether the shot has video: a preview and clips.
    pub has_preview: bool,
    /// Shot page on filmstills.io.
    pub url: String,
    /// 480 px WebP. Signed, works for 30 to 31 days in a browser and for at least 24 hours in scripts and on servers: keep the id and ask again, not the link.
    pub thumbnail_url: String,
    /// Silent mp4. Signed like thumbnail_url; null without video.
    pub preview_url: Option<String>,
    /// Filled only in GET /frames/{id}.
    pub shot_seconds: Option<f64>,
    /// Filled only in GET /frames/{id}.
    pub clip_seconds: Option<f64>,
    pub film: Option<ShotFilm>,
    /// Only in GET /lines, always true there: no clean shot at that line, thumbnail_url is a card with the timecode and id opens nothing. Absent on real shots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<bool>,
}

/// `FoundShot` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoundShot {
    /// 26 characters.
    pub id: String,
    /// How close the shot is, higher is closer. Compare only within one search.
    pub score: f64,
    /// Second of the film (of the episode, in a series).
    pub time: f64,
    /// HH:MM:SS.
    pub timecode: String,
    pub episode: Option<Episode>,
    pub width: i64,
    /// Without letterbox bars.
    pub height: i64,
    pub aspect: f64,
    /// Known values: `closeup`, `medium`, `wide`; others may come.
    pub shot: String,
    /// Known values: `low_key`, `normal`, `high_key`; others may come.
    pub light: String,
    /// null — not computed yet. Known values: `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`, `pink`, `brown`, `bw`; others may come.
    pub colors: Option<Vec<String>>,
    /// 0–9, where 9 is nine or more.
    pub faces: i64,
    /// Whether the shot has video: a preview and clips.
    pub has_preview: bool,
    /// Shot page on filmstills.io.
    pub url: String,
    /// 480 px WebP. Signed, works for 30 to 31 days in a browser and for at least 24 hours in scripts and on servers: keep the id and ask again, not the link.
    pub thumbnail_url: String,
    /// Silent mp4. Signed like thumbnail_url; null without video.
    pub preview_url: Option<String>,
    /// Filled only in GET /frames/{id}.
    pub shot_seconds: Option<f64>,
    /// Filled only in GET /frames/{id}.
    pub clip_seconds: Option<f64>,
    pub film: Option<ShotFilm>,
}

/// `ShotDetailsNeighbors` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShotDetailsNeighbors {
    pub prev: Option<String>,
    pub next: Option<String>,
}

/// `ShotDetails` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShotDetails {
    /// 26 characters.
    pub id: String,
    /// Second of the film (of the episode, in a series).
    pub time: f64,
    /// HH:MM:SS.
    pub timecode: String,
    pub episode: Option<Episode>,
    pub width: i64,
    /// Without letterbox bars.
    pub height: i64,
    pub aspect: f64,
    /// Known values: `closeup`, `medium`, `wide`; others may come.
    pub shot: String,
    /// Known values: `low_key`, `normal`, `high_key`; others may come.
    pub light: String,
    /// null — not computed yet. Known values: `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`, `pink`, `brown`, `bw`; others may come.
    pub colors: Option<Vec<String>>,
    /// 0–9, where 9 is nine or more.
    pub faces: i64,
    /// Whether the shot has video: a preview and clips.
    pub has_preview: bool,
    /// Shot page on filmstills.io.
    pub url: String,
    /// 480 px WebP. Signed, works for 30 to 31 days in a browser and for at least 24 hours in scripts and on servers: keep the id and ask again, not the link.
    pub thumbnail_url: String,
    /// Silent mp4. Signed like thumbnail_url; null without video.
    pub preview_url: Option<String>,
    /// Filled only in GET /frames/{id}.
    pub shot_seconds: Option<f64>,
    /// Filled only in GET /frames/{id}.
    pub clip_seconds: Option<f64>,
    pub film: Option<ShotFilm>,
    pub neighbors: ShotDetailsNeighbors,
    /// Only with faces=1 or names=1; null — faces of this shot are not counted yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people: Option<Vec<Face>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people_note: Option<String>,
}

/// `FaceBox` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FaceBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `FacePerson` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FacePerson {
    pub name: String,
    pub url: String,
}

/// `Face` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Face {
    pub face: String,
    pub r#box: FaceBox,
    pub named: bool,
    /// Only with names=1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<FacePerson>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
}

/// `SearchResultsQuery` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchResultsQuery {
    pub text: String,
    pub lang: Option<String>,
}

/// Only with actor: who was found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchResultsActor {
    pub name: String,
    pub slug: String,
    pub url: String,
}

/// `SearchResults` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchResults {
    pub data: Vec<FoundShot>,
    /// Send it as cursor for the next page; null — no more.
    pub next_cursor: Option<String>,
    pub query: SearchResultsQuery,
    /// Only with actor: who was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<SearchResultsActor>,
    /// Only with actor: why some shots, or all, are missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_note: Option<String>,
}

/// `ImageSearchResults` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImageSearchResults {
    pub data: Vec<FoundShot>,
    /// Only when the image is a link to a filmstills.io shot: its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub similar_to: Option<String>,
}

/// `SimilarShots` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimilarShots {
    pub data: Vec<FoundShot>,
}

/// `Line` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Line {
    pub text: String,
    pub time: f64,
    pub end: Option<f64>,
    pub timecode: String,
    pub episode: Option<Episode>,
    pub film: Option<ShotFilm>,
    pub frame: Shot,
}

/// `Lines` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Lines {
    pub data: Vec<Line>,
    /// Send it as cursor for the next page; null — no more.
    pub next_cursor: Option<String>,
}

/// `ImageLink` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImageLink {
    pub id: String,
    pub width: i64,
    pub height: i64,
    /// Known values: `webp`; others may come.
    pub format: String,
    pub url: String,
    /// null for 480 px: that link works like thumbnail_url.
    pub expires_at: Option<String>,
}

/// `Clip` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Clip {
    pub id: String,
    pub frame_id: String,
    /// Known values: `mp4`, `gif`, `webm`; others may come.
    pub format: String,
    /// Known values: `queued`, `running`, `done`, `failed`; others may come.
    pub status: String,
    pub start: Option<f64>,
    pub end: Option<f64>,
    pub duration: Option<f64>,
    /// null — not known until the clip is cut.
    pub has_audio: Option<bool>,
    /// Bytes.
    pub size: Option<i64>,
    /// Download link, only when status is done.
    pub url: Option<String>,
    pub expires_at: Option<String>,
    /// What happened, in words, when status is failed.
    pub error: Option<String>,
}

/// `ClipAnswer` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ClipAnswer {
    pub clip: Clip,
}

/// `CatalogFilm` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogFilm {
    pub id: String,
    /// Use it in /films/{slug} and in the film filter. Can change when a title is corrected; the old slug keeps working.
    pub slug: String,
    /// English title.
    pub title: Option<String>,
    pub original_title: Option<String>,
    pub year: Option<i64>,
    pub directors: Vec<String>,
    pub cinematographers: Vec<String>,
    /// Film page on filmstills.io.
    pub url: String,
    /// Not the same words as the kind filter: animation finds cartoon and cartoon_series, series finds series and cartoon_series. Known values: `film`, `cartoon`, `series`, `cartoon_series`; others may come.
    pub kind: String,
    /// Number of best shots, as in GET /films/{slug}/frames.
    pub frames: Option<i64>,
}

/// `Films` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Films {
    pub data: Vec<CatalogFilm>,
    /// Send it as cursor for the next page; null — no more.
    pub next_cursor: Option<String>,
    pub total: Option<i64>,
}

/// `FilmStats` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FilmStats {
    pub frames: Option<i64>,
    /// Seconds.
    pub duration: Option<f64>,
    /// Seconds.
    pub average_shot_length: Option<f64>,
    pub aspect: Option<f64>,
    /// 0–1.
    pub closeup_share: Option<f64>,
    /// 0–1.
    pub low_key_share: Option<f64>,
}

/// `Film` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Film {
    pub id: String,
    /// Use it in /films/{slug} and in the film filter. Can change when a title is corrected; the old slug keeps working.
    pub slug: String,
    /// English title.
    pub title: Option<String>,
    pub original_title: Option<String>,
    pub year: Option<i64>,
    pub directors: Vec<String>,
    pub cinematographers: Vec<String>,
    /// Film page on filmstills.io.
    pub url: String,
    /// Not the same words as the kind filter: animation finds cartoon and cartoon_series, series finds series and cartoon_series. Known values: `film`, `cartoon`, `series`, `cartoon_series`; others may come.
    pub kind: String,
    /// Number of best shots, as in GET /films/{slug}/frames.
    pub frames: Option<i64>,
    pub countries: Vec<String>,
    pub imdb_id: Option<String>,
    pub stats: FilmStats,
    pub palette: Option<Vec<String>>,
    pub poster_url: Option<String>,
}

/// Only with actor: who was found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FilmShotsActor {
    pub name: String,
    pub slug: String,
    pub url: String,
}

/// `FilmShots` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FilmShots {
    pub film: FilmOfShots,
    pub data: Vec<Shot>,
    /// Send it as cursor for the next page; null — no more.
    pub next_cursor: Option<String>,
    /// Only with actor: who was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<FilmShotsActor>,
    /// Only with actor: why some shots, or all, are missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_note: Option<String>,
    /// Only with actor: how many shots in all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
}

/// `FilmOfShots` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FilmOfShots {
    pub id: String,
    /// Use it in /films/{slug} and in the film filter. Can change when a title is corrected; the old slug keeps working.
    pub slug: String,
    /// English title.
    pub title: Option<String>,
    pub original_title: Option<String>,
    pub year: Option<i64>,
    pub directors: Vec<String>,
    pub cinematographers: Vec<String>,
    /// Film page on filmstills.io.
    pub url: String,
    /// Not the same words as the kind filter: animation finds cartoon and cartoon_series, series finds series and cartoon_series. Known values: `film`, `cartoon`, `series`, `cartoon_series`; others may come.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Number of best shots, as in GET /films/{slug}/frames.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frames: Option<i64>,
}

/// `SavedShotFilm` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedShotFilm {
    pub id: Option<String>,
    pub slug: Option<String>,
    pub title: Option<String>,
    pub url: Option<String>,
}

/// `SavedShotFolder` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedShotFolder {
    pub id: i64,
    pub name: String,
}

/// `SavedShot` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedShot {
    pub id: String,
    pub saved_at: Option<String>,
    /// Only in GET /saved?folder=….
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_to_folder_at: Option<String>,
    /// true — taken off the site, no links.
    pub removed: bool,
    pub time: f64,
    pub timecode: String,
    pub width: i64,
    pub height: i64,
    pub aspect: f64,
    pub shot: Option<String>,
    pub has_preview: bool,
    pub url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub preview_url: Option<String>,
    pub film: SavedShotFilm,
    pub folders: Vec<SavedShotFolder>,
}

/// `SavedShots` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedShots {
    pub data: Vec<SavedShot>,
    /// Send it as cursor for the next page; null — no more.
    pub next_cursor: Option<String>,
    pub total: i64,
    /// Only with folder: the folder itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<Folder>,
}

/// `RemovedShot` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RemovedShot {
    pub id: String,
    pub saved: bool,
}

/// `Folder` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Folder {
    pub id: i64,
    pub name: String,
    pub count: i64,
    pub url: String,
    pub created_at: Option<String>,
    pub last_added_at: Option<String>,
}

/// `Folders` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Folders {
    pub data: Vec<Folder>,
}

/// `DeletedFolder` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeletedFolder {
    pub id: i64,
    pub deleted: bool,
}

/// `AccountLimitsLimits` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountLimitsLimits {
    /// Calls of this API and of the MCP tools together, as in X-Quota-Remaining.
    pub calls: Limit,
    /// New searches by text. A search counts as a call too.
    pub searches: Limit,
    /// New searches by image and by a line of dialogue.
    pub image_and_dialogue_searches: Limit,
    pub downloads: DownloadLimit,
    pub clips: Limit,
}

/// `AccountLimits` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountLimits {
    /// Your plan. Known values: `free`, `trial`, `pro`; others may come.
    pub plan: String,
    pub limits: AccountLimitsLimits,
}

/// `Limit` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Limit {
    pub used: i64,
    /// null — no limit, 0 — not in your plan.
    pub limit: Option<i64>,
    /// null — no limit.
    pub remaining: Option<i64>,
    /// day, week, month, or plan — the whole time on this plan. null — no limit, or not in your plan.
    pub period: Option<String>,
    /// When used goes back to 0, UTC. null — it does not reset.
    pub resets_at: Option<String>,
}

/// `DownloadLimit` in answers of the API: see the [API reference](https://filmstills.io/docs/api).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DownloadLimit {
    pub used: i64,
    /// null — no limit, 0 — not in your plan.
    pub limit: Option<i64>,
    /// null — no limit.
    pub remaining: Option<i64>,
    /// day, week, month, or plan — the whole time on this plan. null — no limit, or not in your plan.
    pub period: Option<String>,
    /// When used goes back to 0, UTC. null — it does not reset.
    pub resets_at: Option<String>,
    /// The widest image link of your plan, px.
    pub max_width: Option<i64>,
}
