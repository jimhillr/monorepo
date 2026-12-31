//! Stands in for `TVmaze` and Wikidata with the answers recorded in
//! `../catalog/tests/data/`: for `cargo test`, for the end-to-end test and
//! for the web app's browser test (`examples/sources.rs`).

use serde_json::{Value, json};

/// The body the source at `url` sends, or `None` for "no such thing".
pub fn answer(url: &str) -> Option<String> {
    if let Some(show) = url.strip_prefix("https://api.tvmaze.com/shows/") {
        return match show.strip_suffix("/episodes?specials=1") {
            Some(show) => recorded(&format!("tvmaze-episodes-{show}")),
            None => recorded(&format!("tvmaze-show-{show}")),
        };
    }
    if url.starts_with("https://api.tvmaze.com/search/") {
        let asked = url.to_lowercase();
        let file = ["one-piece"]
            .into_iter()
            .find(|words| asked.contains(&words.replace('-', "%20")));
        return Some(
            file.and_then(|words| recorded(&format!("tvmaze-search-{words}")))
                .unwrap_or_else(|| "[]".into()),
        );
    }
    if url.contains("VALUES%20%3Ffilm") {
        return film(url);
    }
    if url.contains("VALUES%20%3Fseries") {
        return series(url);
    }
    let asked = url.to_lowercase();
    ["casino-royale", "zootopia"]
        .into_iter()
        .find(|words| asked.contains(&words.replace('-', "%20")))
        .and_then(|words| recorded(&format!("wikidata-search-{words}")))
        .or_else(|| Some(json!({ "results": { "bindings": [] } }).to_string()))
}

#[expect(clippy::disallowed_methods, reason = "reads the recorded answers")]
fn recorded(name: &str) -> Option<String> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../catalog/tests/data");
    std::fs::read_to_string(format!("{folder}/{name}.json")).ok()
}

/// The rows of the recorded series.
fn rows() -> Option<Vec<Value>> {
    let mut all: Value = serde_json::from_str(&recorded("wikidata-series")?).ok()?;
    serde_json::from_value(all["results"]["bindings"].take()).ok()
}

/// The names after the query's `wd:`, such as `Q151904`.
fn named(url: &str) -> Vec<&str> {
    let ends = |c: char| c == '%';
    url.split("wd%3A")
        .skip(1)
        .take_while(|rest| rest.starts_with('Q'))
        .filter_map(|rest| rest.split(ends).next())
        .collect()
}

fn name<'a>(row: &'a Value, field: &str) -> &'a str {
    let uri = row[field]["value"].as_str().unwrap_or_default();
    uri.rsplit('/').next().unwrap_or_default()
}

/// The recorded rows of the series asked for.
fn series(url: &str) -> Option<String> {
    let (_, values) = url.split_once("VALUES")?;
    let (values, _) = values.split_once("%7D")?;
    let asked = named(values);
    let mut rows = rows()?;
    rows.retain(|row| asked.contains(&name(row, "series")));
    Some(json!({ "results": { "bindings": rows } }).to_string())
}

/// One film as `film.rq` answers it, put together from the recorded series:
/// only Casino Royale was recorded by itself.
fn film(url: &str) -> Option<String> {
    let (_, values) = url.split_once("VALUES")?;
    let (values, _) = values.split_once("%7D")?;
    let film = *named(values).first()?;
    let mut rows = rows()?;
    rows.retain(|row| name(row, "film") == film);
    let series: Vec<&str> = rows.iter().map(|row| name(row, "series")).collect();
    let found: Vec<Value> = rows
        .first()
        .map(|row| {
            json!({
                "film": row["film"],
                "title": row["title"],
                "dates": row["dates"],
                "series": { "type": "literal", "value": series.join(" ") },
            })
        })
        .into_iter()
        .collect();
    Some(json!({ "results": { "bindings": found } }).to_string())
}
