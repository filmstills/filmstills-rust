//! `src/types.rs` is generated from `openapi.json` here.
//!
//! `cargo test --test openapi` fails when the file is out of date;
//! `FILMSTILLS_GENERATE=1 cargo test --test openapi` rewrites it.

use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fmt::Write;

const OUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/types.rs");

fn spec() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn pascal(name: &str) -> String {
    name.split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map(|c| c.to_ascii_uppercase().to_string() + chars.as_str()).unwrap_or_default()
        })
        .collect()
}

fn field_name(name: &str) -> String {
    const KEYWORDS: &[&str] =
        &["box", "type", "match", "move", "ref", "self", "use", "where", "loop", "fn", "mod", "impl"];
    if KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_string()
    }
}

/// The text of a doc comment: brackets would be read as links.
fn doc(text: Option<&str>, pad: &str) -> String {
    let Some(text) = text.filter(|text| !text.is_empty()) else { return String::new() };
    let text = text.replace('[', "\\[").replace(']', "\\]").replace('<', "\\<").replace('>', "\\>");
    format!("{pad}/// {text}\n")
}

fn values(schema: &Value) -> Option<String> {
    let list = schema["enum"].as_array()?;
    let names: Vec<String> = list
        .iter()
        .filter(|v| !v.is_null())
        .map(|v| match v {
            Value::String(s) => format!("`{s}`"),
            other => format!("`{other}`"),
        })
        .collect();
    Some(names.join(", "))
}

struct Gen {
    out: String,
    names: BTreeSet<String>,
}

impl Gen {
    /// The Rust type of a schema and whether it may be null.
    fn kind(&mut self, schema: &Value, owner: &str, field: &str) -> (String, bool) {
        if let Some(reference) = schema["$ref"].as_str() {
            return (reference.rsplit('/').next().unwrap().to_string(), false);
        }
        if let Some(any) = schema["anyOf"].as_array() {
            let null = any.iter().any(|item| item["type"] == "null");
            let rest: Vec<&Value> = any.iter().filter(|item| item["type"] != "null").collect();
            assert_eq!(rest.len(), 1, "{owner}.{field}: anyOf of several types");
            let (kind, inner) = self.kind(rest[0], owner, field);
            return (kind, null || inner);
        }
        let kinds: Vec<&str> = match &schema["type"] {
            Value::String(kind) => vec![kind.as_str()],
            Value::Array(list) => list.iter().map(|v| v.as_str().unwrap()).collect(),
            other => panic!("{owner}.{field}: no type in {other}"),
        };
        let null = kinds.contains(&"null");
        let rest: Vec<&str> = kinds.into_iter().filter(|kind| *kind != "null").collect();
        assert_eq!(rest.len(), 1, "{owner}.{field}: several types");
        let kind = match rest[0] {
            "string" => "String".to_string(),
            "integer" => "i64".to_string(),
            "number" => "f64".to_string(),
            "boolean" => "bool".to_string(),
            "array" => {
                let item = field.strip_suffix('s').unwrap_or(field);
                let (inner, _) = self.kind(&schema["items"], owner, item);
                format!("Vec<{inner}>")
            }
            "object" if schema.get("properties").is_some() => {
                let name = format!("{owner}{}", pascal(field));
                self.answer(&name, schema);
                name
            }
            "object" => "serde_json::Map<String, serde_json::Value>".to_string(),
            other => panic!("{owner}.{field}: type {other}"),
        };
        (kind, null)
    }

    /// A struct of an answer of the API.
    fn answer(&mut self, name: &str, schema: &Value) {
        assert!(self.names.insert(name.to_string()), "two types named {name}");
        let required: BTreeSet<&str> =
            schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let mut fields = String::new();
        for (field, value) in schema["properties"].as_object().unwrap() {
            let (kind, null) = self.kind(value, name, field);
            let mut text = value["description"].as_str().unwrap_or("").to_string();
            if value["type"] == "string" || value["type"] == serde_json::json!(["string", "null"]) {
                if let Some(list) = values(value) {
                    text = format!("{text} Known values: {list}; others may come.").trim().to_string();
                }
            }
            if let Some(list) = values(&value["items"]) {
                text = format!("{text} Known values: {list}; others may come.").trim().to_string();
            }
            fields += &doc(Some(&text), "    ");
            if !required.contains(field.as_str()) {
                fields += "    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n";
            }
            let kind = if null || !required.contains(field.as_str()) { format!("Option<{kind}>") } else { kind };
            let _ = writeln!(fields, "    pub {}: {kind},", field_name(field));
        }
        let fallback =
            format!("`{name}` in answers of the API: see the [API reference](https://filmstills.io/docs/api).");
        self.out += &doc(schema["description"].as_str(), "");
        if schema["description"].as_str().unwrap_or("").is_empty() {
            let _ = writeln!(self.out, "/// {fallback}");
        }
        let _ = write!(
            self.out,
            "#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\n#[non_exhaustive]\npub struct {name} {{\n{fields}}}\n\n"
        );
    }

    /// Options of a method: query parameters or body fields, set with methods of the same name.
    fn options(&mut self, name: &str, method: &str, fields: Vec<(String, Value, Option<String>)>) {
        assert!(self.names.insert(name.to_string()), "two types named {name}");
        let mut body = String::new();
        let mut setters = String::new();
        for (field, schema, text) in fields {
            let (kind, setter) = match schema["type"].as_str().unwrap() {
                "string" => ("String", "value: impl Into<String>"),
                "integer" => ("i64", "value: i64"),
                "number" => ("f64", "value: f64"),
                "boolean" => ("bool", "value: bool"),
                other => panic!("{name}.{field}: type {other}"),
            };
            let mut text = text.unwrap_or_default();
            if let Some(list) = values(&schema) {
                text = format!("{text} One of: {list}.").trim().to_string();
            }
            body += &doc(Some(&text), "    ");
            body += "    #[serde(skip_serializing_if = \"Option::is_none\")]\n";
            let _ = writeln!(body, "    pub {}: Option<{kind}>,", field_name(&field));
            setters += &doc(Some(&text), "    ");
            let into = if kind == "String" { "value.into()" } else { "value" };
            let _ = write!(
                setters,
                "    pub fn {field}(mut self, {setter}) -> Self {{\n        self.{} = Some({into});\n        self\n    }}\n\n",
                field_name(&field)
            );
        }
        let example = if name == "FrameOptions" { ".names(true)" } else { ".limit(10)" };
        let _ = write!(
            self.out,
            "/// Options of [`Filmstills::{method}`](crate::Filmstills::{method}): `{name}::new(){example}`.\n\
             #[derive(Debug, Clone, Default, PartialEq, Serialize)]\n#[non_exhaustive]\npub struct {name} {{\n{body}}}\n\n\
             impl {name} {{\n    /// No options: what the API does by default.\n    pub fn new() -> Self {{\n        Self::default()\n    }}\n\n{}}}\n\n",
            setters.trim_end().to_string() + "\n"
        );
    }
}

fn query(spec: &Value, path: &str, skip: &[&str]) -> Vec<(String, Value, Option<String>)> {
    spec["paths"][path]["get"]["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["in"] == "query" && !skip.contains(&p["name"].as_str().unwrap()))
        .map(|p| {
            (p["name"].as_str().unwrap().to_string(), p["schema"].clone(), p["description"].as_str().map(String::from))
        })
        .collect()
}

fn body(spec: &Value, path: &str, method: &str, skip: &[&str]) -> Vec<(String, Value, Option<String>)> {
    let properties: &Map<String, Value> = spec["paths"][path][method]["requestBody"]["content"]["application/json"]
        ["schema"]["properties"]
        .as_object()
        .unwrap();
    properties
        .iter()
        .filter(|(name, _)| !skip.contains(&name.as_str()))
        .map(|(name, schema)| (name.clone(), schema.clone(), schema["description"].as_str().map(String::from)))
        .collect()
}

fn generate() -> String {
    let spec = spec();
    let mut gen = Gen { out: String::new(), names: BTreeSet::new() };
    gen.out += "// Types of the filmstills API. Generated from openapi.json by tests/openapi.rs: do not edit.\n\n";
    gen.out += "// Fields without a description in openapi.json have no doc here either.\n#![allow(missing_docs)]\n\nuse serde::{Deserialize, Serialize};\n\n";
    let _ = write!(
        gen.out,
        "/// The version of the API this client was made for.\npub const API_VERSION: &str = {};\n\n",
        spec["info"]["version"]
    );
    gen.options("SearchOptions", "search", query(&spec, "/search", &["q"]));
    gen.options("ImageSearchOptions", "search_by_image", body(&spec, "/search/image", "post", &["url"]));
    gen.options("LinesOptions", "lines", query(&spec, "/lines", &["q"]));
    gen.options("SimilarOptions", "similar", query(&spec, "/frames/{id}/similar", &[]));
    gen.options("FrameOptions", "frame_with", query(&spec, "/frames/{id}", &[]));
    gen.options("ClipOptions", "order_clip", body(&spec, "/frames/{id}/clips", "post", &[]));
    gen.options("FilmsOptions", "films", query(&spec, "/films", &[]));
    gen.options("FilmFramesOptions", "film_frames", query(&spec, "/films/{slug}/frames", &[]));
    gen.options("SavedOptions", "saved", query(&spec, "/saved", &[]));
    for (name, schema) in spec["components"]["schemas"].as_object().unwrap() {
        if name != "Error" {
            gen.answer(name, schema);
        }
    }
    gen.out.trim_end().to_string() + "\n"
}

#[test]
fn types_are_up_to_date() {
    let text = generate();
    let old = std::fs::read_to_string(OUT).unwrap_or_default();
    if old == text {
        return;
    }
    if std::env::var_os("FILMSTILLS_GENERATE").is_some() {
        std::fs::write(OUT, text).unwrap();
        println!("wrote src/types.rs");
    } else {
        panic!("src/types.rs is out of date: run FILMSTILLS_GENERATE=1 cargo test --test openapi");
    }
}
