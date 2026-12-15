//! Verifying an email inside sign-in, in the `auth0` stack (Jim,
//! 2026-12-15: "make that error much more clear and also have it part of
//! the auth flow so it's clear it's an auth problem not an app problem";
//! he chose "Code on Auth0's sign-in page" on a decision card).
//!
//! A management sign-in needs a verified email: the Post-Login Action
//! adds the email claim only for one. When Auth0 says the email isn't
//! verified, the Post-Login Action in `auth0.rs` shows this Auth0 Form on
//! the sign-in page instead of letting the app refuse later:
//!
//! 1. the **send** Flow makes a six-digit one-time code and emails it to
//!    the account's address with the tenant's email provider;
//! 2. the form asks for the code;
//! 3. the **check** Flow verifies it and marks the email verified, through
//!    the vault connection, then sign-in carries on.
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

/// The one-time code's reference: the person signing in, so a code works
/// only for the account it was sent to.
const CODE_REFERENCE: &str = "verify-email-{{context.user.user_id}}";

/// Where the form's ID goes in the Post-Login Action's code; [`with_ids`]
/// puts it in at apply time.
pub const FORM_ID: &str = "__VERIFY_FORM_ID__";

const VAULT_ID: &str = "__VAULT_CONNECTION_ID__";
const SEND_FLOW_ID: &str = "__SEND_FLOW_ID__";
const CHECK_FLOW_ID: &str = "__CHECK_FLOW_ID__";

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

/// The send Flow's actions: make a code, email it.
fn send_actions() -> Value {
    json!([
        {
            "id": "generate_code",
            "alias": "Make a one-time code",
            "type": "OTP",
            "action": "GENERATE_CODE",
            "allow_failure": false,
            "mask_output": true,
            "params": { "reference": CODE_REFERENCE, "length": 6 }
        },
        {
            "id": "send_code",
            "alias": "Email the code",
            "type": "AUTH0",
            "action": "SEND_EMAIL",
            "allow_failure": false,
            "mask_output": true,
            "params": {
                "to": "{{context.user.email}}",
                "subject": "Your jimhillr verification code",
                "body": "<p>Your code to verify this email for your jimhillr account is <b>{{actions.generate_code.code}}</b>.</p><p>It works for a few minutes. If you didn't try to sign in, you can ignore this email.</p>"
            }
        }
    ])
}

/// The check Flow's actions: verify the code, then mark the email verified.
fn check_actions(connection_id: &str) -> Value {
    json!([
        {
            "id": "verify_code",
            "alias": "Check the code",
            "type": "OTP",
            "action": "VERIFY_CODE",
            "allow_failure": false,
            "mask_output": true,
            "params": { "reference": CODE_REFERENCE, "code": "{{fields.code}}" }
        },
        {
            "id": "mark_verified",
            "alias": "Mark the email verified",
            "type": "AUTH0",
            "action": "UPDATE_USER",
            "allow_failure": false,
            "mask_output": true,
            "params": {
                "connection_id": connection_id,
                "user_id": "{{context.user.user_id}}",
                "changes": { "email_verified": true }
            }
        }
    ])
}

/// The form's nodes: send the code, ask for it, check it.
fn nodes(send_flow: &str, check_flow: &str) -> Value {
    json!([
        {
            "id": "send",
            "type": "FLOW",
            "alias": "Send a code",
            "coordinates": { "x": 300, "y": 0 },
            "config": { "flow_id": send_flow, "next_node": "enter_code" }
        },
        {
            "id": "enter_code",
            "type": "STEP",
            "alias": "Enter the code",
            "coordinates": { "x": 600, "y": 0 },
            "config": {
                "components": [
                    {
                        "id": "why",
                        "category": "BLOCK",
                        "type": "RICH_TEXT",
                        "config": {
                            "content": "<h2>Verify your email</h2><p>Your jimhillr account's email isn't verified yet, so this sign-in needs one more step. We just emailed a six-digit code to <b>{{context.user.email}}</b>. Enter it here to finish signing in.</p><p>No email after a few minutes? Check your spam folder, or close this page and sign in again for a new code.</p>"
                        }
                    },
                    {
                        "id": "code",
                        "category": "FIELD",
                        "type": "TEXT",
                        "label": "Verification code",
                        "required": true,
                        "sensitive": false,
                        "config": { "min_length": 6, "max_length": 6, "multiline": false }
                    },
                    {
                        "id": "verify",
                        "category": "BLOCK",
                        "type": "NEXT_BUTTON",
                        "config": { "text": "Verify and continue" }
                    }
                ],
                "next_node": "check"
            }
        },
        {
            "id": "check",
            "type": "FLOW",
            "alias": "Check the code",
            "coordinates": { "x": 900, "y": 0 },
            "config": { "flow_id": check_flow, "next_node": "$ending" }
        }
    ])
}

/// Add the vault connection, the two Flows and the Form; answers the
/// form's ID.
pub fn add(stack: &mut terrars::Stack) -> PrimExpr<String> {
    let vault = BuildFlowVaultConnection {
        tf_id: "verify_email".into(),
        app_id: "AUTH0".into(),
        name: VAULT_CONNECTION_NAME.into(),
    }
    .build(stack);

    let send = BuildFlow {
        tf_id: "verify_email_send".into(),
        name: "jimhillr verify email: send a code".into(),
    }
    .build(stack);
    let actions = with_ids(stack, send_actions().to_string(), vec![]);
    let send = send.set_actions(actions);
    let check = BuildFlow {
        tf_id: "verify_email_check".into(),
        name: "jimhillr verify email: check the code".into(),
    }
    .build(stack);
    let actions = with_ids(
        stack,
        check_actions(VAULT_ID).to_string(),
        vec![(VAULT_ID, vault.id())],
    );
    let check = check.set_actions(actions);

    let form_nodes = with_ids(
        stack,
        nodes(SEND_FLOW_ID, CHECK_FLOW_ID).to_string(),
        vec![(SEND_FLOW_ID, send.id()), (CHECK_FLOW_ID, check.id())],
    );
    let form = BuildForm {
        tf_id: "verify_email".into(),
        name: "jimhillr verify email".into(),
    }
    .build(stack)
    .set_start(json!({ "next_node": "send", "coordinates": { "x": 0, "y": 0 } }).to_string())
    .set_nodes(form_nodes)
    .set_ending(json!({ "resume_flow": true, "coordinates": { "x": 1200, "y": 0 } }).to_string())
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
    fn the_code_is_tied_to_the_account_and_marks_only_email_verified() {
        let send = send_actions();
        assert_eq!(send[0]["action"], "GENERATE_CODE");
        assert_eq!(send[0]["params"]["reference"], CODE_REFERENCE);
        assert_eq!(send[1]["params"]["to"], "{{context.user.email}}");
        assert!(
            send[1]["params"]["body"]
                .as_str()
                .unwrap_or_default()
                .contains("{{actions.generate_code.code}}")
        );
        let check = check_actions(VAULT_ID);
        assert_eq!(check[0]["action"], "VERIFY_CODE");
        assert_eq!(check[0]["params"]["reference"], CODE_REFERENCE);
        assert_eq!(check[0]["allow_failure"], false);
        assert_eq!(check[1]["action"], "UPDATE_USER");
        assert_eq!(
            check[1]["params"]["changes"],
            json!({ "email_verified": true })
        );
        assert_eq!(check[1]["params"]["user_id"], "{{context.user.user_id}}");
        // Every step hides its output from Auth0's execution logs.
        for action in send
            .as_array()
            .into_iter()
            .chain(check.as_array())
            .flatten()
        {
            assert_eq!(action["mask_output"], true);
        }
    }

    #[test]
    fn the_form_sends_asks_then_checks() {
        let nodes = nodes("send-id", "check-id");
        assert_eq!(nodes[0]["config"]["flow_id"], "send-id");
        assert_eq!(nodes[0]["config"]["next_node"], "enter_code");
        assert_eq!(nodes[1]["config"]["next_node"], "check");
        assert_eq!(nodes[1]["config"]["components"][1]["id"], "code");
        assert_eq!(nodes[2]["config"]["flow_id"], "check-id");
        assert_eq!(nodes[2]["config"]["next_node"], "$ending");
    }
}
