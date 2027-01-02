//! Conformance cases 1 to 7 of the multi-forge deploys plan (section 8), and
//! case 8, a bundle handed over by a job with its GitHub identity token,
//! against the real Worker and Durable Objects under `wrangler dev`, with a
//! stand-in for Cloudflare's API and GitHub's keys. Nothing here reaches
//! either.
//!
//! Ignored by plain `cargo test` because it needs worker-build and
//! wrangler; `mise run conformance` runs it with `-- --ignored`. Each case
//! has targets of its own, so they run side by side on one Worker.
#![allow(clippy::unwrap_used)]

mod support;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use events_envelope::event::Landed;
use events_envelope::webhook::Secret;
use events_envelope::{Branch, CommitId, Event, Link, Paths, Time};
use serde_json::{Value, json};
use support::cloud::Cloud;
use support::github::GitHub;
use support::http;
use support::worker::Worker;

/// Short, so case 3 sees a lease run out.
const LEASE_SECONDS: u64 = 6;

struct Lab {
    worker: Worker,
    cloud: Cloud,
    github: GitHub,
    signing: String,
}

impl Lab {
    /// Sends the event hub's delivery of a landing that changed one file of
    /// each of `targets`, signed with `signing`; gives the status.
    fn landed_by(&self, signing: &str, seq: u64, targets: &[&str]) -> u16 {
        let body = delivery(seq, targets);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let id = format!("delivery-{seq}");
        let signature = Secret::parse(signing)
            .unwrap()
            .sign(&id, now.as_secs(), &body)
            .unwrap();
        let headers = [
            ("webhook-id", id.as_str()),
            ("webhook-timestamp", &now.as_secs().to_string()),
            ("webhook-signature", &signature),
        ];
        http::send(self.worker.port, "POST", "/events", &headers, &body)
            .unwrap()
            .0
    }

    fn landed(&self, seq: u64, targets: &[&str]) {
        assert_eq!(self.landed_by(&self.signing, seq, targets), 202);
    }

    fn ask(&self, target: &str, ask: &Value) -> Value {
        let path = format!("/{target}");
        let (status, body) =
            http::send(self.worker.port, "POST", &path, &[], &ask.to_string()).unwrap();
        assert_eq!(status, 200, "{body}");
        serde_json::from_str(&body).unwrap()
    }

    fn acquire(&self, target: &str, holder: &str, seq: u64) -> Value {
        let wanted = json!({ "seq": seq, "commit": format!("{seq:040x}") });
        self.ask(
            target,
            &json!({ "acquire": { "holder": holder, "wanted": wanted } }),
        )
    }

    fn until(&self, target: &str, what: &str, done: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let shown = self.ask(target, &json!("show"));
            if done(&shown) {
                return shown;
            }
            assert!(Instant::now() < deadline, "{target}: not {what}: {shown}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn until_live(&self, target: &str, seq: u64) {
        self.until(target, &format!("live at {seq}"), |t| {
            t["live"]["seq"] == seq && t["lease"].is_null()
        });
        assert_eq!(self.cloud.site(target).live, Some(format!("v{seq}")));
    }
}

/// What the hub sends: a list of its events.
fn delivery(seq: u64, targets: &[&str]) -> String {
    let link = "https://github.com/jimhillr/monorepo/pull/7";
    let landed = Landed {
        number: 7,
        commit: CommitId::parse(&format!("{seq:040x}")).unwrap(),
        link: Link::parse(link).unwrap(),
        seq: seq.try_into().unwrap(),
        changed: Paths::fitting(targets.iter().map(|t| format!("{t}/src/a.rs"))),
    };
    let branch = Branch::parse("claude/x").unwrap();
    let event = Event::landed(Time::from_unix(1_800_000_000), branch, landed).unwrap();
    serde_json::to_string(&[event]).unwrap()
}

/// Every case's targets, each built from the folder of its name.
fn target_map() -> String {
    let mut map = serde_json::Map::new();
    for name in ["c1/events", "c2", "c3", "c4/infra", "c5", "c6", "c7"] {
        map.insert(name.into(), json!({ "paths": [format!("{name}/")] }));
    }
    let app = json!({ "paths": ["c4/app/"], "after": ["c4/infra"] });
    map.insert("c4/app".into(), app);
    Value::Object(map).to_string()
}

fn switches(lab: &Lab, target: &str) -> Vec<String> {
    lab.cloud.site(target).switches
}

fn case_1_two_deploys_at_once_switch_once(lab: &Lab) {
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| lab.landed(1, &["c1/events"]));
        }
    });
    lab.until_live("c1/events", 1);
    assert_eq!(switches(lab, "c1/events"), ["v1"]);
    assert_eq!(lab.cloud.site("c1/events").uploads, 1);

    // Jobs elsewhere that ask for the lease at the same moment.
    let answers: Vec<Value> = std::thread::scope(|s| {
        let ask = |n: u32| s.spawn(move || lab.acquire("c1/jobs", &format!("job-{n}"), 1));
        let asked: Vec<_> = (0..6).map(ask).collect();
        asked.into_iter().map(|a| a.join().unwrap()).collect()
    });
    let count = |kind: &str| answers.iter().filter(|a| a[kind].is_object()).count();
    assert_eq!((count("granted"), count("held")), (1, 5), "{answers:?}");
}

fn case_2_an_older_commit_is_superseded(lab: &Lab) {
    lab.landed(43, &["c2"]);
    lab.until_live("c2", 43);
    assert_eq!(lab.acquire("c2", "late", 42), json!("superseded"));
    lab.landed(42, &["c2"]);
    // The newer one after it shows that the older one did nothing.
    lab.landed(44, &["c2"]);
    lab.until_live("c2", 44);
    assert_eq!(switches(lab, "c2"), ["v43", "v44"]);
}

fn case_3_an_expired_lease_cannot_switch(lab: &Lab) {
    let granted = lab.acquire("c3", "slow", 1);
    let token = &granted["granted"]["token"];
    assert_eq!(granted["granted"]["verify"], false);
    let check = json!({ "check": { "token": token, "version": "v1" } });
    assert_eq!(lab.ask("c3", &check), "ok");
    // The alarm ends the lease; nobody asks for it.
    std::thread::sleep(Duration::from_secs(LEASE_SECONDS));
    let shown = lab.until("c3", "expired", |t| t["lease"].is_null());
    assert_eq!(shown["unknown"], true);
    assert_eq!(lab.ask("c3", &check), "stale");
    let done =
        json!({ "complete": { "token": token, "outcome": { "live": { "version": "v1" } } } });
    assert_eq!(lab.ask("c3", &done), "stale");
    // It never switched, so the next deploy looks, sees that, and goes on.
    lab.landed(2, &["c3"]);
    lab.until_live("c3", 2);
}

fn case_4_a_dependent_target_waits(lab: &Lab) {
    // Infra is held, so the app can only wait for it.
    lab.ask("c4/infra", &json!({ "pin": { "why": "holding it" } }));
    lab.landed(5, &["c4/app", "c4/infra"]);
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(lab.cloud.site("c4/app").uploads, 0);
    lab.ask("c4/infra", &json!("unpin"));
    lab.until_live("c4/infra", 5);
    lab.until_live("c4/app", 5);
}

fn case_5_a_pinned_target_stays_until_unpinned(lab: &Lab) {
    lab.landed(1, &["c5"]);
    lab.until_live("c5", 1);
    lab.ask("c5", &json!({ "pin": { "why": "looking into it" } }));
    lab.landed(2, &["c5"]);
    let answer = lab.acquire("c5", "job", 2);
    assert_eq!(answer["pinned"]["why"], "looking into it");
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(switches(lab, "c5"), ["v1"]);
    lab.ask("c5", &json!("unpin"));
    lab.until_live("c5", 2);
}

fn case_6_a_failed_smoke_test_rolls_back_and_pins(lab: &Lab) {
    lab.landed(1, &["c6"]);
    lab.until_live("c6", 1);
    lab.cloud.sicken("c6", "v2");
    lab.landed(2, &["c6"]);
    let shown = lab.until("c6", "pinned", |t| t["pin"].is_object());
    assert_eq!(shown["live"]["seq"], 1);
    assert_eq!(shown["unknown"], false);
    assert_eq!(switches(lab, "c6"), ["v1", "v2", "v1"]);
}

fn case_7_an_event_the_hub_did_not_sign_is_refused(lab: &Lab) {
    let other = format!("whsec_{}", "B".repeat(44));
    assert_eq!(lab.landed_by(&other, 9, &["c7"]), 401);
    let body = delivery(9, &["c7"]);
    let bare = http::send(lab.worker.port, "POST", "/events", &[], &body).unwrap();
    assert_eq!(bare.0, 401);
    let shown = lab.ask("c7", &json!("show"));
    assert!(
        shown["wanted"].is_null() && shown["run"].is_null(),
        "{shown}"
    );
}

fn case_8_a_landings_bundle_is_kept_once_and_only_from_push_main(lab: &Lab) {
    let commit = "8".repeat(40);
    let path = format!("/bundles/{commit}/operate/events");
    let put = |token: &str, sha: &str, body: &str| {
        let token = format!("Bearer {token}");
        let headers = [("authorization", &*token), ("x-bundle-sha256", sha)];
        http::send(lab.worker.port, "PUT", &path, &headers, body).unwrap()
    };
    let (first, second) = ("the bundle", "built again");
    let sha = GitHub::sha256(first).unwrap();
    let good = lab.github.token(&commit, "push-main.yml").unwrap();

    let forged = GitHub::start().unwrap().token(&commit, "push-main.yml");
    let builder = lab.github.token(&commit, "mise-projects.yml");
    for refused in [String::new(), forged.unwrap(), builder.unwrap()] {
        assert_eq!(put(&refused, &sha, first).0, 401);
    }
    let other = lab.github.token(&"9".repeat(40), "push-main.yml").unwrap();
    assert_eq!(put(&other, &sha, first).0, 403);
    // The bucket itself checks the hash.
    assert_eq!(put(&good, &sha, second).0, 422);

    let (status, kept) = put(&good, &sha, first);
    assert_eq!(status, 201, "{kept}");
    let kept: Value = serde_json::from_str(&kept).unwrap();
    assert_eq!(kept["key"], format!("operate/events/{commit}.tar.gz"));
    assert_eq!(
        (&kept["sha256"], &kept["bytes"]),
        (&json!(sha), &json!(first.len()))
    );
    // Another build of the same commit changes nothing.
    let (status, held) = put(&good, &GitHub::sha256(second).unwrap(), second);
    assert_eq!(status, 200, "{held}");
    assert_eq!(serde_json::from_str::<Value>(&held).unwrap(), kept);
}

#[test]
#[ignore = "needs worker-build and wrangler; `mise run conformance` runs it"]
fn cases_1_to_8() {
    let github = GitHub::start().unwrap();
    let cloud = Cloud::start(github.keys().unwrap()).unwrap();
    let signing = format!("whsec_{}", "A".repeat(44));
    let vars = [
        ("CONFORMANCE", "1".to_owned()),
        ("STAND_IN_CLOUD", format!("http://127.0.0.1:{}", cloud.port)),
        ("LEASE_SECONDS", LEASE_SECONDS.to_string()),
        ("RETRY_SECONDS", "1".to_owned()),
        ("DEPLOY_WEBHOOK_SECRET", signing.clone()),
        ("TARGET_MAP", target_map()),
    ];
    let lab = Lab {
        worker: Worker::start(&vars).unwrap(),
        cloud,
        github,
        signing,
    };
    let cases = [
        case_1_two_deploys_at_once_switch_once,
        case_2_an_older_commit_is_superseded,
        case_3_an_expired_lease_cannot_switch,
        case_4_a_dependent_target_waits,
        case_5_a_pinned_target_stays_until_unpinned,
        case_6_a_failed_smoke_test_rolls_back_and_pins,
        case_7_an_event_the_hub_did_not_sign_is_refused,
        case_8_a_landings_bundle_is_kept_once_and_only_from_push_main,
    ];
    std::thread::scope(|s| {
        for case in cases {
            let lab = &lab;
            s.spawn(move || case(lab));
        }
    });
}
