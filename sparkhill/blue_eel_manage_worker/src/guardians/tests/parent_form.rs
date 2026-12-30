//! The parent form's runbook
//! (`standards/docs/runbooks/blue-eel-parent-outside-the-account.md`): the
//! SQL a person runs there still lets a parent in, with every right, after
//! the tables change.

use super::*;
use crate::guardians::wire::DataPage;

const RUNBOOK: &str =
    include_str!("../../../../../standards/docs/runbooks/blue-eel-parent-outside-the-account.md");

/// The runbook's SQL that starts with `start`, filled in.
fn sql(start: &str, learner: &str, code: &str) -> String {
    let from = RUNBOOK.find(start).expect(start);
    let block = &RUNBOOK[from..];
    block[..block.find("```").expect("the block ends")]
        .replace("<learner_id>", learner)
        .replace("<user_id>", PAT)
        .replace("<fingerprint>", &check::hash(code))
}

#[test]
fn the_runbooks_code_lets_a_parent_in_with_every_right() {
    let code = "K7M2QX9PWR";
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    db.raw(&sql("INSERT INTO blue_eel_learner_codes", &robin, code))
        .unwrap();
    db.raw(&sql("INSERT INTO blue_eel_learner_history", &robin, code))
        .unwrap();
    // The query that finds the learner reads the tables as they are.
    let find = sql("SELECT l.learner_id", &robin, code);
    db.raw(&format!("CREATE VIEW found AS {find}")).unwrap();
    assert_eq!(db.count("found"), 1);
    assert_eq!(confirm(&db, SAM, "guardian", 1979).0, 200);
    let accept = format!(r#"{{"action":"accept_invite","code":"{code}"}}"#);
    let (status, body) = post(&db, SAM, &accept);
    assert_eq!(status, 200, "{body}");
    let ask = format!(r#"{{"action":"data","learner":"{robin}"}}"#);
    let (status, body) = post(&db, SAM, &ask);
    assert_eq!(status, 200, "{body}");
    let page: DataPage = serde_json::from_str(&body).unwrap();
    // The history doesn't say the account's holder made the invitation.
    assert!(
        page.history
            .iter()
            .any(|e| e.event == "invite_made" && e.who == "Blue Eel"),
        "{body}"
    );
    assert_eq!(db.count("blue_eel_learner_codes"), 0);
    let delete = format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#);
    assert_eq!(post(&db, SAM, &delete).0, 200);
    assert_eq!(db.count("blue_eel_learners"), 0);
}
