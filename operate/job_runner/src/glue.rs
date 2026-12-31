//! The Workers runtime glue: the service-binding `fetch` handler, the daily
//! jobs and the `Runner` Durable Object that starts the Container.
//! The rules are in `run.rs` and `step.rs`.
//!
//! The only credentials it holds are the drift check's read-only ones
//! (`tofu_glue.rs`), which reach only that step's ask. A run's log is written to R2 and never to the
//! Worker's own logs, which see only the run id, the step and the exit code.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::Duration;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use worker::js_sys::JSON;
use worker::{
    Container, Context, Date, Delay, DurableObject, Env, Headers, Method, Request, RequestInit,
    Response, Result, ScheduleContext, ScheduledEvent, State, console_log, durable_object, event,
};

use crate::infra_drift::{self, InfraDrift, StackDrift};
use crate::licenses;
use crate::problems::Problems;
use crate::run::{
    self, ContainerAnswer, ContainerAsk, NOT_RUN, RunRequest, RunResult, SELF_TEST_KEY,
};
use crate::secrets_history;
use crate::start::{self, By, Ledger, Said, Startable};
use crate::step::Step;
use crate::tofu::{STACK, Stack, TofuAsk};
use crate::tofu_glue;
use crate::workflow_audit::{REPORT_KEY, WorkflowAudit};
use crate::{IMAGE, PORT, Route, Scheduled};

/// How many times to try the Container's port while it starts, a second
/// apart.
const START_TRIES: u32 = 60;

/// While another run is going, a job asks again this often, this many times
/// (10 minutes), so a check started by hand and a cron don't fail each other.
const BUSY_WAIT: Duration = Duration::from_secs(15);
const BUSY_TRIES: u32 = 40;

/// Where the starter keeps its [`Ledger`].
const LEDGER: &str = "started-by-hand";

fn var(env: &Env, name: &str) -> Option<String> {
    env.var(name).ok().map(|v| v.to_string())
}

fn now_ms() -> u64 {
    Date::now().as_millis()
}

fn json_error(status: u16, message: &str) -> Result<Response> {
    Ok(Response::from_json(&serde_json::json!({ "error": message }))?.with_status(status))
}

/// Reached only through a service binding: the Worker has no route and no
/// workers.dev address (`wrangler.toml`).
#[event(fetch)]
pub async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let method = req.method().to_string();
    match crate::route(&method, &req.path()) {
        Route::Health => Response::ok("ok\n"),
        Route::Info => {
            let mut res = Response::ok(crate::info_json(|n| var(&env, n)))?;
            res.headers_mut().set("Content-Type", "application/json")?;
            res.headers_mut().set("Cache-Control", "max-age=60")?;
            Ok(res)
        }
        Route::Version => {
            let mut res = Response::ok(crate::version_json(|n| var(&env, n)))?;
            res.headers_mut().set("Content-Type", "application/json")?;
            Ok(res)
        }
        Route::Run => {
            let body = req.text().await?;
            if body.len() > run::MAX_REQUEST {
                return json_error(413, "the request is too big");
            }
            let request: RunRequest = match serde_json::from_str(&body) {
                Ok(request) => request,
                Err(e) => return json_error(400, &format!("not a run request: {e}")),
            };
            if let Err(e) = request.check() {
                return json_error(400, &e);
            }
            ask_runner(&env, &body).await
        }
        Route::Start(job) => ask_starter(&env, Method::Post, By::Person, job).await,
        Route::Started(job) => ask_starter(&env, Method::Get, By::Person, job).await,
        Route::WrongMethod => json_error(405, "wrong method"),
        Route::NotFound => json_error(404, "not found"),
    }
}

/// The scheduled jobs, each one step ([`crate::job_for_cron`]).
#[event(scheduled)]
pub async fn scheduled(event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    match crate::job_for_cron(&event.cron()) {
        Some(Scheduled::SelfTest) => self_test(&env).await,
        Some(Scheduled::WorkflowAudit) => start_workflow_audit(&env).await,
        Some(Scheduled::Licenses) => check(&env, Step::Licenses, licenses::REPORT_KEY).await,
        Some(Scheduled::SecretsHistory) => {
            check(&env, Step::SecretsHistory, secrets_history::REPORT_KEY).await;
        }
        Some(Scheduled::EvalResults) => eval_results(&env).await,
        Some(Scheduled::EvalsObserve) => evals_observe(&env).await,
        Some(Scheduled::InfraDrift) => infra_drift(&env).await,
        None => console_log!("job runner: unmapped cron {}", event.cron()),
    }
}

/// Runs `step` on its branch and answers its result, or why there is none.
async fn run_newest(env: &Env, step: Step) -> std::result::Result<RunResult, String> {
    run_with(env, step, BTreeMap::new()).await
}

/// [`run_newest`] with the step's `inputs`.
async fn run_with(
    env: &Env,
    step: Step,
    inputs: BTreeMap<String, String>,
) -> std::result::Result<RunResult, String> {
    let request = RunRequest {
        step: step.name().to_string(),
        sha: step.branch().to_string(),
        inputs,
    };
    let body = serde_json::to_string(&request).map_err(|e| e.to_string())?;
    let mut tries = 1;
    let mut res = loop {
        let res = ask_runner(env, &body)
            .await
            .map_err(|e| format!("the Runner didn't answer: {e}"))?;
        if res.status_code() != 409 || tries == BUSY_TRIES {
            break res;
        }
        tries += 1;
        Delay::from(BUSY_WAIT).await;
    };
    let status = res.status_code();
    let answer = res.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str(&answer).map_err(|_| format!("the Runner answered HTTP {status}"))
}

/// Keeps `value` as JSON at `key` in R2.
async fn keep_json(env: &Env, key: &str, value: &impl serde::Serialize) {
    let json = serde_json::to_string(value).unwrap_or_default();
    match env.bucket("ARTIFACTS") {
        Ok(bucket) => {
            if let Err(e) = bucket.put(key, json).execute().await {
                console_log!("job runner: R2 write of {key} failed: {e}");
            }
        }
        Err(e) => console_log!("job runner: no ARTIFACTS binding for {key}: {e}"),
    }
}

/// The daily self-test: the dry-run step, its result also kept at
/// [`SELF_TEST_KEY`] so one read shows whether the runner works.
async fn self_test(env: &Env) {
    match run_newest(env, Step::GitLog).await {
        Ok(result) => {
            console_log!(
                "job runner self-test {}: exit {}, passed {}",
                result.id,
                result.exit_code,
                result.passed()
            );
            keep_json(env, SELF_TEST_KEY, &result).await;
        }
        Err(e) => console_log!("job runner self-test: {e}"),
    }
}

/// The daily workflow audit starts the way a press on pane's Run now does, so
/// a broken start is seen without a press: no report, and pane's light turns
/// red. A start that is refused says why in the report.
async fn start_workflow_audit(env: &Env) {
    let job = Startable::WorkflowAudit;
    let mut tries = 1;
    let refused = loop {
        match ask_starter(env, Method::Post, By::Schedule, job).await {
            Ok(res) if res.status_code() == 202 => return,
            Ok(res) if res.status_code() == 409 && tries < BUSY_TRIES => {}
            Ok(mut res) => {
                let status = res.status_code();
                let why = res.json::<Said>().await.ok().and_then(|said| said.error);
                break why.unwrap_or_else(|| format!("the starter answered HTTP {status}"));
            }
            Err(e) => break format!("the starter didn't answer: {e}"),
        }
        tries += 1;
        Delay::from(BUSY_WAIT).await;
    };
    console_log!("job runner workflow audit: not started: {refused}");
    let report = WorkflowAudit::not_run(run::rfc3339(now_ms()), refused);
    keep_json(env, REPORT_KEY, &report).await;
}

/// The daily workflow audit: zizmor over every workflow, and its report for
/// pane, written whether or not the audit could run.
async fn workflow_audit(env: &Env) {
    let report = match run_newest(env, Step::Zizmor).await {
        Ok(result) => WorkflowAudit::from_run(&result),
        Err(e) => WorkflowAudit::not_run(run::rfc3339(now_ms()), e),
    };
    console_log!(
        "job runner workflow audit: worst {}, {} error(s)",
        report.worst.as_deref().unwrap_or("none"),
        report.errors.len()
    );
    keep_json(env, REPORT_KEY, &report).await;
}

/// A step that looks for problems, and its report for pane at `key`, written
/// whether or not the step could run.
async fn check(env: &Env, step: Step, key: &str) {
    let run = run_newest(env, step).await;
    let report = Problems::from_run(run::rfc3339(now_ms()), run.as_ref().map_err(Clone::clone));
    console_log!(
        "job runner {}: {} problem(s){}",
        step.name(),
        report.problems.len(),
        if report.error.is_some() {
            ", couldn't finish"
        } else {
            ""
        }
    );
    keep_json(env, key, &report).await;
}

/// The eval results for pane. The Runner keeps the step's file when it
/// passed, so a failed run leaves the last good one, and pane shows its date.
async fn eval_results(env: &Env) {
    match run_newest(env, Step::EvalResults).await {
        Ok(result) => console_log!(
            "job runner eval results {}: exit {}, passed {}",
            result.id,
            result.exit_code,
            result.passed()
        ),
        Err(e) => console_log!("job runner eval results: {e}"),
    }
}

/// The daily check of everything live, then the eval results for pane with
/// it. A run that fails leaves the earlier checks, which stop counting after
/// 2 days, so pane says when this stops.
async fn evals_observe(env: &Env) {
    match run_newest(env, Step::EvalsObserve).await {
        Ok(result) => console_log!(
            "job runner live evals {}: exit {}, passed {}",
            result.id,
            result.exit_code,
            result.passed()
        ),
        Err(e) => console_log!("job runner live evals: {e}"),
    }
    eval_results(env).await;
}

/// The weekly infra drift check: each stack in turn, and one report for
/// pane, written whether or not every stack could be checked.
async fn infra_drift(env: &Env) {
    let mut stacks = Vec::new();
    for stack in Stack::ALL {
        let inputs = BTreeMap::from([(STACK.to_string(), stack.name().to_string())]);
        let run = run_with(env, Step::InfraDrift, inputs).await;
        let said = StackDrift::from_run(stack, run.as_ref().map_err(Clone::clone));
        console_log!(
            "job runner infra drift: {} {} drifted{}",
            said.stack,
            said.drifted.len(),
            if said.error.is_some() {
                ", couldn't finish"
            } else {
                ""
            }
        );
        stacks.push(said);
        // Kept after each stack, so a check cut short still reports: the
        // stacks not reached yet say so.
        let waiting = Stack::ALL.iter().skip(stacks.len()).map(|next| {
            StackDrift::from_run(
                *next,
                Err("the check stopped before this stack".to_string()),
            )
        });
        let report = InfraDrift {
            version: 1,
            taken_at: run::rfc3339(now_ms()),
            stacks: stacks.iter().cloned().chain(waiting).collect(),
        };
        keep_json(env, infra_drift::REPORT_KEY, &report).await;
    }
}

/// Hands a checked request body to the one `Runner`.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the Runner Durable Object (no network)"
)]
async fn ask_runner(env: &Env, body: &str) -> Result<Response> {
    let stub = env
        .durable_object("RUNNER")?
        .id_from_name("runner")?
        .get_stub()?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(body.to_string().into()));
    let req = Request::new_with_init("https://runner/run", &init)?;
    stub.fetch_with_request(req).await
}

/// Asks the one starter to start `job`, or whether it is still running. It
/// is a second `Runner`, so its alarm outlives the caller while the first
/// one runs the steps. It never starts a Container of its own.
async fn ask_starter(env: &Env, method: Method, by: By, job: Startable) -> Result<Response> {
    let stub = env
        .durable_object("RUNNER")?
        .id_from_name("starter")?
        .get_stub()?;
    let url = format!("https://starter{}{}", by.prefix(), job.name());
    stub.fetch_with_request(Request::new(&url, method)?).await
}

// The two parts of the runtime's Container that Durable Object scheduling
// needs and workers-rs 0.9 doesn't bind (as in bear_down/live's Oddsmaker):
// `images`, every image of the `[[containers]]` entry by name, and `start`
// with an image and an instance type.
#[wasm_bindgen]
extern "C" {
    type ScheduledContainer;

    #[wasm_bindgen(method, getter)]
    fn images(this: &ScheduledContainer) -> JsValue;

    #[wasm_bindgen(method, catch)]
    fn start(this: &ScheduledContainer, options: &JsValue) -> std::result::Result<(), JsValue>;
}

pub(crate) fn js_text(value: &JsValue) -> String {
    value.as_string().unwrap_or_else(|| format!("{value:?}"))
}

/// Starts the Container from the [`IMAGE`] on the step's instance type.
/// No internet but the checkout's: the runtime has no per-host list, so
/// the step allow-list is what keeps the Container to its checkout.
fn start(container: &Container, step: Step) -> std::result::Result<(), String> {
    let runtime: &ScheduledContainer = container.as_ref().unchecked_ref();
    let images = JSON::stringify(&runtime.images())
        .ok()
        .and_then(|text| text.as_string())
        .unwrap_or_default();
    let images: BTreeMap<String, String> = serde_json::from_str(&images).unwrap_or_default();
    let image = images
        .get(IMAGE)
        .filter(|image| !image.is_empty())
        .ok_or_else(|| format!("the Container has no image named {IMAGE}"))?;
    let options = serde_json::json!({
        "image": image,
        "instance": step.instance(),
        "enableInternet": true,
    });
    let options = JSON::parse(&options.to_string()).map_err(|e| js_text(&e))?;
    runtime.start(&options).map_err(|e| js_text(&e))
}

/// Starts the Container, hands it the ask and waits for its answer, trying
/// its port while it starts.
async fn ask_container(
    state: &State,
    step: Step,
    ask: &ContainerAsk,
) -> std::result::Result<ContainerAnswer, String> {
    let container = state
        .container()
        .ok_or("no container is configured for the Runner")?;
    if !container.running() {
        start(&container, step)?;
    }
    let port = container.get_tcp_port(PORT).map_err(|e| e.to_string())?;
    let body = serde_json::to_string(ask).map_err(|e| e.to_string())?;
    let mut last = String::new();
    for _ in 0..START_TRIES {
        let h = Headers::new();
        h.set("Content-Type", "application/json")
            .map_err(|e| e.to_string())?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(h)
            .with_body(Some(body.clone().into()));
        match port.fetch("http://container/run", Some(init)).await {
            Ok(mut res) => {
                let status = res.status_code();
                let text = res.text().await.map_err(|e| e.to_string())?;
                if status != 200 {
                    return Err(format!(
                        "the Container answered HTTP {status}: {}",
                        text.chars().take(200).collect::<String>()
                    ));
                }
                // A made file is JSON inside JSON, so its quotes are escaped:
                // allow twice its size.
                let most =
                    run::MAX_LOG + 64 * 1024 + step.output_key().map_or(0, |_| 2 * run::MAX_OUTPUT);
                if text.len() > most {
                    return Err(format!("the answer is {} bytes", text.len()));
                }
                return serde_json::from_str(&text).map_err(|e| e.to_string());
            }
            // Not listening yet: the Container is still starting.
            Err(e) => last = e.to_string(),
        }
        Delay::from(Duration::from_secs(1)).await;
    }
    Err(format!("the Container didn't answer: {last}"))
}

/// The one `Runner` (`id_from_name("runner")`): one run at a time, so at
/// most one Container runs (`max_instances = 1` in its resource record).
#[durable_object(alarm)]
pub struct Runner {
    state: State,
    env: Env,
    busy: Cell<bool>,
}

impl Runner {
    async fn ledger(&self) -> Result<Ledger> {
        let text: Option<String> = self.state.storage().get(LEDGER).await?;
        // One it can't read is from another version: start a new one.
        Ok(text
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default())
    }

    async fn keep_ledger(&self, ledger: &Ledger) -> Result<()> {
        let text = serde_json::to_string(ledger)?;
        self.state.storage().put(LEDGER, text).await
    }

    /// The starter's half of `/start/<job>` and `/scheduled/<job>`.
    async fn started(&self, start: bool, by: By, job: Startable) -> Result<Response> {
        let mut ledger = self.ledger().await?;
        if !start {
            return Response::from_json(&ledger.said(job, now_ms()));
        }
        let (status, said, run) = ledger.start(job, by, now_ms());
        if run {
            self.keep_ledger(&ledger).await?;
            self.state.storage().set_alarm(0).await?;
            console_log!("job runner: {} started, by {by:?}", job.name());
        }
        Ok(Response::from_json(&said)?.with_status(status))
    }

    /// Runs the check the starter was asked for.
    async fn run_started(&self) -> Result<()> {
        let mut ledger = self.ledger().await?;
        let taken = ledger.take();
        self.keep_ledger(&ledger).await?;
        let Some((job, asked)) = taken else {
            return Ok(());
        };
        match job {
            Startable::WorkflowAudit => workflow_audit(&self.env).await,
            Startable::InfraDrift => infra_drift(&self.env).await,
            Startable::Licenses => {
                check(&self.env, Step::Licenses, job.report_key()).await;
            }
            Startable::SecretsHistory => {
                check(&self.env, Step::SecretsHistory, job.report_key()).await;
            }
        }
        let written = self
            .env
            .bucket("ARTIFACTS")?
            .head(job.report_key())
            .await?
            .map(|object| object.uploaded().as_millis());
        let mut ledger = self.ledger().await?;
        ledger.finish(job, start::unreported(asked, written));
        self.keep_ledger(&ledger).await
    }

    /// The state and credentials of the stack `request` names.
    async fn gather(&self, request: &RunRequest) -> std::result::Result<TofuAsk, String> {
        tofu_glue::gather(&self.env, request.stack()?).await
    }

    /// The file an earlier run made that `step` reads. One that can't be
    /// read is an error, never "none yet": the step would drop its history.
    async fn earlier(&self, step: Step) -> std::result::Result<Option<String>, String> {
        let Some(key) = step.reads_key() else {
            return Ok(None);
        };
        let read = async {
            let object = self.env.bucket("ARTIFACTS")?.get(key).execute().await?;
            match object.as_ref().and_then(worker::Object::body) {
                Some(body) => body.text().await.map(Some),
                None => Ok(None),
            }
        };
        read.await.map_err(|e| format!("reading {key}: {e}"))
    }

    async fn run(&self, request: &RunRequest, step: Step) -> RunResult {
        let started = now_ms();
        let id = run::run_id(started, step, &request.sha);
        let (tofu, untold) = if step.holds_credentials() {
            match self.gather(request).await {
                Ok(tofu) => (Some(tofu), None),
                Err(why) => (None, Some(why)),
            }
        } else {
            (None, None)
        };
        let (earlier, unread) = match self.earlier(step).await {
            Ok(earlier) => (earlier, None),
            Err(why) => (None, Some(why)),
        };
        let ask = ContainerAsk {
            id: id.clone(),
            step: request.step.clone(),
            sha: request.sha.clone(),
            inputs: request.inputs.clone(),
            source: var(&self.env, "CHECKOUT_FROM").unwrap_or_default(),
            // No token yet: the source is readable without one while the
            // repository is public. A token minted per run is the to-do
            // operate/issues/job-runner-read-token.md, before the flip.
            token: None,
            tofu,
            earlier,
        };
        let (answer, error) = match untold.or(unread).map_or_else(|| ask.check(), Err) {
            Err(e) => (None, Some(e)),
            Ok(_) => match ask_container(&self.state, step, &ask).await {
                Ok(answer) => (Some(answer), None),
                Err(e) => (None, Some(e)),
            },
        };
        if let Some(container) = self.state.container() {
            // Stopped after every run; a failure here only costs time.
            let _ = container.destroy(None).await;
        }
        let log = match (&answer, &error) {
            (Some(answer), _) => run::clean_log(&answer.log, &ask.secrets()),
            (None, Some(e)) => format!("job runner: {e}\n"),
            (None, None) => String::new(),
        };
        let mut result = RunResult {
            log_key: run::log_key(&id),
            log_bytes: log.len(),
            id,
            step: request.step.clone(),
            sha: request.sha.clone(),
            commit: answer
                .as_ref()
                .map_or_else(String::new, |a| a.commit.clone()),
            exit_code: answer.as_ref().map_or(NOT_RUN, |a| a.exit_code),
            timed_out: answer.as_ref().is_some_and(|a| a.timed_out),
            found: answer.as_ref().map_or_else(Vec::new, |a| a.found.clone()),
            started_at: run::rfc3339(started),
            finished_at: run::rfc3339(now_ms()),
            error,
        };
        // Only the branch's newest commit replaces what pane shows, never
        // an older one a caller named.
        if let (true, Some(key), Some(output)) = (
            result.passed() && request.sha == step.branch(),
            step.output_key(),
            answer.and_then(|a| a.output),
        ) {
            self.keep_output(&mut result, key, output).await;
        }
        self.keep(&result, log).await;
        result
    }

    /// Writes the file the step made to R2 at `key`. A failure is the
    /// caller's to see: the run then says it didn't pass.
    async fn keep_output(&self, result: &mut RunResult, key: &str, output: String) {
        let written = match self.env.bucket("ARTIFACTS") {
            Ok(bucket) => bucket.put(key, output).execute().await.map(|_| ()),
            Err(e) => Err(e),
        };
        if let Err(e) = written {
            console_log!("job runner {}: R2 write of {key} failed: {e}", result.id);
            result.error = Some(format!("writing {key}: {e}"));
        }
    }

    /// Writes the log and the result to R2. A failed write is logged and
    /// noted in the answer's `error`, never retried here.
    async fn keep(&self, result: &RunResult, log: String) {
        let Ok(bucket) = self.env.bucket("ARTIFACTS") else {
            console_log!("job runner {}: no ARTIFACTS binding", result.id);
            return;
        };
        let json = serde_json::to_string(result).unwrap_or_default();
        for (key, body) in [
            (result.log_key.clone(), log),
            (run::result_key(&result.id), json),
        ] {
            if let Err(e) = bucket.put(&key, body).execute().await {
                console_log!("job runner {}: R2 write of {key} failed: {e}", result.id);
            }
        }
    }
}

impl DurableObject for Runner {
    fn new(state: State, env: Env) -> Self {
        Self {
            state,
            env,
            busy: Cell::new(false),
        }
    }

    /// Internal only, reached through the `RUNNER` binding: `POST /run`
    /// with a [`RunRequest`] runs it and answers its [`RunResult`]. The
    /// starter answers `/start/<job>` and `/scheduled/<job>`.
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        if let Some((job, by)) = Startable::asked(&req.path()) {
            return self.started(req.method() == Method::Post, by, job).await;
        }
        if req.path() != "/run" || req.method() != Method::Post {
            return json_error(404, "not found");
        }
        let Ok(request) = req.json::<RunRequest>().await else {
            return json_error(400, "not a run request");
        };
        let step = match request.check() {
            Ok(step) => step,
            Err(e) => return json_error(400, &e),
        };
        if self.busy.replace(true) {
            return json_error(409, "a run is already going; try again when it ends");
        }
        let result = self.run(&request, step).await;
        self.busy.set(false);
        console_log!(
            "job runner {}: {} exit {}{}",
            result.id,
            result.step,
            result.exit_code,
            if result.error.is_some() {
                " (not run)"
            } else {
                ""
            }
        );
        Response::from_json(&result)
    }

    /// Only the starter sets one. A failure is logged, not thrown: a retry
    /// would only find the run already taken.
    async fn alarm(&self) -> Result<Response> {
        if let Err(e) = self.run_started().await {
            console_log!("job runner: the starter's check failed: {e}");
        }
        Response::ok("done")
    }
}
