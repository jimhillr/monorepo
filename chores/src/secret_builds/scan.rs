//! Find a build in shell text: a build tool run as a command, a `mise run`
//! of a task that isn't a deploy task, or a `wrangler deploy` that would
//! run wrangler.toml's `[build]` command.
//!
//! wrangler 4 has no flag to skip `[build]`: `wrangler deploy` always runs
//! it. So a deploy uploads with `-c .wrangler.deploy.toml`, a copy of
//! wrangler.toml written with [`STRIP_BUILD`], which leaves `[build]` out.

/// The sed program that copies wrangler.toml without its `[build]` table.
/// Text that runs `wrangler deploy` must contain it, and the deploy must
/// name the copy, `.wrangler.deploy.toml`.
pub const STRIP_BUILD: &str = r"/^\[build\]/,/^\[/{/^\[build\]/d;/^\[/!d;}";

/// The copy of wrangler.toml a deploy uploads with.
const DEPLOY_CONFIG: &str = ".wrangler.deploy.toml";

/// Commands that compile (and so run build scripts and proc macros).
const BUILD_TOOLS: &[&str] = &[
    "cargo",
    "worker-build",
    "dx",
    "perseus",
    "trunk",
    "wasm-pack",
    "rustc",
];

/// Split a line into words, treating shell punctuation as a break.
fn words(line: &str) -> Vec<&str> {
    line.split(|c: char| c.is_whitespace() || ";&|()`{}".contains(c))
        .map(|w| w.trim_matches(|c| c == '"' || c == '\'' || c == '$'))
        .filter(|w| !w.is_empty())
        .collect()
}

/// Whether a `mise run` target is a deploy task (allowed: deploy tasks are
/// checked themselves).
pub fn is_deploy_task(name: &str) -> bool {
    name == "deploy" || name.starts_with("deploy:")
}

/// The first build in one line of shell, if any. `strips` says whether the
/// text writes the deploy copy of wrangler.toml without `[build]`.
fn line_build(line: &str, strips: bool) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.starts_with('#') || trimmed.starts_with("echo ") {
        return None;
    }
    let w = words(trimmed);
    for (i, word) in w.iter().enumerate() {
        if BUILD_TOOLS.contains(word) && w.get(i + 1).is_some() {
            return Some(trimmed.to_string());
        }
        if *word == "mise" && w.get(i + 1) == Some(&"run") {
            match w.get(i + 2) {
                Some(task) if is_deploy_task(task) => {}
                _ => return Some(trimmed.to_string()),
            }
        }
        if *word == "wrangler"
            && w.get(i + 1) == Some(&"deploy")
            && !(strips && w.contains(&DEPLOY_CONFIG))
        {
            return Some(trimmed.to_string());
        }
    }
    None
}

/// Shell text with every quoted string replaced by `Q`, so a message such
/// as an `echo` saying "run mise run release first" isn't read as a command. A
/// build inside `sh -c "..."` is missed the same way.
fn unquote(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
                out.push(' ');
            }
            '\'' => {
                chars.by_ref().find(|&n| n == '\'');
                out.push('Q');
            }
            '"' => {
                while let Some(n) = chars.next() {
                    match n {
                        '\\' => {
                            chars.next();
                        }
                        '"' => break,
                        _ => {}
                    }
                }
                out.push('Q');
            }
            _ => out.push(c),
        }
    }
    out
}

/// The first build in a block of shell, if any. A line ending in `\`
/// continues onto the next.
pub fn find_build(text: &str) -> Option<String> {
    // Drop comment lines (an apostrophe in one would open a quote), join
    // continued lines (a trailing `\` is not an escape), then unquote.
    let code: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect();
    let strips = text.contains(STRIP_BUILD);
    let text = unquote(&code.join("\n").replace("\\\n", " "));
    text.lines().find_map(|l| line_build(l, strips))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_builds() {
        assert!(find_build("cargo build --release").is_some());
        assert!(find_build("x=1 && cargo run -p a -- b").is_some());
        assert!(find_build("(cd web && dx bundle)").is_some());
        assert!(find_build("worker-build --release").is_some());
        assert!(find_build("mise run release").is_some());
        assert!(find_build("mise run //:audit").is_some());
        assert!(find_build("wrangler deploy -c x.toml").is_some());
        assert!(find_build("wrangler deploy \\\n  --var A:b").is_some());
    }

    #[test]
    fn allows_uploads_and_deploy_tasks() {
        let copy = format!("sed '{STRIP_BUILD}' wrangler.toml > .wrangler.deploy.toml\n");
        assert!(
            find_build(&format!(
                "{copy}wrangler deploy -c .wrangler.deploy.toml --var A:b"
            ))
            .is_none()
        );
        assert!(
            find_build(&format!(
                "{copy}wrangler \\\n  deploy -c .wrangler.deploy.toml"
            ))
            .is_none()
        );
        // The copy alone isn't enough: the deploy has to use it.
        assert!(find_build(&format!("{copy}wrangler deploy --var A:b")).is_some());
        // Nor is naming it without writing it without [build].
        assert!(find_build("wrangler deploy -c .wrangler.deploy.toml").is_some());
        assert!(find_build("wrangler pages deploy").is_none());
        assert!(find_build("mise run deploy:secret-types").is_none());
        assert!(find_build("mise run deploy 2>&1 | tee log").is_none());
        assert!(find_build("\"$cli\" stats --site x").is_none());
        assert!(find_build("# cargo build in a comment").is_none());
        assert!(find_build("echo 'run cargo build first'").is_none());
        assert!(find_build("bash free-tiers.sh worker").is_none());
        assert!(
            find_build("[ -f x ] || { echo \"run \\`mise run release\\` first\"; exit 1; }")
                .is_none()
        );
        assert!(find_build("test -f x || { echo 'run mise run release'; exit 1; }").is_none());
        assert!(find_build("# the Worker's bundle\ncargo build").is_some());
    }
}
