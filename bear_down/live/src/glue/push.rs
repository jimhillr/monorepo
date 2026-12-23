//! `GET /v1/live/socket`: the pushed scores (`src/push.rs`). The Worker
//! checks the pass and the page's `Origin` and hands the upgrade to the
//! `Scoreboard` object, which holds the sockets with the Hibernation API,
//! so an idle object sleeps while fans stay connected.

use pay_gate::client::Client;
use serde::{Deserialize, Serialize};
use worker::{Env, Headers, Request, RequestInit, Response, Result, WebSocket, WebSocketPair};

use super::{
    ADDRESS_HEADER, BOARD, CLIENT_HEADER, Scoreboard, checked_token, json_status, scoreboard_stub,
    site_only, slow_down, text, var,
};
use crate::board;
use crate::budget::{Allowance, DEFAULT_PAGE_POLL};
use crate::format::Scoreboard as File;
use crate::push::{self, Mode};

/// The checked pass's `cb`, the keyed hash of the client it is for, travels
/// to the object in this header and is the socket's tag, so a client's open
/// sockets are counted even after the object has slept. It goes when the
/// socket does. (A new day's pass key gives a new hash, so for an hour a
/// client may hold twice its sockets.)
const CLIENT_TAG_HEADER: &str = "X-Jimhillr-Client-Tag";
const PROTOCOL_HEADER: &str = "Sec-WebSocket-Protocol";

/// What the object keeps with each socket while it sleeps.
#[derive(Serialize, Deserialize)]
struct Opened {
    /// Seconds since 1970; a float, as JavaScript keeps it.
    at: f64,
}

/// The `LIVE_PUSH` switch.
pub(super) fn mode(env: &Env) -> Mode {
    Mode::named(&var(env, "LIVE_PUSH"))
}

/// The Worker's side: refuse here whatever can be refused, at no Durable
/// Object request, then hand the upgrade over.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the scoreboard Durable Object (no network)"
)]
pub(super) async fn connect(req: &Request, env: &Env) -> Result<Response> {
    if mode(env) == Mode::Off {
        return text("not found\n", 404, "no-store");
    }
    let offered = req.headers().get(PROTOCOL_HEADER)?;
    let pass = match checked_token(push::offered_pass(offered.as_deref()), req, env).await? {
        Ok(pass) => pass,
        Err(refusal) => return Ok(refusal),
    };
    if req.headers().get("Origin")?.as_deref() != Some(var(env, "ALLOWED_ORIGIN").as_str()) {
        return site_only(req, env);
    }
    let upgrade = req.headers().get("Upgrade")?.unwrap_or_default();
    if !upgrade.eq_ignore_ascii_case("websocket") {
        return text("a WebSocket only\n", 426, "no-store");
    }
    let h = Headers::new();
    h.set("Upgrade", "websocket")?;
    h.set(CLIENT_TAG_HEADER, &pass.cb)?;
    if let Some(ip) = req.headers().get(ADDRESS_HEADER)? {
        h.set(CLIENT_HEADER, &ip)?;
    }
    let mut init = RequestInit::new();
    init.with_headers(h);
    let inner = Request::new_with_init("https://scoreboard/socket", &init)?;
    let mut answer = scoreboard_stub(env)?.fetch_with_request(inner).await?;
    if answer.status_code() == 101 {
        return Ok(answer);
    }
    let status = answer.status_code();
    json_status(answer.text().await?, status, req, env)
}

fn refuse(error: &str, status: u16) -> Result<Response> {
    let body = serde_json::json!({ "error": error }).to_string();
    Ok(Response::ok(body)?.with_status(status))
}

impl Scoreboard {
    /// `/socket`: counts the connect against the client and the breaker,
    /// accepts it and sends the current file at once.
    pub(super) async fn socket(
        &self,
        req: &Request,
        client: &Client,
        now: u64,
    ) -> Result<Response> {
        let tag = req.headers().get(CLIENT_TAG_HEADER)?.unwrap_or_default();
        let Some(file) = self.load::<File>(BOARD).await? else {
            return refuse("nothing_on", 409);
        };
        let file = self.pushed(&file, now);
        if file.push.is_none() {
            return refuse("nothing_on", 409);
        }
        let mine = self.state.get_websockets_with_tag(&tag).len();
        if !push::room(self.state.get_websockets().len(), mine)
            || !self.clients(now)?.connect(client, now)
        {
            return slow_down();
        }
        if matches!(self.count(now).await?, Allowance::Paused { .. }) {
            return refuse("paused", 503);
        }
        let pair = WebSocketPair::new()?;
        self.state.accept_websocket_with_tags(&pair.server, &[&tag]);
        #[expect(clippy::cast_precision_loss, reason = "seconds since 1970 fit an f64")]
        let at = now as f64;
        pair.server.serialize_attachment(Opened { at })?;
        pair.server.send(&file)?;
        let h = Headers::new();
        h.set(PROTOCOL_HEADER, push::PROTOCOL)?;
        Ok(Response::from_websocket(pair.client)?.with_headers(h))
    }

    /// The stored file as a connected page gets it. Never "paused": the
    /// breaker counts connects, not pushes, so once it is spent the fans who
    /// are connected keep their scores.
    fn pushed(&self, stored: &File, now: u64) -> File {
        let page_poll = DEFAULT_PAGE_POLL;
        let mut file = board::serve(stored, Allowance::Serve { page_poll }, now);
        file.push = push::offer(mode(&self.env), &file.games, now);
        file
    }

    /// Sends `stored` to every connected page, after each poll. Closes the
    /// sockets that have had their hour, and all of them once nothing is on.
    /// A socket that fails is gone already: its page asks again by itself.
    pub(super) fn push_all(&self, stored: &File, now: u64) -> Result<()> {
        let sockets = self.state.get_websockets();
        if sockets.is_empty() {
            return Ok(());
        }
        let file = self.pushed(stored, now);
        let body = serde_json::to_string(&file)?;
        for socket in sockets {
            let _ = socket.send_with_str(&body);
            if file.push.is_none() || push::expired(opened_at(&socket), now) {
                let _ = socket.close(Some(push::CLOSE_DONE), Some("done"));
            }
        }
        Ok(())
    }
}

/// A page sends nothing, since incoming messages are what Cloudflare bills:
/// a socket that does is closed.
pub(super) fn spoke(socket: &WebSocket) -> Result<()> {
    socket.close(Some(push::CLOSE_SPOKE), Some("send nothing"))
}

fn opened_at(socket: &WebSocket) -> Option<u64> {
    let opened = socket.deserialize_attachment::<Opened>().ok().flatten()?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "seconds since 1970, written by us"
    )]
    Some(opened.at as u64)
}
