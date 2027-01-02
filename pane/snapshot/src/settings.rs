//! The settings made by hand and when to look at each again
//! ([`pane_model::settings`]). `evals_model` owns both files' formats, so
//! pane and `evals human-checks due` read them the same way.

use std::path::Path;

use evals_model::ResultStatus;
use evals_model::{
    Setting as Entry, SettingCheck, human_issue_file_name, latest_check, parse_settings,
};
use pane_model::settings::{ANSWERS, Answer, SOURCE, Setting};

use crate::repo::read_if_exists;

/// Every setting without an open human task of its own. A checkout without
/// the manifest (a test fixture) has none; a bad line in either file fails
/// the snapshot, so a check never goes missing quietly.
pub fn all(root: &Path) -> Result<Vec<Setting>, String> {
    let Some(text) = read_if_exists(&root.join(SOURCE))? else {
        return Ok(Vec::new());
    };
    let entries = parse_settings(&text).map_err(|errors| {
        let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
        format!("{SOURCE}: {}", errors.join("; "))
    })?;
    let answers = answers(&read_if_exists(&root.join(ANSWERS))?.unwrap_or_default())?;
    let asked = |id: &str| {
        let task = Path::new("issues/human").join(human_issue_file_name(id));
        root.join(task).is_file()
    };
    let open = entries.into_iter().filter(|e| !asked(&e.id));
    Ok(open.map(|e| setting(e, &answers)).collect())
}

fn answers(text: &str) -> Result<Vec<SettingCheck>, String> {
    let lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty());
    lines
        .map(|(i, l)| serde_json::from_str(l).map_err(|e| format!("{ANSWERS}:{}: {e}", i + 1)))
        .collect()
}

fn setting(entry: Entry, answers: &[SettingCheck]) -> Setting {
    let every = entry.interval();
    let last = latest_check(&entry.id, answers);
    let is_ok = |answer: &SettingCheck| answer.status != ResultStatus::Fail;
    Setting {
        due: last
            .filter(|a| is_ok(a))
            .map(|a| (a.at + every).format("%Y-%m-%d").to_string()),
        last: last.map(|a| Answer {
            on: a.at.format("%Y-%m-%d").to_string(),
            ok: is_ok(a),
            note: a.note.clone(),
        }),
        every_days: u32::try_from(every.num_days()).unwrap_or(u32::MAX),
        id: entry.id,
        vendor: entry.vendor,
        place: entry.location,
        expect: entry.expect,
        why: entry.why,
    }
}
