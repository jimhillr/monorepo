//! [`S3Store`] against a pretend S3: a [`Transport`] that keeps each request
//! and answers from a list. The real wire is tested against Garage by the
//! `test:garage` task; this checks what we send and how we read each answer.

use std::cell::RefCell;
use std::collections::VecDeque;

use pollster::block_on;

use super::*;
use crate::store::{PutError, Store};

/// One answer: status, `Content-Length` and body, or no answer at all.
type Answer = Result<(u16, Option<u64>, &'static str), &'static str>;

#[derive(Default)]
struct PretendS3 {
    answers: RefCell<VecDeque<Answer>>,
    seen: RefCell<Vec<HttpRequest<Vec<u8>>>>,
}

impl Transport for PretendS3 {
    type Body = Vec<u8>;
    type Download = Vec<u8>;

    fn now_unix(&self) -> u64 {
        1_797_033_600
    }

    async fn send(&self, request: HttpRequest<Vec<u8>>) -> Result<HttpResponse<Vec<u8>>, String> {
        self.seen.borrow_mut().push(request);
        let answer = self.answers.borrow_mut().pop_front();
        let (status, content_length, body) = answer.expect("one more request than answers")?;
        Ok(HttpResponse {
            status,
            content_length,
            body: body.as_bytes().to_vec(),
        })
    }

    async fn read_all(&self, body: Vec<u8>) -> Result<Vec<u8>, String> {
        Ok(body)
    }
}

fn config() -> S3Config {
    S3Config {
        endpoint: "https://s3.example".to_owned(),
        bucket: "lfs-objects".to_owned(),
        region: "auto".to_owned(),
        credentials: Credentials {
            access_key_id: "key-id".to_owned(),
            secret_access_key: "not-a-real-key".to_owned(),
        },
    }
}

fn store(answers: &[Answer]) -> S3Store<PretendS3> {
    let s3 = PretendS3 {
        answers: RefCell::new(answers.iter().copied().collect()),
        ..PretendS3::default()
    };
    S3Store::new(config(), s3).expect("a good config")
}

fn header<'a>(request: &'a HttpRequest<Vec<u8>>, name: &str) -> Option<&'a str> {
    let found = request.headers.iter().find(|(n, _)| n == name);
    found.map(|(_, value)| value.as_str())
}

const DENIED: &str = "<Error><Code>AccessDenied</Code><Message>no</Message></Error>";

#[test]
fn a_bad_endpoint_or_bucket_is_refused() {
    let with = |endpoint: &str, bucket: &str| {
        let config = S3Config {
            endpoint: endpoint.to_owned(),
            bucket: bucket.to_owned(),
            ..config()
        };
        S3Store::new(config, PretendS3::default()).err()
    };
    assert_eq!(with("http://127.0.0.1:3900", "lfs"), None);
    for endpoint in ["s3.example", "https://", "https://s3.example/path"] {
        let error = with(endpoint, "lfs").expect("refused");
        assert!(error.contains("S3 endpoint"), "{error}");
    }
    for bucket in ["ab", "Upper", "a/b"] {
        let error = with("https://s3.example", bucket).expect("refused");
        assert!(error.contains("not an S3 bucket name"), "{error}");
    }
}

#[test]
fn stat_reads_the_size_or_that_it_is_missing() {
    let oid = Oid::of(b"hello");
    let store = store(&[
        Ok((200, Some(5), "")),
        Ok((404, None, "")),
        Ok((200, None, "")),
        Ok((403, None, DENIED)),
        Err("no route"),
    ]);
    assert_eq!(block_on(store.stat(&oid)), Ok(Some(5)));
    assert_eq!(block_on(store.stat(&oid)), Ok(None));
    let error = |text: &str| Err(StoreError(text.to_owned()));
    assert_eq!(
        block_on(store.stat(&oid)),
        error("S3 HEAD sent no Content-Length")
    );
    assert_eq!(
        block_on(store.stat(&oid)),
        error("S3 HEAD answered 403 AccessDenied")
    );
    assert_eq!(block_on(store.stat(&oid)), error("no route"));

    let seen = store.transport.seen.borrow();
    assert_eq!(seen[0].method, "HEAD");
    assert_eq!(
        seen[0].url,
        format!("https://s3.example/lfs-objects/{}", oid.key())
    );
    assert!(header(&seen[0], "authorization").is_some_and(|a| a.starts_with("AWS4-HMAC-SHA256 ")));
}

#[test]
fn an_upload_is_signed_with_the_object_id_as_its_hash() {
    let oid = Oid::of(b"hello");
    let store = store(&[Ok((200, None, ""))]);
    assert_eq!(block_on(store.put(&oid, 5, b"hello".to_vec())), Ok(()));
    let seen = store.transport.seen.borrow();
    assert_eq!(seen[0].method, "PUT");
    assert_eq!(header(&seen[0], "x-amz-content-sha256"), Some(oid.as_str()));
    assert_eq!(header(&seen[0], "content-length"), Some("5"));
    assert_eq!(seen[0].body, Some((5, b"hello".to_vec())));
}

#[test]
fn an_upload_s3_refuses_says_why() {
    let oid = Oid::of(b"hello");
    let garage = "<Error><Code>InvalidDigest</Code><Message>SHA256 checksum verification failed</Message></Error>";
    let store = store(&[
        Ok((400, None, garage)),
        Ok((
            400,
            None,
            "<Error><Code>IncompleteBody</Code><Message>short</Message></Error>",
        )),
        Ok((503, None, "<Error><Code>SlowDown</Code></Error>")),
        Err("no route"),
    ]);
    let put = || block_on(store.put(&oid, 5, b"jello".to_vec()));
    assert_eq!(put(), Err(PutError::HashMismatch));
    assert_eq!(put(), Err(PutError::SizeMismatch));
    let failed = |text: &str| Err(PutError::Store(StoreError(text.to_owned())));
    assert_eq!(put(), failed("S3 PUT answered 503 SlowDown"));
    assert_eq!(put(), failed("no route"));
}

#[test]
fn a_download_hands_back_the_size_and_bytes() {
    let oid = Oid::of(b"hello");
    let store = store(&[
        Ok((200, Some(5), "hello")),
        Ok((404, None, "")),
        Ok((200, None, "hello")),
        Ok((500, None, "not xml")),
    ]);
    assert_eq!(block_on(store.get(&oid)), Ok(Some((5, b"hello".to_vec()))));
    assert_eq!(block_on(store.get(&oid)), Ok(None));
    let error = |text: &str| Err(StoreError(text.to_owned()));
    assert_eq!(
        block_on(store.get(&oid)),
        error("S3 GET sent no Content-Length")
    );
    assert_eq!(block_on(store.get(&oid)), error("S3 GET answered 500 "));
}

#[test]
fn used_bytes_adds_up_every_page_of_the_listing() {
    let first = "<ListBucketResult><IsTruncated>true</IsTruncated><Contents><Size>5</Size></Contents><Contents><Size>7</Size></Contents><NextContinuationToken>a/b=</NextContinuationToken></ListBucketResult>";
    let last = "<ListBucketResult><IsTruncated>false</IsTruncated><Contents><Size>30</Size></Contents></ListBucketResult>";
    let store = store(&[
        Ok((200, None, first)),
        Ok((200, None, last)),
        Ok((403, None, DENIED)),
    ]);
    assert_eq!(block_on(store.used_bytes()), Ok(42));
    assert_eq!(
        block_on(store.used_bytes()),
        Err(StoreError("S3 list answered 403 AccessDenied".to_owned()))
    );
    let seen = store.transport.seen.borrow();
    assert_eq!(seen[0].url, "https://s3.example/lfs-objects?list-type=2");
    assert_eq!(
        seen[1].url,
        "https://s3.example/lfs-objects?continuation-token=a%2Fb%3D&list-type=2"
    );
}
