//! A page for each team's rooting guide other than the Bears', whose guide
//! is the front page: `teams/DET.html`, served at `/teams/DET`. Each is the
//! bundled `index.html`, so the same app runs on it, with the team's guide
//! prerendered in the team's colors and its own title, description and
//! canonical address. So a shared link shows its own team before the app
//! runs, with JavaScript off and in a link preview (WEB-201, WEB-306).

use std::path::Path;

use anyhow::Context;
use bear_down_core::names::{ALL, name, nickname};
use bear_down_core::nav::team_path;
use bear_down_core::{BEARS, cries};

use crate::page::fill;
use crate::places::set_head;
use crate::prerender::escape;
use crate::rooting::Guide;

/// The app's own theme on `index.html`'s `<html>`, which a team's colors are
/// a variant of.
const THEME: &str = "data-ds-default=\"bears\"";

/// What a search result or a shared link says about `team`'s page.
fn description(team: &str) -> String {
    format!(
        "Which NFL games {} fans should root for this week: each game ranked by how much it helps their Super Bowl and playoff odds.",
        nickname(team)
    )
}

/// `index`, the filled `index.html`, made into the page of `guide`'s team.
/// The tab's title is the app's, the team's rallying cry; a shared link's
/// names the team, since a cry alone may not.
pub fn page(index: &str, guide: &Guide) -> anyhow::Result<String> {
    let team = &guide.team;
    let html = fill(index, guide)?;
    let html = set_head(
        &html,
        &team_path(team),
        &escape(&cries::title(team)),
        &escape(&format!(
            "{}: which NFL games to root for this week",
            name(team)
        )),
        &escape(&description(team)),
    );
    anyhow::ensure!(html.contains(THEME), "the index's <html> has no {THEME}");
    let variant = team.to_ascii_lowercase();
    Ok(html.replacen(THEME, &format!("{THEME} data-variant=\"{variant}\""), 1))
}

/// Writes every other team's page into `dir/teams`, from the filled `index`
/// and the guide beside it (`teams/DET.json`), and answers with the teams
/// that have one. A site without other teams' guides (`--teams-dir`) gets no
/// pages; one with some missing is an error, since the site links them all.
pub fn write(dir: &Path, index: &str) -> anyhow::Result<Vec<&'static str>> {
    let dir = dir.join("teams");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let teams: Vec<&'static str> = ALL.into_iter().filter(|team| *team != BEARS).collect();
    for team in &teams {
        let path = dir.join(format!("{team}.json"));
        let json = std::fs::read_to_string(&path)
            .with_context(|| format!("couldn't read {}", path.display()))?;
        let guide: Guide = serde_json::from_str(&json)
            .with_context(|| format!("{} isn't a guide", path.display()))?;
        anyhow::ensure!(
            guide.team == *team,
            "{} is the {} guide",
            path.display(),
            guide.team
        );
        let path = path.with_extension("html");
        std::fs::write(&path, page(index, &guide)?)
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    Ok(teams)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const INDEX: &str = include_str!("../../web/index.html");

    /// The sample guide as `team`'s.
    fn guide(team: &str) -> anyhow::Result<Guide> {
        let mut guide: Guide = serde_json::from_str(include_str!("../../web/public/rooting.json"))?;
        guide.team = team.to_string();
        guide.banner = None;
        Ok(guide)
    }

    /// Writes every other team's guide into `site/teams`, as `--teams-dir`
    /// does, each the sample's.
    pub fn write_guides(site: &Path) -> anyhow::Result<()> {
        std::fs::create_dir_all(site.join("teams"))?;
        for team in ALL.into_iter().filter(|team| *team != BEARS) {
            let json = serde_json::to_string(&guide(team)?)?;
            std::fs::write(site.join(format!("teams/{team}.json")), json)?;
        }
        Ok(())
    }

    #[test]
    fn a_teams_page_is_its_own_before_the_app_runs() -> anyhow::Result<()> {
        let html = page(INDEX, &guide("DET")?)?;
        let (head, body) = html.split_once("</head>").context("no head")?;
        for tag in [
            "<html lang=\"en-US\" data-theme=\"bears\" data-ds-default=\"bears\" data-variant=\"det\">",
            "<title>Restore the Roar: which NFL games to root for this week</title>",
            "<link rel=\"canonical\" href=\"https://bear-down.jimhillr.com/teams/DET\">",
            "<meta property=\"og:url\" content=\"https://bear-down.jimhillr.com/teams/DET\">",
            "<meta property=\"og:title\" content=\"Detroit Lions: which NFL games to root for this week\">",
        ] {
            assert_eq!(head.matches(tag).count(), 1, "{tag}");
        }
        assert_eq!(head.matches("Which NFL games Lions fans").count(), 2);
        assert!(body.contains("brand-wordmark\">Restore the Roar</span>"));
        assert!(body.contains("<h2>Detroit Lions <span"));
        assert!(body.contains("<option value=\"DET\" selected>"));
        assert!(body.contains("<a href=\"/teams/DET\" aria-current=\"page\">Picks</a>"));
        assert!(body.contains("<a href=\"/schedule?team=DET\">Schedule</a>"));
        assert!(!body.contains("Chicago Bears <span"));
        Ok(())
    }

    /// `web/tests/prerender.spec.ts` serves the Lions' page from the dev
    /// server's index with this in it, so it checks the app against what
    /// the deploy writes.
    #[test]
    fn the_committed_fixture_is_the_lions_page() -> anyhow::Result<()> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../web/tests/fixtures/prerender/teams-DET.html");
        let html = crate::prerender::render(&guide("DET")?);
        if std::env::var_os("BEAR_DOWN_BLESS").is_some() {
            std::fs::write(&path, &html)?;
        }
        assert!(
            crate::prerender::same_page(&std::fs::read_to_string(&path).unwrap_or_default(), &html),
            "{} is out of step with the CLI: run `BEAR_DOWN_BLESS=1 cargo test -p bear_down_cli team_pages` from bear_down/",
            path.display()
        );
        Ok(())
    }

    #[test]
    fn every_description_fits_a_search_result() {
        // 70 to 160 characters (WEB-101).
        for team in ALL {
            let length = description(team).chars().count();
            assert!((70..=160).contains(&length), "{team}: {length}");
        }
    }

    #[test]
    fn writes_a_page_for_every_team_or_says_which_guide_is_missing() -> anyhow::Result<()> {
        let site = std::env::temp_dir().join(format!("bear-down-teams-{}", std::process::id()));
        std::fs::create_dir_all(&site)?;
        assert!(write(&site, INDEX)?.is_empty());
        write_guides(&site)?;
        let teams = write(&site, INDEX)?;
        assert_eq!(teams.len(), 31);
        assert!(!teams.contains(&BEARS));
        for team in teams {
            assert!(site.join(format!("teams/{team}.html")).is_file(), "{team}");
        }
        std::fs::remove_file(site.join("teams/KC.json"))?;
        let error = write(&site, INDEX).err().context("KC.json is missing")?;
        assert!(error.to_string().contains("KC.json"), "{error}");
        std::fs::remove_dir_all(&site)?;
        Ok(())
    }
}
