//! Keeps a bundle ([`crate::bundle`] has the rules): the job's token, then
//! its body streamed straight into the private bucket, which checks the
//! hash. Nothing reads the body before the token is checked.

use std::collections::HashMap;

use serde_json::json;
use worker::{Conditional, Data, Env, Request, Response, Result, console_log};

use crate::bundle::{self, AUDIENCE, Bundle, MAX_BYTES, Refused, SHA_HEADER};

/// The bucket's binding (wrangler.toml).
pub const BUCKET: &str = "BUNDLES";

fn refuse(refused: &Refused) -> Result<Response> {
    match refused {
        Refused::Unreadable(why) => Response::error(*why, 400),
        Refused::TooLarge => Response::error(format!("over {MAX_BYTES} bytes"), 413),
        Refused::OtherCommit => Response::error("the token is for another commit", 403),
    }
}

/// `PUT /bundles/<commit>/<project>`: 201 when it is kept now, 200 when this
/// commit's bundle already was. The first one stays, so a commit never
/// means two bundles.
pub async fn keep(req: &Request, env: &Env) -> Result<Response> {
    let header = |name: &str| req.headers().get(name).ok().flatten();
    let (sha, length) = (header(SHA_HEADER), header("content-length"));
    let bundle = match bundle::read(&req.path(), sha.as_deref(), length.as_deref()) {
        Ok(bundle) => bundle,
        Err(refused) => return refuse(&refused),
    };
    let token = header("authorization").unwrap_or_default();
    let token = token.strip_prefix("Bearer ").unwrap_or_default();
    let mut pin = bundle::pin();
    // The end-to-end test signs its own tokens, on the machine it runs on.
    if env.var("CONFORMANCE").is_ok() {
        pin.keys = format!("{}/keys/github", env.var("STAND_IN_CLOUD")?);
    }
    let job = match forge_oidc::verify(token, &[pin], AUDIENCE).await? {
        Ok(job) => job,
        Err(why) => {
            console_log!("bundle refused: {why}");
            return Response::error("the token is not accepted", 401);
        }
    };
    if let Err(refused) = bundle.is_from(&job) {
        return refuse(&refused);
    }
    let Some(body) = req.inner().body() else {
        return Response::error("no bundle", 400);
    };
    store(env, &bundle, job.claim("run_id").unwrap_or_default(), body).await
}

async fn store(
    env: &Env,
    bundle: &Bundle,
    run: &str,
    body: web_sys::ReadableStream,
) -> Result<Response> {
    let bucket = env.bucket(BUCKET)?;
    let key = bundle.key();
    let sha256 = bundle::hex(&bundle.sha256);
    let about = HashMap::from([
        ("project".to_owned(), bundle.project.to_string()),
        ("commit".to_owned(), bundle.commit.clone()),
        ("sha256".to_owned(), sha256.clone()),
        ("run".to_owned(), run.to_owned()),
    ]);
    let none_yet = Conditional {
        etag_matches: None,
        etag_does_not_match: Some("*".into()),
        uploaded_before: None,
        uploaded_after: None,
    };
    let put = bucket
        .put(&key, Data::ReadableStream(body))
        .custom_metadata(about)
        .sha256(bundle.sha256)
        .only_if(none_yet)
        .execute()
        .await;
    let (status, sha256, size) = match put {
        Ok(Some(kept)) => (201, sha256, kept.size()),
        Ok(None) => {
            let Some(held) = bucket.head(&key).await? else {
                return Response::error("not kept; try again", 503);
            };
            let sha256 = held.custom_metadata()?.remove("sha256");
            (200, sha256.unwrap_or_default(), held.size())
        }
        Err(e) => {
            console_log!("bundle {key} not kept: {e}");
            return Response::error(
                "not kept: the bytes don't match the hash, or try again",
                422,
            );
        }
    };
    console_log!("bundle {key} {status} {sha256} {size} bytes");
    let answer = json!({ "key": key, "sha256": sha256, "bytes": size });
    Ok(Response::from_json(&answer)?.with_status(status))
}
