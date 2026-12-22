//! The batch answers, uploads and limits, against [`MemoryStore`].

use pollster::block_on;
use serde_json::{Value, json};

use crate::{Lfs, Limits, Links, MemoryStore, Oid, ReplyBody, Route, route};

const BASE: &str = "https://lfs.example/jimhillr";

fn lfs(limits: Limits) -> Lfs<MemoryStore> {
    Lfs::new(MemoryStore::new(), limits)
}

fn small() -> Limits {
    Limits {
        max_object_bytes: 10,
        quota_bytes: 20,
        max_batch_objects: 5,
    }
}

fn batch(lfs: &Lfs<MemoryStore>, request: &Value) -> (u16, Value) {
    let reply = block_on(lfs.batch(&Links::new(BASE), request.to_string().as_bytes()));
    let body = reply.json_text().map_or(Value::Null, |text| {
        serde_json::from_str(text).expect("batch answers JSON")
    });
    (reply.status, body)
}

fn put(lfs: &Lfs<MemoryStore>, bytes: &[u8]) -> u16 {
    let oid = Oid::of(bytes);
    block_on(lfs.upload(&oid, Some(bytes.len() as u64), bytes.to_vec())).status
}

fn objects(op: &str, list: &[(&str, u64)]) -> Value {
    let objects: Vec<Value> = list
        .iter()
        .map(|(oid, size)| json!({"oid": oid, "size": size}))
        .collect();
    json!({"operation": op, "transfers": ["basic"], "objects": objects, "hash_algo": "sha256"})
}

#[test]
fn routes() {
    let oid = Oid::of(b"x");
    let path = format!("/objects/{oid}");
    assert_eq!(route("POST", "/objects/batch"), Route::Batch);
    assert_eq!(route("POST", "/objects/verify"), Route::Verify);
    assert_eq!(route("PUT", &path), Route::Upload(oid.clone()));
    assert_eq!(route("GET", &path), Route::Download(oid));
    assert_eq!(route("GET", "/objects/batch"), Route::MethodNotAllowed);
    assert_eq!(route("DELETE", &path), Route::MethodNotAllowed);
    assert_eq!(route("POST", "/locks/verify"), Route::Locks);
    assert_eq!(route("GET", "/locks?path=a"), Route::Locks);
    assert_eq!(route("GET", "/objects/../../etc"), Route::NotFound);
    assert_eq!(route("GET", "/"), Route::NotFound);
}

#[test]
fn locks_answer_404() {
    assert_eq!(lfs(small()).locks().status, 404);
}

#[test]
fn upload_batch_gives_upload_and_verify_actions() {
    let lfs = lfs(small());
    let oid = Oid::of(b"hello");
    let (status, body) = batch(&lfs, &objects("upload", &[(oid.as_str(), 5)]));
    assert_eq!(status, 200);
    assert_eq!(body["transfer"], "basic");
    assert_eq!(body["hash_algo"], "sha256");
    let object = &body["objects"][0];
    assert_eq!(
        object["actions"]["upload"]["href"],
        format!("{BASE}/objects/{oid}")
    );
    assert_eq!(
        object["actions"]["verify"]["href"],
        format!("{BASE}/objects/verify")
    );
    assert!(object.get("error").is_none());
}

#[test]
fn upload_batch_skips_objects_already_stored() {
    let lfs = lfs(small());
    assert_eq!(put(&lfs, b"hello"), 200);
    let oid = Oid::of(b"hello");
    let (status, body) = batch(&lfs, &objects("upload", &[(oid.as_str(), 5)]));
    assert_eq!(status, 200);
    assert!(body["objects"][0].get("actions").is_none());
    assert!(body["objects"][0].get("error").is_none());
}

#[test]
fn download_batch_finds_stored_objects_and_404s_the_rest() {
    let lfs = lfs(small());
    assert_eq!(put(&lfs, b"hello"), 200);
    let here = Oid::of(b"hello");
    let gone = Oid::of(b"gone");
    let (status, body) = batch(
        &lfs,
        &objects("download", &[(here.as_str(), 5), (gone.as_str(), 4)]),
    );
    assert_eq!(status, 200);
    assert_eq!(
        body["objects"][0]["actions"]["download"]["href"],
        format!("{BASE}/objects/{here}")
    );
    assert_eq!(body["objects"][1]["error"]["code"], 404);
}

#[test]
fn download_batch_refuses_a_pointer_with_the_wrong_size() {
    let lfs = lfs(small());
    assert_eq!(put(&lfs, b"hello"), 200);
    let oid = Oid::of(b"hello");
    let (_, body) = batch(&lfs, &objects("download", &[(oid.as_str(), 6)]));
    assert_eq!(body["objects"][0]["error"]["code"], 422);
}

#[test]
fn batch_refuses_bad_object_ids_one_by_one() {
    let lfs = lfs(small());
    let good = Oid::of(b"a");
    let (status, body) = batch(
        &lfs,
        &objects("upload", &[("../../etc/passwd", 1), (good.as_str(), 1)]),
    );
    assert_eq!(status, 200);
    assert_eq!(body["objects"][0]["error"]["code"], 422);
    assert!(body["objects"][1]["actions"]["upload"].is_object());
}

#[test]
fn batch_refuses_other_hashes_transfers_and_junk() {
    let lfs = lfs(small());
    let oid = Oid::of(b"a");
    let mut sha512 = objects("upload", &[(oid.as_str(), 1)]);
    sha512["hash_algo"] = json!("sha512");
    assert_eq!(batch(&lfs, &sha512).0, 409);
    let mut tus = objects("upload", &[(oid.as_str(), 1)]);
    tus["transfers"] = json!(["tus"]);
    assert_eq!(batch(&lfs, &tus).0, 422);
    assert_eq!(batch(&lfs, &json!({"operation": "delete"})).0, 422);
    let many: Vec<(&str, u64)> = vec![(oid.as_str(), 1); 6];
    assert_eq!(batch(&lfs, &objects("upload", &many)).0, 413);
}

#[test]
fn batch_answers_each_object_once() {
    let lfs = lfs(small());
    let oid = Oid::of(b"a");
    let (_, body) = batch(&lfs, &objects("upload", &[(oid.as_str(), 1); 3]));
    assert_eq!(body["objects"].as_array().map(Vec::len), Some(1));
}

#[test]
fn objects_over_the_size_limit_are_refused() {
    let lfs = lfs(small());
    let big = vec![7u8; 11];
    let oid = Oid::of(&big);
    let (status, body) = batch(&lfs, &objects("upload", &[(oid.as_str(), 11)]));
    assert_eq!(status, 200);
    assert_eq!(body["objects"][0]["error"]["code"], 422);
    let message = body["objects"][0]["error"]["message"]
        .as_str()
        .unwrap_or("");
    assert!(message.contains("Split it"), "{message}");
    assert_eq!(put(&lfs, &big), 413);
    assert!(lfs.store.keys().is_empty());
}

#[test]
fn the_committed_95_mb_limit_is_what_is_refused() {
    let lfs = lfs(Limits::committed().expect("lfs.toml parses"));
    let ok = Oid::of(b"ok");
    let (_, body) = batch(
        &lfs,
        &objects(
            "upload",
            &[
                (ok.as_str(), 95_000_000),
                (Oid::of(b"no").as_str(), 95_000_001),
            ],
        ),
    );
    assert!(body["objects"][0]["actions"]["upload"].is_object());
    assert_eq!(body["objects"][1]["error"]["code"], 422);
    let message = body["objects"][1]["error"]["message"]
        .as_str()
        .unwrap_or("");
    assert!(message.contains("at most 95.0 MB"), "{message}");
}

#[test]
fn uploads_past_the_quota_are_refused_with_a_reason() {
    let lfs = lfs(small());
    assert_eq!(put(&lfs, b"0123456789"), 200);
    assert_eq!(put(&lfs, b"abcdefgh"), 200);
    // 18 of 20 bytes used: 2 more fit, 3 do not.
    let three = Oid::of(b"xyz");
    let (status, body) = batch(&lfs, &objects("upload", &[(three.as_str(), 3)]));
    assert_eq!(status, 507);
    let message = body["message"].as_str().unwrap_or("");
    assert!(message.contains("the LFS store is full"), "{message}");
    assert!(message.contains("forge/lfs/lfs.toml"), "{message}");
    assert_eq!(put(&lfs, b"xyz"), 507);
    assert_eq!(put(&lfs, b"xy"), 200);
    // Objects already stored never count against the quota again.
    let stored = Oid::of(b"xy");
    assert_eq!(
        batch(&lfs, &objects("upload", &[(stored.as_str(), 2)])).0,
        200
    );
}

#[test]
fn a_bad_hash_is_refused_and_nothing_is_kept() {
    let lfs = lfs(small());
    let claimed = Oid::of(b"hello");
    let reply = block_on(lfs.upload(&claimed, Some(5), b"jello".to_vec()));
    assert_eq!(reply.status, 422);
    assert!(reply.json_text().unwrap_or("").contains("do not hash"));
    assert!(lfs.store.keys().is_empty());
}

#[test]
fn a_wrong_size_is_refused_and_nothing_is_kept() {
    let lfs = lfs(small());
    let oid = Oid::of(b"hello");
    let reply = block_on(lfs.upload(&oid, Some(6), b"hello".to_vec()));
    assert_eq!(reply.status, 422);
    assert!(reply.json_text().unwrap_or("").contains("not the 6 bytes"));
    assert!(lfs.store.keys().is_empty());
    let reply = block_on(lfs.upload(&oid, None, b"hello".to_vec()));
    assert_eq!(reply.status, 411);
}

#[test]
fn verify_checks_the_stored_size() {
    let lfs = lfs(small());
    assert_eq!(put(&lfs, b"hello"), 200);
    let oid = Oid::of(b"hello");
    let verify = |size: u64| {
        let body = json!({"oid": oid.as_str(), "size": size}).to_string();
        block_on(lfs.verify(body.as_bytes())).status
    };
    assert_eq!(verify(5), 200);
    assert_eq!(verify(4), 422);
    let missing = json!({"oid": Oid::of(b"x").as_str(), "size": 1}).to_string();
    assert_eq!(block_on(lfs.verify(missing.as_bytes())).status, 404);
}

#[test]
fn downloads_return_the_bytes_and_their_length() {
    let lfs = lfs(small());
    assert_eq!(put(&lfs, b"hello"), 200);
    let reply = block_on(lfs.download(&Oid::of(b"hello")));
    assert_eq!(reply.status, 200);
    match reply.body {
        ReplyBody::Object { size, body } => {
            assert_eq!(size, 5);
            assert_eq!(body, b"hello");
        }
        other => panic!("expected an object, got {other:?}"),
    }
    assert_eq!(block_on(lfs.download(&Oid::of(b"nope"))).status, 404);
}

#[test]
fn objects_are_kept_under_the_sharded_key() {
    let lfs = lfs(small());
    assert_eq!(put(&lfs, b"hello"), 200);
    let oid = Oid::of(b"hello");
    assert_eq!(lfs.store.keys(), vec![format!("2c/f2/{oid}")]);
}
