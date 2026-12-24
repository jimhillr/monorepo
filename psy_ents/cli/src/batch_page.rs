//! The one page Jim works from, `batch.html`: a single file he opens in a
//! browser, with every item's pictures and prompt inside it and a button to
//! save or copy each. It never asks him for a command: he hands the
//! pictures back in the project thread and an agent does the rest.

use std::collections::BTreeMap;

use anyhow::Result;
use serde::Serialize;

use crate::batch::{BatchFile, title_name};
use crate::person_seat::UPLOAD;
use crate::seat::Flow;

const TEMPLATE: &str = include_str!("batch_page.html");

#[derive(Serialize)]
struct Shown<'a> {
    heading: String,
    steps: Vec<String>,
    items: Vec<ShownItem<'a>>,
    /// Each different picture once, as a `data:` address.
    pictures: &'a BTreeMap<String, String>,
}

#[derive(Serialize)]
struct ShownItem<'a> {
    id: &'a str,
    title: String,
    prompt: &'a str,
    pictures: Vec<ShownPicture>,
}

#[derive(Serialize)]
struct ShownPicture {
    key: String,
    label: String,
    /// The name it is saved under, so an item's pictures sort together and
    /// in the order they are uploaded.
    file: String,
}

/// What a reference is kept under on the page: the character on it, since
/// every item shares the same sheets (`ref-2-miss-willow.png` gives
/// `miss-willow`).
#[must_use]
pub fn reference_key(file: &str) -> String {
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    stem.strip_prefix("ref-")
        .and_then(|s| s.split_once('-'))
        .map_or(stem, |(_, name)| name)
        .to_owned()
}

fn steps(batch: &BatchFile) -> Vec<String> {
    let app = batch.app.title();
    let back = if batch.flow == Flow::Cast {
        "Keep the names the pictures come with. If a name doesn't say which character it is, say so in your message."
    } else {
        "Names and order don't matter."
    };
    vec![
        format!(
            "In {app}, choose images, the wide shape (16:9) and 2 or more pictures per prompt."
        ),
        "For each item below: save its pictures, upload them to a new prompt in the order they are numbered, copy the prompt, paste it unchanged and generate.".to_owned(),
        "Download the ones you like, at the largest size offered. If it refuses one, note which and go on.".to_owned(),
        format!("Attach them in the project thread, as many at a time as you like. {back} There is nothing to run: Claude sorts, checks and answers there."),
    ]
}

/// The page for `batch`. `pictures` holds each picture's `data:` address:
/// an upload under its item's id, a reference under [`reference_key`].
///
/// # Errors
///
/// When the batch can't be written as JSON.
pub fn page(batch: &BatchFile, pictures: &BTreeMap<String, String>) -> Result<String> {
    let round = if batch.round > 1 {
        format!(", round {}", batch.round)
    } else {
        String::new()
    };
    let items = batch
        .items
        .iter()
        .map(|item| {
            let upload = item
                .upload
                .then(|| (item.id.clone(), UPLOAD.trim_end_matches(".png").to_owned()));
            let references = item.references.iter().map(|r| {
                let key = reference_key(r);
                (key.clone(), key)
            });
            ShownItem {
                id: &item.id,
                title: format!("{}. {}", item.order, title_name(&item.id)),
                prompt: &item.prompt,
                pictures: upload
                    .into_iter()
                    .chain(references)
                    .enumerate()
                    .map(|(k, (key, name))| ShownPicture {
                        label: if key == item.id {
                            format!("{}. The drawing", k + 1)
                        } else {
                            format!("{}. {}", k + 1, title_name(&name))
                        },
                        key,
                        file: format!("{}-{}-{name}.jpg", item.folder, k + 1),
                    })
                    .collect(),
            }
        })
        .collect();
    let shown = Shown {
        heading: format!(
            "{}: {} batch, {}{round}",
            batch.title, batch.flow, batch.date
        ),
        steps: steps(batch),
        items,
        pictures,
    };
    // Inside a script element only `<` could end it early.
    let json = serde_json::to_string(&shown)?.replace('<', "\\u003c");
    Ok(TEMPLATE.replace("{{BATCH}}", &json))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::batch::BatchItem;
    use crate::person_seat::App;
    use crate::seat::Shape;

    fn batch(flow: Flow) -> BatchFile {
        BatchFile {
            book: "01-go-climbing".into(),
            title: "Go Climbing".into(),
            date: "2026-12-23".into(),
            flow,
            app: App::Flow,
            shape: Shape {
                width: 3570,
                height: 1530,
            },
            round: 2,
            items: vec![BatchItem {
                order: 1,
                id: "spread-02".into(),
                folder: "01-spread-02".into(),
                upload: true,
                references: vec!["ref-1-miss-willow.png".into()],
                prompt: "Repaint </script> A.".into(),
                eggs: false,
                part: None,
            }],
        }
    }

    #[test]
    fn the_page_holds_every_picture_and_prompt_and_no_command() -> Result<()> {
        let pictures = BTreeMap::from([
            (
                "spread-02".to_owned(),
                "data:image/jpeg;base64,AA==".to_owned(),
            ),
            (
                "miss-willow".to_owned(),
                "data:image/jpeg;base64,BB==".to_owned(),
            ),
        ]);
        let html = page(&batch(Flow::Whole), &pictures)?;
        assert!(html.contains("Go Climbing: whole batch, 2026-12-23, round 2"));
        assert!(html.contains("Flow (Nano Banana)"));
        assert!(html.contains("Names and order don't matter."));
        assert!(html.contains("01-spread-02-1-upload.jpg"));
        assert!(html.contains("01-spread-02-2-miss-willow.jpg"));
        assert!(html.contains("1. The drawing") && html.contains("2. Miss Willow"));
        assert!(html.contains("base64,BB=="));
        assert!(
            html.contains("Repaint \\u003c/script> A."),
            "a prompt can't end the script"
        );
        assert!(!html.contains("psy-ents art") && !html.contains("{{BATCH}}"));
        let cast = page(&batch(Flow::Cast), &pictures)?;
        assert!(cast.contains("which character it is"));
        Ok(())
    }

    #[test]
    fn a_reference_is_kept_under_its_character() {
        assert_eq!(reference_key("ref-2-miss-willow.png"), "miss-willow");
        assert_eq!(reference_key("pip.png"), "pip");
    }
}
