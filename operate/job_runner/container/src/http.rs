//! Just enough HTTP/1.1 for the `Runner` Durable Object and the Container's
//! health checks: one request a connection, a body only with
//! `Content-Length`, and every answer closes the connection. Each
//! connection gets its own thread, so a health check is answered while a
//! step runs, and one step runs at a time: a second `POST /run` meanwhile
//! is told `409`.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use operate_job_runner::run::{ContainerAsk, MAX_ASK};
use operate_job_runner::step::Step;

use crate::steps;

/// The longest request line and headers together.
const MAX_HEAD: usize = 16 * 1024;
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

/// Answers connections on `listener` until the process stops, running
/// steps under `work`.
#[expect(
    clippy::disallowed_types,
    reason = "the Container's one listening port, reached only by its Runner"
)]
pub fn serve(listener: &std::net::TcpListener, work: &Path) {
    let busy = std::sync::Arc::new(Mutex::new(()));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let busy = std::sync::Arc::clone(&busy);
        let work = work.to_path_buf();
        std::thread::spawn(move || {
            if let Err(error) = connection(stream, &work, &busy) {
                eprintln!("job-runner: connection: {error}");
            }
        });
    }
}

#[expect(
    clippy::disallowed_types,
    reason = "one connection on the listening port"
)]
fn connection(
    mut stream: std::net::TcpStream,
    work: &Path,
    busy: &Mutex<()>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    let response = match read_request(&mut stream) {
        Ok((method, path, body)) => route(&method, &path, &body, work, busy),
        Err(error) => Response::error(400, &error),
    };
    write_response(&mut stream, &response)
}

/// Reads the method, the path and the body.
fn read_request(stream: &mut impl Read) -> Result<(String, String, Vec<u8>), String> {
    let mut reader = BufReader::new(stream);
    let mut head = 0;
    let mut length = 0;
    let mut first = String::new();
    loop {
        let mut line = Vec::new();
        let read = reader
            .by_ref()
            .take((MAX_HEAD - head) as u64)
            .read_until(b'\n', &mut line)
            .map_err(|error| error.to_string())?;
        if read == 0 || !line.ends_with(b"\n") {
            return Err("the request's head is cut off or too long".to_string());
        }
        head += line.len();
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
    if length > MAX_ASK {
        return Err(format!("the body is over {MAX_ASK} bytes"));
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
pub fn route(method: &str, path: &str, body: &[u8], work: &Path, busy: &Mutex<()>) -> Response {
    const HEALTH: [&str; 4] = ["/livez", "/readyz", "/startupz", "/healthz"];
    match (method, path) {
        ("GET", p) if HEALTH.contains(&p) => Response::text(200, "ok\n"),
        ("GET", "/infoz" | "/version.json") => Response::json(200, info()),
        ("POST", "/run") => run(body, work, busy),
        (_, p) if HEALTH.contains(&p) || p == "/infoz" || p == "/version.json" => {
            Response::error(405, "use GET")
        }
        (_, "/run") => Response::error(405, "use POST"),
        _ => Response::error(404, "not found"),
    }
}

fn run(body: &[u8], work: &Path, busy: &Mutex<()>) -> Response {
    let ask: ContainerAsk = match serde_json::from_slice(body) {
        Ok(ask) => ask,
        Err(error) => return Response::error(400, &format!("not a run ask: {error}")),
    };
    if let Err(error) = ask.check() {
        return Response::error(400, &error);
    }
    let Ok(_running) = busy.try_lock() else {
        return Response::error(409, "a step is already running");
    };
    let answer = steps::answer(&ask, work);
    eprintln!(
        "job-runner: run {} step {} exit {}",
        ask.id, ask.step, answer.exit_code
    );
    match serde_json::to_string(&answer) {
        Ok(json) => Response::json(200, json),
        Err(error) => Response::error(500, &error.to_string()),
    }
}

/// What this binary is: `/infoz` and `/version.json`. The commit and build
/// time come from `DEPLOY_COMMIT` and `DEPLOY_TIME` at build time, which
/// Push Main CI/CD sets (IMG-007); a build without them says `null`.
fn info() -> String {
    let steps: Vec<&str> = Step::ALL.iter().map(|s| s.name()).collect();
    serde_json::json!({
        "project": "operate/job_runner",
        "program": "job-runner",
        "commit": option_env!("DEPLOY_COMMIT").filter(|value| !value.is_empty()),
        "built_at": option_env!("DEPLOY_TIME").filter(|value| !value.is_empty()),
        "steps": steps,
    })
    .to_string()
}

fn write_response(stream: &mut impl Write, response: &Response) -> std::io::Result<()> {
    let reason = match response.status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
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
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exchange(raw: &[u8]) -> String {
        let mut input = raw;
        let response = match read_request(&mut input) {
            Ok((method, path, body)) => route(
                &method,
                &path,
                &body,
                &std::env::temp_dir(),
                &Mutex::new(()),
            ),
            Err(error) => Response::error(400, &error),
        };
        let mut out = Vec::new();
        write_response(&mut out, &response).unwrap();
        String::from_utf8(out).unwrap()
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
    fn infoz_lists_the_steps() {
        let answer = exchange(b"GET /infoz HTTP/1.1\r\nHost: c\r\n\r\n");
        assert!(
            answer.contains(
                r#""steps":["git-log","zizmor","eval-results","evals-observe","licenses","secrets-history","infra-drift"]"#
            ),
            "{answer}"
        );
    }

    #[test]
    fn bad_requests_are_refused_without_running() {
        let post = |body: &str| {
            exchange(
                format!(
                    "POST /run HTTP/1.1\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            )
        };
        assert!(post("not json").starts_with("HTTP/1.1 400 "));
        assert!(
            post(r#"{"id":"x","step":"sh","sha":"main","source":"https://x"}"#)
                .starts_with("HTTP/1.1 400 ")
        );
        let chunked = b"POST /run HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n";
        assert!(exchange(chunked).starts_with("HTTP/1.1 400 "));
        let huge = format!(
            "POST /run HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_ASK + 1
        );
        assert!(exchange(huge.as_bytes()).starts_with("HTTP/1.1 400 "));
        assert!(exchange(b"GET /run HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405 "));
        assert!(exchange(b"GET /secrets HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404 "));
        assert!(exchange(b"nonsense\r\n\r\n").starts_with("HTTP/1.1 400 "));
    }

    #[test]
    fn one_step_at_a_time() {
        let busy = Mutex::new(());
        let _running = busy.lock().unwrap();
        let ask = serde_json::json!({
            "id": "19700101T000000000Z-git-log-main",
            "step": "git-log",
            "sha": "main",
            "source": "https://127.0.0.1:9/x.git",
        })
        .to_string();
        let response = route("POST", "/run", ask.as_bytes(), &std::env::temp_dir(), &busy);
        assert_eq!(response.status, 409);
    }

    /// Sends `raw` to a listening `serve` and reads the whole answer.
    #[expect(
        clippy::disallowed_types,
        reason = "talks to its own listener on this machine"
    )]
    fn over_the_wire(address: std::net::SocketAddr, raw: &str) -> String {
        let mut stream = std::net::TcpStream::connect(address).unwrap();
        stream.write_all(raw.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    #[test]
    #[expect(
        clippy::disallowed_types,
        reason = "listens on a free port on this machine"
    )]
    fn serve_answers_health_checks_and_runs_a_step() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let work = std::env::temp_dir().join(format!("job-runner-serve-{}", std::process::id()));
        std::thread::spawn(move || serve(&listener, &work));

        let health = over_the_wire(address, "GET /livez HTTP/1.1\r\nHost: c\r\n\r\n");
        assert!(health.starts_with("HTTP/1.1 200 OK\r\n"), "{health}");
        let cut_off = over_the_wire(address, "GET /livez HTTP/2\r\n\r\n");
        assert!(cut_off.starts_with("HTTP/1.1 400 "), "{cut_off}");

        // Nothing listens on port 9, so the step answers that it did not run.
        let ask = serde_json::json!({
            "id": "19700101T000000000Z-git-log-main",
            "step": "git-log",
            "sha": "main",
            "source": "https://127.0.0.1:9/x.git",
        })
        .to_string();
        let post = format!(
            "POST /run HTTP/1.1\r\nContent-Length: {}\r\n\r\n{ask}",
            ask.len()
        );
        let ran = over_the_wire(address, &post);
        assert!(ran.starts_with("HTTP/1.1 200 OK\r\n"), "{ran}");
        assert!(ran.contains("checkout failed"), "{ran}");
    }
}
