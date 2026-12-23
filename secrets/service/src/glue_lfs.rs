//! Serves the Git LFS batch API at `/lfs` to an authorized agent session
//! (`crate::lfs_relay`), from the LFS store's R2 bucket bound as `LFS`.
//! Built only for wasm.

use worker::{Env, Request, Response, Result, console_log};

use crate::glue::json_err;
use crate::lfs_relay::BASE;

/// The caller is already authorized. Logs the method and status, never an
/// object ID.
pub async fn handle(req: Request, env: &Env, rest: &str) -> Result<Response> {
    let Ok(bucket) = env.bucket("LFS") else {
        return json_err(503, "the LFS store is not bound (forge/lfs_worker)");
    };
    let method = req.method();
    let response = forge_lfs::worker_host::serve(req, bucket, BASE, rest).await?;
    console_log!(
        "lfs relay: {} answered {}",
        method.as_ref(),
        response.status_code()
    );
    Ok(response)
}
