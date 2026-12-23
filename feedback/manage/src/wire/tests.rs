use super::*;

const ID: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn staff_lists_are_read_from_a_short_plain_query() {
    assert_eq!(
        Query::parse(FEEDBACK_PATH, ""),
        Ok(Query::Feedback { topic: None })
    );
    assert_eq!(
        Query::parse(FEEDBACK_PATH, "topic=letter"),
        Ok(Query::Feedback {
            topic: Some("letter".into())
        })
    );
    assert_eq!(
        Query::parse(SUPPORT_PATH, ""),
        Ok(Query::Inbox { state: None })
    );
    assert_eq!(
        Query::parse(SUPPORT_PATH, "state=answered"),
        Ok(Query::Inbox {
            state: Some(State::Answered)
        })
    );
    assert_eq!(
        Query::parse(SUPPORT_PATH, &format!("id={ID}")),
        Ok(Query::Open { id: ID.into() })
    );
}

#[test]
fn anything_else_in_a_staff_query_is_refused_not_ignored() {
    let status = |path: &str, query: &str| Query::parse(path, query).unwrap_err().0;
    assert_eq!(status("/api/manage/other", ""), 404);
    assert_eq!(status(FEEDBACK_PATH, "state=open"), 400);
    assert_eq!(status(FEEDBACK_PATH, "topic=Letter%20A"), 400);
    assert_eq!(status(FEEDBACK_PATH, "topic="), 400);
    assert_eq!(status(SUPPORT_PATH, "state=waiting"), 400);
    assert_eq!(status(SUPPORT_PATH, "id=not-a-key"), 400);
    assert_eq!(status(SUPPORT_PATH, &format!("id={ID}&state=open")), 400);
    assert_eq!(status(SUPPORT_PATH, "secret=abc"), 400);
}

#[test]
fn filters_list_by_state_and_open_first() {
    assert_eq!(Filter::default(), Filter::Open);
    for filter in Filter::ALL {
        let path = filter.path();
        let (path, query) = path.split_once('?').unwrap_or((&path, ""));
        assert_eq!(
            Query::parse(path, query),
            Ok(Query::Inbox {
                state: filter.state()
            })
        );
    }
    let path = feedback_path(Some("letter"));
    let (path, query) = path.split_once('?').unwrap();
    assert!(matches!(
        Query::parse(path, query),
        Ok(Query::Feedback { topic: Some(_) })
    ));
    assert_eq!(open_path(ID), format!("{SUPPORT_PATH}?id={ID}"));
}

#[test]
fn staff_answers_are_trimmed_and_kept_as_typed() {
    let answer = Action::Answer {
        id: ID.into(),
        text: "  Press Clear, then trace again. Ask privacy@jimhillr.com about data.  ".into(),
    };
    let checked = answer.checked().unwrap();
    assert_eq!(
        checked,
        Action::Answer {
            id: ID.into(),
            text: "Press Clear, then trace again. Ask privacy@jimhillr.com about data.".into(),
        }
    );
    let body = checked.body();
    assert_eq!(serde_json::from_str::<Action>(&body).unwrap(), checked);
    assert!(body.contains(r#""action":"answer""#));
}

#[test]
fn an_empty_or_long_answer_or_a_bad_id_is_refused() {
    let answer = |id: &str, text: String| {
        Action::Answer {
            id: id.into(),
            text,
        }
        .checked()
    };
    assert!(answer(ID, "   ".into()).is_err());
    assert!(answer(ID, "a".repeat(MAX_QUESTION + 1)).is_err());
    assert!(answer(ID, "a".repeat(MAX_QUESTION)).is_ok());
    assert!(answer("abc", "Hi".into()).is_err());
    assert!(Action::Close { id: "x".into() }.checked().is_err());
    assert!(Action::Close { id: ID.into() }.checked().is_ok());
    assert!(
        serde_json::from_str::<Action>(&format!(
            r#"{{"action":"close","id":"{ID}","secret":"x"}}"#
        ))
        .is_err()
    );
    assert!(
        serde_json::from_str::<Action>(&format!(r#"{{"action":"delete","id":"{ID}"}}"#)).is_err()
    );
}

#[test]
fn answers_say_what_went_wrong_in_plain_words() {
    let read = |status: u16, body: &str| Answer::<Vec<RequestItem>>::from_status(status, body);
    assert_eq!(read(200, "[]"), Answer::Got(Vec::new()));
    assert_eq!(
        read(200, "nope").problem().unwrap(),
        "That didn't work: the answer couldn't be read."
    );
    assert!(read(401, "").problem().unwrap().contains("Sign in again"));
    assert!(
        read(403, "x")
            .problem()
            .unwrap()
            .contains("Only the people who answer support")
    );
    assert!(read(409, "x").problem().unwrap().contains("closed"));
    assert_eq!(
        read(503, "no more changes today, try tomorrow")
            .problem()
            .unwrap(),
        "no more changes today, try tomorrow."
    );
    assert_eq!(read(500, "").problem().unwrap(), "That didn't work (500).");
    assert_eq!(read(200, "[]").problem(), None);
}

#[test]
fn every_state_has_words_for_staff() {
    assert_eq!(state_label(State::Open), "Waiting for us");
    assert_eq!(state_label(State::Answered), "Waiting for them");
    assert_eq!(state_label(State::Closed), "Closed");
}
