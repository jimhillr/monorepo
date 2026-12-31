//! A small product for the end-to-end test: signed-in people keep notes,
//! and it takes part in deletion exactly as a real product does. Built
//! only with the `stand-in` feature, never deployed.

use auth_sdk_account::product::{Account, OwnedTables, route};
use auth_sdk_account::wire::Why;
use auth_sdk_token_check::Policy;
use product_db::{Insert, ProductDb, Select, Table};
use serde::Deserialize;
use worker::{Context, Env, Method, Request, Response, Result, event};

/// Its one table, as `tests/stand_in/migrations` makes it.
static NOTES: Table = Table {
    name: "notes",
    columns: &[
        product_db::Column::new("id", product_db::Kind::Text),
        product_db::Column::owner("sub", product_db::Kind::Text),
    ],
    key: &["id"],
    indexes: &[product_db::Index {
        name: "notes_by_sub",
        columns: &["sub"],
    }],
};

#[derive(Deserialize)]
struct Note {
    id: String,
}

fn failed(e: impl std::fmt::Display) -> worker::Error {
    e.to_string().into()
}

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let db = ProductDb::open(&env).map_err(failed)?;
    let now_ms = worker::Date::now().as_millis();
    let handler = OwnedTables {
        store: &db,
        tables: &[&NOTES],
        // A real product uses a random ID; one test account needs one name.
        record_id: &format!("record-{now_ms}"),
        now_ms,
    };
    let account = Account {
        service: env.service("ACCOUNT")?,
        product: "stand_in".to_owned(),
    };
    if let Some(answer) = route(&mut req, &account, &handler).await {
        return answer;
    }

    let policy = Policy {
        issuer: env.var("AUTH0_ISSUER")?.to_string(),
        audience: env.var("AUTH0_AUDIENCE")?.to_string(),
        permission: None,
    };
    let token = req.headers().get("Authorization")?;
    let user = match auth_sdk_token_check::check(&policy, token.as_deref()).await {
        Ok(user) => user,
        Err(rejection) => return Response::error(rejection.reason(), rejection.status()),
    };
    if handler.closed(&user.sub).await.map_err(failed)? {
        return Response::error("this account is deleted", 403);
    }
    match (req.path().as_str(), req.method()) {
        // Every note there is, whoever's, so the test sees what is left.
        ("/notes", Method::Get) => {
            let all = Select::all(&NOTES).columns(&["id"]);
            let notes: Vec<Note> = db.all(&all).await.map_err(failed)?;
            let ids: Vec<String> = notes.into_iter().map(|n| n.id).collect();
            Response::ok(ids.join(","))
        }
        ("/notes", Method::Post) => {
            let note = Insert::row(&NOTES)
                .value("id", req.text().await?)
                .value("sub", user.sub);
            db.write(&[note.into()]).await.map_err(failed)?;
            Response::ok("kept")
        }
        // Lookups, by an ID or an address in the body.
        ("/email", Method::Post) => {
            let found = account.email_of(&req.text().await?, Why::Notice).await?;
            Response::ok(found.unwrap_or_else(|| "nothing".to_owned()))
        }
        ("/account", Method::Post) => {
            let found = account.account_with(&req.text().await?).await?;
            Response::ok(found.unwrap_or_else(|| "nothing".to_owned()))
        }
        _ => Response::error("not found", 404),
    }
}
