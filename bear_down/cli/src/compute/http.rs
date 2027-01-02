//! Just enough HTTP/1.1 for `Oddsmaker` and the Container's health checks:
//! one request a connection, a body only with `Content-Length`, and every
//! answer closes the connection. Each connection gets its own thread, so a
//! health check is answered while a computation runs, and one computation
//! runs at a time: a second `POST /compute` meanwhile is told `409`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::Args;
use super::answer::{self, Request};
use super::injuries;
use super::pages;
use super::standings;

/// The longest request line and headers together.
const MAX_HEAD: usize = 16 * 1024;
/// The longest body: a request with [`answer::MAX_PENDING`] ids fits.
const MAX_BODY: usize = 64 * 1024;
/// How long a client may take to send its request.
const READ_TIMEOUT: Duration = Duration::from_secs(10);

/// An HTTP answer.
#[derive(Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub body: String,
}

impl Response {
    fn json(status: u16, body: String) -> Self {
        Response {
            status,
            content_type: "application/json",
            body,
        }
    }

    fn error(status: u16, message: &str) -> Self {
        Response::json(status, serde_json::json!({ "error": message }).to_string())
    }

    fn text(status: u16, body: &str) -> Self {
        Response {
            status,
            content_type: "text/plain; charset=utf-8",
            body: body.to_string(),
        }
    }
}

/// Answers connections on `listener` until the process stops.
pub fn serve(listener: TcpListener, args: &Args) -> anyhow::Result<()> {
    let busy = Arc::new(Mutex::new(()));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let (args, busy) = (args.clone(), Arc::clone(&busy));
        std::thread::spawn(move || {
            if let Err(error) = connection(stream, &args, &busy) {
                eprintln!("bear_down: compute connection: {error:#}");
            }
        });
    }
    Ok(())
}

fn connection(mut stream: TcpStream, args: &Args, busy: &Mutex<()>) -> anyhow::Result<()> {
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    let response = match read_request(&mut stream) {
        Ok((method, path, body)) => route(&method, &path, &body, args, busy),
        Err(error) => Response::error(400, &error),
    };
    write_response(&mut stream, &response)
}

/// Reads the method, the path and the body.
fn read_request(stream: &mut TcpStream) -> Result<(String, String, Vec<u8>), String> {
    let mut reader = BufReader::new(stream);
    let mut head = Vec::new();
    let mut length = 0;
    let mut first = String::new();
    loop {
        let mut line = Vec::new();
        let read = reader
            .by_ref()
            .take((MAX_HEAD - head.len()) as u64)
            .read_until(b'\n', &mut line)
            .map_err(|error| error.to_string())?;
        if read == 0 || !line.ends_with(b"\n") {
            return Err("the request's head is cut off or too long".to_string());
        }
        head.extend_from_slice(&line);
        let line = String::from_utf8(line).map_err(|_| "the head isn't UTF-8".to_string())?;
        let line = line.trim_end_matches(['\r', '\n']);
        if first.is_empty() {
            first = line.to_string();
            continue;
        }
        if line.is_empty() {
            break;
        }
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| format!("{line:?} is not a header"))?;
        let (name, value) = (name.trim().to_ascii_lowercase(), value.trim());
        if name == "content-length" {
            length = value
                .parse::<usize>()
                .map_err(|_| "Content-Length is not a number".to_string())?;
        } else if name == "transfer-encoding" {
            return Err("send the body with Content-Length".to_string());
        }
    }
    if length > MAX_BODY {
        return Err(format!("the body is over {MAX_BODY} bytes"));
    }
    let mut parts = first.split(' ');
    let (Some(method), Some(path), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(format!("{first:?} is not a request line"));
    };
    if !version.starts_with("HTTP/1.") {
        return Err(format!("{version} is not HTTP/1.x"));
    }
    let mut body = vec![0; length];
    reader
        .read_exact(&mut body)
        .map_err(|_| "the body is shorter than Content-Length".to_string())?;
    Ok((method.to_string(), path.to_string(), body))
}

/// Answers one request.
pub fn route(method: &str, path: &str, body: &[u8], args: &Args, busy: &Mutex<()>) -> Response {
    match (method, path) {
        ("GET", "/livez" | "/readyz" | "/startupz" | "/healthz") => Response::text(200, "ok\n"),
        ("GET", "/infoz" | "/version.json") => Response::json(200, info()),
        ("POST", "/compute") => compute(body, args, busy),
        // A download and a page, so these needn't wait for a computation.
        ("POST", "/injuries") => page(injuries::answer(args)),
        ("POST", "/standings") => page(standings::answer(args)),
        ("POST", "/stats") => page(pages::stats(args)),
        ("POST", "/matchups") => page(pages::matchups(args)),
        (_, "/livez" | "/readyz" | "/startupz" | "/healthz" | "/infoz" | "/version.json") => {
            Response::error(405, "use GET")
        }
        (_, "/compute" | "/injuries" | "/standings" | "/stats" | "/matchups") => {
            Response::error(405, "use POST")
        }
        _ => Response::error(404, "not found"),
    }
}

/// A page's answer; it fails only when nflverse can't be read.
fn page(answer: anyhow::Result<String>) -> Response {
    match answer {
        Ok(json) => Response::json(200, json),
        Err(error) => Response::error(502, &format!("{error:#}")),
    }
}

fn compute(body: &[u8], args: &Args, busy: &Mutex<()>) -> Response {
    let request: Request = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(error) => return Response::error(400, &format!("not a compute request: {error}")),
    };
    if let Err(error) = request.check() {
        return Response::error(400, &format!("{error:#}"));
    }
    let Ok(_running) = busy.try_lock() else {
        return Response::error(409, "a computation is already running");
    };
    let csv = match crate::read_games(&args.games) {
        Ok(csv) => csv,
        Err(error) => return Response::error(502, &format!("{error:#}")),
    };
    match answer::answer(&csv, &request, args.simulations) {
        Ok(answer) => {
            eprintln!(
                "bear_down: compute key {} scored {} waiting {} guides {}",
                answer.key,
                answer.scored.len(),
                answer.waiting.len(),
                answer.guides.as_ref().map_or(0, Vec::len)
            );
            match serde_json::to_string(&answer) {
                Ok(json) => Response::json(200, json),
                Err(error) => Response::error(500, &error.to_string()),
            }
        }
        Err(error) => Response::error(500, &format!("{error:#}")),
    }
}

/// What this binary is: `/infoz` and `/version.json`. The commit and build
/// time come from `DEPLOY_COMMIT` and `DEPLOY_TIME` at build time, which
/// Push Main CI/CD sets (IMG-007); a build without them says `null`.
fn info() -> String {
    serde_json::json!({
        "project": "bear_down",
        "program": "bear_down compute",
        "commit": option_env!("DEPLOY_COMMIT").filter(|value| !value.is_empty()),
        "built_at": option_env!("DEPLOY_TIME").filter(|value| !value.is_empty()),
        "model": bear_down_core::MODEL_VERSION,
        "simulator": crate::inputs::simulator(),
    })
    .to_string()
}

fn write_response(stream: &mut TcpStream, response: &Response) -> anyhow::Result<()> {
    let reason = match response.status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        502 => "Bad Gateway",
        _ => "Internal Server Error",
    };
    write!(
        stream,
        "HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        response.status,
        response.content_type,
        response.body.len()
    )?;
    stream.write_all(response.body.as_bytes())?;
    stream.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(file: &str) -> String {
        format!("{}/fixtures/compute/{file}", env!("CARGO_MANIFEST_DIR"))
    }

    fn fixture_args() -> Args {
        Args {
            listen: "127.0.0.1:0".to_string(),
            games: concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/compute/games.csv").to_string(),
            simulations: Some(20),
            injuries: Some(
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/injuries.csv").to_string(),
            ),
            team_stats: Some(fixture("stats_team.csv")),
            player_stats: Some(fixture("stats_player.csv")),
        }
    }

    /// Sends `raw` to a server on a free port and returns its whole answer.
    fn exchange(raw: &[u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
        let addr = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
        let args = fixture_args();
        std::thread::spawn(move || serve(listener, &args));
        let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("{e}"));
        stream.write_all(raw).unwrap_or_else(|e| panic!("{e}"));
        let mut answer = String::new();
        stream
            .read_to_string(&mut answer)
            .unwrap_or_else(|e| panic!("{e}"));
        answer
    }

    fn post(body: &str) -> String {
        exchange(
            format!(
                "POST /compute HTTP/1.1\r\nHost: container\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .as_bytes(),
        )
    }

    #[test]
    fn health_endpoints_answer_ok() {
        for path in ["/livez", "/readyz", "/startupz", "/healthz"] {
            let answer = exchange(format!("GET {path} HTTP/1.1\r\nHost: c\r\n\r\n").as_bytes());
            assert!(
                answer.starts_with("HTTP/1.1 200 OK\r\n"),
                "{path}: {answer}"
            );
            assert!(answer.ends_with("\r\n\r\nok\n"), "{path}: {answer}");
        }
    }

    #[test]
    fn infoz_names_the_model_and_simulator() {
        let answer = exchange(b"GET /infoz HTTP/1.1\r\nHost: c\r\n\r\n");
        assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
        assert!(answer.contains(crate::inputs::simulator()), "{answer}");
        assert!(answer.contains(bear_down_core::MODEL_VERSION), "{answer}");
    }

    #[test]
    fn compute_over_http_answers_the_key_and_guides() {
        let answer = post(r#"{"current":null,"pending":["2025_18_CAR_TB"]}"#);
        assert!(
            answer.starts_with("HTTP/1.1 200 OK\r\n"),
            "{}",
            &answer[..answer.len().min(300)]
        );
        let body = answer.split_once("\r\n\r\n").map_or("", |(_, body)| body);
        let json: serde_json::Value = serde_json::from_str(body).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(json["waiting"], serde_json::json!(["2025_18_CAR_TB"]));
        assert_eq!(json["guides"].as_array().map(Vec::len), Some(32));
        assert_eq!(json["key"].as_str().map(str::len), Some(32));
    }

    #[test]
    fn bad_requests_are_refused_without_computing() {
        assert!(post("not json").starts_with("HTTP/1.1 400 "));
        assert!(post(r#"{"current":"nope"}"#).starts_with("HTTP/1.1 400 "));
        let chunked = b"POST /compute HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n";
        assert!(exchange(chunked).starts_with("HTTP/1.1 400 "));
        let huge = format!(
            "POST /compute HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY + 1
        );
        assert!(exchange(huge.as_bytes()).starts_with("HTTP/1.1 400 "));
        assert!(exchange(b"GET /compute HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405 "));
        assert!(exchange(b"GET /secrets HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404 "));
        assert!(exchange(b"nonsense\r\n\r\n").starts_with("HTTP/1.1 400 "));
    }

    #[test]
    fn one_computation_at_a_time() {
        let busy = Mutex::new(());
        let _running = busy.lock().unwrap_or_else(|e| panic!("{e}"));
        let response = route(
            "POST",
            "/compute",
            br#"{"current":null}"#,
            &fixture_args(),
            &busy,
        );
        assert_eq!(response.status, 409);
    }

    #[test]
    fn injuries_are_answered_while_a_computation_runs() {
        let busy = Mutex::new(());
        let _running = busy.lock().unwrap_or_else(|e| panic!("{e}"));
        let response = route("POST", "/injuries", b"", &fixture_args(), &busy);
        assert_eq!(response.status, 200, "{}", response.body);
        let json: serde_json::Value =
            serde_json::from_str(&response.body).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(json["title"], "Week 18 NFL injury reports");
        assert!(json["built_at"].is_string() && json["updated_at"].is_string());
        let get = route("GET", "/injuries", b"", &fixture_args(), &busy);
        assert_eq!(get.status, 405);
    }

    #[test]
    fn standings_are_answered_while_a_computation_runs() {
        let busy = Mutex::new(());
        let _running = busy.lock().unwrap_or_else(|e| panic!("{e}"));
        let response = route("POST", "/standings", b"", &fixture_args(), &busy);
        assert_eq!(response.status, 200, "{}", response.body);
        let json: serde_json::Value =
            serde_json::from_str(&response.body).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(json["title"], "2025 NFL standings");
        let body = json["body"].as_str().unwrap_or_default();
        assert!(body.starts_with("<h1>2025 NFL standings</h1>"));
        // The live Worker refuses a page with a script in it.
        assert!(!body.contains("<script"));
        assert_eq!(json["results"]["format"], "bear-down-results/1");
        assert_eq!(json["results"]["generated_at"], json["built_at"]);
        // Weeks 1 to 17: all but week 18's sixteen games.
        assert_eq!(json["results"]["games"].as_array().map(Vec::len), Some(256));
        let get = route("GET", "/standings", b"", &fixture_args(), &busy);
        assert_eq!(get.status, 405);
    }

    /// The answer to `POST /<section>` while a computation runs.
    fn section(section: &str) -> serde_json::Value {
        let busy = Mutex::new(());
        let _running = busy.lock().unwrap_or_else(|e| panic!("{e}"));
        let path = format!("/{section}");
        let get = route("GET", &path, b"", &fixture_args(), &busy);
        assert_eq!(get.status, 405);
        let response = route("POST", &path, b"", &fixture_args(), &busy);
        assert_eq!(response.status, 200, "{}", response.body);
        serde_json::from_str(&response.body).unwrap_or_else(|e| panic!("{e}"))
    }

    /// Checks `answer` has a page for the section and for every team, as the
    /// live Worker takes them, and returns the section's and the Bears'.
    fn every_page(answer: &serde_json::Value) -> (String, String) {
        let pages = answer["pages"].as_array().cloned().unwrap_or_default();
        let teams: Vec<_> = pages
            .iter()
            .filter_map(|page| page["team"].as_str())
            .collect();
        assert_eq!(teams, bear_down_core::names::ALL);
        assert!(pages[0]["team"].is_null());
        for page in &pages {
            let body = page["body"].as_str().unwrap_or_default();
            assert!(body.starts_with("<h1>"), "{}", page["team"]);
            assert!(!body.contains("<script") && !body.contains("http"));
        }
        let body = |team: Option<&str>| {
            let page = pages.iter().find(|page| page["team"].as_str() == team);
            page.and_then(|page| page["body"].as_str())
                .unwrap_or_default()
                .to_string()
        };
        (body(None), body(Some("CHI")))
    }

    #[test]
    fn stats_are_answered_while_a_computation_runs() {
        let (league, bears) = every_page(&section("stats"));
        assert!(league.contains("<h2>League leaders</h2>"));
        assert!(bears.starts_with("<h1>Chicago Bears stats, 2025</h1>"));
        assert!(bears.contains("<h2>Last game</h2>"), "{bears}");
        // The week bar goes last, and to the same team's other weeks.
        assert!(bears.contains("href=\"/stats/CHI/2025-"));
    }

    #[test]
    fn matchups_are_answered_while_a_computation_runs() {
        let (league, bears) = every_page(&section("matchups"));
        assert!(league.starts_with("<h1>Playoff matchups</h1>"));
        assert!(bears.starts_with("<h1>Who can the Bears meet in the playoffs?</h1>"));
        for body in [league, bears] {
            assert!(body.contains("so these matchups may be missing its result"));
        }
    }

    #[test]
    fn stats_that_cannot_be_read_are_a_bad_gateway() {
        let args = Args {
            team_stats: Some("/nowhere/stats.csv".to_string()),
            ..fixture_args()
        };
        let response = route("POST", "/stats", b"", &args, &Mutex::new(()));
        assert_eq!(response.status, 502);
    }

    #[test]
    fn injuries_that_cannot_be_read_are_a_bad_gateway() {
        let args = Args {
            injuries: Some("/nowhere/injuries.csv".to_string()),
            ..fixture_args()
        };
        let response = route("POST", "/injuries", b"", &args, &Mutex::new(()));
        assert_eq!(response.status, 502);
    }

    #[test]
    fn a_missing_games_csv_is_a_bad_gateway() {
        let args = Args {
            games: "/nowhere/games.csv".to_string(),
            ..fixture_args()
        };
        let response = route(
            "POST",
            "/compute",
            br#"{"current":null}"#,
            &args,
            &Mutex::new(()),
        );
        assert_eq!(response.status, 502);
    }
}
