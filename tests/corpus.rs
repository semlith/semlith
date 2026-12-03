//! `/api/corpus` narrowed to one store with `?store=` (0.52.0).
//!
//! The portal's `Inside the index` page opens one store at a time, and reading
//! every store to show one of them measured stores nobody had opened. What is
//! asserted is that the narrowed answer is the very row the whole answer holds
//! for that store, that a name with no store behind it is a 404 rather than an
//! empty list, and that the unnarrowed answer still has a row per store.
//!
//! These index real text, so they embed and download a model on first run:
//!
//! ```sh
//! cargo test --test corpus -- --ignored
//! ```

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// Two files of different sizes, so a row taken from the wrong store cannot
/// pass for the right one.
const A: &str = "\
/// Sourdough rises because a starter of flour and water ferments.
fn hydration(flour: f32, water: f32) -> f32 {
    water / flour
}

fn crumb() -> f32 {
    hydration(1000.0, 800.0)
}
";

const B: &str = "\
/// The borrow checker proves that no value has two mutable aliases.
fn ownership() -> u8 {
    7
}
";

struct Daemon {
    child: Child,
    port: u16,
    token: String,
    _dir: tempfile::TempDir,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Answer {
    status: u16,
    body: String,
}

impl Answer {
    fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or_else(|e| panic!("not JSON: {e}\n{}", self.body))
    }
}

fn model_cache() -> PathBuf {
    if let Ok(dir) = std::env::var("SEMLITH_MODEL_CACHE") {
        return PathBuf::from(dir);
    }
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
        .join(".cache")
        .join("semlith")
        .join("models")
}

fn semlith(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_semlith"));
    command
        .env("SEMLITH_HOME", home)
        .env("HOME", home)
        .env("SEMLITH_MODEL_CACHE", model_cache())
        .env_remove("SEMLITH_STORE")
        .env_remove("SEMLITH_AIRGAP")
        .env_remove("SEMLITH_PORT");
    command
}

impl Daemon {
    fn start(home: &Path, work: &Path, dir: tempfile::TempDir) -> Self {
        let mut child = semlith(home)
            .arg("start")
            .arg("--port")
            .arg("0")
            .current_dir(work)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("semlith start runs");

        // The banner, not a sleep: the daemon prints its URL when it is
        // listening, and how long it takes to get there grows with the binary.
        let mut line = String::new();
        BufReader::new(child.stdout.as_mut().expect("stdout is piped"))
            .read_line(&mut line)
            .expect("the daemon prints its URL");
        let url = line.trim().to_string();
        let rest = url
            .strip_prefix("http://127.0.0.1:")
            .unwrap_or_else(|| panic!("the URL does not bind loopback: {url}"));
        let (port, token) = rest
            .split_once("/?token=")
            .unwrap_or_else(|| panic!("no token in the URL: {url}"));

        Self {
            child,
            port: port.parse().expect("a port"),
            token: token.to_string(),
            _dir: dir,
        }
    }

    fn get(&self, path: &str) -> Answer {
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nSemlith-Token: {}\r\n\
             Connection: close\r\n\r\n",
            self.port, self.token
        );
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).expect("the daemon listens");
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        stream.flush().unwrap();

        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).unwrap();
        let text = String::from_utf8_lossy(&raw).into_owned();
        let (headers, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
        Answer {
            status: headers
                .lines()
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            body: body.to_string(),
        }
    }
}

/// Index `name` into the store home.
fn store(home: &Path, work: &Path, name: &str, source: &str) {
    let corpus = work.join(name);
    std::fs::create_dir_all(&corpus).unwrap();
    std::fs::write(corpus.join("lib.rs"), source).unwrap();
    let out = semlith(home)
        .arg("index")
        .arg(&corpus)
        .arg("--quiet")
        .output()
        .expect("semlith index runs");
    assert!(
        out.status.success(),
        "indexing {name} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        home.join("stores").join(name).join("store.db").is_file(),
        "no store for {name}"
    );
}

/// Both stores are a few chunks, under the inline measure, so every row
/// carries its figures on the first read and the comparison is exact.
#[test]
#[ignore = "indexes two stores, which downloads an embedding model on first run"]
fn corpus_narrowed_to_one_store_answers_that_stores_row_alone() {
    let dir = tempfile::Builder::new()
        .prefix("semlith-corpus-")
        .tempdir()
        .unwrap();
    let home = dir.path().join("home");
    let work = dir.path().join("work");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&work).unwrap();

    store(&home, &work, "a", A);
    store(&home, &work, "b", B);
    let daemon = Daemon::start(&home, &work, dir);

    // ------------------------------------------------- unnarrowed: one per store
    let answer = daemon.get("/api/corpus");
    assert_eq!(answer.status, 200, "{}", answer.body);
    let whole = answer.json();
    let rows = whole["stores"].as_array().expect("a stores list");
    let mut names: Vec<&str> = rows.iter().filter_map(|r| r["store"].as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["a", "b"], "a row per store: {whole}");
    let a_row = rows.iter().find(|r| r["store"] == "a").unwrap();
    assert!(
        a_row["lines"].as_i64().is_some_and(|n| n > 0),
        "a small store is measured on the first read: {whole}"
    );

    // ------------------------------------------------------- narrowed to `a`
    let answer = daemon.get("/api/corpus?store=a");
    assert_eq!(answer.status, 200, "{}", answer.body);
    let narrowed = answer.json();
    let rows = narrowed["stores"].as_array().expect("a stores list");
    assert_eq!(rows.len(), 1, "only the store asked for: {narrowed}");
    assert_eq!(rows[0]["store"], "a", "{narrowed}");
    for figure in ["lines", "words", "symbols"] {
        assert_eq!(rows[0][figure], a_row[figure], "{figure}: {narrowed}");
    }
    assert_eq!(&rows[0], a_row, "the same row the whole answer holds");
}

/// A name with no store behind it is refused, not answered with an empty list
/// the page would draw as a store with nothing in it.
#[test]
#[ignore = "indexes a store, which downloads an embedding model on first run"]
fn corpus_narrowed_to_an_unknown_store_is_a_404() {
    let dir = tempfile::Builder::new()
        .prefix("semlith-corpus-")
        .tempdir()
        .unwrap();
    let home = dir.path().join("home");
    let work = dir.path().join("work");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&work).unwrap();

    store(&home, &work, "a", A);
    let daemon = Daemon::start(&home, &work, dir);

    let answer = daemon.get("/api/corpus?store=nope");
    assert_eq!(
        answer.status, 404,
        "a name with no store behind it is not an empty list: {}",
        answer.body
    );
    assert!(answer.body.contains("nope"), "{}", answer.body);
}
