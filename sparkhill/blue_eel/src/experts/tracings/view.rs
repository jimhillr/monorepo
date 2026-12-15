//! The Tracings page: the upload form, what became of each file, and the
//! list. [`TracingsList`] and [`Results`] only render what they are given,
//! so the SSR tests check them natively.

use dioxus::prelude::*;

use super::wire::{
    File, FileResult, MAX_FILE_BYTES, MAX_FILES, Outcome, PATH, State, Tracing, TracingsPage,
    Upload,
};
use crate::experts::feedback::{date, version_label};
use crate::experts::learners::client;

/// The page, for the expert with `token`.
#[component]
pub fn TracingsView(token: String) -> Element {
    let loader = token.clone();
    let mut page = use_signal(|| None::<Result<TracingsPage, String>>);
    use_future(move || {
        let token = loader.clone();
        async move {
            page.set(Some(
                client::call::<TracingsPage>(&crate::experts::api_url(PATH), &token, None).await,
            ));
        }
    });
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None::<String>);
    let mut results = use_signal(Vec::<FileResult>::new);
    let on_pick = move |event: FormEvent| {
        let token = token.clone();
        let picked = event.files();
        spawn(async move {
            busy.set(true);
            failed.set(None);
            let mut files = Vec::new();
            // A file past the limit isn't read or sent: the Worker would
            // refuse it anyway.
            let mut too_big = Vec::new();
            for file in picked.into_iter().take(MAX_FILES + 1) {
                let name = file.name();
                if usize::try_from(file.size()).unwrap_or(usize::MAX) > MAX_FILE_BYTES {
                    too_big.push(refused(name, TOO_BIG));
                } else {
                    let text = file.read_string().await.unwrap_or_default();
                    files.push(File { name, text });
                }
            }
            if files.is_empty() && !too_big.is_empty() {
                results.set(too_big);
            } else {
                match upload(&token, files).await {
                    Ok(after) => {
                        let mut all = after.results.clone();
                        all.extend(too_big);
                        results.set(all);
                        page.set(Some(Ok(after)));
                    }
                    Err(error) => failed.set(Some(error)),
                }
            }
            busy.set(false);
        });
    };
    rsx! {
        section { class: "tracings", "aria-labelledby": "tracings-title",
            h2 { id: "tracings-title", "Tracings" }
            UploadForm { busy: busy(), on_pick }
            if let Some(error) = failed() {
                p { class: "feedback-notice feedback-failed", role: "alert", "{error}" }
            }
            Results { results: results() }
            match page() {
                None => rsx! { p { class: "feedback-quiet", role: "status", "Loading the tracings…" } },
                Some(Err(error)) => rsx! { p { class: "feedback-notice feedback-failed", role: "alert", "{error}" } },
                Some(Ok(page)) => rsx! { TracingsList { tracings: page.tracings } },
            }
        }
    }
}

/// What a file past [`MAX_FILE_BYTES`] is told.
const TOO_BIG: &str = "It is bigger than a tracing file can be (64 KB).";

/// `name`, refused for `why`.
fn refused(name: String, why: &str) -> FileResult {
    FileResult {
        name,
        outcome: Outcome::Refused,
        why: Some(why.to_owned()),
    }
}

/// `POST` `files` and get the page after them, or the sentence saying why
/// not.
async fn upload(token: &str, files: Vec<File>) -> Result<TracingsPage, String> {
    if files.is_empty() {
        return Err("Pick at least one tracing file.".to_owned());
    }
    if files.len() > MAX_FILES {
        return Err("Upload at most 20 files at a time.".to_owned());
    }
    let body = serde_json::to_string(&Upload { files })
        .map_err(|_| "Those files couldn't be read.".to_owned())?;
    client::call::<TracingsPage>(&crate::experts::api_url(PATH), token, Some(body)).await
}

/// What the expert is told before picking files, and the picker.
#[component]
pub fn UploadForm(busy: bool, on_pick: EventHandler<FormEvent>) -> Element {
    rsx! {
        div { class: "tracings-upload",
            p {
                "Upload tracings you saved in Blue Eel with "
                strong { "Save this tracing" }
                " (Settings, Check: compare). Each is labeled right or wrong, and the tracing scorecard uses them to see how often each check agrees with you."
            }
            p { class: "tracings-rule",
                strong { "Adults' tracings only, with no names." }
                " Upload your own tracings, or ones another adult agreed to share, never a child's. A file holding anything beyond the tracing, such as a name, is refused."
            }
            label { class: "manage-button tracings-pick",
                if busy { "Uploading…" } else { "Choose tracing files" }
                input {
                    r#type: "file",
                    class: "tracings-input",
                    accept: ".json,application/json",
                    multiple: true,
                    disabled: busy,
                    onchange: move |event| on_pick.call(event),
                }
            }
            p { class: "feedback-quiet", "Up to 20 files at a time, 64 KB each." }
        }
    }
}

/// What became of each file of the last upload.
#[component]
pub fn Results(results: Vec<FileResult>) -> Element {
    if results.is_empty() {
        return rsx! {};
    }
    let saved = results
        .iter()
        .filter(|r| r.outcome == Outcome::Saved)
        .count();
    let (summary, class) = match saved {
        0 => (
            "Nothing was saved.".to_owned(),
            "feedback-notice feedback-failed",
        ),
        1 => (
            "1 tracing saved.".to_owned(),
            "feedback-notice feedback-done",
        ),
        n => (
            format!("{n} tracings saved."),
            "feedback-notice feedback-done",
        ),
    };
    rsx! {
        div { class, role: "status",
            p { "{summary}" }
            ul { class: "tracings-results",
                for (i, result) in results.into_iter().enumerate() {
                    li { key: "{i}", class: if result.outcome == Outcome::Refused { "tracings-refused" } else { "" },
                        "{result.name}: {outcome_words(&result)}"
                    }
                }
            }
        }
    }
}

/// One file's outcome, in words.
fn outcome_words(result: &FileResult) -> String {
    match result.outcome {
        Outcome::Saved => "saved".to_owned(),
        Outcome::AlreadyThere => "already uploaded, so nothing new was kept".to_owned(),
        Outcome::Refused => format!(
            "not saved. {}",
            result.why.as_deref().unwrap_or("It isn't a tracing file.")
        ),
    }
}

/// Every uploaded tracing, newest first.
#[component]
pub fn TracingsList(tracings: Vec<Tracing>) -> Element {
    if tracings.is_empty() {
        return rsx! { p { class: "feedback-quiet", "No tracings uploaded yet." } };
    }
    rsx! {
        div { class: "tracings-scroll",
        table { class: "tracings-table",
            caption { "Uploaded tracings, newest first" }
            thead {
                tr {
                    th { scope: "col", "Traced" }
                    th { scope: "col", "Label" }
                    th { scope: "col", "Letters" }
                    th { scope: "col", "Technique" }
                    th { scope: "col", "Uploaded" }
                    th { scope: "col", "In the repo" }
                }
            }
            tbody {
                for tracing in tracings {
                    tr { key: "{tracing.id}",
                        td { "{tracing.expression}" }
                        td { "{label_words(&tracing)}" }
                        td { "{letters_words(&tracing)}" }
                        td { "{tracing.technique}" }
                        td {
                            "{date::day(tracing.at)}"
                            if tracing.yours { " (yours)" }
                        }
                        td {
                            match tracing.state {
                                State::New => "Not yet",
                                State::TakenUp => "Yes",
                            }
                        }
                    }
                }
            }
        }
        }
    }
}

/// `Right`, or `Wrong: order`.
fn label_words(tracing: &Tracing) -> String {
    match (tracing.label.as_str(), tracing.reason.as_deref()) {
        ("right", _) => "Right".to_owned(),
        (_, Some(reason)) => format!("Wrong: {reason}"),
        (_, None) => "Wrong".to_owned(),
    }
}

/// The lettering version, `v2 (ideal)`, with `aligned` when it was.
fn letters_words(tracing: &Tracing) -> String {
    let version = version_label(&tracing.version);
    if tracing.aligned {
        format!("{version} aligned")
    } else {
        version
    }
}
