//! The redential declarations in `docs/secrets.toml` (secrets decisions
//! 0003 and 0004): what infra mints, where each value lives, and the
//! permissions each vendor token holds. Never a value.

use anyhow::{Context, bail};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::Path;

/// The default declarations file.
pub const DEFAULT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/secrets.toml");

/// Where a minted value may live: a repository secret, or one of these
/// GitHub environments.
pub const TARGETS: &[&str] = &["repo", "production", "infra", "infra-credentials"];

/// The prefix of a target that is a Cloudflare Worker's own secrets:
/// `worker:<name>`. Infra Mint writes the value straight into that Worker,
/// so it never sits in a GitHub secret or passes through a deploy (operate
/// plan 2026-12-off-github-actions, "How a job moves", point 3).
pub const WORKER_TARGET_PREFIX: &str = "worker:";

/// The Worker a `worker:<name>` target names, if it is one.
pub fn worker_of(target: &str) -> Option<&str> {
    target.strip_prefix(WORKER_TARGET_PREFIX)
}

/// Whether `name` could be a Worker's name: lowercase letters, digits and
/// `-`, not starting or ending with `-`.
fn is_worker_name(name: &str) -> bool {
    is_kebab(name) && !name.starts_with('-') && !name.ends_with('-')
}

/// The prefix of a project's own deploy environment: `deploy-<project>`,
/// one per project with a deploy token (iam decision 0002). The `github`
/// stack makes each one, limited to `main`.
pub const DEPLOY_ENVIRONMENT_PREFIX: &str = "deploy-";

/// The secret a project's deploy token is stored as, in its own
/// environment, so `wrangler` finds it without the workflow naming it.
pub const DEPLOY_SECRET: &str = "CLOUDFLARE_API_TOKEN";

/// The deploy environment of a top-level project folder, such as
/// `deploy-bear-down` for `bear_down`.
pub fn deploy_environment(project: &str) -> String {
    format!("{DEPLOY_ENVIRONMENT_PREFIX}{}", project.replace('_', "-"))
}

/// Name endings that mean secret (secrets decision 0003, point 2).
const SECRET_SUFFIXES: &[&str] = &["_SECRET", "_TOKEN", "_PASSWORD", "_PASSPHRASE", "_KEY"];

/// Secret names older than decision 0003, renamed in its phase 1.
const NAMES_BEFORE_0003: &[&str] = &["ANDROID_KEYSTORE_BASE64"];

/// The whole file.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declarations {
    #[serde(default)]
    pub credential: Vec<Credential>,
}

/// How a credential is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mint {
    CloudflareToken,
    Auth0App,
    Password,
    AndroidKeystore,
    StateOrigin,
    /// A product's authz key pair (`auth_sdk` decision 0001 item 5): the
    /// opening key as a secret, the public recipient in the job summary.
    AuthzKey,
    /// A product's data key pair (risk issue
    /// `encrypt-user-fields-with-our-key`): like an authz key, the opening
    /// key as its one secret and the public recipient in the job summary,
    /// committed at `<project>/authz/data.pub`. It seals the product's
    /// kept user data (Blue Eel's signed consent forms first), never grants.
    DataKey,
    /// A Cloudflare Turnstile widget (cost decision 0005):
    /// its secret key as the one secret, its public sitekey in the job
    /// summary to commit. Made with a short-lived token holding only
    /// `scopes.account`, deleted after use.
    TurnstileWidget,
    /// An Auth0 Machine to Machine app whose id and secret go only into
    /// the Auth0 Flows vault connection named its `vendor_name`, for a
    /// Flow to call the Management API (the verify-email Flows in the
    /// `auth0` stack). No GitHub secret: nothing outside Auth0 holds it.
    Auth0FlowConnection,
    /// A Cloudflare token holding only Email Sending, written straight into
    /// Auth0's email provider as its SMTP password (`mint/auth0_email.rs`):
    /// Auth0 sends sign-in email through Cloudflare Email Service. No
    /// GitHub secret: nothing outside Auth0 and Cloudflare holds it.
    Auth0EmailProvider,
    /// The gate's Ed25519 commit signing key (`mint/signing_key.rs`, forge
    /// decision 0022): the private key straight into the one Worker that
    /// signs, the public key in the job summary for each forge.
    SshSigningKey,
    /// The email of the one person who is a member of the Cloudflare account
    /// (`mint/owner_email.rs`): who becomes the first admin of every app
    /// (`auth_sdk` decision 0006). Read, never made, with a short-lived token
    /// holding only `scopes.account`, deleted after use.
    OwnerEmail,
    /// A GitHub App key made by hand; infra mint never makes it.
    GithubApp,
    /// A value another place already holds, written into a job's Worker as
    /// it is (`mint/copy.rs`). Never made, changed or remade here.
    Copy,
}

/// What a credential may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Read,
    Apply,
    Deploy,
    Billing,
    State,
    /// A scheduled job's own token, held only by the job engine Worker
    /// that runs it (operate decision 0003), one per job (secrets
    /// decision 0006).
    Job,
}

/// When a credential is remade without anyone asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rotation {
    /// By the scheduled quarterly run.
    Quarterly,
    /// Only when its generation goes up.
    OnDemand,
    /// Never: a new value would break something (`why` says what).
    Never,
}

/// Permissions a vendor token holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scopes {
    /// Cloudflare permission groups on the account.
    #[serde(default)]
    pub account: Vec<String>,
    /// Cloudflare permission groups on every zone in the account.
    #[serde(default)]
    pub zone: Vec<String>,
    /// Auth0 Management API scopes.
    #[serde(default)]
    pub auth0: Vec<String>,
    /// GitHub App permissions, such as `administration:read`.
    #[serde(default)]
    pub github: Vec<String>,
    /// Cloudflare permission groups on each Worker in the credential's
    /// `workers`, and on no other (Workers roles such as "Workers Editor").
    #[serde(default)]
    pub worker: Vec<String>,
}

/// One credential.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credential {
    pub id: String,
    pub mint: Mint,
    #[serde(default)]
    pub vendor_name: Option<String>,
    pub level: Level,
    #[serde(default)]
    pub stack: Option<String>,
    pub targets: Vec<String>,
    #[serde(default)]
    pub secrets: Vec<String>,
    #[serde(default)]
    pub plain: Vec<String>,
    #[serde(default)]
    pub variables: Vec<String>,
    pub rotation: Rotation,
    #[serde(default)]
    pub why: Option<String>,
    pub generation: u32,
    #[serde(default)]
    pub lifetime_days: Option<u32>,
    #[serde(default)]
    pub redeploys: Option<String>,
    #[serde(default)]
    pub scopes: Scopes,
    pub runbook: String,
    /// The top-level project folder an authz key opens grants for, such
    /// as `sparkhill`, or a project deploy token deploys (iam decision
    /// 0002), whose one target is that project's `deploy-<project>`.
    #[serde(default)]
    pub project: Option<String>,
    /// The hostnames a Turnstile widget answers for, such as
    /// `bear-down.jimhillr.com`.
    #[serde(default)]
    pub domains: Vec<String>,
    /// The Workers `scopes.worker` applies to, by name.
    #[serde(default)]
    pub workers: Vec<String>,
    /// The Pages projects it deploys, by name. Cloudflare can't scope Pages
    /// permissions to one project yet, so `Pages Write` stays account-wide;
    /// the list says what the token is for, and the mint's check reads them.
    #[serde(default)]
    pub pages: Vec<String>,
    /// Whether the project's deploy job uses this token yet. A new one
    /// starts `false`, so the deploy keeps the shared token while Infra
    /// Apply makes the environment and Infra Mint makes and checks the
    /// token; a later PR sets it `true` (iam decision 0002).
    #[serde(default)]
    pub active: bool,
}

impl Credential {
    /// Every GitHub secret name it writes: its secrets, then its plain names.
    pub fn stored_names(&self) -> impl Iterator<Item = &String> {
        self.secrets.iter().chain(self.plain.iter())
    }

    /// The vendor-side name, which `validate` makes sure exists where needed.
    pub fn vendor_name(&self) -> &str {
        self.vendor_name.as_deref().unwrap_or(&self.id)
    }
}

impl Declarations {
    /// Parse and validate declarations from TOML text.
    pub fn parse(text: &str) -> anyhow::Result<Self> {
        let declarations: Declarations = toml::from_str(text)?;
        declarations.validate()?;
        Ok(declarations)
    }

    /// Parse declarations without today's rules: for an older copy, such
    /// as Infra Mint's `--before`, which only compares generations and may
    /// predate a rule that changed in the same commit.
    pub fn parse_unchecked(text: &str) -> anyhow::Result<Self> {
        Ok(toml::from_str(text)?)
    }

    /// Read and validate the declarations file.
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("in {}", path.display()))
    }

    /// The credential with this id.
    pub fn get(&self, id: &str) -> Option<&Credential> {
        self.credential.iter().find(|c| c.id == id)
    }

    /// Every place a declared value lives: the fixed targets, then each
    /// project's deploy environment.
    pub fn all_targets(&self) -> Vec<String> {
        let mut out: Vec<String> = TARGETS.iter().map(|t| (*t).to_string()).collect();
        for c in &self.credential {
            for t in &c.targets {
                if !out.contains(t) {
                    out.push(t.clone());
                }
            }
        }
        out
    }

    /// The project deploy tokens, in file order.
    pub fn project_deploys(&self) -> impl Iterator<Item = &Credential> {
        self.credential.iter().filter(|c| c.is_project_deploy())
    }

    /// The read or apply credential that serves a stack.
    pub fn for_stack(&self, stack: &str, level: Level) -> Vec<&Credential> {
        self.credential
            .iter()
            .filter(|c| c.level == level && c.stack.as_deref() == Some(stack))
            .collect()
    }

    fn validate(&self) -> anyhow::Result<()> {
        let mut problems: Vec<String> = self
            .credential
            .iter()
            .flat_map(Credential::problems)
            .collect();
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        let mut read_stacks = BTreeSet::new();
        for c in &self.credential {
            if !ids.insert(c.id.as_str()) {
                problems.push(format!("{}: the id is declared twice", c.id));
            }
            // A name may repeat in different places (each project's deploy
            // environment holds its own CLOUDFLARE_API_TOKEN), never in one.
            for name in c.stored_names().chain(c.variables.iter()) {
                for target in &c.targets {
                    if !names.insert((target.as_str(), name.as_str())) {
                        problems.push(format!("{}: {name} is declared twice in {target}", c.id));
                    }
                }
            }
            if let (Level::Read, Some(stack)) = (c.level, &c.stack)
                && !read_stacks.insert(stack.as_str())
            {
                problems.push(format!(
                    "{}: the {stack} stack already has a read credential; each stack has exactly one",
                    c.id
                ));
            }
        }
        for c in self.credential.iter().filter(|c| c.mint == Mint::Copy) {
            for name in &c.secrets {
                let source = self
                    .credential
                    .iter()
                    .any(|o| o.mint != Mint::Copy && o.secrets.contains(name));
                if !source {
                    problems.push(format!(
                        "{}: nothing here declares {name}, so there is nothing to copy",
                        c.id
                    ));
                }
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            bail!("{}", problems.join("\n"))
        }
    }
}

fn is_kebab(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_upper_snake(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn looks_secret(name: &str) -> bool {
    SECRET_SUFFIXES.iter().any(|s| name.ends_with(s))
}

impl Credential {
    /// Every problem with this credential, each prefixed with its id.
    fn problems(&self) -> Vec<String> {
        let mut out = self.general_problems();
        out.extend(self.name_problems());
        out.extend(self.mint_problems().into_iter().map(String::from));
        out.into_iter()
            .map(|p| format!("{}: {p}", self.id))
            .collect()
    }

    fn general_problems(&self) -> Vec<String> {
        let rules: [(bool, &str); 8] = [
            (!is_kebab(&self.id), "the id must be kebab-case"),
            (
                self.targets.is_empty() && !self.lives_at_vendor(),
                "no targets",
            ),
            (
                self.secrets.is_empty()
                    && self.variables.is_empty()
                    && self.mint != Mint::OwnerEmail
                    && !self.lives_at_vendor(),
                "writes nothing: list its secrets or variables",
            ),
            (
                !self.variables.is_empty() && self.targets != ["repo"],
                "variables are repository variables: targets must be [\"repo\"]",
            ),
            (
                self.rotation == Rotation::Never && self.why.is_none(),
                "rotation never needs a `why`",
            ),
            (self.generation == 0, "generation starts at 1"),
            (
                matches!(self.level, Level::Read | Level::Apply) && self.stack.is_none(),
                "a read or apply credential names the one stack it serves",
            ),
            (
                self.redeploys.as_deref().is_some_and(|r| {
                    r != "tofu_state"
                        && r.strip_prefix("project:").is_none_or(|p| {
                            p.is_empty()
                                || !p.chars().all(|c| {
                                    c.is_ascii_lowercase()
                                        || c.is_ascii_digit()
                                        || c == '_'
                                        || c == '/'
                                })
                        })
                }),
                "redeploys: tofu_state, or project:<path> (a project Push Main CI/CD deploys, such as bear_down/live)",
            ),
        ];
        let mut out: Vec<String> = rules
            .iter()
            .filter(|(bad, _)| *bad)
            .map(|(_, m)| (*m).to_string())
            .collect();
        out.extend(
            self.targets
                .iter()
                .filter(|t| {
                    !TARGETS.contains(&t.as_str())
                        && !self.is_own_deploy_target(t)
                        && worker_of(t).is_none()
                })
                .map(|t| {
                    format!(
                        "unknown target {t:?} (one of {TARGETS:?}, a project deploy token's own deploy-<project>, or worker:<name>)"
                    )
                }),
        );
        out.extend(self.project_problems().into_iter().map(String::from));
        out.extend(self.worker_target_problems().into_iter().map(String::from));
        out
    }

    /// A value written into a Worker's own secrets: a Cloudflare token for
    /// one scheduled job, in that one Worker and nowhere else; a copy for
    /// such a job; or a stack's Auth0 read app, shared with a job.
    fn worker_target_problems(&self) -> Vec<&'static str> {
        let workers: Vec<&str> = self.targets.iter().filter_map(|t| worker_of(t)).collect();
        let is_job = self.level == Level::Job;
        // The drift job reads Auth0 with the plans' own read app: Auth0's
        // free plan stops at 10 applications (decision 0006's downside about
        // vendor caps), so it gets no app of its own.
        let shared_app = self.mint == Mint::Auth0App && self.level == Level::Read;
        if workers.is_empty() {
            return if is_job {
                vec!["a job's token lives in its job engine Worker: targets = [\"worker:<name>\"]"]
            } else {
                vec![]
            };
        }
        let rules = [
            (
                workers.iter().any(|w| !is_worker_name(w)),
                "worker:<name> names a Worker: lowercase letters, digits and -",
            ),
            (
                self.targets.len() != 1 && !shared_app,
                "a Worker secret has exactly one target, its Worker (one key per workload, secrets decision 0006)",
            ),
            (
                !shared_app
                    && self.mint != Mint::SshSigningKey
                    && !(is_job && matches!(self.mint, Mint::CloudflareToken | Mint::Copy)),
                "only a job's Cloudflare token or copy (level job), a stack's Auth0 read app or a commit signing key goes into a Worker's secrets",
            ),
            (
                self.redeploys.is_some(),
                "a Worker secret needs no redeploy: Infra Mint writes it into the running Worker",
            ),
            (
                !self.scopes.worker.is_empty()
                    || self.scopes.zone.iter().any(|g| !g.ends_with(" Read")),
                "a job's token holds scopes.account, and in scopes.zone only Read permissions",
            ),
        ];
        rules
            .into_iter()
            .filter_map(|(bad, why)| bad.then_some(why))
            .collect()
    }

    fn is_own_deploy_target(&self, target: &str) -> bool {
        self.is_project_deploy()
            && self
                .project
                .as_deref()
                .is_some_and(|p| target == deploy_environment(p))
    }

    /// A project's own deploy token: a Cloudflare token at level deploy
    /// that names its project (iam decision 0002).
    pub fn is_project_deploy(&self) -> bool {
        self.mint == Mint::CloudflareToken && self.level == Level::Deploy && self.project.is_some()
    }

    /// A project deploy token: one Cloudflare token, in exactly its
    /// project's own environment, as `CLOUDFLARE_API_TOKEN`, scoped to
    /// what it deploys.
    fn project_problems(&self) -> Vec<&'static str> {
        let project = self
            .project
            .as_deref()
            .filter(|_| self.mint == Mint::CloudflareToken);
        let Some(project) = project else {
            return if self.workers.is_empty() && self.pages.is_empty() && !self.active {
                vec![]
            } else {
                vec!["workers, pages and active belong to a project deploy token"]
            };
        };
        let own = [deploy_environment(project)];
        let rules = [
            (
                !project
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                    || project.is_empty(),
                "project is a top-level folder name, such as bear_down",
            ),
            (
                self.level != Level::Deploy,
                "a Cloudflare token with a project is a project deploy token, at level deploy",
            ),
            (
                self.targets != own,
                "a project deploy token's one target is its own deploy-<project> environment",
            ),
            (
                self.secrets != [DEPLOY_SECRET],
                "a project deploy token is stored as CLOUDFLARE_API_TOKEN",
            ),
            (
                self.workers.is_empty() && self.pages.is_empty(),
                "a project deploy token names the Workers or Pages projects it deploys",
            ),
            (
                self.workers.is_empty() != self.scopes.worker.is_empty(),
                "named workers need scopes.worker, and scopes.worker needs named workers",
            ),
            (
                !self.pages.is_empty() && !self.scopes.account.iter().any(|g| g == "Pages Write"),
                "named pages projects need Pages Write in scopes.account",
            ),
            (
                self.scopes
                    .account
                    .iter()
                    .any(|g| g.starts_with("Workers Scripts")),
                "a project deploy token uses Workers roles on its named Workers, not the legacy account-wide Workers Scripts groups",
            ),
            (
                !self.scopes.zone.is_empty(),
                "a project deploy token has no zone permissions",
            ),
        ];
        rules
            .into_iter()
            .filter_map(|(bad, why)| bad.then_some(why))
            .collect()
    }

    fn name_problems(&self) -> Vec<String> {
        let all = self.stored_names().chain(self.variables.iter());
        let mut out: Vec<String> = all
            .filter(|n| !is_upper_snake(n))
            .map(|n| format!("{n:?} isn't an UPPER_SNAKE name"))
            .collect();
        out.extend(
            self.secrets
                .iter()
                .filter(|n| !looks_secret(n) && !NAMES_BEFORE_0003.contains(&n.as_str()))
                .map(|n| {
                    format!(
                        "secret {n} must end in one of {SECRET_SUFFIXES:?} (secrets decision 0003)"
                    )
                }),
        );
        out.extend(
            self.plain
                .iter()
                .chain(self.variables.iter())
                .filter(|n| {
                    looks_secret(n)
                        && !n.ends_with("_PUBLIC_KEY")
                        && !n.ends_with("_PUBLISHABLE_KEY")
                })
                .map(|n| {
                    format!("{n} ends like a secret but is declared plain (secrets decision 0003)")
                }),
        );
        out
    }

    /// What each way of minting needs, as `(broken, why)` rules.
    fn mint_problems(&self) -> Vec<&'static str> {
        let one_secret = self.secrets.len() == 1 && self.plain.is_empty();
        let rules: Vec<(bool, &'static str)> = match self.mint {
            Mint::CloudflareToken => self.cloudflare_rules(),
            Mint::Auth0App => self.auth0_rules(),
            Mint::GithubApp => vec![(
                self.scopes.github.is_empty(),
                "a GitHub App lists its scopes.github permissions",
            )],
            Mint::Copy => self.copy_rules(),
            Mint::Password => vec![(!one_secret, "a password is exactly one secret")],
            Mint::AndroidKeystore => vec![(
                self.secrets.len() != 2 || !self.secrets.iter().any(|n| n.ends_with("_PASSWORD")),
                "the Android keystore writes the keystore and its *_PASSWORD",
            )],
            Mint::StateOrigin => vec![(
                self.variables.len() != 1 || !self.secrets.is_empty(),
                "the state origin is exactly one variable",
            )],
            Mint::AuthzKey => self.authz_rules(one_secret),
            Mint::DataKey => self.data_key_rules(one_secret),
            Mint::TurnstileWidget => self.turnstile_rules(one_secret),
            Mint::SshSigningKey => self.signing_key_rules(one_secret),
            Mint::OwnerEmail => self.owner_email_rules(),
            Mint::Auth0FlowConnection => self.flow_connection_rules(),
            Mint::Auth0EmailProvider => self.email_provider_rules(),
        };
        let vendor = matches!(
            self.mint,
            Mint::CloudflareToken
                | Mint::Auth0App
                | Mint::Auth0FlowConnection
                | Mint::Auth0EmailProvider
                | Mint::GithubApp
                | Mint::TurnstileWidget
                | Mint::OwnerEmail
        );
        let scoped = self.scopes != Scopes::default();
        let domained = self.mint != Mint::TurnstileWidget && !self.domains.is_empty();
        rules
            .into_iter()
            .chain([(!vendor && scoped, "only vendor tokens have scopes")])
            .chain([(domained, "only a Turnstile widget has domains")])
            .filter_map(|(bad, why)| bad.then_some(why))
            .collect()
    }

    fn turnstile_rules(&self, one_secret: bool) -> Vec<(bool, &'static str)> {
        let s = &self.scopes;
        vec![
            (
                self.vendor_name.is_none(),
                "a Turnstile widget needs its vendor_name, the widget's name",
            ),
            (
                !one_secret || !self.secrets[0].ends_with("_TURNSTILE_SECRET_KEY"),
                "a Turnstile widget is exactly one secret, <PRODUCT>_TURNSTILE_SECRET_KEY",
            ),
            (
                self.domains.is_empty()
                    || self.domains.iter().any(|d| d.is_empty() || d.contains('/')),
                "a Turnstile widget lists its domains, bare hostnames",
            ),
            (
                s.account != ["Turnstile Sites Write"]
                    || !s.zone.is_empty()
                    || !s.auth0.is_empty()
                    || !s.github.is_empty(),
                "a Turnstile widget's scopes are exactly account = [\"Turnstile Sites Write\"], for the short-lived token that makes it",
            ),
            (
                self.targets.iter().any(|t| t == "repo"),
                "a Turnstile secret never goes in a repository secret, which every branch can read",
            ),
        ]
    }

    /// Whether `project` is a top-level folder name: lowercase letters,
    /// digits and `_`.
    fn names_a_project_folder(&self) -> bool {
        self.project.as_deref().is_some_and(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
    }

    fn authz_rules(&self, one_secret: bool) -> Vec<(bool, &'static str)> {
        let project_ok = self.names_a_project_folder();
        vec![
            (
                !one_secret
                    || self.project.as_deref().is_none_or(|p| {
                        self.secrets[0] != format!("{}_AUTHZ_OPEN_KEY", p.to_ascii_uppercase())
                    }),
                "an authz key is exactly one secret, <PROJECT>_AUTHZ_OPEN_KEY",
            ),
            (
                !project_ok,
                "an authz key names its top-level project folder, such as `sparkhill`",
            ),
            (
                self.rotation != Rotation::Never,
                "an authz key is rotation never: a new key needs every grant resealed in the same run",
            ),
            (
                self.targets.iter().any(|t| t == "repo"),
                "an authz key never goes in a repository secret, which every branch can read",
            ),
        ]
    }

    fn signing_key_rules(&self, one_secret: bool) -> Vec<(bool, &'static str)> {
        vec![
            (
                !one_secret || !self.secrets[0].ends_with("_SIGNING_KEY"),
                "a commit signing key is exactly one secret, *_SIGNING_KEY",
            ),
            (
                self.targets.iter().any(|t| worker_of(t).is_none()),
                "a commit signing key lives only in the Worker that signs: targets = [\"worker:<name>\"]",
            ),
            (
                self.rotation != Rotation::OnDemand,
                "a commit signing key is rotation on-demand: a person adds each new public key to the forges",
            ),
        ]
    }

    fn owner_email_rules(&self) -> Vec<(bool, &'static str)> {
        let only = Scopes {
            account: vec!["Account Settings Read".to_string()],
            ..Scopes::default()
        };
        vec![
            (
                self.vendor_name.is_none(),
                "an owner's email needs a vendor_name, for the short-lived token that reads it",
            ),
            (
                self.plain.len() != 1 || !self.secrets.is_empty(),
                "an owner's email is exactly one plain name: it opens nothing by itself",
            ),
            (
                self.scopes != only,
                "an owner's email's scopes are exactly account = [\"Account Settings Read\"], for the short-lived token that reads it",
            ),
            (
                self.rotation != Rotation::Never,
                "an owner's email is rotation never: a run would undo one Jim saved by hand",
            ),
            (
                self.targets.iter().any(|t| t == "repo"),
                "an owner's email never goes in a repository secret, which every branch can read",
            ),
        ]
    }

    fn copy_rules(&self) -> Vec<(bool, &'static str)> {
        vec![
            (
                self.level != Level::Job,
                "a copy is for one job: level job, targets = [\"worker:<name>\"]",
            ),
            (
                self.rotation != Rotation::Never,
                "a copy is rotation never: its source is what rotates, and each run copies it again",
            ),
        ]
    }

    fn data_key_rules(&self, one_secret: bool) -> Vec<(bool, &'static str)> {
        let project_ok = self.names_a_project_folder();
        vec![
            (
                !one_secret
                    || self.project.as_deref().is_none_or(|p| {
                        self.secrets[0] != format!("{}_DATA_OPEN_KEY", p.to_ascii_uppercase())
                    }),
                "a data key is exactly one secret, <PROJECT>_DATA_OPEN_KEY",
            ),
            (
                !project_ok,
                "a data key names its top-level project folder, such as `sparkhill`",
            ),
            (
                self.rotation != Rotation::Never,
                "a data key is rotation never: a new key needs everything it sealed resealed in the same run",
            ),
            (
                self.targets.iter().any(|t| t == "repo"),
                "a data key never goes in a repository secret, which every branch can read",
            ),
        ]
    }

    fn cloudflare_rules(&self) -> Vec<(bool, &'static str)> {
        let s = &self.scopes;
        vec![
            (
                self.vendor_name.is_none(),
                "a Cloudflare token needs its vendor_name",
            ),
            (
                s.account.is_empty() && s.worker.is_empty(),
                "a Cloudflare token needs scopes.account or scopes.worker",
            ),
            (
                !s.auth0.is_empty() || !s.github.is_empty(),
                "a Cloudflare token has only account, zone and worker scopes",
            ),
            (
                self.lifetime_days.is_none_or(|d| d == 0 || d > 366),
                "a Cloudflare token needs lifetime_days, 1 to 366",
            ),
            (
                self.secrets.len() != 1 || !self.plain.is_empty(),
                "a Cloudflare token is exactly one secret",
            ),
        ]
    }

    fn auth0_rules(&self) -> Vec<(bool, &'static str)> {
        let s = &self.scopes;
        let others = !s.account.is_empty()
            || !s.zone.is_empty()
            || !s.github.is_empty()
            || !s.worker.is_empty();
        vec![
            (
                self.vendor_name.is_none(),
                "an Auth0 app needs its vendor_name",
            ),
            (
                s.auth0.is_empty() || others,
                "an Auth0 app has only scopes.auth0",
            ),
            (
                !self.auth0_names_ok(),
                "an Auth0 app writes one *_CLIENT_SECRET and plain *_DOMAIN and *_CLIENT_ID",
            ),
        ]
    }

    fn flow_connection_rules(&self) -> Vec<(bool, &'static str)> {
        let s = &self.scopes;
        let others = !s.account.is_empty() || !s.zone.is_empty() || !s.github.is_empty();
        vec![
            (
                self.vendor_name.is_none(),
                "an Auth0 Flows connection needs its vendor_name, the vault connection and app name",
            ),
            (
                s.auth0.is_empty() || others,
                "an Auth0 Flows connection has only scopes.auth0",
            ),
            (
                !self.targets.is_empty()
                    || self.stored_names().next().is_some()
                    || !self.variables.is_empty(),
                "an Auth0 Flows connection's secret lives only in Auth0's vault: no targets, secrets, plain or variables",
            ),
        ]
    }

    fn email_provider_rules(&self) -> Vec<(bool, &'static str)> {
        let s = &self.scopes;
        vec![
            (
                self.vendor_name.is_none(),
                "Auth0's email provider needs its vendor_name, the Cloudflare token's name",
            ),
            (
                s.account != ["Email Sending Write"]
                    || !s.zone.is_empty()
                    || !s.auth0.is_empty()
                    || !s.github.is_empty(),
                "Auth0's email provider token holds exactly account = [\"Email Sending Write\"]",
            ),
            (
                !self.targets.is_empty()
                    || self.stored_names().next().is_some()
                    || !self.variables.is_empty(),
                "Auth0's SMTP password lives only in Auth0: no targets, secrets, plain or variables",
            ),
        ]
    }

    /// Whether the value lives only at a vendor, never in a GitHub secret.
    fn lives_at_vendor(&self) -> bool {
        matches!(
            self.mint,
            Mint::Auth0FlowConnection | Mint::Auth0EmailProvider
        )
    }

    fn auth0_names_ok(&self) -> bool {
        self.secrets.len() == 1
            && self.secrets[0].ends_with("_CLIENT_SECRET")
            && self.plain.len() == 2
            && self.plain.iter().any(|p| p.ends_with("_DOMAIN"))
            && self.plain.iter().any(|p| p.ends_with("_CLIENT_ID"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err_of(text: &str) -> String {
        match Declarations::parse(text) {
            Ok(_) => String::new(),
            Err(e) => format!("{e:#}"),
        }
    }

    const PASSWORD: &str = r#"
[[credential]]
id = "state-read-password"
mint = "password"
level = "state"
targets = ["repo"]
secrets = ["TOFU_STATE_READ_PASSWORD"]
rotation = "quarterly"
generation = 1
runbook = "r.md"
"#;

    #[test]
    fn the_committed_declarations_are_valid() -> anyhow::Result<()> {
        let d = Declarations::load(Path::new(DEFAULT_PATH))?;
        assert!(d.get("cloudflare-infra-read").is_some());
        for stack in ["auth0", "cloudflare", "github"] {
            assert_eq!(d.for_stack(stack, Level::Read).len(), 1, "{stack}");
        }
        Ok(())
    }

    #[test]
    fn a_minimal_password_parses() -> anyhow::Result<()> {
        let d = Declarations::parse(PASSWORD)?;
        assert_eq!(d.credential[0].mint, Mint::Password);
        assert!(d.get("state-read-password").is_some());
        Ok(())
    }

    const AUTHZ: &str = r#"
[[credential]]
id = "shop-authz-key"
mint = "authz-key"
project = "shop"
level = "deploy"
targets = ["production"]
secrets = ["SHOP_AUTHZ_OPEN_KEY"]
rotation = "never"
why = "w"
generation = 1
runbook = "r.md"
"#;

    #[test]
    fn an_authz_key_names_its_project_secret_and_never_rotates() -> anyhow::Result<()> {
        Declarations::parse(AUTHZ)?;
        let cases = [
            (
                "SHOP_AUTHZ_OPEN_KEY",
                "OTHER_AUTHZ_OPEN_KEY",
                "exactly one secret",
            ),
            ("project = \"shop\"\n", "", "names its top-level project"),
            (
                "rotation = \"never\"",
                "rotation = \"on-demand\"",
                "rotation never",
            ),
            (
                "[\"production\"]",
                "[\"repo\"]",
                "never goes in a repository secret",
            ),
        ];
        for (from, to, want) in cases {
            let err = err_of(&AUTHZ.replace(from, to));
            assert!(err.contains(want), "{from} -> {to}: {err}");
        }
        Ok(())
    }

    const DATA: &str = r#"
[[credential]]
id = "shop-data-key"
mint = "data-key"
project = "shop"
level = "deploy"
targets = ["production"]
secrets = ["SHOP_DATA_OPEN_KEY"]
rotation = "never"
why = "w"
generation = 1
runbook = "r.md"
"#;

    #[test]
    fn a_data_key_names_its_project_secret_and_never_rotates() -> anyhow::Result<()> {
        Declarations::parse(DATA)?;
        let cases = [
            (
                "SHOP_DATA_OPEN_KEY",
                "SHOP_AUTHZ_OPEN_KEY",
                "exactly one secret, <PROJECT>_DATA_OPEN_KEY",
            ),
            ("project = \"shop\"\n", "", "names its top-level project"),
            (
                "rotation = \"never\"",
                "rotation = \"on-demand\"",
                "rotation never",
            ),
            (
                "[\"production\"]",
                "[\"repo\"]",
                "never goes in a repository secret",
            ),
        ];
        for (from, to, want) in cases {
            let err = err_of(&DATA.replace(from, to));
            assert!(err.contains(want), "{from} -> {to}: {err}");
        }
        Ok(())
    }

    #[test]
    fn a_secret_outside_the_reserved_suffixes_fails() {
        let text = PASSWORD.replace("TOFU_STATE_READ_PASSWORD", "TOFU_STATE_READ_S");
        let err = err_of(&text);
        assert!(err.contains("must end in one of"), "{err}");
    }

    #[test]
    fn a_plain_name_that_looks_secret_fails() {
        let text = PASSWORD.replace(
            "runbook = \"r.md\"",
            "plain = [\"STRIPE_PORTAL_KEY\"]\nrunbook = \"r.md\"",
        );
        let err = err_of(&text);
        assert!(err.contains("ends like a secret"), "{err}");
    }

    #[test]
    fn unknown_targets_and_fields_fail() {
        let text = PASSWORD.replace("[\"repo\"]", "[\"staging\"]");
        assert!(Declarations::parse(&text).is_err());
        let text = PASSWORD.replace("generation = 1", "generation = 1\nrotate = true");
        assert!(Declarations::parse(&text).is_err());
    }

    const JOB: &str = r#"
[[credential]]
id = "jobs-x"
mint = "cloudflare-token"
vendor_name = "jimhillr-operate-jobs-x"
level = "job"
targets = ["worker:jimhillr-operate-jobs"]
secrets = ["CLOUDFLARE_X_TOKEN"]
rotation = "quarterly"
generation = 1
lifetime_days = 180
runbook = "r.md"
[credential.scopes]
account = ["Pages Read"]
"#;

    const SIGNING: &str = r#"
[[credential]]
id = "gate-signing-key"
mint = "ssh-signing-key"
level = "deploy"
targets = ["worker:jimhillr-forge-merger"]
secrets = ["GATE_COMMIT_SIGNING_KEY"]
rotation = "on-demand"
generation = 1
runbook = "r.md"
"#;

    #[test]
    fn a_signing_key_lives_only_in_the_worker_that_signs() -> anyhow::Result<()> {
        Declarations::parse(SIGNING)?;
        for (from, to, why) in [
            (
                "worker:jimhillr-forge-merger",
                "infra",
                "only in the Worker that signs",
            ),
            (
                "worker:jimhillr-forge-merger",
                "repo",
                "only in the Worker that signs",
            ),
            (
                "GATE_COMMIT_SIGNING_KEY",
                "GATE_KEY",
                "exactly one secret, *_SIGNING_KEY",
            ),
            ("on-demand", "quarterly", "rotation on-demand"),
        ] {
            let err = Declarations::parse(&SIGNING.replace(from, to))
                .err()
                .map(|e| e.to_string());
            assert!(
                err.as_ref().is_some_and(|e| e.contains(why)),
                "{to}: {err:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn a_job_token_lives_only_in_its_worker() {
        assert_eq!(err_of(JOB), "");
        let cases = [
            (
                JOB.replace("[\"worker:jimhillr-operate-jobs\"]", "[\"infra\"]"),
                "lives in its job engine Worker",
            ),
            (
                JOB.replace(
                    "[\"worker:jimhillr-operate-jobs\"]",
                    "[\"worker:jimhillr-operate-jobs\", \"infra\"]",
                ),
                "exactly one target",
            ),
            (
                JOB.replace("worker:jimhillr-operate-jobs", "worker:Jobs_X"),
                "names a Worker",
            ),
            (
                JOB.replace("level = \"job\"", "level = \"deploy\""),
                "only a job's Cloudflare token",
            ),
            (
                JOB.replace(
                    "runbook = \"r.md\"",
                    "runbook = \"r.md\"\nredeploys = \"project:operate/job_engine\"",
                ),
                "needs no redeploy",
            ),
            (
                JOB.replace(
                    "account = [\"Pages Read\"]",
                    "account = [\"Pages Read\"]\nzone = [\"DNS Write\"]",
                ),
                "in scopes.zone only Read",
            ),
        ];
        for (text, want) in cases {
            let err = err_of(&text);
            assert!(err.contains(want), "want {want:?}, got {err}");
        }
    }

    const COPY: &str = r#"
[[credential]]
id = "source"
mint = "password"
level = "state"
targets = ["repo"]
secrets = ["X_PASSPHRASE"]
rotation = "never"
why = "w"
generation = 1
runbook = "r.md"

[[credential]]
id = "copy-x"
mint = "copy"
level = "job"
targets = ["worker:a-job"]
secrets = ["X_PASSPHRASE"]
rotation = "never"
why = "w"
generation = 1
runbook = "r.md"
"#;

    #[test]
    fn a_copy_names_its_source_and_one_job_worker() {
        assert_eq!(err_of(COPY), "");
        let copy = |from: &str, to: &str| {
            let at = COPY.rfind("[[credential]]").unwrap_or_default();
            format!("{}{}", &COPY[..at], COPY[at..].replace(from, to))
        };
        for (text, want) in [
            (copy("X_PASSPHRASE", "Y_PASSPHRASE"), "nothing to copy"),
            (
                copy("worker:a-job", "production"),
                "in its job engine Worker",
            ),
            (copy("level = \"job\"", "level = \"deploy\""), "level job"),
            (copy("\"never\"", "\"quarterly\""), "rotation never"),
        ] {
            let err = err_of(&text);
            assert!(err.contains(want), "want {want:?}, got {err}");
        }
    }

    /// The drift check reads what the stack's plans read, so a scope added
    /// for the plans must reach it too.
    #[test]
    fn the_drift_token_holds_the_plans_read_scopes() -> anyhow::Result<()> {
        let d = Declarations::load(Path::new(DEFAULT_PATH))?;
        let scopes = |id: &str| d.get(id).map(|c| c.scopes.clone());
        assert!(scopes("cloudflare-infra-read").is_some());
        assert_eq!(
            scopes("job-runner-infra-drift"),
            scopes("cloudflare-infra-read")
        );
        Ok(())
    }

    #[test]
    fn only_a_read_app_is_shared_with_a_worker() {
        let app = r#"
[[credential]]
id = "a"
mint = "auth0-app"
vendor_name = "a"
level = "read"
stack = "auth0"
targets = ["repo", "worker:a-job"]
secrets = ["A_CLIENT_SECRET"]
plain = ["A_DOMAIN", "A_CLIENT_ID"]
rotation = "quarterly"
generation = 1
runbook = "r.md"
[credential.scopes]
auth0 = ["read:clients"]
"#;
        assert_eq!(err_of(app), "");
        let err = err_of(&app.replace("\"read\"", "\"apply\""));
        assert!(err.contains("exactly one target"), "{err}");
    }

    #[test]
    fn the_declared_job_tokens_each_have_their_own_worker_secret() -> anyhow::Result<()> {
        let d = Declarations::load(Path::new(DEFAULT_PATH))?;
        let jobs: Vec<&Credential> = d
            .credential
            .iter()
            .filter(|c| c.level == Level::Job && c.mint == Mint::CloudflareToken)
            .collect();
        assert_eq!(jobs.len(), 5);
        let names: BTreeSet<&str> = jobs.iter().map(|c| c.secrets[0].as_str()).collect();
        assert_eq!(names.len(), 5, "one slot per job");
        let pages_write: Vec<&str> = jobs
            .iter()
            .filter(|c| c.scopes.account.iter().any(|g| g == "Pages Write"))
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(pages_write, ["operate-jobs-retire-resources"]);
        Ok(())
    }

    #[test]
    fn two_read_credentials_for_one_stack_fail() {
        let one = r#"
[[credential]]
id = "ID"
mint = "cloudflare-token"
vendor_name = "ID"
level = "read"
stack = "cloudflare"
targets = ["repo"]
secrets = ["NAME_TOKEN"]
rotation = "quarterly"
generation = 1
lifetime_days = 180
runbook = "r.md"
[credential.scopes]
account = ["Pages Read"]
"#;
        let text = one.replace("ID", "a").replace("NAME", "A")
            + &one.replace("ID", "b").replace("NAME", "B");
        let err = err_of(&text);
        assert!(err.contains("already has a read credential"), "{err}");
    }

    #[test]
    fn never_rotated_needs_a_reason() {
        let text = PASSWORD.replace("quarterly", "never");
        assert!(Declarations::parse(&text).is_err());
    }

    #[test]
    fn an_owners_email_is_read_once_with_the_one_scope_it_needs() {
        let good = r#"
[[credential]]
id = "apps-first-admin"
mint = "owner-email"
vendor_name = "jimhillr-first-admin"
level = "deploy"
targets = ["production"]
plain = ["AUTHZ_BOOTSTRAP_ADMIN"]
rotation = "never"
why = "it names a person"
generation = 1
scopes.account = ["Account Settings Read"]
runbook = "r.md"
"#;
        assert_eq!(err_of(good), "");
        for (from, to, why) in [
            ("Settings Read", "Settings Write", "scopes are exactly"),
            ("\"never\"", "\"quarterly\"", "rotation never"),
            ("\"production\"", "\"repo\"", "repository secret"),
            ("plain = ", "variables = ", "one plain name"),
            (
                "vendor_name = \"jimhillr-first-admin\"\n",
                "",
                "vendor_name",
            ),
        ] {
            let got = err_of(&good.replace(from, to));
            assert!(got.contains(why), "{from} -> {to}: {got:?}");
        }
    }
}
