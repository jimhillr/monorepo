//! Text, Markdown summary and third-party notices for a license audit.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::Audit;
use crate::policy::Owes;

pub fn text(audit: &Audit) -> String {
    let mut out = String::new();
    for f in &audit.findings {
        let level = if f.error { "error" } else { "warning" };
        let _ = writeln!(out, "{level}[{}] {}: {}", f.code, f.what, f.message);
    }
    if !audit.skipped.is_empty() {
        let _ = writeln!(
            out,
            "note: the licenses in {} Cargo lockfiles not checked (--offline), only that each is up to date; the All Licenses workflow checks them",
            audit.skipped.len()
        );
    }
    let _ = writeln!(
        out,
        "licenses: {} packages and assets checked, {} errors, {} warnings (standards/docs/licenses.md)",
        audit.entries.len(),
        audit.errors(),
        audit.findings.len() - audit.errors()
    );
    out
}

#[derive(Default)]
struct Row {
    packages: usize,
    shipped: usize,
    owes: BTreeMap<Owes, usize>,
    errors: usize,
    warnings: usize,
}

pub fn summary(audit: &Audit) -> String {
    let mut rows: BTreeMap<&str, Row> = BTreeMap::new();
    for e in &audit.entries {
        let row = rows.entry(&e.project).or_default();
        row.packages += 1;
        if e.shipped {
            row.shipped += 1;
            *row.owes.entry(e.owes).or_default() += 1;
        }
    }
    for f in &audit.findings {
        let row = rows.entry(&f.project).or_default();
        if f.error {
            row.errors += 1;
        } else {
            row.warnings += 1;
        }
    }
    let mut out = String::from("## License audit\n\n");
    let _ = writeln!(
        out,
        "{} packages and assets checked against `standards/licenses.toml`: **{} errors**, {} warnings.\n",
        audit.entries.len(),
        audit.errors(),
        audit.findings.len() - audit.errors()
    );
    out.push_str("| Project | Packages | Shipped | Owe a notice | Owe a NOTICE file | Owe source | Errors | Warnings |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for (project, r) in &rows {
        let n = |o: Owes| r.owes.get(&o).copied().unwrap_or(0);
        let _ = writeln!(
            out,
            "| {project} | {} | {} | {} | {} | {} | {} | {} |",
            r.packages,
            r.shipped,
            n(Owes::Notice) + n(Owes::NoticeFile) + n(Owes::Source),
            n(Owes::NoticeFile),
            n(Owes::Source),
            r.errors,
            r.warnings
        );
    }
    if !audit.findings.is_empty() {
        out.push_str("\n### Findings\n\n");
        for f in &audit.findings {
            let level = if f.error { "error" } else { "warning" };
            let _ = writeln!(out, "- {level} **{}** `{}`: {}", f.code, f.what, f.message);
        }
    }
    out
}

/// Markdown third-party notices for one project: every shipped package and
/// asset that owes something, grouped by license.
pub fn notices(audit: &Audit, project: &str) -> String {
    let mut by_license: BTreeMap<&str, BTreeMap<String, Owes>> = BTreeMap::new();
    for e in audit
        .entries
        .iter()
        .filter(|e| e.project == project && e.shipped && e.owes > Owes::Nothing)
    {
        let label = if e.version.is_empty() {
            e.name.clone()
        } else {
            format!("{} {} ({})", e.name, e.version, e.ecosystem)
        };
        by_license
            .entry(&e.license)
            .or_default()
            .insert(label, e.owes);
    }
    let mut out = format!("# Third-party notices: {project}\n\n");
    for (license, items) in by_license {
        let _ = writeln!(out, "## {license}\n");
        for (item, owes) in items {
            let _ = writeln!(out, "- {item}: owes {}", owes.label());
        }
        out.push('\n');
    }
    out
}
