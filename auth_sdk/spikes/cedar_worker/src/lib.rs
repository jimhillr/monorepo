//! Throwaway spike for auth_sdk decision 0003: Cedar as the authorization
//! engine inside a Rust Cloudflare Worker.
//!
//! The policies and schema are repo files (`policies/`), compiled into the
//! Worker. The entities (who holds which level, who is in which team, which
//! cookbook a recipe is in) come per check as Cedar entity JSON, the shape
//! the D1 appointment rows and the sealed admin would be turned into.

use std::str::FromStr;

use cedar_policy::{
    Authorizer, Context, Decision, Entities, EntityUid, PolicySet, Request, Schema, ValidationMode,
    Validator,
};

/// The schema, as committed.
pub const SCHEMA: &str = include_str!("../policies/cookbook.cedarschema");
/// The policies, as committed.
pub const POLICIES: &str = include_str!("../policies/cookbook.cedar");

/// The parsed, validated schema and policies. Build it once per isolate.
pub struct Engine {
    schema: Schema,
    policies: PolicySet,
    authorizer: Authorizer,
}

/// What a check answered, and which policies decided it.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    /// True only when some permit matched and no forbid did.
    pub allowed: bool,
    /// The `@id`s of the policies that decided it.
    pub reasons: Vec<String>,
}

impl Engine {
    /// Parse the schema and policies and validate the policies against the
    /// schema in strict mode, so a typo in a policy fails here, not at a
    /// check.
    ///
    /// # Errors
    /// Any parse or validation error, as text.
    pub fn new() -> Result<Self, String> {
        let (schema, _warnings) =
            Schema::from_cedarschema_str(SCHEMA).map_err(|e| e.to_string())?;
        let policies = PolicySet::from_str(POLICIES).map_err(|e| e.to_string())?;
        let result = Validator::new(schema.clone()).validate(&policies, ValidationMode::Strict);
        if !result.validation_passed() {
            let errors: Vec<String> = result
                .validation_errors()
                .map(ToString::to_string)
                .collect();
            return Err(errors.join("; "));
        }
        Ok(Self {
            schema,
            policies,
            authorizer: Authorizer::new(),
        })
    }

    /// Parse the policies without validating them against the schema: for a
    /// Worker, when CI has already validated the same files (`Engine::new`
    /// in the tests). Measured to see how much of the cold start is the
    /// validator.
    ///
    /// # Errors
    /// Any parse error, as text.
    pub fn new_unvalidated() -> Result<Self, String> {
        let (schema, _warnings) =
            Schema::from_cedarschema_str(SCHEMA).map_err(|e| e.to_string())?;
        let policies = PolicySet::from_str(POLICIES).map_err(|e| e.to_string())?;
        Ok(Self {
            schema,
            policies,
            authorizer: Authorizer::new(),
        })
    }

    /// Parse entity JSON (checked against the schema).
    ///
    /// # Errors
    /// Malformed JSON or an entity the schema doesn't allow.
    pub fn entities(&self, json: &str) -> Result<Entities, String> {
        Entities::from_json_str(json, Some(&self.schema)).map_err(|e| e.to_string())
    }

    /// May `principal` do `action` on `resource`, given these entities?
    /// Fails closed: any error is a deny.
    #[must_use]
    pub fn check(
        &self,
        entities: &Entities,
        principal: &str,
        action: &str,
        resource: &str,
    ) -> Answer {
        let denied = Answer {
            allowed: false,
            reasons: Vec::new(),
        };
        let (Ok(p), Ok(a), Ok(r)) = (
            EntityUid::from_str(principal),
            EntityUid::from_str(action),
            EntityUid::from_str(resource),
        ) else {
            return denied;
        };
        let Ok(request) = Request::new(p, a, r, Context::empty(), Some(&self.schema)) else {
            return denied;
        };
        let response = self
            .authorizer
            .is_authorized(&request, &self.policies, entities);
        if response.diagnostics().errors().next().is_some() {
            return denied;
        }
        let mut reasons: Vec<String> = response
            .diagnostics()
            .reason()
            .filter_map(|id| {
                self.policies
                    .policy(id)
                    .and_then(|p| p.annotation("id"))
                    .map(str::to_owned)
            })
            .collect();
        reasons.sort();
        Answer {
            allowed: response.decision() == Decision::Allow,
            reasons,
        }
    }
}

/// A small world for the tests and the benchmark: Jim is the sealed admin,
/// Ana is an appointed curator, Bo is in the team that owns one cookbook,
/// and Cy is signed in with nothing.
pub const SAMPLE_ENTITIES: &str = r#"[
  {"uid": {"type": "User", "id": "auth0|jim"}, "attrs": {}, "parents": [{"type": "Level", "id": "cookbook/admin"}]},
  {"uid": {"type": "User", "id": "auth0|ana"}, "attrs": {}, "parents": [{"type": "Level", "id": "cookbook/curator"}]},
  {"uid": {"type": "User", "id": "auth0|bo"}, "attrs": {}, "parents": [{"type": "Team", "id": "hill-family"}]},
  {"uid": {"type": "User", "id": "auth0|cy"}, "attrs": {}, "parents": []},
  {"uid": {"type": "Level", "id": "cookbook/admin"}, "attrs": {}, "parents": []},
  {"uid": {"type": "Level", "id": "cookbook/curator"}, "attrs": {}, "parents": []},
  {"uid": {"type": "Team", "id": "hill-family"}, "attrs": {}, "parents": []},
  {"uid": {"type": "Team", "id": "other-family"}, "attrs": {}, "parents": []},
  {"uid": {"type": "App", "id": "cookbook"}, "attrs": {}, "parents": []},
  {"uid": {"type": "Cookbook", "id": "family"}, "attrs": {"owner": {"__entity": {"type": "Team", "id": "hill-family"}}}, "parents": [{"type": "App", "id": "cookbook"}]},
  {"uid": {"type": "Cookbook", "id": "neighbors"}, "attrs": {"owner": {"__entity": {"type": "Team", "id": "other-family"}}}, "parents": [{"type": "App", "id": "cookbook"}]},
  {"uid": {"type": "Recipe", "id": "chili"}, "attrs": {"cookbook": {"__entity": {"type": "Cookbook", "id": "family"}}}, "parents": [{"type": "Cookbook", "id": "family"}]},
  {"uid": {"type": "Recipe", "id": "pie"}, "attrs": {"cookbook": {"__entity": {"type": "Cookbook", "id": "neighbors"}}}, "parents": [{"type": "Cookbook", "id": "neighbors"}]}
]"#;

#[cfg(target_arch = "wasm32")]
mod worker_glue;
