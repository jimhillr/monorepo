//! The Durable Object that keeps one [`Target`]. It reads the target,
//! changes it and saves it with nothing outside in between, so no two calls
//! mix, and its alarm carries the deploy forward. Nothing here decides
//! anything; [`crate::target`] and [`crate::run`] do.

use serde_json::{Value as Json, json};
use worker::{
    DurableObject, Env, Error, Request, Response, Result, State, console_error, console_log,
    durable_object,
};

use crate::cloud;
use crate::glue::{Ask, ask, now};
use crate::name::{Millis, TargetName};
use crate::target::{Needs, Outcome, Pace, Stale, Target};

/// The one key: the whole target, as JSON, so a save is all or nothing.
const KEY: &str = "target";
/// The target's own name, which an alarm isn't told.
const NAME: &str = "name";

#[durable_object(alarm)]
pub struct DeployTarget {
    state: State,
    env: Env,
}

impl DeployTarget {
    fn pace(&self) -> Pace {
        let seconds = |name: &str, usual: Millis| {
            self.env
                .var(name)
                .ok()
                .and_then(|v| v.to_string().parse::<Millis>().ok())
                .map_or(usual, |s| s * 1000)
        };
        let usual = Pace::default();
        Pace {
            lease: seconds("LEASE_SECONDS", usual.lease),
            retry: seconds("RETRY_SECONDS", usual.retry),
        }
    }

    async fn load(&self) -> Result<Target> {
        let saved: Option<String> = self.state.storage().get(KEY).await?;
        Ok(match saved {
            Some(json) => serde_json::from_str(&json)?,
            None => Target::default(),
        })
    }

    /// Saves the target and sets the alarm for what is next due in it.
    async fn save(&self, target: &Target) -> Result<()> {
        let storage = self.state.storage();
        storage.put(KEY, serde_json::to_string(target)?).await?;
        match target.wake_at() {
            Some(at) => {
                let wait = i64::try_from(at.saturating_sub(now())).unwrap_or(i64::MAX);
                storage.set_alarm(wait).await
            }
            None => storage.delete_alarm().await,
        }
    }

    async fn answer(&self, question: Ask) -> Result<Json> {
        let reached = match &question {
            Ask::Acquire { wanted, .. } => self.reached(&wanted.needs).await?,
            _ => Needs::new(),
        };
        let mut target = self.load().await?;
        let (now, pace) = (now(), self.pace());
        let held = |answer: std::result::Result<Json, Stale>| {
            answer.unwrap_or_else(|Stale| json!("stale"))
        };
        let answer = match question {
            Ask::Show => return Ok(json!(target)),
            Ask::Want(wanted) => {
                target.want(wanted, now);
                json!("saved")
            }
            Ask::Acquire { holder, wanted } => {
                json!(target.acquire(holder, &wanted, &reached, pace, now))
            }
            Ask::Renew { token } => held(
                target
                    .renew(token, pace, now)
                    .map(|until| json!({ "until": until })),
            ),
            Ask::Check { token, version } => {
                held(target.check(token, version, now).map(|()| json!("ok")))
            }
            Ask::Complete { token, outcome } => {
                held(target.complete(token, outcome, now).map(|()| json!("ok")))
            }
            Ask::Pin { why } => {
                target.pin(why, now);
                json!("ok")
            }
            Ask::Unpin => {
                target.unpin(now);
                json!("ok")
            }
        };
        self.save(&target).await?;
        Ok(answer)
    }

    /// The live `seq` of each dependency that has one.
    async fn reached(&self, needs: &Needs) -> Result<Needs> {
        let mut reached = Needs::new();
        for name in needs.keys() {
            let shown = ask(&self.env, name, &Ask::Show).await?;
            if let Some(live) = serde_json::from_str::<Target>(&shown)?.live {
                reached.insert(name.clone(), live.seq);
            }
        }
        Ok(reached)
    }

    /// Ends a lease that ran out, starts what is wanted, and takes the
    /// deploy as far as it goes now.
    async fn work(&self, name: &TargetName) -> Result<()> {
        let pace = self.pace();
        let mut target = self.load().await?;
        target.expire(now());
        self.save(&target).await?;
        let needs = target.wanted.map_or_else(Needs::new, |w| w.needs);
        let reached = self.reached(&needs).await?;
        // Read again: another call may have changed it meanwhile.
        let mut target = self.load().await?;
        if let Some(answer) = target.start(&reached, pace, now()) {
            console_log!("{name}: {}", json!(answer));
        }
        loop {
            let task = target.next(pace, now());
            // Saved before anything happens outside, so a Worker that stops
            // now goes on from this step.
            self.save(&target).await?;
            let Some(task) = task else { return Ok(()) };
            let report = cloud::act(&self.env, &name.to_string(), &task.action).await;
            target = self.load().await?;
            match target.report(&task, report, pace, now()) {
                Ok(None) => {}
                Ok(Some(outcome)) => tell(name, &outcome),
                Err(Stale) => console_error!("{name}: lost its lease at {:?}", task.step),
            }
            self.save(&target).await?;
        }
    }
}

fn tell(name: &TargetName, outcome: &Outcome) {
    match outcome {
        Outcome::Live { .. } => console_log!("{name}: {}", json!(outcome)),
        _ => console_error!("{name}: {}", json!(outcome)),
    }
}

impl DurableObject for DeployTarget {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    /// Only the service's own Worker and targets reach this ([`ask`]).
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let question: Ask = serde_json::from_str(&req.text().await?)?;
        if !matches!(question, Ask::Show) {
            let name = req.path().trim_start_matches('/').to_owned();
            self.state.storage().put(NAME, name).await?;
        }
        match self.answer(question).await {
            Ok(answer) => Response::from_json(&answer),
            Err(why) => Response::error(why.to_string(), 500),
        }
    }

    async fn alarm(&self) -> Result<Response> {
        let name: Option<TargetName> = self.state.storage().get(NAME).await?;
        let name = name.ok_or_else(|| Error::RustError("a target with no name".into()))?;
        if let Err(e) = self.work(&name).await {
            console_error!("{name}: {e}");
            let wait = i64::try_from(self.pace().retry).unwrap_or(i64::MAX);
            self.state.storage().set_alarm(wait).await?;
        }
        Response::ok("done")
    }
}
