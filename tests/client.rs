//! The client against a fake API: no request leaves the machine.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use filmstills::*;
use serde_json::{json, Value};
use wiremock::matchers::{any, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const SHOT: &str = "1RNJ47E65GH2BH8VGS9ZM5H3BV";

fn spec() -> Value {
    serde_json::from_str(include_str!("../openapi.json")).unwrap()
}

async fn server(answer: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(any()).respond_with(answer).mount(&server).await;
    server
}

fn ok(body: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

fn client(server: &MockServer) -> Filmstills {
    Filmstills::builder().api_key("fs_test").base_url(server.uri()).build().unwrap()
}

type Call = fn(Filmstills) -> Pin<Box<dyn Future<Output = Result<(), Error>>>>;

macro_rules! call {
    ($client:ident => $body:expr) => {
        (|$client: Filmstills| Box::pin(async move { $body.await.map(|_| ()) }) as Pin<Box<dyn Future<Output = _>>>)
            as Call
    };
}

/// operationId -> a call with every option there is.
fn calls() -> BTreeMap<&'static str, Call> {
    BTreeMap::from([
        (
            "search",
            call!(c => c.search("neon rain", SearchOptions::new().shot("wide").light("low_key").color("teal,orange").faces("1").aspect("2.39").kind("film").decade("1980").film("alien-1979").actor("sigourney-weaver").limit(5).cursor("c"))),
        ),
        (
            "searchByImage",
            call!(c => c.search_by_image(ImageInput::url("https://example.com/a.jpg"), ImageSearchOptions::new().shot("wide").light("low_key").color("teal").faces("1").aspect("2.39").kind("film").decade("1980").film("alien-1979").limit(5))),
        ),
        ("lines", call!(c => c.lines("you are special", LinesOptions::new().film("alien-1979").limit(5).cursor("c")))),
        (
            "similar",
            call!(c => c.similar(SHOT, SimilarOptions::new().shot("wide").light("low_key").color("teal").faces("1").aspect("2.39").kind("film").decade("1980").film("alien-1979").limit(5))),
        ),
        ("frame", call!(c => c.frame_with(SHOT, FrameOptions::new().faces(true).names(true)))),
        ("image", call!(c => c.image(SHOT, Some(1280)))),
        ("orderClip", call!(c => c.order_clip(SHOT, ClipOptions::new().format("gif").time(1.5).end(3.0)))),
        ("clip", call!(c => c.clip("clp_1"))),
        (
            "films",
            call!(c => c.films(FilmsOptions::new().letter("#").decade(1980).kind("film").sort("year").limit(5).cursor("c"))),
        ),
        ("film", call!(c => c.film("alien-1979"))),
        (
            "filmFrames",
            call!(c => c.film_frames("alien-1979", FilmFramesOptions::new().actor("sigourney-weaver").limit(5).cursor("c"))),
        ),
        ("saved", call!(c => c.saved(SavedOptions::new().folder(12).limit(5).cursor("c")))),
        ("save", call!(c => c.save(SHOT, Some(&[12])))),
        ("unsave", call!(c => c.unsave(SHOT))),
        ("folders", call!(c => c.folders())),
        ("createFolder", call!(c => c.create_folder("Neon"))),
        ("renameFolder", call!(c => c.rename_folder(12, "Neon"))),
        ("deleteFolder", call!(c => c.delete_folder(12))),
        ("addToFolder", call!(c => c.add_to_folder(12, SHOT))),
        ("removeFromFolder", call!(c => c.remove_from_folder(12, SHOT))),
        ("limits", call!(c => c.limits())),
    ])
}

/// operationId -> (method, path, operation).
fn operations() -> BTreeMap<String, (String, String, Value)> {
    let spec = spec();
    let mut out = BTreeMap::new();
    for (path, methods) in spec["paths"].as_object().unwrap() {
        for (method, operation) in methods.as_object().unwrap() {
            if method != "parameters" {
                let id = operation["operationId"].as_str().unwrap().to_string();
                out.insert(id, (method.to_uppercase(), path.clone(), operation.clone()));
            }
        }
    }
    out
}

/// The answer of the spec's 2xx response: its example, else built from its schema.
fn example(spec: &Value, operation: &Value) -> Value {
    let responses = operation["responses"].as_object().unwrap();
    let (_, response) = responses.iter().find(|(status, _)| status.starts_with('2')).unwrap();
    let content = &response["content"]["application/json"];
    if !content["example"].is_null() {
        return content["example"].clone();
    }
    fake(spec, &content["schema"])
}

/// A value that fits a schema.
fn fake(spec: &Value, schema: &Value) -> Value {
    if let Some(reference) = schema["$ref"].as_str() {
        let name = reference.rsplit('/').next().unwrap();
        return fake(spec, &spec["components"]["schemas"][name]);
    }
    if let Some(any) = schema["anyOf"].as_array() {
        return fake(spec, &any[0]);
    }
    let kind = match &schema["type"] {
        Value::Array(kinds) => kinds[0].as_str().unwrap().to_string(),
        kind => kind.as_str().unwrap_or("object").to_string(),
    };
    match kind.as_str() {
        "string" => schema["enum"].get(0).cloned().unwrap_or(json!("x")),
        "integer" => json!(1),
        "number" => json!(1.5),
        "boolean" => json!(true),
        "array" => json!([fake(spec, &schema["items"])]),
        "null" => Value::Null,
        _ => {
            let mut object = serde_json::Map::new();
            for (name, value) in schema["properties"].as_object().into_iter().flatten() {
                object.insert(name.clone(), fake(spec, value));
            }
            Value::Object(object)
        }
    }
}

fn names(request: &Request) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = request.url.query_pairs().map(|(name, _)| name.into_owned()).collect();
    if let Ok(Value::Object(body)) = serde_json::from_slice::<Value>(&request.body) {
        out.extend(body.keys().cloned());
    }
    out
}

fn allowed(operation: &Value) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = operation["parameters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["in"] == "query")
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect();
    for (_, content) in operation["requestBody"]["content"].as_object().into_iter().flatten() {
        out.extend(content["schema"]["properties"].as_object().into_iter().flatten().map(|(k, _)| k.clone()));
    }
    out
}

fn path_fits(template: &str, path: &str) -> bool {
    let template: Vec<&str> = template.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    template.len() == path.len() && template.iter().zip(&path).all(|(t, p)| t.starts_with('{') || t == p)
}

#[test]
fn every_operation_of_the_api_has_a_method() {
    let ours: BTreeSet<String> = calls().keys().map(|k| k.to_string()).collect();
    let theirs: BTreeSet<String> = operations().keys().cloned().collect();
    assert_eq!(ours, theirs);
}

#[tokio::test]
async fn every_method_matches_the_api_description_and_reads_its_answer() {
    let spec = spec();
    for (id, (method, template, operation)) in operations() {
        let server = server(ok(example(&spec, &operation))).await;
        let result = calls()[id.as_str()](client(&server)).await;
        assert!(result.is_ok(), "{id}: {result:?}");
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1, "{id}");
        let request = &requests[0];
        assert_eq!(request.method.as_str(), method, "{id}");
        assert!(
            path_fits(&format!("/{}", template.trim_start_matches('/')), request.url.path()),
            "{id}: {}",
            request.url
        );
        let unknown: Vec<String> = names(request).difference(&allowed(&operation)).cloned().collect();
        assert!(unknown.is_empty(), "{id} sends what the API does not know: {unknown:?}");
        if method != "GET" && method != "DELETE" && !request.body.is_empty() {
            assert_eq!(request.headers["content-type"], "application/json", "{id}");
        }
    }
}

#[tokio::test]
async fn headers() {
    let server = server(ok(json!({ "data": [] }))).await;
    client(&server).folders().await.unwrap();
    let request = &server.received_requests().await.unwrap()[0];
    assert_eq!(request.headers["authorization"], "Bearer fs_test");
    assert_eq!(request.headers["accept"], "application/json");
    assert_eq!(request.headers["user-agent"], format!("filmstills-rust/{}", env!("CARGO_PKG_VERSION")).as_str());
}

#[test]
fn the_version_is_the_one_in_cargo_toml() {
    assert_eq!(USER_AGENT_VALUE, concat!("filmstills-rust/", env!("CARGO_PKG_VERSION")));
    let changelog = include_str!("../CHANGELOG.md");
    assert!(
        changelog.contains(&format!("## {}", env!("CARGO_PKG_VERSION"))),
        "CHANGELOG.md has no entry for this version"
    );
}

#[tokio::test]
async fn answers_are_unwrapped() {
    let spec = spec();
    let clip = fake(&spec, &json!({ "$ref": "#/components/schemas/Clip" }));
    let server = server(ok(json!({ "clip": clip }))).await;
    assert_eq!(client(&server).clip("clp_1").await.unwrap().id, "x");
    let server =
        server_with(ok(json!({ "data": [fake(&spec, &json!({ "$ref": "#/components/schemas/Folder" }))] }))).await;
    assert_eq!(client(&server).folders().await.unwrap().len(), 1);
}

async fn server_with(answer: ResponseTemplate) -> MockServer {
    server(answer).await
}

#[tokio::test]
async fn limits() {
    let answer = example(&spec(), &operations()["limits"].2);
    let server = server(ok(answer.clone())).await;
    let account = client(&server).limits().await.unwrap();
    assert_eq!(serde_json::to_value(&account).unwrap(), answer);
    assert_eq!(account.plan, "pro");
    assert_eq!(account.limits.searches.limit, None, "no limit is not the same as 0");
    assert_eq!(account.limits.image_and_dialogue_searches.remaining, Some(0));
    assert_eq!(account.limits.downloads.max_width, Some(1920));
}

#[tokio::test]
async fn a_line_without_a_clean_shot() {
    let spec = spec();
    let mut line = fake(&spec, &json!({ "$ref": "#/components/schemas/Line" }));
    line["frame"]["placeholder"] = json!(true);
    line["frame"]["shot"] = json!("unknown");
    let server = server(ok(json!({ "data": [line], "next_cursor": null }))).await;
    let lines = client(&server).lines("hello", LinesOptions::new()).await.unwrap();
    assert_eq!(lines.data[0].frame.placeholder, Some(true));
    assert_eq!(lines.data[0].frame.shot, "unknown");
    assert_eq!(lines.next_cursor, None);
}

#[tokio::test]
async fn fields_the_client_does_not_know_are_ignored() {
    let spec = spec();
    let mut folder = fake(&spec, &json!({ "$ref": "#/components/schemas/Folder" }));
    folder["something_new"] = json!({ "a": 1 });
    let server = server(ok(folder)).await;
    assert_eq!(client(&server).create_folder("Neon").await.unwrap().id, 1);
}

#[tokio::test]
async fn an_image_file_is_uploaded() {
    let server = server(ok(json!({ "data": [] }))).await;
    let jpeg = vec![0xff, 0xd8, 0xff, 0xe0, 1, 2, 3];
    client(&server)
        .search_by_image(ImageInput::bytes(jpeg), ImageSearchOptions::new().color("teal,orange").limit(20))
        .await
        .unwrap();
    let request = &server.received_requests().await.unwrap()[0];
    assert_eq!(request.url.path(), "/search/image");
    let kind = request.headers["content-type"].to_str().unwrap();
    assert!(kind.starts_with("multipart/form-data; boundary="), "{kind}");
    let body = String::from_utf8_lossy(&request.body);
    assert!(body.contains("name=\"color\"\r\n\r\nteal,orange\r\n"), "{body}");
    assert!(body.contains("name=\"limit\"\r\n\r\n20\r\n"), "{body}");
    assert!(body.contains("name=\"image\"; filename=\"image\"\r\nContent-Type: image/jpeg"), "{body}");
}

#[tokio::test]
async fn an_image_link_goes_as_json() {
    let server = server(ok(json!({ "data": [], "similar_to": SHOT }))).await;
    let found = client(&server)
        .search_by_image(ImageInput::url("https://example.com/a.jpg"), ImageSearchOptions::new())
        .await
        .unwrap();
    assert_eq!(found.similar_to.as_deref(), Some(SHOT));
    let request = &server.received_requests().await.unwrap()[0];
    assert_eq!(serde_json::from_slice::<Value>(&request.body).unwrap(), json!({ "url": "https://example.com/a.jpg" }));
}

#[tokio::test]
async fn an_empty_folder_list_is_sent_no_list_is_not() {
    let spec = spec();
    let saved = fake(&spec, &json!({ "$ref": "#/components/schemas/SavedShot" }));
    let server = server(ok(saved)).await;
    let c = client(&server);
    c.save(SHOT, Some(&[])).await.unwrap();
    c.save(SHOT, None).await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&requests[0].body).unwrap(), json!({ "folders": [] }));
    assert_eq!(serde_json::from_slice::<Value>(&requests[1].body).unwrap(), json!({}));
}

#[tokio::test]
async fn ids_stay_in_their_place() {
    let server = server(ok(json!({}))).await;
    let c = client(&server);
    let _ = c.frame("../films/x").await;
    let _ = c.film("a b?c#d").await;
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.path(), "/frames/..%2Ffilms%2Fx");
    assert_eq!(requests[1].url.path(), "/films/a%20b%3Fc%23d");
    assert!(matches!(c.frame("..").await, Err(Error::InvalidArgument(_))));
    assert!(matches!(c.frame("").await, Err(Error::InvalidArgument(_))));
}

#[tokio::test]
async fn errors_have_a_kind() {
    let cases = [
        (400, "invalid_parameter", ErrorKind::InvalidRequest),
        (401, "unauthenticated", ErrorKind::Authentication),
        (403, "forbidden", ErrorKind::PermissionDenied),
        (404, "frame_not_found", ErrorKind::NotFound),
        (410, "gone", ErrorKind::NotFound),
        (422, "invalid_parameter", ErrorKind::InvalidRequest),
        (429, "quota_exceeded", ErrorKind::QuotaExceeded),
        (429, "rate_limited", ErrorKind::RateLimit),
        (500, "server_error", ErrorKind::Server),
    ];
    for (status, code, kind) in cases {
        let body = json!({ "error": { "code": code, "message": "Nope.", "details": { "field": "q" } } });
        let server =
            server(ResponseTemplate::new(status).set_body_json(body).insert_header("Retry-After", "120")).await;
        let c = Filmstills::builder().api_key("fs_test").base_url(server.uri()).max_retries(0).build().unwrap();
        let error = c.frame(SHOT).await.unwrap_err();
        let api = error.api().unwrap_or_else(|| panic!("{status} {code}: {error:?}"));
        assert_eq!((api.status, api.code.as_str(), api.kind()), (status, code, kind));
        assert_eq!(api.message, "Nope.");
        assert_eq!(api.details["field"], "q");
        assert_eq!(api.retry_after, Some(Duration::from_secs(120)));
        assert_eq!(error.to_string(), format!("{status} {code}: Nope."));
    }
}

#[tokio::test]
async fn an_answer_that_is_not_json() {
    let server = server(ResponseTemplate::new(200).set_body_string("<html>")).await;
    let error = client(&server).frame(SHOT).await.unwrap_err();
    assert_eq!(error.api().unwrap().code, "unexpected_response");
}

#[tokio::test]
async fn busy_is_repeated_after_the_wait_the_api_asks_for() {
    let server = MockServer::start().await;
    let busy = json!({ "error": { "code": "busy", "message": "Busy." } });
    Mock::given(path("/folders"))
        .respond_with(ResponseTemplate::new(503).set_body_json(busy).insert_header("Retry-After", "0.05"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ok(
            json!({ "id": 3, "name": "Neon", "count": 0, "url": "u", "created_at": null, "last_added_at": null }),
        ))
        .mount(&server)
        .await;
    // a POST too: busy means nothing was done
    assert_eq!(client(&server).create_folder("Neon").await.unwrap().id, 3);
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn gives_up() {
    // Asked to wait longer than allowed: the error at once.
    let limited = json!({ "error": { "code": "rate_limited", "message": "Slow down." } });
    let server =
        server(ResponseTemplate::new(429).set_body_json(limited.clone()).insert_header("Retry-After", "600")).await;
    let error = client(&server).frame(SHOT).await.unwrap_err();
    assert_eq!(error.api().unwrap().kind(), ErrorKind::RateLimit);
    assert_eq!(server.received_requests().await.unwrap().len(), 1);

    // Busy every time: three tries in all.
    let server = server_with(ResponseTemplate::new(429).set_body_json(limited).insert_header("Retry-After", "0")).await;
    assert!(client(&server).frame(SHOT).await.is_err());
    assert_eq!(server.received_requests().await.unwrap().len(), 3);

    // A POST that failed on our side is not repeated: it may have worked.
    let server = server_with(ResponseTemplate::new(502)).await;
    assert!(client(&server).create_folder("Neon").await.is_err());
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_broken_connection() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let c = Filmstills::builder()
        .api_key("fs_secret_key")
        .base_url(format!("http://{address}"))
        .max_retry_wait(Duration::from_millis(10))
        .build()
        .unwrap();
    let error = c.frame(SHOT).await.unwrap_err();
    assert!(matches!(error, Error::Connection(_)), "{error:?}");
    assert!(error.to_string().starts_with("Could not reach the filmstills API"), "{error}");
    assert!(!format!("{error:?}").contains("fs_secret_key"));
}

#[tokio::test]
async fn wait_for_clip() {
    let server = MockServer::start().await;
    let clip = |status: &str, url: Value| json!({ "clip": { "id": "clp_1", "frame_id": SHOT, "format": "mp4", "status": status, "start": 1.0, "end": 2.0, "duration": 1.0, "has_audio": true, "size": 10, "url": url, "expires_at": null, "error": null } });
    Mock::given(any()).respond_with(ok(clip("running", Value::Null))).up_to_n_times(2).mount(&server).await;
    Mock::given(any()).respond_with(ok(clip("done", json!("https://example.com/c.mp4")))).mount(&server).await;
    let c = client(&server);
    let done = c.wait_for_clip_with("clp_1", Duration::from_secs(5), Duration::from_millis(10)).await.unwrap();
    assert_eq!(done.url.as_deref(), Some("https://example.com/c.mp4"));
    assert_eq!(server.received_requests().await.unwrap().len(), 3);

    let server = server_with(ok(clip("running", Value::Null))).await;
    let error = client(&server)
        .wait_for_clip_with("clp_1", Duration::from_millis(30), Duration::from_millis(10))
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Clip(_)));

    let mut failed = clip("failed", Value::Null);
    failed["clip"]["error"] = json!("No video.");
    let server = server_with(ok(failed)).await;
    let error = client(&server).wait_for_clip("clp_1").await.unwrap_err();
    assert_eq!(error.to_string(), "No video.");
}

#[tokio::test]
async fn download() {
    let server = MockServer::start().await;
    Mock::given(path("/f.webp"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![1, 2, 3]))
        .mount(&server)
        .await;
    Mock::given(path("/gone.webp")).respond_with(ResponseTemplate::new(403)).mount(&server).await;
    let c = client(&server);
    assert_eq!(c.download(&format!("{}/f.webp", server.uri())).await.unwrap(), vec![1, 2, 3]);
    let request = &server.received_requests().await.unwrap()[0];
    assert!(!request.headers.contains_key("authorization"), "the key went to a file host");
    assert!(request.headers["user-agent"].to_str().unwrap().starts_with("filmstills-rust/"));
    let error = c.download(&format!("{}/gone.webp", server.uri())).await.unwrap_err();
    assert_eq!(error.api().unwrap().kind(), ErrorKind::PermissionDenied);
}

#[tokio::test]
async fn a_refused_download_is_repeated() {
    let busy = json!({ "error": { "code": "too_many_at_once", "message": "Up to 3 parallel downloads." } });
    let refused = ResponseTemplate::new(429).set_body_json(busy);
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(refused.clone().insert_header("Retry-After", "0.05"))
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(any()).respond_with(ResponseTemplate::new(200).set_body_bytes(vec![1, 2, 3])).mount(&server).await;
    let link = |server: &MockServer| format!("{}/d/1.webp?signature=x", server.uri());
    assert_eq!(client(&server).download(&link(&server)).await.unwrap(), vec![1, 2, 3]);
    assert_eq!(server.received_requests().await.unwrap().len(), 3);

    // Refused every time: three tries in all, and the error says why.
    let server = server_with(refused.insert_header("Retry-After", "0")).await;
    let error = client(&server).download(&link(&server)).await.unwrap_err();
    assert_eq!(error.api().unwrap().code, "too_many_at_once");
    assert_eq!(server.received_requests().await.unwrap().len(), 3);

    // An expired link will not get better.
    let server = server_with(ResponseTemplate::new(403)).await;
    assert!(client(&server).download(&link(&server)).await.is_err());
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn the_api_key() {
    // The only test that touches the environment.
    std::env::remove_var("FILMSTILLS_API_KEY");
    let error = Filmstills::new().unwrap_err();
    assert!(matches!(error, Error::Configuration(_)));
    assert!(error.to_string().contains("FILMSTILLS_API_KEY"));
    assert!(matches!(Filmstills::with_api_key("   "), Err(Error::Configuration(_))));

    let server = server(ok(json!({ "data": [] }))).await;
    std::env::set_var("FILMSTILLS_API_KEY", " fs_env\n");
    Filmstills::builder().base_url(server.uri()).build().unwrap().folders().await.unwrap();
    std::env::remove_var("FILMSTILLS_API_KEY");
    Filmstills::builder().api_key("  fs_spaces ").base_url(server.uri()).build().unwrap().folders().await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].headers["authorization"], "Bearer fs_env");
    assert_eq!(requests[1].headers["authorization"], "Bearer fs_spaces");

    for bad in ["fs_one\ntwo", "fs_ключ"] {
        let error = Filmstills::with_api_key(bad).unwrap_err();
        assert!(matches!(error, Error::Configuration(_)));
        assert!(!format!("{error:?}").contains("fs_"), "the key is shown: {error:?}");
    }
    assert!(!format!("{:?}", Filmstills::with_api_key("fs_secret").unwrap()).contains("fs_secret"));
}
