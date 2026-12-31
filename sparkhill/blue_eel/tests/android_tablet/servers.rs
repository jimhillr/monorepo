//! What a sign-in needs besides the tablet: a stand-in tenant that plays
//! Auth0 and Blue Eel's real API Worker, both on this computer. The app is
//! told where they are in the file Dioxus reads as an app that isn't a
//! release starts, and `adb` carries its requests here.

use super::Worked;
use super::built::said;
use super::tablet::Tablet;
use super::worker::{Worker, api};
use auth_sdk_token_check::test_identities::{Account, TestTenant};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Command;

/// Also in `src/learner_session.rs`: the API the app signs in for.
const AUDIENCE: &str = "https://jimhillr-blue-eel-manage.pages.dev/api";
/// Where Dioxus looks for what to tell the app.
const FOLDER: &str = "/data/local/tmp/dx";
/// An educator, who signs in on the tablet, and a guardian, who doesn't.
pub const TEACHER: &str = "teacher";
const PARENT: &str = "parent";

pub struct Servers {
    pub tenant: TestTenant,
    api: Worker,
    home: PathBuf,
}

impl Servers {
    /// Starts both, with a learner whose guardian has shared them with the
    /// educator and signed the consent form, which nobody has sent in yet.
    pub fn start() -> Worked<Self> {
        let home = std::env::temp_dir().join(format!("blue-eel-tablet-{}", std::process::id()));
        std::fs::create_dir_all(&home)?;
        let tenant = TestTenant::start(&home.join("tenant"), 0).map_err(|e| e.to_string())?;
        let api = api(&home, &tenant, &[("LEARNER_SHARING", "on")]);
        let servers = Self { tenant, api, home };
        servers.share_robin()?;
        Ok(servers)
    }

    fn share_robin(&self) -> Worked {
        let notice = include_str!("../../../docs/privacy/learner-notice.toml")
            .lines()
            .find_map(|line| line.strip_prefix("version = "))
            .ok_or("no version of the learner notice")?
            .parse::<u32>()?;
        let adult = |role: &str| json!({ "action": "confirm_adult", "role": role, "birth_year": 1984, "notice": notice });
        self.post(PARENT, "/api/guardian", &adult("guardian"))?;
        self.post(TEACHER, "/api/guardian", &adult("educator"))?;
        let robin = json!({ "action": "add_learner", "nickname": "Robin", "avatar": "otter" });
        let robin = self.post(PARENT, "/api/guardian", &robin)?;
        let follow = json!({ "action": "follow_link", "kind": "educator", "scopes": ["progress", "programs", "sessions"] });
        let follow = self.post(TEACHER, "/api/grants", &follow)?;
        let accept = json!({
            "action": "accept_follow",
            "code": follow["code"]["code"],
            "learner": robin["learners"][0]["id"],
            "notice": notice,
        });
        self.post(PARENT, "/api/grants", &accept)?;
        Ok(())
    }

    /// Sends `body` to the API as `name`, as Blue Eel does.
    fn post(&self, name: &str, path: &str, body: &Value) -> Worked<Value> {
        let account = Account::new(name, AUDIENCE).map_err(|e| e.to_string())?;
        let token = self.tenant.token(&account).map_err(|e| e.to_string())?;
        let answer = said(
            Command::new("curl")
                .args(["--silent", "--show-error", "--noproxy", "127.0.0.1"])
                .args(["--header", &format!("authorization: Bearer {token}")])
                .args(["--header", "content-type: application/json"])
                .args(["--header", "cf-ipcountry: US"])
                .args(["--data", &body.to_string()])
                .args(["--write-out", "\n%{http_code}"])
                .arg(format!("{}{path}", self.api.address)),
        )?;
        match answer.rsplit_once('\n') {
            Some((answer, "200")) => Ok(serde_json::from_str(answer)?),
            _ => Err(format!("{path} {body}: {answer}\n{}", self.api.log()).into()),
        }
    }

    /// Has the app on `tablet` use these from its next start.
    pub fn serve(&self, tablet: &Tablet) -> Worked {
        for address in [self.tenant.issuer(), &self.api.address] {
            let port = address.trim_end_matches('/').rsplit(':').next();
            let port = format!("tcp:{}", port.ok_or("no port")?);
            tablet.adb(&["reverse", &port, &port])?;
        }
        tablet.shell(&format!(
            "mkdir -p {FOLDER} && echo '{}' >{FOLDER}/servers.txt && \
             echo 'BLUE_EEL_TEST_SERVERS={FOLDER}/servers.txt' >{FOLDER}/.env && \
             echo 'BLUE_EEL_TEST_TENANT={}' >>{FOLDER}/.env && \
             chmod 755 {FOLDER} && chmod 644 {FOLDER}/.env {FOLDER}/servers.txt",
            self.api.address,
            self.tenant.issuer()
        ))?;
        tablet.force_stop()
    }

    pub fn log(&self) -> String {
        self.api.log()
    }
}

impl Drop for Servers {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}
