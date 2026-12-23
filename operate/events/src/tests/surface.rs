use crate::status::answer;

#[test]
fn status_paths_say_what_is_deployed_and_whether_the_log_answers() {
    let var = |name: &str| (name == "DEPLOY_COMMIT").then(|| "abc".to_owned());
    for path in ["/livez", "/startupz", "/version.json", "/infoz"] {
        assert_eq!(answer(path, false, var).unwrap().status, 200, "{path}");
    }
    for path in ["/readyz", "/healthz"] {
        assert_eq!(answer(path, true, var).unwrap().status, 200, "{path}");
        assert_eq!(answer(path, false, var).unwrap().status, 503, "{path}");
    }
    assert!(
        answer("/version.json", true, var)
            .unwrap()
            .body
            .contains("abc")
    );
    assert!(answer("/publish", true, var).is_none());
}

#[test]
fn the_built_in_subscriptions_read() {
    crate::subscriptions().unwrap();
}
