//! **Retired 2026-12-15, unused:** Jim chose Auth0-native email
//! verification (the Post-Login Action in `auth0.rs` ends an unverified
//! sign-in with a plain message; Auth0 sends its own verification email
//! through a real sender). These resources stay through the 7-day grace;
//! `infra/issues/delete-verify-email-check-flow.md` deletes them.
//!
//! Verifying an email inside sign-in, in the `auth0` stack (Jim,
//! 2026-12-15: "make that error much more clear and also have it part of
//! the auth flow so it's clear it's an auth problem not an app problem").
//!
//! A management sign-in needs a verified email: the Post-Login Action
//! adds the email claim only for one. When Auth0 says the email isn't
//! verified, the Post-Login Action in `auth0.rs` shows this Auth0 Form on
//! the sign-in page instead of letting the app refuse later:
//!
//! 1. the **send** Flow asks Auth0 to email its own verification link
//!    (`POST /api/v2/jobs/verification-email`), which Auth0's built-in
//!    email sender delivers on the Free plan;
//! 2. the form says where the link went and waits;
//! 3. **Continue** hands back to the Action, which lets the sign-in carry
//!    on once the email is verified, or says plainly to open the link and
//!    sign in again.
//!
//! Jim first chose a code typed on the page, but a Flow's own email step
//! needs a tenant email provider, which we don't have, so no code arrived
//! (2026-12-15); he then chose Auth0's own link.
//!
//! The vault connection is made here empty: Infra Mint fills it with a
//! Machine to Machine app that holds only `update:users` (the
//! `auth0-verify-email` credential in `docs/secrets.toml`), so no secret is
//! ever in git or state.

use crate::tfschema::auth0::{BuildFlow, BuildFlowVaultConnection, BuildForm, BuildForm_Languages};
use serde_json::{Value, json};
use terrars::{PrimExpr, PrimField};

/// The vault connection's name; Infra Mint finds it by this name.
pub const VAULT_CONNECTION_NAME: &str = "jimhillr-verify-email";

const VAULT_ID: &str = "__VAULT_CONNECTION_ID__";
const SEND_FLOW_ID: &str = "__SEND_FLOW_ID__";

/// `text` as an HCL quoted string: terrars' `expr_lit` leaves newlines
/// raw, which OpenTofu refuses inside quotes.
fn hcl_string(text: &str) -> String {
    let mut out = String::from("\"");
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '$' | '%' if chars.peek() == Some(&'{') => {
                out.push(c);
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `value` as the auth0 provider writes JSON it reads back: Go escapes `<`,
/// `>` and `&`. The provider compares a JSON list as text, so the same list
/// written plainly was a change on every plan.
fn as_auth0_reads(value: &Value) -> String {
    value
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

/// `text` with each placeholder replaced, at apply time, by its resource's
/// ID (OpenTofu's `replace`), since a `${...}` written in a string is
/// escaped as text.
pub fn with_ids(
    stack: &terrars::Stack,
    text: String,
    ids: Vec<(&str, PrimExpr<String>)>,
) -> PrimField<String> {
    let mut expr: PrimExpr<String> = stack.expr(hcl_string(&text));
    for (placeholder, id) in ids {
        expr = stack
            .func("replace")
            .a(expr)
            .a(placeholder.to_string())
            .a(id)
            .into();
    }
    expr.into()
}

/// The send Flow's one action: Auth0 emails its verification link to the
/// person signing in, and only to them.
fn send_actions(connection_id: &str) -> Value {
    json!([
        {
            "id": "send_link",
            "alias": "Email Auth0's verification link",
            "type": "AUTH0",
            "action": "SEND_REQUEST",
            "allow_failure": false,
            "mask_output": true,
            "params": {
                "connection_id": connection_id,
                "pathname": "/api/v2/jobs/verification-email",
                "method": "POST",
                "payload": { "user_id": "{{context.user.user_id}}" }
            }
        }
    ])
}

/// The form's nodes: send the link, then say where it went.
fn nodes(send_flow: &str) -> Value {
    json!([
        {
            "id": "send",
            "type": "FLOW",
            "alias": "Send the link",
            "coordinates": { "x": 300, "y": 0 },
            "config": { "flow_id": send_flow, "next_node": "open_link" }
        },
        {
            "id": "open_link",
            "type": "STEP",
            "alias": "Open the link",
            "coordinates": { "x": 600, "y": 0 },
            "config": {
                "components": [
                    {
                        "id": "why",
                        "category": "BLOCK",
                        "type": "RICH_TEXT",
                        "config": {
                            "content": "<h2>Verify your email</h2><p>Your jimhillr account's email isn't verified yet, so this sign-in needs one more step. We just emailed a link to <b>{{context.user.email}}</b>.</p><p>Open that link, then come back here and press <b>Continue</b>.</p><p>No email after a few minutes? Check your spam folder, or close this page and sign in again to get a new link.</p>"
                        }
                    },
                    {
                        "id": "continue",
                        "category": "BLOCK",
                        "type": "NEXT_BUTTON",
                        "config": { "text": "Continue" }
                    }
                ],
                "next_node": "$ending"
            }
        }
    ])
}

/// Add the vault connection, the send Flow and the Form; answers the
/// form's ID.
pub fn add(stack: &mut terrars::Stack) -> PrimExpr<String> {
    let vault = BuildFlowVaultConnection {
        tf_id: "verify_email".into(),
        app_id: "AUTH0".into(),
        name: VAULT_CONNECTION_NAME.into(),
    }
    .build(stack)
    // Auth0 writes this display label itself once Infra Mint fills the
    // connection. The provider can't clear it, so leaving it unset was a
    // change on every plan. Only the label: any other attribute still shows.
    .ignore_changes_to_attr("account_name");

    let send = BuildFlow {
        tf_id: "verify_email_send".into(),
        name: "jimhillr verify email: send the link".into(),
    }
    .build(stack);
    let actions = with_ids(
        stack,
        send_actions(VAULT_ID).to_string(),
        vec![(VAULT_ID, vault.id())],
    );
    let send = send.set_actions(actions);

    // The old code-check Flow: nothing calls it, and it stays
    // through the 7-day grace before a delete (standards/docs/resources.md);
    // infra/issues/delete-verify-email-check-flow.md removes it. Its
    // actions are ignored, not set to `[]`: the provider drops an empty list
    // from its request, so Auth0 still holds the old code check and every
    // plan emptied it again. Only a delete takes them away.
    BuildFlow {
        tf_id: "verify_email_check".into(),
        name: "jimhillr verify email: retired".into(),
    }
    .build(stack)
    .ignore_changes_to_attr("actions");

    let form_nodes = with_ids(
        stack,
        as_auth0_reads(&nodes(SEND_FLOW_ID)),
        vec![(SEND_FLOW_ID, send.id())],
    );
    let form = BuildForm {
        tf_id: "verify_email".into(),
        name: "jimhillr verify email".into(),
    }
    .build(stack)
    .set_start(json!({ "next_node": "send", "coordinates": { "x": 0, "y": 0 } }).to_string())
    .set_nodes(form_nodes)
    .set_ending(json!({ "resume_flow": true, "coordinates": { "x": 900, "y": 0 } }).to_string())
    .set_languages(vec![
        BuildForm_Languages {}
            .build()
            .set_default("en")
            .set_primary("en"),
    ]);
    form.id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hcl_strings_escape_quotes_newlines_and_templates() {
        assert_eq!(
            hcl_string("a \"b\"\n${x} %{y} \\"),
            "\"a \\\"b\\\"\\n$${x} %%{y} \\\\\""
        );
    }

    #[test]
    fn json_is_written_as_the_provider_reads_it_back() -> anyhow::Result<()> {
        let value = json!([{ "content": "<b>a & b</b>" }]);
        let text = as_auth0_reads(&value);
        assert_eq!(
            text,
            r#"[{"content":"\u003cb\u003ea \u0026 b\u003c/b\u003e"}]"#
        );
        assert_eq!(serde_json::from_str::<Value>(&text)?, value);
        Ok(())
    }

    #[test]
    fn the_link_goes_only_to_the_person_signing_in() {
        let send = send_actions(VAULT_ID);
        assert_eq!(send.as_array().map(Vec::len), Some(1));
        assert_eq!(send[0]["type"], "AUTH0");
        assert_eq!(send[0]["action"], "SEND_REQUEST");
        assert_eq!(send[0]["params"]["connection_id"], VAULT_ID);
        assert_eq!(send[0]["params"]["method"], "POST");
        assert_eq!(
            send[0]["params"]["pathname"],
            "/api/v2/jobs/verification-email"
        );
        assert_eq!(
            send[0]["params"]["payload"],
            json!({ "user_id": "{{context.user.user_id}}" })
        );
        assert_eq!(send[0]["mask_output"], true);
    }

    #[test]
    fn the_form_sends_the_link_then_waits_for_continue() {
        let nodes = nodes("send-id");
        assert_eq!(nodes[0]["config"]["flow_id"], "send-id");
        assert_eq!(nodes[0]["config"]["next_node"], "open_link");
        assert_eq!(nodes[1]["config"]["next_node"], "$ending");
        assert_eq!(nodes[1]["config"]["components"][1]["type"], "NEXT_BUTTON");
    }
}
