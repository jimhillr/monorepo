//! `infra mint`: make the infra tokens and passwords straight into GitHub
//! secrets (or, for a job's token, into its job engine Worker's secrets,
//! `worker_secrets.rs`), for the Infra Mint workflow (decision 0011, secrets decision
//! 0004 phase 0). It replaces `scripts/mint.sh`.
//!
//! What to make comes from `docs/secrets.toml`, never from a typed input:
//!
//! - a declared name missing from any of its targets is made, and the same
//!   new value written to every target (a new credential, or one moved to a
//!   new place);
//! - a vendor token whose live permissions differ from its declared
//!   `scopes` gets exactly those, in place, without a new value;
//! - a credential whose `generation` went up since `--before` (the
//!   declarations before the merged commit) is remade;
//! - the scheduled run (`--scheduled`) remakes every `quarterly` one;
//! - a copy left in a place the credential no longer lists is deleted once
//!   every listed place has it.
//!
//! - a `copy` credential is a value the workflow already holds, written into
//!   its job's Worker on every run (`copy.rs`).
//!
//! `OpenTofu` never does this: a vendor-made secret would land in its state.
//! Each value goes from the vendor's answer (or the runner's random source)
//! into `gh secret set` on stdin, masked in the log, and is never written to
//! git, state or a file, nor seen by anyone.

mod auth0;
mod auth0_email;
mod authz;
pub mod cli;
mod cloudflare;
mod copy;
mod data_key;
pub mod io;
pub mod local;
mod owner_email;
mod signing_key;
#[cfg(test)]
mod tests;
mod turnstile;
mod worker_secrets;

use crate::declared::{Credential, Declarations, Mint, Rotation, worker_of};
use anyhow::bail;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write;

/// The bootstrap credentials from `infra-credentials`, which a person made
/// (standards/docs/runbooks/infra-credentials-environment.md).
pub const BOOTSTRAP: &[&str] = &[
    "GH_TOKEN",
    "GITHUB_REPOSITORY",
    "AUTH0_INFRA_CREDENTIALS_DOMAIN",
    "AUTH0_INFRA_CREDENTIALS_CLIENT_ID",
    "AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET",
    "CLOUDFLARE_INFRA_CREDENTIALS_TOKEN",
    "CLOUDFLARE_ACCOUNT_ID",
];

/// The bootstrap names that are unset in `env`.
pub fn missing_bootstrap(env: &dyn Fn(&str) -> Option<String>) -> Vec<&'static str> {
    BOOTSTRAP
        .iter()
        .copied()
        .filter(|n| env(n).is_none_or(|v| v.is_empty()))
        .collect()
}

/// The settings a run needs, read from the environment.
#[derive(Debug, Clone)]
pub struct Settings {
    pub cf_api: String,
    pub cf_account: String,
    pub cf_token: String,
    pub auth0_scheme: String,
    pub auth0_domain: String,
    pub auth0_client_id: String,
    pub auth0_client_secret: String,
    /// The current deploy token, to find the state origin when this run
    /// doesn't make a new one.
    pub deploy_token: Option<String>,
    /// The values `copy` credentials write, by name (`copy.rs`).
    pub copies: BTreeMap<String, String>,
}

impl Settings {
    pub fn from_env(env: &dyn Fn(&str) -> Option<String>) -> Self {
        let get = |n: &str| env(n).unwrap_or_default();
        Self {
            cf_api: env("CF_API").unwrap_or_else(|| "https://api.cloudflare.com/client/v4".into()),
            cf_account: get("CLOUDFLARE_ACCOUNT_ID"),
            cf_token: get("CLOUDFLARE_INFRA_CREDENTIALS_TOKEN"),
            auth0_scheme: env("AUTH0_SCHEME").unwrap_or_else(|| "https".into()),
            auth0_domain: get("AUTH0_INFRA_CREDENTIALS_DOMAIN"),
            auth0_client_id: get("AUTH0_INFRA_CREDENTIALS_CLIENT_ID"),
            auth0_client_secret: get("AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET"),
            deploy_token: env("CLOUDFLARE_API_TOKEN").filter(|v| !v.is_empty()),
            copies: BTreeMap::new(),
        }
    }
}

/// What a run did, for the workflow.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Rows for the job summary: name, and what happened where.
    pub rows: Vec<(String, String)>,
    /// A new value means the state Worker must be redeployed.
    pub redeploy_state: bool,
    /// Projects whose deploy installs a new value (`redeploys =
    /// "project:<path>"`), for Push Main CI/CD to redeploy.
    pub redeploy_projects: Vec<String>,
    /// A stack's read or apply credential changed, so plans that failed
    /// for want of a scope can run again.
    pub rerun_infra: bool,
    /// New authz recipients, `(project, recipient.pub text)`: public, to
    /// commit by PR.
    pub recipients: Vec<(String, String)>,
    /// New data key recipients, `(project, data.pub text)`: public, to
    /// commit by PR.
    pub data_recipients: Vec<(String, String)>,
    /// Each commit signing key made, by id, with its public half.
    pub signing_keys: Vec<(String, String)>,
    /// New Turnstile widgets, `(widget name, sitekey)`: public, to commit
    /// in the product's page by PR.
    pub sitekeys: Vec<(String, String)>,
}

/// The credentials to remake even though every place has them: those
/// whose generation went up since `before`, and on the schedule every
/// quarterly one. Fails for one that must never be remade.
pub fn to_remake(
    declared: &Declarations,
    before: Option<&Declarations>,
    scheduled: bool,
) -> anyhow::Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for c in &declared.credential {
        let raised = before
            .and_then(|b| b.get(&c.id))
            .is_some_and(|old| c.generation > old.generation);
        if raised {
            match (c.rotation, c.mint) {
                (Rotation::Never, _) => bail!(
                    "{}: its generation went up, but it is never remade here: {}",
                    c.id,
                    c.why.as_deref().unwrap_or("see its runbook")
                ),
                (_, Mint::GithubApp) => {
                    bail!("{}: a GitHub App key is made by hand ({})", c.id, c.runbook)
                }
                _ => {
                    out.insert(c.id.clone());
                }
            }
        }
        if scheduled && c.rotation == Rotation::Quarterly {
            out.insert(c.id.clone());
        }
    }
    Ok(out)
}

/// One run of the mint.
pub struct Minter<'a> {
    pub http: &'a mut dyn io::Http,
    pub store: &'a mut dyn io::Store,
    pub keystore: &'a mut dyn io::Keystore,
    /// The job log (masks and progress), never a value except in a mask.
    pub log: &'a mut dyn Write,
    pub settings: Settings,
    have: BTreeSet<(String, String)>,
    /// Declared places that don't exist yet: environments the `github`
    /// stack hasn't made.
    absent: BTreeSet<String>,
    variables: BTreeSet<String>,
    remake: BTreeSet<String>,
    outcome: Outcome,
    minted_deploy_token: Option<String>,
    /// Every project deploy token's Workers, as `(credential id, Worker)`.
    project_workers: Vec<(String, String)>,
    cf: cloudflare::Cache,
    auth0_token: Option<String>,
    /// The short-lived token for Worker secrets, `(id, value)`, made on
    /// first use and deleted when the run ends.
    worker_token: Option<(String, String)>,
    /// The first wait after a vendor's rate limit (HTTP 429), doubled on
    /// each retry. Tests set it to zero.
    pub backoff: std::time::Duration,
}

impl<'a> Minter<'a> {
    pub fn new(
        http: &'a mut dyn io::Http,
        store: &'a mut dyn io::Store,
        keystore: &'a mut dyn io::Keystore,
        log: &'a mut dyn Write,
        settings: Settings,
    ) -> Self {
        Self {
            http,
            store,
            keystore,
            log,
            settings,
            have: BTreeSet::new(),
            absent: BTreeSet::new(),
            variables: BTreeSet::new(),
            remake: BTreeSet::new(),
            outcome: Outcome::default(),
            minted_deploy_token: None,
            project_workers: Vec::new(),
            cf: cloudflare::Cache::default(),
            auth0_token: None,
            worker_token: None,
            backoff: std::time::Duration::from_secs(2),
        }
    }

    /// A Worker that another project's deploy token deploys and `c`
    /// must not reach.
    fn workers_of_others(&self, c: &Credential) -> Option<String> {
        self.project_workers
            .iter()
            .find(|(id, w)| *id != c.id && !c.workers.contains(w))
            .map(|(_, w)| w.clone())
    }

    fn say(&mut self, line: &str) -> anyhow::Result<()> {
        writeln!(self.log, "mint: {line}")?;
        Ok(())
    }

    /// Mask a value in the job log, every line of it.
    fn mask(&mut self, value: &str) -> anyhow::Result<()> {
        for line in value.lines().filter(|l| !l.is_empty()) {
            writeln!(self.log, "::add-mask::{line}")?;
        }
        Ok(())
    }

    /// Make every declared credential that is due, then prune copies left
    /// behind.
    pub fn run(
        mut self,
        declared: &Declarations,
        remake: BTreeSet<String>,
    ) -> anyhow::Result<Outcome> {
        let result = self.run_all(declared, remake);
        // Delete the Worker secrets token even when the run failed.
        let finished = worker_secrets::finish(&mut self);
        result?;
        finished?;
        Ok(self.outcome)
    }

    fn run_all(&mut self, declared: &Declarations, remake: BTreeSet<String>) -> anyhow::Result<()> {
        self.remake = remake;
        self.project_workers = declared
            .project_deploys()
            .flat_map(|c| c.workers.iter().map(|w| (c.id.clone(), w.clone())))
            .collect();
        let environments = self.store.environments()?;
        for target in declared.all_targets() {
            if let Some(worker) = worker_of(&target) {
                // A Worker its first deploy hasn't made yet counts as absent.
                match worker_secrets::list(self, worker)? {
                    Some(names) => {
                        for name in names {
                            self.have.insert((target.clone(), name));
                        }
                    }
                    None => {
                        self.absent.insert(target);
                    }
                }
                continue;
            }
            if target != "repo" && !environments.contains(&target) {
                self.absent.insert(target);
                continue;
            }
            for name in self.store.list_secrets(&target)? {
                self.have.insert((target.clone(), name));
            }
        }
        self.variables = self.store.list_variables()?.into_iter().collect();
        // Cloudflare first: the state origin needs the deploy token.
        let order = [
            Mint::CloudflareToken,
            Mint::Password,
            Mint::StateOrigin,
            Mint::Auth0App,
            Mint::Auth0FlowConnection,
            Mint::Auth0EmailProvider,
            Mint::AndroidKeystore,
            Mint::AuthzKey,
            Mint::DataKey,
            Mint::TurnstileWidget,
            Mint::SshSigningKey,
            Mint::OwnerEmail,
            Mint::Copy,
        ];
        let due = order
            .iter()
            .flat_map(|kind| declared.credential.iter().filter(move |c| c.mint == *kind));
        for c in due {
            self.make(c)?;
        }
        self.prune(declared)
    }

    fn make(&mut self, c: &Credential) -> anyhow::Result<()> {
        let absent: Vec<String> = c
            .targets
            .iter()
            .filter(|t| self.absent.contains(*t))
            .cloned()
            .collect();
        if let Some(worker) = absent.iter().find_map(|t| worker_of(t)) {
            // A Worker that isn't deployed yet: its project's deploy makes it.
            self.say(&format!(
                "skipped {}: no Worker {worker} yet; run Infra Mint again once its deploy has made it",
                c.id
            ))?;
            self.outcome.rows.push((
                c.id.clone(),
                format!("skipped: Worker {worker} doesn't exist yet"),
            ));
            return Ok(());
        }
        if !absent.is_empty() {
            // A project's new deploy environment: Infra Apply of the
            // `github` stack makes it, after Jim approves that run.
            let places = absent.join(" ");
            self.say(&format!(
                "skipped {}: no environment {places} yet; run Infra Mint again once Infra Apply has made it",
                c.id
            ))?;
            self.outcome.rows.push((
                c.id.clone(),
                format!("skipped: environment {places} doesn't exist yet"),
            ));
            return Ok(());
        }
        if c.mint == Mint::CloudflareToken
            && let Some(group) = cloudflare::unscopable(self, c)?
        {
            // Cloudflare's token API has no per-Worker scope yet: skip this
            // token instead of failing every other credential's run.
            self.say(&format!(
                "skipped {}: Cloudflare can't grant '{group}' on one Worker through its token API yet",
                c.id
            ))?;
            self.outcome.rows.push((
                c.id.clone(),
                format!("skipped: '{group}' can't be scoped to one Worker yet"),
            ));
            return Ok(());
        }
        match c.mint {
            Mint::CloudflareToken => cloudflare::token(self, c),
            Mint::Auth0App => auth0::app(self, c),
            Mint::Auth0FlowConnection => auth0::flow_connection(self, c),
            Mint::Auth0EmailProvider => auth0_email::provider(self, c),
            Mint::Password => self.password(c),
            Mint::StateOrigin => self.origin(c),
            Mint::AndroidKeystore => self.android(c),
            Mint::AuthzKey => self.authz_key(c),
            Mint::DataKey => self.data_key(c),
            Mint::TurnstileWidget => turnstile::widget(self, c),
            Mint::SshSigningKey => self.signing_key(c),
            Mint::OwnerEmail => owner_email::save(self, c),
            Mint::Copy => copy::copy(self, c),
            Mint::GithubApp => Ok(()),
        }
    }

    /// Whether a credential is made this run: a name missing from one of
    /// its targets, or due to be remade.
    fn wanted(&self, c: &Credential) -> bool {
        self.remake.contains(&c.id) || self.missing(c)
    }

    fn missing(&self, c: &Credential) -> bool {
        c.stored_names().any(|name| {
            c.targets
                .iter()
                .any(|t| !self.have.contains(&(t.clone(), name.clone())))
        })
    }

    /// Store a value as the secret `name` in every target of `c`.
    fn put(&mut self, c: &Credential, name: &str, value: &str) -> anyhow::Result<()> {
        if value.is_empty() {
            bail!("empty value for {name}; not storing it");
        }
        self.mask(value)?;
        for target in &c.targets {
            if let Some(worker) = worker_of(target) {
                worker_secrets::set(self, worker, name, value)?;
            } else {
                self.store.set_secret(target, name, value)?;
            }
            self.have.insert((target.clone(), name.to_string()));
            let place = if target == "repo" {
                "repository secret".to_string()
            } else if let Some(worker) = worker_of(target) {
                format!("secret of the Worker {worker}")
            } else {
                format!("secret of {target}")
            };
            self.say(&format!("set {name} ({place})"))?;
            let row = if target == "repo" {
                "repository".to_string()
            } else if let Some(worker) = worker_of(target) {
                format!("Worker `{worker}`")
            } else {
                target.clone()
            };
            self.outcome.rows.push((name.to_string(), row));
        }
        if c.redeploys.as_deref() == Some("tofu_state") {
            self.outcome.redeploy_state = true;
        }
        if let Some(project) = c
            .redeploys
            .as_deref()
            .and_then(|r| r.strip_prefix("project:"))
            && !self.outcome.redeploy_projects.iter().any(|p| p == project)
        {
            self.outcome.redeploy_projects.push(project.to_string());
        }
        if c.stack.is_some() {
            self.outcome.rerun_infra = true;
        }
        Ok(())
    }

    fn password(&mut self, c: &Credential) -> anyhow::Result<()> {
        if self.wanted(c) {
            let value = local::password()?;
            let name = c.secrets[0].clone();
            self.put(c, &name, &value)?;
        }
        Ok(())
    }

    fn android(&mut self, c: &Credential) -> anyhow::Result<()> {
        if !self.wanted(c) {
            return Ok(());
        }
        let password = local::password()?;
        let keystore = local::base64(&self.keystore.make(&password)?);
        for name in c.secrets.clone() {
            let value = if name.ends_with("_PASSWORD") {
                &password
            } else {
                &keystore
            };
            self.put(c, &name, value)?;
        }
        Ok(())
    }

    /// The state Worker's URL, from the account's workers.dev subdomain.
    fn origin(&mut self, c: &Credential) -> anyhow::Result<()> {
        let name = c.variables[0].clone();
        if self.variables.contains(&name) && !self.remake.contains(&c.id) {
            return Ok(());
        }
        let Some(token) = self
            .minted_deploy_token
            .clone()
            .or_else(|| self.settings.deploy_token.clone())
        else {
            bail!(
                "{name} needs a deploy token; none was made in this run or given as CLOUDFLARE_API_TOKEN"
            );
        };
        let url = format!(
            "{}/accounts/{}/workers/subdomain",
            self.settings.cf_api, self.settings.cf_account
        );
        let answer = cloudflare::ok(
            self.http.call("GET", &url, Some(&token), None)?,
            "GET workers/subdomain",
        )?;
        let sub = answer["result"]["subdomain"].as_str().unwrap_or_default();
        if sub.is_empty()
            || !sub
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        {
            bail!("unexpected workers.dev subdomain {sub:?}");
        }
        let origin = format!("https://jimhillr-tofu-state.{sub}.workers.dev");
        self.store.set_variable(&name, &origin)?;
        self.variables.insert(name.clone());
        self.say(&format!("set variable {name}={origin}"))?;
        self.outcome
            .rows
            .push((name, format!("repository variable: {origin}")));
        Ok(())
    }

    /// Delete each copy of a declared secret in a place its credential no
    /// longer lists, once every listed place has it: a repository secret
    /// reaches every branch's workflows, so a copy left behind would undo
    /// the move.
    fn prune(&mut self, declared: &Declarations) -> anyhow::Result<()> {
        // Where each name is meant to be, over every credential: the same
        // name may live in several places for different credentials (each
        // project's deploy environment holds its own CLOUDFLARE_API_TOKEN).
        let meant: BTreeSet<(String, String)> = declared
            .credential
            .iter()
            .flat_map(|c| {
                c.targets
                    .iter()
                    .flat_map(move |t| c.stored_names().map(move |n| (t.clone(), n.clone())))
            })
            .collect();
        let mut stray: BTreeMap<(String, String), &Credential> = BTreeMap::new();
        let minted = declared
            .credential
            .iter()
            .filter(|c| c.mint != Mint::GithubApp);
        let targets = declared.all_targets();
        for c in minted {
            let elsewhere = targets.iter().filter(|t| !c.targets.contains(t));
            let copies =
                elsewhere.flat_map(|t| c.stored_names().map(move |n| (t.clone(), n.clone())));
            for key in copies.filter(|key| self.have.contains(key) && !meant.contains(key)) {
                stray.insert(key, c);
            }
        }
        for ((target, name), c) in stray {
            self.prune_one(c, &target, name)?;
        }
        Ok(())
    }

    fn prune_one(&mut self, c: &Credential, target: &str, name: String) -> anyhow::Result<()> {
        let missing: Vec<&str> = c
            .targets
            .iter()
            .filter(|t| !self.have.contains(&((*t).clone(), name.clone())))
            .map(String::as_str)
            .collect();
        let place = if target == "repo" {
            "repository"
        } else {
            target
        };
        if !missing.is_empty() {
            return self.say(&format!(
                "kept the {place} copy of {name} until it is in: {}",
                missing.join(" ")
            ));
        }
        if let Some(worker) = worker_of(target) {
            worker_secrets::delete(self, worker, &name)?;
        } else {
            self.store.delete_secret(target, &name)?;
        }
        self.have.remove(&(target.to_string(), name.clone()));
        self.say(&format!(
            "deleted the {place} copy of {name} (it is only in {} now)",
            c.targets.join(" ")
        ))?;
        self.outcome
            .rows
            .push((name, format!("deleted the {place} copy")));
        Ok(())
    }
}

/// The job summary for an outcome.
pub fn summary(outcome: &Outcome) -> String {
    let mut out = String::from("### Minted\n\n");
    if outcome.rows.is_empty() {
        out.push_str(
            "Nothing to do: every declared credential exists with its declared scopes. \
             Raise a credential's `generation` in infra/docs/secrets.toml to remake it.\n",
        );
        return out;
    }
    out.push_str("| Set | Where |\n| --- | --- |\n");
    for (name, place) in &outcome.rows {
        let _ = writeln!(out, "| `{name}` | {place} |");
    }
    for (widget, sitekey) in &outcome.sitekeys {
        let _ = write!(
            out,
            "\n#### Commit the `{widget}` Turnstile sitekey\n\n\
             Public: the page sends it to Turnstile. Commit it by PR where the page reads it.\n\n```text\n{sitekey}\n```\n"
        );
    }
    for (project, recipient) in &outcome.recipients {
        let _ = write!(
            out,
            "\n#### Commit `{project}/authz/recipient.pub`\n\n\
             Public: it only seals grants. Commit it by PR, then seal grants with \
             `chores authz seal --project {project}`.\n\n```text\n{recipient}```\n"
        );
    }
    for (project, recipient) in &outcome.data_recipients {
        let _ = write!(
            out,
            "\n#### Commit `{project}/authz/data.pub`\n\n\
             Public: it only seals the product's kept data. Commit it by PR \
             (standards/docs/runbooks/data-keys.md).\n\n```text\n{recipient}```\n"
        );
    }
    for (id, public) in &outcome.signing_keys {
        let _ = write!(
            out,
            "\n#### Add the `{id}` public key to both forges\n\n\
             Public: it only verifies commits. Add it as a signing key, never for \
             authentication (standards/docs/runbooks/gate-commit-signing.md).\n\n```text\n{public}\n```\n"
        );
    }
    out
}
