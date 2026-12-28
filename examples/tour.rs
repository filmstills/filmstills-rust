//! Every method of the client against the real API, cleaning up after itself.
//!
//! `FILMSTILLS_API_KEY=fs_… cargo run --example tour`
//!
//! It spends a few searches, two downloads and one clip of your plan.

use filmstills::{ClipOptions, FilmsOptions, Filmstills, ImageInput, ImageSearchOptions, LinesOptions, SavedOptions};
use filmstills::{FilmFramesOptions, SearchOptions, SimilarOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Filmstills::new()?;

    let found =
        client.search("neon rain at night", SearchOptions::new().shot("wide").light("low_key").limit(5)).await?;
    println!("search: {} shots, next page: {}", found.data.len(), found.next_cursor.is_some());
    let shot = &found.data[0];
    println!("  {:?} {} {}", shot.film.as_ref().and_then(|f| f.title.as_deref()), shot.timecode, shot.url);

    let teal = client.search("a face in the dark", SearchOptions::new().color("teal,orange").limit(3)).await?;
    println!("search with two colors: {} shots", teal.data.len());

    let detail = client.frame(&shot.id).await?;
    println!(
        "frame: {}x{}, neighbours {:?} / {:?}",
        detail.width, detail.height, detail.neighbors.prev, detail.neighbors.next
    );

    let similar = client.similar(&shot.id, SimilarOptions::new().limit(3)).await?;
    println!("similar: {} shots", similar.data.len());

    let by_link = client.search_by_image(ImageInput::url(&shot.url), ImageSearchOptions::new().limit(3)).await?;
    println!("search_by_image (link to a shot): {} shots, similar_to {:?}", by_link.data.len(), by_link.similar_to);

    let link = client.image(&shot.id, Some(960)).await?;
    let file = client.download(&link.url).await?;
    println!("image + download: {} {}x{}, {} bytes", link.format, link.width, link.height, file.len());

    let by_file = client.search_by_image(ImageInput::bytes(file), ImageSearchOptions::new().limit(3)).await?;
    println!(
        "search_by_image (file): {} shots, first is the same shot: {}",
        by_file.data.len(),
        by_file.data[0].id == shot.id
    );

    let thumbnail = client.download(&shot.thumbnail_url).await?;
    println!("download of a thumbnail: {} bytes", thumbnail.len());

    let lines = client.lines("you're gonna need a bigger boat", LinesOptions::new().limit(3)).await?;
    println!("lines: {}", lines.data.len());
    let line = lines.data.iter().find(|line| line.frame.placeholder != Some(true)).expect("a line with a shot");
    println!("  {:?} at {}: {}", line.film.as_ref().and_then(|f| f.title.as_deref()), line.timecode, line.text);

    let mut order = ClipOptions::new().time(line.time);
    if let Some(end) = line.end {
        order = order.end(end);
    }
    let clip = client.order_clip(&line.frame.id, order).await?;
    println!("order_clip: {} {}", clip.id, clip.status);
    let clip = client.clip(&clip.id).await?;
    println!("clip: {}", clip.status);
    let clip = client.wait_for_clip(&clip.id).await?;
    println!("wait_for_clip: {} s, {} bytes", clip.duration.unwrap_or_default(), clip.size.unwrap_or_default());

    let films = client.films(FilmsOptions::new().sort("frames").limit(3)).await?;
    println!("films: {} of {:?}", films.data.len(), films.total);
    let film = client.film(&films.data[0].slug).await?;
    println!("film: {:?} {:?}, average shot {:?} s", film.title, film.year, film.stats.average_shot_length);
    let frames = client.film_frames(&film.slug, FilmFramesOptions::new().limit(3)).await?;
    println!("film_frames: {} shots of {:?}", frames.data.len(), frames.film.title);

    let folder = client.create_folder("filmstills-rust tour").await?;
    println!("create_folder: {} {}", folder.id, folder.name);
    let folder = client.rename_folder(folder.id, "filmstills-rust tour, renamed").await?;
    println!("rename_folder: {}", folder.name);
    let saved = client.save(&shot.id, Some(&[folder.id])).await?;
    println!("save: in {} folder(s)", saved.folders.len());
    let other = &found.data[1].id;
    let added = client.add_to_folder(folder.id, other).await?;
    println!("add_to_folder: {}", added.id);
    let in_folder = client.saved(SavedOptions::new().folder(folder.id)).await?;
    println!("saved in the folder: {}", in_folder.total);
    println!("folders: {}", client.folders().await?.len());
    let out = client.remove_from_folder(folder.id, other).await?;
    println!("remove_from_folder: in {} folder(s)", out.folders.len());
    let removed = client.unsave(&shot.id).await?;
    println!("unsave: saved {}", removed.saved);
    client.unsave(other).await?;
    let deleted = client.delete_folder(folder.id).await?;
    println!("delete_folder: {}", deleted.deleted);

    let account = client.limits().await?;
    println!("limits: plan {}, calls left {:?}", account.plan, account.limits.calls.remaining);

    match client.frame("00000000000000000000000000").await {
        Err(filmstills::Error::Api(error)) => println!("a shot that is not there: {:?} {}", error.kind(), error.code),
        other => println!("a shot that is not there: unexpected {other:?}"),
    }
    Ok(())
}
