//! Blue Eel's Worker under `wrangler dev`, run as each of its personas
//! (`../../../authz/personas.toml`): `as_persona` signs a synthetic account
//! in, makes it a tester and turns the persona on, as a tester would
//! (`auth_sdk` decision 0007 item 8, rule PER-006). A real family and a real
//! note are there first, and no persona may see or change them.

use std::path::PathBuf;

use auth_sdk_token_check::test_identities::{
    ACCESS_PATH, Account, App, PERSONAS_PATH, PersonaSession, REQUEST_PATH, SYNTHETIC_HEADER,
    TestTenant, as_persona,
};
use serde_json::{Value, json};

use super::{AUDIENCE, Result, Server, confirm_body, free_port, send, start};

/// The Worker, the stand-in tenant it trusts and the app's admin.
struct Lab {
    port: u16,
    tenant: TestTenant,
    app: App,
    server: Server,
    /// The tenant's key, removed with the Worker's own folder.
    _keys: Keys,
}

struct Keys(PathBuf);

impl Drop for Keys {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Lab {
    fn start() -> Result<Self> {
        let named = |what: &str| {
            std::env::temp_dir().join(format!("blue-eel-personas-{what}-{}", std::process::id()))
        };
        let (keys, dir) = (Keys(named("tenant")), named("worker"));
        std::fs::create_dir_all(&keys.0)?;
        std::fs::create_dir_all(&dir)?;
        let tenant = TestTenant::start(&keys.0, 0)?;
        let admin = Account::new("owner", AUDIENCE)?;
        let port = free_port()?;
        let server = start(port, dir, tenant.issuer(), &admin.admin_grant("blue_eel"))?;
        let base = format!("http://127.0.0.1:{port}");
        let app = App {
            base: base.clone(),
            api: base,
            audience: AUDIENCE.to_owned(),
            admin,
        };
        Ok(Self {
            port,
            tenant,
            app,
            server,
            _keys: keys,
        })
    }

    /// One call with `token`, from the United States; a `GET` when `body`
    /// is empty. It must answer `want`.
    fn call(&self, token: &str, path: &str, body: &str, want: u16) -> Result<Value> {
        let (name, value) = SYNTHETIC_HEADER;
        let headers = [
            format!("Authorization: Bearer {token}"),
            format!("{name}: {value}"),
            "CF-IPCountry: US".to_owned(),
        ];
        let method = if body.is_empty() { "GET" } else { "POST" };
        let (status, text) = send(self.port, method, path, &headers, body)?;
        if status != want {
            return Err(format!(
                "{method} {path} {body}: got {status} '{text}', want {want}\n\nwrangler log:\n{}",
                self.server.log()
            )
            .into());
        }
        Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    fn token(&self, name: &str) -> Result<String> {
        Ok(self.tenant.token(&Account::new(name, AUDIENCE)?)?)
    }

    /// Asks for access as `name` and gives it the tester level as the admin.
    /// `as_persona` would, but Blue Eel's request needs a note (sparkhill
    /// decision 0008 item 7).
    fn make_tester(&self, name: &str) -> Result<()> {
        let account = Account::new(name, AUDIENCE)?;
        let ask = r#"{"action":"ask","note":"A test persona."}"#;
        self.call(&self.tenant.token(&account)?, REQUEST_PATH, ask, 200)?;
        let approve = json!({"action": "approve", "sub": account.sub(), "relation": "tester"});
        let admin = self.tenant.token(&self.app.admin)?;
        self.call(&admin, ACCESS_PATH, &approve.to_string(), 200)?;
        Ok(())
    }

    fn persona(&self, key: &str) -> Result<PersonaSession> {
        self.make_tester(&format!("persona-{}", key.replace('_', "-")))?;
        let session = as_persona(&self.tenant, &self.app, key)?;
        assert_eq!(session.sample(), Some("sample_family"), "{key}");
        let me = self.call(&session.token, "/api/me", "", 200)?;
        assert_eq!(me["persona"]["key"], key);
        // Never the tester's own account.
        assert!(text(&me["sub"]).starts_with("sample|"), "{me}");
        Ok(session)
    }

    /// Selects Stop.
    fn stop(&self, token: &str) -> Result<()> {
        self.call(token, PERSONAS_PATH, r#"{"action":"stop"}"#, 200)?;
        let me = self.call(token, "/api/me", "", 200)?;
        assert_eq!(me["persona"], Value::Null);
        Ok(())
    }

    /// `name`, a real guardian with one learner; gives back the learner's ID.
    fn real_family(&self, name: &str, learner: &str) -> Result<String> {
        let token = self.token(name)?;
        let page = self.call(&token, "/api/guardian", "", 200)?;
        let confirm = confirm_body(page["notice"].as_u64().unwrap_or(0));
        self.call(&token, "/api/guardian", &confirm, 200)?;
        let add = json!({"action": "add_learner", "nickname": learner, "avatar": "cat"});
        let page = self.call(&token, "/api/guardian", &add.to_string(), 200)?;
        Ok(text(&page["learners"][0]["id"]).to_owned())
    }

    fn learners(&self, token: &str) -> Result<Vec<String>> {
        let page = self.call(token, "/api/guardian", "", 200)?;
        Ok(each(&page["learners"], "nickname"))
    }
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// Each `field` of the objects in `list`.
fn each(list: &Value, field: &str) -> Vec<String> {
    let rows = list.as_array().map_or(&[][..], Vec::as_slice);
    rows.iter()
        .map(|row| text(&row[field]).to_owned())
        .collect()
}

#[test]
#[ignore = "needs worker-build, wrangler and openssl; mise run ci runs it"]
fn each_persona_runs_on_sample_rows_only() -> Result<()> {
    let lab = Lab::start()?;
    let rosa = lab.real_family("pat", "Rosa")?;
    guardian(&lab, &rosa)?;
    learner(&lab)?;
    domain_expert(&lab)?;
    educator(&lab)?;
    // The real family is as it was.
    assert_eq!(lab.learners(&lab.token("pat")?)?, ["Rosa"]);
    Ok(())
}

/// `@persona:guardian`: the sample family, never the tester's own learner or
/// anyone else's, and no consent or sharing.
fn guardian(lab: &Lab, rosa: &str) -> Result<()> {
    lab.real_family("persona-guardian", "Theo")?;
    let session = lab.persona("guardian")?;
    let token = &session.token;
    assert_eq!(lab.learners(token)?, ["Sample Ava", "Sample Ben"]);
    let data = json!({"action": "data", "learner": rosa}).to_string();
    lab.call(token, "/api/guardian", &data, 404)?;
    lab.call(token, "/api/guardian", &confirm_body(1), 403)?;
    lab.call(token, "/api/grants", r#"{"action":"share"}"#, 403)?;
    lab.stop(token)?;
    assert_eq!(lab.learners(token)?, ["Theo"]);
    // Then they delete only what Blue Eel keeps for them.
    let delete = r#"{"action":"delete_account"}"#;
    let page = lab.call(token, "/api/guardian", delete, 200)?;
    assert_eq!(page["learners"], json!([]));
    Ok(())
}

/// `@persona:learner`: a timed session, which Stop ends.
fn learner(lab: &Lab) -> Result<()> {
    const SESSION: &str = "/api/learner/session";
    let token = lab.persona("learner")?.token;
    let page = lab.call(&token, SESSION, "", 200)?;
    let ava = text(&page["running"][0]["learner"]).to_owned();
    let check = json!({"action": "check", "learner": ava}).to_string();
    lab.call(&token, SESSION, &check, 200)?;
    lab.stop(&token)?;
    lab.call(&token, SESSION, &check, 403)?;
    Ok(())
}

/// `@persona:domain_expert`: for the admin, an expert's pages with the
/// sample notes and tracings and not the real ones; nothing for a tester
/// who is no expert, since a persona never adds a power.
fn domain_expert(lab: &Lab) -> Result<()> {
    let admin = lab.token("owner")?;
    let note = json!({"action": "add", "version": "v2", "letter": "g", "text": "A real note", "name": "Jo"});
    lab.call(&admin, "/api/notes", &note.to_string(), 200)?;
    let on = r#"{"action":"start","persona":"domain_expert"}"#;
    lab.call(&admin, PERSONAS_PATH, on, 200)?;
    let page = lab.call(&admin, "/api/notes", "", 200)?;
    assert_eq!(each(&page["notes"], "letter"), ["a", "b", "hi"]);
    assert_eq!(page["may_set_state"], false, "an expert, not the admin");
    let page = lab.call(&admin, "/api/tracings", "", 200)?;
    assert_eq!(page["tracings"].as_array().map(Vec::len), Some(3));
    lab.stop(&admin)?;
    let page = lab.call(&admin, "/api/notes", "", 200)?;
    assert_eq!(each(&page["notes"], "letter"), ["g"]);
    let page = lab.call(&admin, "/api/tracings", "", 200)?;
    assert_eq!(page["tracings"], json!([]));

    let tester = lab.persona("domain_expert")?;
    lab.call(&tester.token, "/api/notes", "", 403)?;
    Ok(())
}

/// `@persona:educator`: three sample students, with a program, progress and
/// a session of their own, none of them the tester's own account's.
fn educator(lab: &Lab) -> Result<()> {
    const GRANTS: &str = "/api/grants";
    let session = lab.persona("educator")?;
    let token = &session.token;
    assert_eq!(session.choice("learner_sharing"), Some("on"));
    let page = lab.call(token, GRANTS, "", 200)?;
    let mut names = each(&page["held"], "nickname");
    names.sort_unstable();
    assert_eq!(names, ["Sample Cam", "Sample Dan", "Sample Fay"]);
    let cam = page["held"]
        .as_array()
        .and_then(|held| held.iter().find(|h| h["nickname"] == "Sample Cam"))
        .expect("Sample Cam is shared");
    let open = json!({"action": "open", "grant": cam["id"]}).to_string();
    let page = lab.call(token, GRANTS, &open, 200)?;
    let letters = page["practice"]["letters"].as_array().map(Vec::len);
    assert_eq!(letters, Some(2));
    let make = json!({
        "action": "make", "name": "For Cam", "practice": ["c"], "technique": "",
        "learner": cam["learner"],
    });
    let page = lab.call(token, "/api/programs", &make.to_string(), 200)?;
    let set: Vec<_> = page["learners"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| l["program"]["name"] == "For Cam")
        .collect();
    assert_eq!(set.len(), 1);
    let begin = json!({
        "action": "start", "learner": cam["learner"], "minutes": 15, "educator": true,
    });
    lab.call(token, "/api/learner/session", &begin.to_string(), 200)?;
    lab.stop(token)?;
    // The tester's own account holds none of them.
    let page = lab.call(token, GRANTS, "", 200)?;
    assert_eq!(page["held"], json!([]));
    Ok(())
}
