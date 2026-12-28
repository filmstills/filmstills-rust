# filmstills for Rust

[![crates.io](https://img.shields.io/crates/v/filmstills.svg)](https://crates.io/crates/filmstills)
[![docs.rs](https://img.shields.io/docsrs/filmstills)](https://docs.rs/filmstills)

Official client for the [filmstills](https://filmstills.io/?utm_source=crates) API: search reference shots from real films by description, by image or by a line of dialogue, and get stills and short clips.

```bash
cargo add filmstills
cargo add tokio --features macros,rt-multi-thread
```

Async, on `reqwest` with rustls (no OpenSSL); Rust 1.88 or newer. Create an API key at [filmstills.io/account/api](https://filmstills.io/account/api?utm_source=crates); the free plan includes the API.

## Quick start

```rust
use filmstills::{Filmstills, SearchOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Filmstills::new()?; // reads FILMSTILLS_API_KEY, or Filmstills::with_api_key("fs_…")

    let found = client
        .search("neon rain at night", SearchOptions::new().shot("wide").light("low_key").limit(10))
        .await?;
    for shot in &found.data {
        let title = shot.film.as_ref().and_then(|film| film.title.as_deref()).unwrap_or("?");
        println!("{title} {} {}", shot.timecode, shot.url);
    }

    // Save the first one, 1280 px wide
    let link = client.image(&found.data[0].id, Some(1280)).await?;
    std::fs::write("shot.webp", client.download(&link.url).await?)?;
    Ok(())
}
```

Describe in English what one frame shows: people, objects, place, light, framing.

Keep the key on your server: anyone who gets your program can read a key inside it.

## More

```rust
use filmstills::{ClipOptions, FilmFramesOptions, FrameOptions, ImageInput, ImageSearchOptions, LinesOptions, SearchOptions};

// By image: a file or a public link
client.search_by_image(ImageInput::bytes(std::fs::read("reference.jpg")?), ImageSearchOptions::new().limit(20)).await?;
client.search_by_image(ImageInput::url("https://example.com/reference.jpg"), Default::default()).await?;

// By a line of dialogue, with a clip of the whole line
let line = &client.lines("you're gonna need a bigger boat", LinesOptions::new()).await?.data[0];
if line.frame.placeholder == Some(true) {
    // no clean shot at that line: nothing to download or cut
    println!("No shot at {}", line.timecode);
} else {
    let mut options = ClipOptions::new().time(line.time);
    if let Some(end) = line.end {
        options = options.end(end);
    }
    let order = client.order_clip(&line.frame.id, options).await?;
    let clip = client.wait_for_clip(&order.id).await?;
    std::fs::write("line.mp4", client.download(clip.url.as_deref().unwrap()).await?)?;
}

// More like this shot
client.similar("1RNJ47E65GH2BH8VGS9ZM5H3BV", Default::default()).await?;

// Films
client.film("blade-runner-2049-2017").await?;
client.film_frames("blade-runner-2049-2017", Default::default()).await?;

// Who is in the shot: a box for each face, the actor and the character
let shot = client.frame_with("1RNJ47E65GH2BH8VGS9ZM5H3BV", FrameOptions::new().names(true)).await?;
for face in shot.people.unwrap_or_default() {
    println!("{:?} {:?} {:?}", face.r#box, face.person.map(|person| person.name), face.character);
}

// Only shots with an actor (Pro ×10)
client.search("close-up, neon light", SearchOptions::new().actor("ryan-gosling")).await?;
client.film_frames("blade-runner-2049-2017", FilmFramesOptions::new().actor("ryan-gosling")).await?;

// Every page, one by one (each page is one call of your plan)
let mut cursor = None;
loop {
    let mut options = SearchOptions::new();
    options.cursor = cursor;
    let page = client.search("empty diner", options).await?;
    for shot in &page.data {
        println!("{}", shot.url);
    }
    match page.next_cursor {
        Some(next) => cursor = Some(next),
        None => break,
    }
}

// Your saved shots
let folder = client.create_folder("Neon nights").await?;
client.save("1RNJ47E65GH2BH8VGS9ZM5H3BV", Some(&[folder.id])).await?;
```

Answers have the fields of the [API reference](https://filmstills.io/docs/api?utm_source=crates); every method and type is on [docs.rs](https://docs.rs/filmstills).

## Errors

```rust
use filmstills::{Error, ErrorKind};

match client.search("neon rain at night", Default::default()).await {
    Ok(found) => println!("{} shots", found.data.len()),
    Err(Error::Api(error)) if error.kind() == ErrorKind::QuotaExceeded => {
        println!("Used up until {}", error.details["resets_at"]);
    }
    Err(Error::Api(error)) => println!("{} {} {}", error.status, error.code, error.message),
    Err(error) => return Err(error.into()),
}
```

| `Error` | When |
|---|---|
| `Api` | the API answered with an error: see `kind()` below |
| `Connection` | no answer |
| `Clip` | a clip failed or was not ready in time |
| `Configuration` | no API key, or one that cannot be sent |
| `InvalidArgument` | an id the API would not take, such as an empty one |

| `ErrorKind` | When |
|---|---|
| `InvalidRequest` | 400, 409, 422: something in the request is wrong |
| `Authentication` | 401: no key, or a wrong one |
| `PermissionDenied` | 403 |
| `NotFound` | 404, 410: no such shot, film, clip or folder |
| `RateLimit` | 429: too many requests |
| `QuotaExceeded` | 429: your plan is used up for now |
| `Server` | 5xx |

When the API is busy or the connection breaks, the client tries again, twice by default: `Filmstills::builder().max_retries(0).build()?` turns this off.

## Limits

Calls, searches, downloads and clips count against [your plan](https://filmstills.io/pricing?utm_source=crates). The API takes up to 60 requests a minute, up to 3 searches at a time and up to 3 parallel downloads of images 960 px and wider.

What your account has left, and when it resets; asking is free and works when the quota is used up:

```rust
let left = client.limits().await?.limits.downloads;
println!("{:?} of {:?} until {:?}", left.remaining, left.limit, left.resets_at); // None in limit: no limit
```

## Other ways in

- [filmstills for JavaScript and TypeScript](https://github.com/filmstills/filmstills-js), [Python](https://github.com/filmstills/filmstills-python) and [PHP](https://github.com/filmstills/filmstills-php)
- [MCP server](https://filmstills.io/api?utm_source=crates) for Claude, ChatGPT, Cursor and other assistants

## License

MIT, for this client. Film stills belong to their rights holders; see the [terms](https://filmstills.io/terms?utm_source=crates).
