//! Each test serves a built folder on loopback as the live site, and
//! carries from it.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use super::*;

/// Serves `dir` until the test ends, and returns its address.
fn serve(dir: PathBuf) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let address = format!("http://{}", listener.local_addr().expect("an address"));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.expect("a connection");
            let mut reader = BufReader::new(stream.try_clone().expect("a copy"));
            let mut first = String::new();
            reader.read_line(&mut first).expect("a request");
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                line.clear();
            }
            let path = first.split(' ').nth(1).unwrap_or("/");
            let (status, body) = match fs::read(dir.join(path.trim_start_matches('/'))) {
                Ok(body) => ("200 OK", body),
                Err(_) => ("404 Not Found", b"<!doctype html>".to_vec()),
            };
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(&[head.as_bytes(), &body].concat());
        }
    });
    address
}

/// A build with one page and the files `names`, each holding its own name.
fn build(names: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a folder");
    fs::create_dir_all(dir.path().join("assets")).expect("assets");
    fs::write(dir.path().join("index.html"), "a page").expect("a page");
    for name in names {
        fs::write(dir.path().join(name), name).expect("a file");
    }
    dir
}

fn deploy(dir: &tempfile::TempDir, live: &str) {
    run(&Args {
        dir: dir.path().to_path_buf(),
        live: live.to_owned(),
    })
    .expect("carry-files");
}

fn has(dir: &tempfile::TempDir, name: &str) -> bool {
    dir.path().join(name).exists()
}

/// The list `dir` was given.
fn list(dir: &tempfile::TempDir) -> Listed {
    let text = fs::read_to_string(dir.path().join(LIST)).expect("a list");
    Listed::read(&text).expect("a list that reads")
}

const A: &str = "assets/app-dxh00000000000000a1.js";
const B: &str = "assets/app-dxh00000000000000b2.js";
const C: &str = "assets/app-dxh00000000000000c3.js";
const SAME: &str = "assets/part-dxh0000000000000099.wasm";

#[test]
fn a_build_holds_the_files_of_the_one_before_and_none_older() {
    let first = build(&[A, SAME]);
    let nowhere = build(&[]);
    deploy(&first, &serve(nowhere.path().to_path_buf()));
    assert!(list(&first).carried.is_empty());

    let second = build(&[B, SAME]);
    deploy(&second, &serve(first.path().to_path_buf()));
    assert_eq!(fs::read_to_string(second.path().join(A)).expect("A"), A);
    assert_eq!(list(&second).carried.keys().collect::<Vec<_>>(), [A]);
    assert_eq!(list(&second).own.keys().collect::<Vec<_>>(), [B, SAME]);

    let third = build(&[C, SAME]);
    deploy(&third, &serve(second.path().to_path_buf()));
    assert!(has(&third, B) && !has(&third, A));
}

#[test]
fn the_same_site_deployed_again_keeps_what_it_carried() {
    let first = build(&[A]);
    deploy(&first, "http://127.0.0.1:1");
    let second = build(&[B]);
    deploy(&second, &serve(first.path().to_path_buf()));
    let again = build(&[B]);
    deploy(&again, &serve(second.path().to_path_buf()));
    assert!(has(&again, A));
    assert_eq!(list(&again), list(&second));
}

#[test]
fn a_site_that_cannot_be_read_stops_nothing() {
    let new = build(&[B]);
    deploy(&new, "http://127.0.0.1:1");
    assert_eq!(list(&new).own.len(), 1);
    assert!(list(&new).carried.is_empty());
}

#[test]
fn a_file_that_came_wrong_is_not_carried() {
    let live = build(&[A, SAME]);
    deploy(&live, "http://127.0.0.1:1");
    fs::write(live.path().join(A), "<!doctype html>").expect("an error page");
    let new = build(&[B]);
    deploy(&new, &serve(live.path().to_path_buf()));
    assert!(!has(&new, A) && has(&new, SAME));
    assert_eq!(list(&new).carried.keys().collect::<Vec<_>>(), [SAME]);
}

#[test]
fn only_plain_paths_to_files_named_by_their_contents_are_read() {
    let sha = "0".repeat(64);
    for path in [
        "../assets/app-dxh0000000000000001.js",
        "/etc/app-dxh0000000000000001.js",
        "assets//app-dxh0000000000000001.js",
        "assets/app.js",
        "assets/app-dxh.js",
        "index.html",
        "_headers",
    ] {
        let text = format!("{FIRST_LINE}\nown {sha} {path}\n");
        assert_eq!(Listed::read(&text), None, "{path}");
    }
    assert_eq!(Listed::read("<!doctype html>"), None);
    assert_eq!(Listed::read(""), None);
}

#[test]
fn a_folder_that_is_no_release_build_is_refused() {
    let dir = build(&[]);
    let args = Args {
        dir: dir.path().to_path_buf(),
        live: String::new(),
    };
    assert!(run(&args).is_err());
}

/// The page's script reads the same list, by the same first line.
#[test]
fn the_page_reads_this_list() {
    let script = include_str!("../../sparkhill/blue_eel/public/load-again.js");
    assert!(script.contains(&format!("\"/{LIST}\"")));
    assert!(script.contains(&format!("\"{FIRST_LINE}\"")));
}
