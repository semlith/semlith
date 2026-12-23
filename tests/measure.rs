//! The numbers behind the non-functional claims: 0.4.0's watcher, and what
//! 0.5.0's multi-store search costs.
//!
//! "Event-driven, not polling" and "memory does not grow" are exactly the
//! claims that are true in the design and false in the code, so they are
//! measured here rather than asserted in a document. Run with:
//!
//! ```sh
//! cargo test --release --test measure -- --ignored --nocapture
//! ```
//!
//! Every measurement prints what it saw. The assertions are the contract's
//! thresholds; the printed numbers are the evidence.

#![cfg(unix)]

use semlith::Semlith;
use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Files in the measurement corpus. Large enough that a polling watcher would
/// be obvious in the CPU numbers and a whole-index rewrite is a real write.
const CORPUS_FILES: usize = 1000;

/// How long the watcher is left alone to prove it costs nothing when nothing
/// happens.
const IDLE_WINDOW: Duration = Duration::from_secs(60);

/// The contract's ceiling for a save becoming searchable, model already warm.
const LATENCY_BUDGET: Duration = Duration::from_secs(5);

#[test]
#[ignore = "takes minutes and downloads an embedding model on first run"]
fn measure_the_watcher() {
    let corpus = tempfile::tempdir().unwrap();
    let store = tempfile::tempdir().unwrap();

    for i in 0..CORPUS_FILES {
        fs::write(
            corpus.path().join(format!("note_{i:04}.md")),
            format!(
                "Note {i}. Fermentation, ownership, retries and backoff, \
                 described at moderate length so the chunk is worth embedding.\n"
            ),
        )
        .unwrap();
    }

    println!("\n--- corpus: {CORPUS_FILES} files");

    let indexed = Instant::now();
    {
        let mut s = Semlith::open(store.path(), None).unwrap();
        s.quiet = true;
        s.index_paths(&[corpus.path().to_path_buf()], |_, _| {})
            .unwrap();
    }
    println!("initial index: {:.1}s", indexed.elapsed().as_secs_f32());

    let index_bytes = index_bytes(store.path());
    println!("vector index: {} KB", index_bytes / 1024);

    let mut watcher = Watcher::start(store.path(), corpus.path());
    watcher.wait_until_watching();

    // --- idle cost -------------------------------------------------------
    let cpu_before = watcher.cpu_seconds();
    let rss_after_start = watcher.rss_kb();
    thread::sleep(IDLE_WINDOW);
    let idle_cpu = watcher.cpu_seconds() - cpu_before;
    println!(
        "idle: {idle_cpu:.2}s CPU over {}s, RSS {} MB",
        IDLE_WINDOW.as_secs(),
        rss_after_start / 1024
    );
    assert!(
        idle_cpu <= 1.0,
        "an idle watcher burned {idle_cpu:.2}s of CPU in {}s — that is a poller",
        IDLE_WINDOW.as_secs()
    );

    // --- edit to searchable ----------------------------------------------
    // The reader is warmed first: the criterion is about the watcher's
    // latency, not about a cold ONNX model in the process asking.
    let mut reader = Semlith::open(store.path(), None).unwrap();
    reader.quiet = true;
    reader.warm().unwrap();
    let _ = reader.search("fermentation and backoff", 3).unwrap();

    let query = "single owner freed when it goes out of scope";
    // Where the feed stood before the edit, so a failed burst prints the
    // latency edit's batches and its own, and nothing from the catch-up.
    let feed_mark = watcher.feed().len();
    let passes = watcher.passes();
    let started = Instant::now();
    fs::write(
        corpus.path().join("ownership.md"),
        "Ownership means each value has a single owner, and the compiler \
         frees it when that owner goes out of scope.\n",
    )
    .unwrap();

    let mut latency = None;
    while started.elapsed() < Duration::from_secs(60) {
        if reader
            .search(query, 5)
            .unwrap()
            .iter()
            .any(|h| h.path.ends_with("ownership.md"))
        {
            latency = Some(started.elapsed());
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let latency = latency.expect("the edit never became searchable");
    println!("edit to searchable: {:.2}s", latency.as_secs_f32());
    assert!(
        latency <= LATENCY_BUDGET,
        "an edit took {latency:?}, over the {LATENCY_BUDGET:?} budget"
    );

    // --- index writes per burst ------------------------------------------
    // Settle first. The latency loop above returns the instant the hit
    // appears, which is before the pass that indexed it is over: on a slow
    // runner that pass took up to 10 s, and its index write then landed in
    // the burst's count and read as a debounce failure. So wait for the
    // watcher to say the pass ended, then for any trailing batch.
    watcher.wait_for_a_pass_after(passes);
    thread::sleep(Duration::from_secs(5));
    let before = generation(store.path());
    let burst = Instant::now();
    for i in 0..10 {
        fs::write(
            corpus.path().join("ownership.md"),
            format!("Ownership, revision {i}. Each value has one owner.\n"),
        )
        .unwrap();
    }
    thread::sleep(Duration::from_secs(6));
    let writes = generation(store.path()) - before;
    println!(
        "10 saves in {:.0}ms cost {writes} index write(s) of {} KB",
        burst.elapsed().as_millis(),
        index_bytes / 1024
    );
    assert!(
        writes <= 1,
        "a burst inside one debounce window cost {writes} index rewrites; \
         the watcher's feed from the latency edit on:\n{}",
        watcher.feed().get(feed_mark..).unwrap_or_default()
    );

    // --- memory across many events ---------------------------------------
    let rss_before_churn = watcher.rss_kb();
    for i in 0..100 {
        fs::write(
            corpus.path().join("churn.md"),
            format!("Revision {i} of a file being saved over and over.\n"),
        )
        .unwrap();
        thread::sleep(Duration::from_millis(120));
    }
    thread::sleep(Duration::from_secs(5));
    let rss_after_churn = watcher.rss_kb();
    println!(
        "RSS: {} MB at start, {} MB after 100 edits",
        rss_before_churn / 1024,
        rss_after_churn / 1024
    );
    assert!(
        rss_after_churn < rss_before_churn + 200 * 1024,
        "RSS grew from {} MB to {} MB across 100 edits",
        rss_before_churn / 1024,
        rss_after_churn / 1024
    );

    watcher.stop();
}

/// Files per store in the multi-store fixture. Three of these is the same order
/// of magnitude as the watcher corpus above, so the two sets of numbers are
/// comparable.
const STORE_FILES: usize = 300;

/// Searches per configuration. Enough that one slow first query does not decide
/// the number.
const SEARCHES: usize = 20;

/// What adding a store costs: query embeds, latency, and resident memory.
///
/// "One embed per model, not one per store" and "not three copies of the model"
/// are both true in the design and cheap to get wrong in the code, so they are
/// counted and measured rather than claimed.
#[test]
#[ignore = "takes minutes and downloads an embedding model on first run"]
fn measure_multi_store_search() {
    let mut corpora = Vec::new();
    let mut stores = Vec::new();
    for (n, topic) in ["fermentation", "ownership", "retries"].iter().enumerate() {
        let corpus = tempfile::tempdir().unwrap();
        for i in 0..STORE_FILES {
            fs::write(
                corpus.path().join(format!("note_{i:04}.md")),
                format!(
                    "Note {i} about {topic}. Described at moderate length so the \
                     chunk is worth embedding, and so a store of {STORE_FILES} \
                     files is a realistic size.\n"
                ),
            )
            .unwrap();
        }
        let store = corpus.path().join(".semlith");
        {
            let mut s = semlith::Semlith::open(&store, None).unwrap();
            s.quiet = true;
            s.index_paths(&[corpus.path().to_path_buf()], |_, _| {})
                .unwrap();
        }
        println!("store {n}: {STORE_FILES} files of {topic}");
        stores.push(store);
        corpora.push(corpus);
    }

    println!("\n--- query embeds per search");
    let mut fleet = semlith::fleet::Fleet::open(&stores).unwrap();
    fleet.quiet = true;
    fleet.warm().unwrap();
    let before = fleet.query_embeds();
    let _ = fleet.search("how does this work", 8).unwrap();
    let embeds = fleet.query_embeds() - before;
    println!("3 same-model stores, 1 search: {embeds} query embed(s)");
    assert_eq!(
        embeds, 1,
        "a search embedded the query {embeds} times over 3 stores that share a model"
    );

    println!("\n--- latency by store count");
    let mut previous: Option<Duration> = None;
    for count in 1..=stores.len() {
        let mut fleet = semlith::fleet::Fleet::open(&stores[..count]).unwrap();
        fleet.quiet = true;
        fleet.warm().unwrap();
        // Warm query: the first search of a process pays for the tokenizer's
        // first allocation, and that is not what is being measured.
        let _ = fleet.search("a warming query", 8).unwrap();

        let mut times = Vec::new();
        for i in 0..SEARCHES {
            let started = Instant::now();
            let _ = fleet
                .search(&format!("how is retry backoff described {i}"), 8)
                .unwrap();
            times.push(started.elapsed());
        }
        times.sort();
        let median = times[times.len() / 2];
        // Signed, because at a few milliseconds the difference between two and
        // three stores is inside the noise and can come out negative. Duration
        // subtraction panics on that, which is how this was found.
        let increment = match previous {
            Some(p) => format!(
                ", {:+.1}ms against {} store(s)",
                (median.as_secs_f64() - p.as_secs_f64()) * 1000.0,
                count - 1
            ),
            None => String::new(),
        };
        println!(
            "{count} store(s): median {:.1}ms over {SEARCHES} searches{increment}",
            median.as_secs_f64() * 1000.0
        );
        previous = Some(median);
    }

    println!("\n--- resident memory of a reader");
    // One real server process holding all three stores, because the claim is
    // about what an agent's MCP server costs and one loaded model is most of
    // it. Measured first while it answers from one store, then while it
    // answers from all three: the difference is what the two extra stores
    // cost, in the same process.
    //
    // Two processes -- a one-store server beside a three-store one -- is how
    // this used to be measured, and it compared two different things (#149).
    // A server's footprint is settled at its first query and then flat, but
    // where it settles varies between processes started the same way: across
    // six identical one-store servers it settled at 103, 206, 208, 221, 221
    // and 222 MB. The extra stores' few MB were inside that spread, so
    // whichever process landed lower decided the test. Within one process the
    // spread is not there to be measured.
    let mut server = McpServer::start(&stores);
    let first = stores[0]
        .parent()
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap();
    // Several queries and the largest reading, because one query and one
    // `ps` is not a measurement: the model loads on the first search and a
    // store's vectors on the first that needs them.
    let one_rss = server.warm_peak_rss_kb_on(Some(&first));
    let three_rss = server.warm_peak_rss_kb_on(None).max(one_rss);
    println!(
        "mcp answering from 1 store: {} MB; from 3 stores: {} MB (+{} MB)",
        one_rss / 1024,
        three_rss / 1024,
        (three_rss - one_rss) / 1024,
    );
    // What an extra store costs, which is the number the claim is about: its
    // vector index and connection, not another copy of the weights.
    //
    // Asserted against the model's own size rather than as a fraction of the
    // one-store total. A ratio measures the wrong thing here — it tightens
    // whenever the base case gets *lighter*, so making a one-store reader
    // cheaper would fail a test about model duplication. 0.16.0 did exactly
    // that.
    //
    // The embedding model is ~52 MB of weights before its runtime allocates
    // anything, so a store that loaded its own copy could not come in under
    // this.
    const MODEL_MB: u64 = 50;
    let per_store_mb = ((three_rss - one_rss) / 2) / 1024;
    println!("each extra store: {per_store_mb} MB (a second model would be {MODEL_MB}+)");
    assert!(
        per_store_mb < MODEL_MB,
        "each extra store cost {per_store_mb} MB, at or above the {MODEL_MB} MB a second copy \
         of the weights would take — that looks like a model per store",
    );
    server.stop();
}

/// What the tool list costs an agent, and what a server holds while it idles.
///
/// The tool list is loaded into an agent's context at the start of every
/// session, whether or not a single tool is called, so growing it spends the
/// context this product exists to save. 0.5.0 shipped two tools; 0.6.0 ships
/// five, and the size of that is a number rather than a shrug.
///
/// The lock is measured in the same test because both are properties of a
/// server sitting still: an MCP server must hold no store lock at rest, or
/// `semlith index` in another terminal fails for as long as the agent is open.
#[test]
#[ignore = "downloads an embedding model on first run"]
fn measure_the_tool_list_and_what_an_idle_server_holds() {
    let corpus = tempfile::tempdir().unwrap();
    fs::write(
        corpus.path().join("ownership.md"),
        "Rust ownership gives every value exactly one owner.\n",
    )
    .unwrap();
    let store = corpus.path().join(".semlith");
    {
        let mut s = Semlith::open(&store, None).unwrap();
        s.quiet = true;
        s.index_paths(&[corpus.path().to_path_buf()], |_, _| {})
            .unwrap();
    }

    let mut server = McpServer::start(std::slice::from_ref(&store));
    let listed = server.request(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#);

    let tools: serde_json::Value = serde_json::from_str(&listed).unwrap();
    let count = tools["result"]["tools"].as_array().unwrap().len();
    let bytes = listed.trim_end().len();
    // Four characters to the token is the rule of thumb every tokenizer
    // roughly agrees with on English prose; it is an estimate and is printed
    // as one.
    println!("\n--- what the tool list costs every session");
    println!(
        "{count} tools: {bytes} bytes on the wire, ~{} tokens estimated at 4 bytes/token",
        bytes.div_ceil(4)
    );

    println!("\n--- what an idle server holds");
    let indexed = Command::new(env!("CARGO_BIN_EXE_semlith"))
        .arg("--store")
        .arg(&store)
        .arg("index")
        .arg(corpus.path())
        .arg("--quiet")
        .output()
        .unwrap();
    println!(
        "`semlith index` against the store an MCP server is open on: exit {}",
        indexed.status
    );
    assert!(
        indexed.status.success(),
        "the idle MCP server was holding the store's write lock: {}",
        String::from_utf8_lossy(&indexed.stderr)
    );

    server.stop();
}

/// Corpus sizes, in files of one chunk each: seven hundred, seven thousand and
/// seventy thousand vectors. An order of magnitude between each, which is what
/// it takes to tell a bounded curve from a linear one, and the largest more
/// than ten times the 6527-chunk corpus the project's other numbers come from.
///
/// One chunk per file, and a short one. What is being measured is what a vector
/// costs to hold, and there is one vector per chunk whatever its length — but
/// embedding time is not flat in chunk length, so full-length chunks would take
/// five times as long to reach the same vector count and measure the same
/// curve. The corpus is shaped for the measurement and says so.
const SCALE_FILES: [usize; 3] = [700, 7_000, 70_000];

/// Everything a searching process holds that is not vectors: the ONNX runtime,
/// the model weights, SQLite, the binary itself. Measured at the smallest
/// corpus, where the vectors are a rounding error, and then allowed for at
/// every larger one.
///
/// It is stated rather than derived because the claim is about the vectors: a
/// bound on the whole process would be a bound on fastembed's allocator, which
/// is not this release's to make.
const FIXED_OVERHEAD_MB: u64 = 200;

/// How the binaries under test are labelled in the tables below.
///
/// Labels rather than version numbers, because the version each binary actually
/// reports is printed beside its label under `--- binaries` and is the honest
/// place for it. The file carried the literals `"0.6.0"` and `"0.7.0"` until
/// 0.23.0, by which point neither was the binary being measured and the tables
/// said so in every run.
const CURRENT: &str = "current";
const BASELINE: &str = "baseline";

/// What a large store costs to open, to search, and to change one file in.
///
/// This is the release's central claim and the only place it is a number, so
/// the current binary is measured every run: the three corpora are indexed,
/// warm query p50 and peak indexing memory are printed as a table, and the
/// invariants this file's own constants justify are asserted against that one
/// binary.
///
/// Comparing against an earlier release is a second arm rather than the point
/// of the stage. Point `OLD` at a binary to get it, and every figure below is
/// taken for that binary too, on the same corpora:
///
/// ```sh
/// OLD=/path/to/semlith-0.6.0 cargo test --release --test measure -- \
///     --ignored --nocapture measure_the_store_at_scale
/// ```
///
/// It was the other way round until 0.23.0: a missing `OLD` returned before
/// anything was indexed, so the stage measured nothing and still exited 0.
/// 0.22.0 recorded warm query p50 and peak indexing memory as NOT MEASURED for
/// exactly that reason, and the suite's green exit stood for the five other
/// stages rather than for this one. A baseline binary the machine may not have
/// is a reason to skip the comparison; it was never a reason to skip the
/// measurement.
///
/// From 0.23.0 the index also carries an `exact.f32` sidecar beside the 4-bit
/// codes and the query path rescores against it, so both the bytes on disk and
/// the work a warm search does are larger here than in 0.22.0. That is the
/// feature, and the numbers below report it rather than guard against it.
#[test]
#[ignore = "indexes a hundred thousand chunks twice over; takes tens of minutes"]
fn measure_the_store_at_scale() {
    let current = env!("CARGO_BIN_EXE_semlith").to_string();
    let baseline = std::env::var("OLD").ok();

    println!("\n--- binaries");
    println!("{CURRENT}: {}", version(&current));
    match &baseline {
        Some(old) => println!("{BASELINE}: {}", version(old)),
        None => println!(
            "{BASELINE}: none. Set OLD to an earlier release binary for the comparison arm:\n  \
             cargo install semlith --version 0.6.0 --root /tmp/old\n  \
             OLD=/tmp/old/bin/semlith cargo test --release --test measure -- --ignored \
             --nocapture measure_the_store_at_scale"
        ),
    }

    // Baseline first where there is one, so the current binary's figures are
    // the last thing printed under each corpus and the comparison reads in the
    // direction it is written: what changed, against what.
    let mut binaries: Vec<(&str, &str)> = Vec::new();
    if let Some(old) = &baseline {
        binaries.push((BASELINE, old));
    }
    binaries.push((CURRENT, &current));

    let root = tempfile::tempdir().unwrap();
    let mut rows = Vec::new();

    for files in SCALE_FILES {
        let corpus = root.path().join(format!("corpus_{files}"));
        fs::create_dir_all(&corpus).unwrap();
        for i in 0..files {
            // Ten paragraphs of roughly a chunk each, varied enough that the
            // embeddings are not all the same point.
            let body = format!(
                "Note {i}. Fermentation, ownership, retries and backoff, indexes and \
                 locks. This note is about topic {}, which is not what the note before \
                 it was about.\n",
                i % 997
            );
            fs::write(corpus.join(format!("note_{i:06}.md")), body).unwrap();
        }

        for &(label, binary) in &binaries {
            let store = root.path().join(format!("store_{label}_{files}"));
            let started = Instant::now();
            let index_rss = index_and_measure(binary, &store, &corpus, None);
            let indexed = started.elapsed();
            let chunks = chunk_count(&store);
            println!(
                "\n--- {label}: {files} files, {chunks} chunks, indexed in {:.0}s, \
                 peak RSS while indexing {} MB, index on disk {} KB",
                indexed.as_secs_f32(),
                index_rss / 1024,
                index_bytes(&store) / 1024,
            );

            let mut server = McpServer::start_with(binary, std::slice::from_ref(&store), None);
            server.handshake();
            let mut idles = vec![server.rss_kb()];
            let median = server.median_search();
            let busy = server.rss_kb();
            server.stop();
            // One open's idle RSS is bimodal on hosted runners (#199): the
            // 700-chunk figure landed at 193 MB or 215 MB on the same code,
            // and the growth assertion below measured that noise. The median
            // of five fresh opens is the store's figure.
            for _ in 0..4 {
                let mut again = McpServer::start_with(binary, std::slice::from_ref(&store), None);
                again.handshake();
                idles.push(again.rss_kb());
                again.stop();
            }
            idles.sort_unstable();
            let idle = idles[idles.len() / 2];
            println!(
                "{label}: idle RSS {} MB, searching RSS {} MB, median search {:.1}ms",
                idle / 1024,
                busy / 1024,
                median.as_secs_f64() * 1000.0,
            );
            rows.push((label, chunks, idle, busy, median, index_rss, store.clone()));
        }
    }

    // --- what a store past its budget costs ---------------------------------
    let biggest = rows
        .iter()
        .filter(|r| r.0 == CURRENT)
        .max_by_key(|r| r.1)
        .unwrap()
        .clone();
    // Below what a single shard costs, so the store cannot hold all of itself
    // and every query pays to read a shard back. This is the cost side of the
    // trade, and it is measured on the store that exceeds its budget rather
    // than on one that comfortably fits.
    //
    // RSS is read three times, at widening query counts, because the question
    // is not only how much a churning store holds but whether that number
    // settles. Freed shard memory is not necessarily handed back to the
    // operating system, so a plateau is the honest form of "bounded" here.
    println!(
        "\n--- {CURRENT} on {} chunks, budget cut to 8 MB",
        biggest.1
    );
    let mut squeezed = McpServer::start_with(&current, std::slice::from_ref(&biggest.6), Some("8"));
    squeezed.handshake();
    println!("idle RSS {} MB", squeezed.rss_kb() / 1024);
    let squeezed_median = squeezed.median_search();
    let mut churn = Vec::new();
    for round in 1..=3 {
        for i in 0..60 {
            let _ = squeezed.search_request(&format!("a churning question {round} {i}"));
        }
        let rss = squeezed.rss_kb();
        churn.push(rss);
        println!("after {} searches: RSS {} MB", 20 + round * 60, rss / 1024);
    }
    squeezed.stop();
    println!(
        "median search under an 8 MB budget: {:.1}ms",
        squeezed_median.as_secs_f64() * 1000.0,
    );

    // --- what changing one file costs ---------------------------------------
    println!("\n--- one file changed, on the largest corpus");
    for &(label, binary) in &binaries {
        let row = rows
            .iter()
            .filter(|r| r.0 == label)
            .max_by_key(|r| r.1)
            .unwrap();
        let corpus = root.path().join(format!("corpus_{}", SCALE_FILES[2]));
        let (rewritten, total, took) = change_one_file(binary, &row.6, &corpus, None);
        println!(
            "{label}: {} KB rewritten of a {} KB index, whole run {:.1}s",
            rewritten / 1024,
            total / 1024,
            took.as_secs_f32(),
        );
    }

    // At the shipped shard size a corpus of this size is two shards, and a
    // modified file necessarily touches two: the shard losing its old vector
    // and the open shard taking the new one. So the same measurement is taken
    // again on a store with many shards, where the property is visible rather
    // than hidden by the store being barely larger than a shard.
    println!("\n--- one file changed, on a store of many shards");
    let many = root.path().join("store_many_shards");
    let corpus = root.path().join(format!("corpus_{}", SCALE_FILES[1]));
    index_with_shards(&current, &many, &corpus, Some("512"));
    let shards = fs::read_dir(many.join("index"))
        .map(|d| d.flatten().count())
        .unwrap_or(0);
    let (rewritten, total, took) = change_one_file(&current, &many, &corpus, Some("512"));
    println!(
        "{CURRENT}, {} chunks in {shards} shards of 512: {} KB rewritten of a {} KB index, \
         whole run {:.1}s",
        chunk_count(&many),
        rewritten / 1024,
        total / 1024,
        took.as_secs_f32(),
    );
    assert!(
        rewritten * 3 < total,
        "changing one file rewrote {rewritten} of {total} bytes across {shards} shards"
    );

    println!("\n--- what a hundredfold corpus costs an open store");
    let mut slopes = Vec::new();
    for &(label, _) in &binaries {
        let mine: Vec<_> = rows.iter().filter(|r| r.0 == label).collect();
        let (small, large) = (mine.first().unwrap(), mine.last().unwrap());
        let idle_growth = large.2 as i64 - small.2 as i64;
        let busy_growth = large.3 as i64 - small.3 as i64;
        println!(
            "{label}: {} to {} chunks — idle RSS {} MB to {} MB ({idle_growth:+} KB), \
             searching {} MB to {} MB ({busy_growth:+} KB), \
             {:.0} bytes per chunk while searching",
            small.1,
            large.1,
            small.2 / 1024,
            large.2 / 1024,
            small.3 / 1024,
            large.3 / 1024,
            busy_growth as f64 * 1024.0 / (large.1 - small.1).max(1) as f64,
        );
        slopes.push((label, idle_growth, busy_growth));
    }

    // Ordered as `binaries` is, so the current binary is last whether or not a
    // baseline was measured beside it.
    let current_rows: Vec<_> = rows.iter().filter(|r| r.0 == CURRENT).collect();
    let current_idle = slopes.last().unwrap().1;

    // --- the current binary, as a table --------------------------------------
    // The two figures the release notes quote, gathered out of the per-corpus
    // blocks above and into one place. Warm query p50 is the median of the
    // twenty warm searches `median_search` drives against a real MCP server —
    // the first three are thrown away, so this is a session's queries rather
    // than a process starting up. Peak indexing memory is the kernel's maximum
    // resident set size for the whole index run, as `/usr/bin/time -l` reports
    // it.
    println!("\n--- {CURRENT}: warm query p50 and peak indexing memory");
    println!("| chunks | warm query p50 | peak RSS while indexing | idle RSS | searching RSS |");
    println!("|---|---|---|---|---|");
    for row in &current_rows {
        println!(
            "| {} | {:.1} ms | {} MB | {} MB | {} MB |",
            row.1,
            row.4.as_secs_f64() * 1000.0,
            row.5 / 1024,
            row.2 / 1024,
            row.3 / 1024,
        );
    }

    // Opening cost against the release before it, when a baseline was given.
    // Only the comparison waits on `OLD`: whether opening a store is cheap in
    // absolute terms is asserted below on the current binary alone, and that is
    // the part that must run every time.
    if baseline.is_some() {
        let (new_idle, old_idle) = (slopes[1].1, slopes[0].1);
        // Growth, not the signed delta. A store that shrank across the corpus
        // grew by nothing, and both of these do: 0.21.0 falls 67 MB from its
        // 700-chunk figure because opening a *small* store cost it 215 MB, and
        // 0.23.0 falls 0.7 MB because opening one costs it 150 MB whatever is
        // in it. Comparing the raw deltas read "shrank less" as "regressed" and
        // failed the run on the binary that was better at both ends.
        //
        // What this still catches is the thing it was written for: a current
        // binary that grows with the corpus where the baseline did not.
        let growth = |kb: i64| kb.max(0);
        assert!(
            growth(new_idle) <= growth(old_idle),
            "an opened-but-unsearched {CURRENT} store grew by {new_idle} KB across a hundredfold \
             corpus against the {BASELINE}'s {old_idle} KB — opening is still loading vectors"
        );
    }
    assert!(
        current_idle < 16 * 1024,
        "an opened-but-unsearched store grew {current_idle} KB with the corpus"
    );

    // The resident vector budget the binary itself enforces, read from the
    // crate rather than written out here: a literal 512 would keep asserting
    // against the old figure for a release after the constant moved, and would
    // do it silently.
    let budget_mb = semlith::index::INDEX_MEMORY_MB as u64;
    let ceiling = (budget_mb + FIXED_OVERHEAD_MB) * 1024;
    assert!(
        current_rows.last().unwrap().3 < ceiling,
        "searching the largest store held {} MB, past the {budget_mb} MB budget plus \
         {FIXED_OVERHEAD_MB} MB of fixed overhead",
        current_rows.last().unwrap().3 / 1024,
    );
    // Peak indexing memory, on every corpus rather than only the largest. The
    // claim is that it does not grow with the corpus, so a run that sits under
    // the ceiling at seven hundred files and goes through it at seventy
    // thousand is precisely the failure this is here for, and only checking the
    // last row would miss it.
    //
    // The same ceiling: an index run holds the batch it is embedding and the
    // vectors it has not yet flushed, both inside the budget, on top of the
    // model and the runtime that `FIXED_OVERHEAD_MB` stands for. 0.23.0's
    // `exact.f32` sidecar is written out as the shards are, so it costs disk
    // rather than another resident copy of the corpus.
    for row in &current_rows {
        assert!(
            row.5 < ceiling,
            "indexing {} chunks peaked at {} MB, past the {budget_mb} MB vector budget plus \
             {FIXED_OVERHEAD_MB} MB of fixed overhead",
            row.1,
            row.5 / 1024,
        );
    }
    // Warm query p50 is a recorded figure, not a gate. Nothing in this file
    // says what a search ought to cost — it grows with the corpus by design,
    // the scan being linear — and a threshold invented here would fail on a
    // loaded machine rather than on the code. The one bound it can honestly
    // carry is `LATENCY_BUDGET`, the contract's ceiling for a save becoming
    // searchable, which a single warm search is one part of: a median above the
    // whole budget means the search path is broken rather than slow.
    for row in &current_rows {
        assert!(
            row.4 < LATENCY_BUDGET,
            "warm query p50 on {} chunks was {:.1} ms, over the whole {LATENCY_BUDGET:?} \
             edit-to-searchable budget that one search sits inside",
            row.1,
            row.4.as_secs_f64() * 1000.0,
        );
    }
    // Not a bound on RSS: a store past its budget reloads shards constantly and
    // the allocator keeps what it frees. What must be true is that it settles:
    // the last reading is no higher than the highest before it, give or take.
    // Measured against that peak rather than the reading just before, because
    // the allocator handing pages back between two samples is not growth —
    // 920, 848, 920 MB is a plateau with a dip in it, and failed as though it
    // were climbing (0.31.0's CI; 0.30.x read 897-919 MB flat).
    assert!(
        churn[2] < churn[0].max(churn[1]) + 32 * 1024,
        "RSS under continuous shard churn went {} MB then {} MB then {} MB — that is \
         not a plateau",
        churn[0] / 1024,
        churn[1] / 1024,
        churn[2] / 1024,
    );
}

/// Change one file in `corpus`, re-index it into `store`, and report
/// `(bytes rewritten, bytes of index, how long the run took)`.
fn change_one_file(
    binary: &str,
    store: &Path,
    corpus: &Path,
    shard_vectors: Option<&str>,
) -> (u64, u64, Duration) {
    let before = index_files(store);
    fs::write(
        corpus.join("note_000000.md"),
        "A note rewritten so exactly one file has changed.\n",
    )
    .unwrap();
    // A whole-index rewrite and a one-shard rewrite are indistinguishable
    // inside one filesystem timestamp tick.
    thread::sleep(Duration::from_millis(1100));
    let started = Instant::now();
    index_with_shards(binary, store, corpus, shard_vectors);
    let took = started.elapsed();
    let rewritten: u64 = index_files(store)
        .into_iter()
        .filter(|(p, _, when)| !before.iter().any(|(bp, _, bwhen)| bp == p && bwhen >= when))
        .map(|(_, len, _)| len)
        .sum();
    (rewritten, before.iter().map(|(_, len, _)| len).sum(), took)
}

/// Index with a shard size in force, for the measurements that need more
/// shards than a corpus a test can afford would otherwise produce.
fn index_with_shards(binary: &str, store: &Path, corpus: &Path, shard_vectors: Option<&str>) {
    let mut cmd = Command::new(binary);
    if let Some(n) = shard_vectors {
        cmd.env("SEMLITH_SHARD_VECTORS", n);
    }
    let out = cmd
        .arg("--store")
        .arg(store)
        .arg("index")
        .arg(corpus)
        .arg("--quiet")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "indexing failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn version(binary: &str) -> String {
    let out = Command::new(binary).arg("--version").output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn chunk_count(store: &Path) -> i64 {
    let s = Semlith::open(store, None).unwrap();
    semlith::store::durable_chunks(s.db()).unwrap()
}

/// Index `corpus` into `store` with `binary`, returning the run's peak RSS in
/// kilobytes as the kernel reports it.
fn index_and_measure(binary: &str, store: &Path, corpus: &Path, budget: Option<&str>) -> u64 {
    let mut cmd = Command::new("/usr/bin/time");
    cmd.arg("-l").arg(binary);
    if let Some(mb) = budget {
        cmd.env("SEMLITH_INDEX_MEMORY", mb);
    }
    let out = cmd
        .arg("--store")
        .arg(store)
        .arg("index")
        .arg(corpus)
        .arg("--quiet")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "indexing failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    peak_rss_kb(&String::from_utf8_lossy(&out.stderr))
}

/// `maximum resident set size` out of `/usr/bin/time -l`, in kilobytes.
///
/// macOS reports it in bytes on that line; GNU time prints kilobytes under a
/// different label, and this measurement is taken on the former.
fn peak_rss_kb(text: &str) -> u64 {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_suffix("maximum resident set size") {
            return rest.trim().parse::<u64>().unwrap_or(0) / 1024;
        }
    }
    0
}

/// Every file of a store's vector index, with its size and mtime.
fn index_files(store: &Path) -> Vec<(std::path::PathBuf, u64, std::time::SystemTime)> {
    let single = store.join("index.tv");
    let paths: Vec<std::path::PathBuf> = if single.exists() {
        vec![single]
    } else {
        fs::read_dir(store.join("index"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect()
    };
    paths
        .into_iter()
        .filter_map(|p| {
            let m = fs::metadata(&p).ok()?;
            Some((p, m.len(), m.modified().ok()?))
        })
        .collect()
}

/// The floor sharding has to clear, decided before the comparison was run.
///
/// turbovec fits its TQ+ calibration from the first batch added to an index, so
/// a store split across shards fits it once per shard rather than once for the
/// corpus. Two shards therefore score in slightly different coordinate systems,
/// and the merged ranking is not guaranteed to be the ranking one index would
/// have produced.
///
/// The floor is 0.85 rather than the 0.90 this figure usually reports, because
/// the figure is not bit-reproducible and the assertion has to sit outside its
/// spread rather than inside it. Two things move it. The query is embedded by
/// ONNX Runtime, which reduces across its threads in whatever order they
/// finish, so the same sentence gives slightly different vectors on a loaded
/// machine than on a quiet one — and a different query vector lands nearer or
/// further from the ties that sharding can reorder. Measured across runs and
/// across four commits that never touched the search path, this reported 0.875,
/// 0.892, 0.917, 0.933, 0.967 and 0.983. A floor inside that band fails on the
/// weather rather than on the code; one below it still catches what it is for,
/// which is sharding buying bounded memory with recall rather than with
/// rounding.
const RECALL_FLOOR: f32 = 0.85;

/// What splitting an index into shards costs the answers.
///
/// The same corpus, the same model, the same queries, indexed twice: once with
/// every vector in one shard, once with the shards small enough that a corpus
/// this size spans several. The only difference between the two stores is the
/// split, so the difference between their answers is what the split costs.
#[test]
#[ignore = "indexes this repository twice; downloads an embedding model on first run"]
fn measure_what_sharding_costs_recall() {
    // A real corpus rather than generated notes: prose, code and configuration
    // in the proportions a developer actually points semlith at. Copied out of
    // the repository first, so both stores see identical bytes — indexing the
    // working tree twice would let a file written between the two runs move a
    // ranking and be read as a cost of sharding.
    let snapshot = tempfile::tempdir().unwrap();
    // The repository, unless `SEMLITH_MEASURE_CORPUS` names another tree. The
    // override exists because this number moves with the corpus as well as with
    // the code, so comparing two releases means holding one of them still —
    // which is how the jitter above was found rather than argued about.
    let repo = std::env::var_os("SEMLITH_MEASURE_CORPUS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf());
    let repo = repo.as_path();
    let corpus = snapshot.path();
    for name in ["src", "tests", "docs"] {
        copy_tree(&repo.join(name), &corpus.join(name));
    }
    // The graph fixtures are forty-six files that deliberately all define
    // `helper`, `acquire` and `Lock`, one per language, so that every language
    // has the same three things to find. That is exactly right for asserting
    // what each grammar extracts and exactly wrong for this corpus, which is
    // supposed to be prose, code and configuration in the proportions a
    // developer actually points semlith at. Forty-six identical definitions
    // land in different shards from one run to the next, and the measurement
    // swung between 0.842 and 1.000 on unchanged code because of it. With them
    // out, the same code scores 1.000 three times over.
    fs::remove_dir_all(corpus.join("tests/fixtures/graph")).ok();
    // And the retrieval harness's pinned corpus, which 0.22.0 checked in under
    // `tests/fixtures/retrieval/corpus`. It is a whole second copy of `src`,
    // `tests` and `docs` — 146 files and 3.1 MB — carrying its own nested copy
    // of the graph fixtures the line above exists to remove. Left in, this
    // measurement would be taken over two copies of the repository, half of
    // them frozen at 0.21.0, and the recall figure would drift with a fixture
    // rather than with the code.
    fs::remove_dir_all(corpus.join("tests/fixtures/retrieval/corpus")).ok();
    for name in ["README.md", "CHANGELOG.md", "Cargo.toml"] {
        fs::copy(repo.join(name), corpus.join(name)).unwrap();
    }

    let whole = tempfile::tempdir().unwrap();
    let split = tempfile::tempdir().unwrap();
    // 1 shard against roughly a dozen. 128 is far below the shipped shard size,
    // which makes this the pessimistic case: the smaller the shard, the less
    // data each calibration is fitted on.
    index_with(whole.path(), corpus, "100000000");
    index_with(split.path(), corpus, "128");

    let mut one = Semlith::open(whole.path(), None).unwrap();
    one.quiet = true;
    let mut many = Semlith::open(split.path(), None).unwrap();
    many.quiet = true;

    let shards = fs::read_dir(split.path().join("index"))
        .map(|d| d.flatten().count())
        .unwrap_or(0);
    println!("\n--- recall, 1 shard against {shards}");
    assert!(shards > 4, "the split store has only {shards} shard(s)");
    assert_eq!(
        one.len(),
        many.len(),
        "the two stores did not index the same corpus"
    );

    // Questions in the shape an agent asks them: about meaning, not about a
    // literal identifier the keyword half would find on its own.
    let queries = [
        "how are vectors kept from filling memory",
        "what happens when an index run is interrupted",
        "how does the store decide a file has changed",
        "why does a search look deeper than k",
        "what stops two writers corrupting a store",
        "how is a query embedded once for several stores",
        "what does the watcher do when a file is deleted",
        "how are results from keyword and vector search combined",
        "what makes a store from an older version still readable",
        "how does an agent narrow a search to one subsystem",
        "what limits the size of a file that gets indexed",
        "how does a long tool call avoid timing out",
    ];

    let mut overlaps = Vec::new();
    let mut identical = 0;
    for query in queries {
        // One query vector for both stores. Embedding the query twice — once
        // per store, as `search` would — puts the runtime's thread jitter in
        // the difference between them, which is the thing this measurement is
        // trying to attribute to sharding.
        let vector = one.embed_query(query).unwrap();
        let a = ranking(&mut one, query, &vector);
        let b = ranking(&mut many, query, &vector);
        let shared = a.iter().filter(|hit| b.contains(hit)).count();
        let overlap = shared as f32 / a.len().max(1) as f32;
        if a == b {
            identical += 1;
        }
        println!("  {overlap:.2}  {query}");
        overlaps.push(overlap);
    }
    let mean = overlaps.iter().sum::<f32>() / overlaps.len() as f32;
    let worst = overlaps.iter().cloned().fold(f32::INFINITY, f32::min);
    println!(
        "mean overlap@10 {mean:.3}, worst {worst:.2}, {identical}/{} rankings identical",
        queries.len()
    );
    assert!(
        mean >= RECALL_FLOOR,
        "sharding cost recall: mean overlap@10 {mean:.3} is below the {RECALL_FLOOR} floor"
    );
}

/// Copy a directory of files, one level of nesting deep, which is as deep as
/// this repository goes.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Index `corpus` into `store` through the binary, so the shard size is in
/// force for the whole run.
///
/// One embedding thread, deliberately. ONNX Runtime reduces across its intra-op
/// threads in whatever order they finish, so the same text embedded twice on
/// several threads differs in the last bits — and int8 quantisation turns a
/// last-bit difference into a rank flip between two near-equal chunks. With the
/// default thread count this test measured that jitter as well as the sharding
/// it is about: the same code and the same corpus scored 0.875 on one run and
/// 0.917 on the next, which is a wider spread than the floor it asserts.
/// Pinned to one thread, the only difference between the two stores is the
/// split, which is the whole claim.
fn index_with(store: &Path, corpus: &Path, shard_vectors: &str) {
    let out = Command::new(env!("CARGO_BIN_EXE_semlith"))
        .arg("--store")
        .arg(store)
        .arg("index")
        .arg(corpus)
        .arg("--quiet")
        .env("SEMLITH_SHARD_VECTORS", shard_vectors)
        .env("SEMLITH_EMBED_THREADS", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "indexing failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The top ten hits as a comparable list. Line spans rather than chunk ids: two
/// stores built separately need not agree on ids, but they do on what a chunk
/// is.
fn ranking(store: &mut Semlith, query: &str, vector: &[f32]) -> Vec<(String, u32)> {
    store
        .search_with_vector(query, vector, 10, &semlith::filter::Filter::default())
        .unwrap()
        .into_iter()
        .map(|h| (h.path, h.start_line))
        .collect()
}

/// A real `semlith mcp` process, for measuring what an agent's server costs.
struct McpServer {
    child: Child,
    /// Held for the life of the server, not made per request: a `BufReader`
    /// built fresh each time can swallow a response that arrived in the same
    /// read as the previous one, which turns into a hang several requests later.
    out: std::io::BufReader<std::process::ChildStdout>,
}

impl McpServer {
    fn start(stores: &[std::path::PathBuf]) -> Self {
        Self::start_with(env!("CARGO_BIN_EXE_semlith"), stores, None)
    }

    /// A server from a named binary, so one release can be measured beside
    /// another with the same client driving both.
    fn start_with(binary: &str, stores: &[std::path::PathBuf], budget: Option<&str>) -> Self {
        let mut cmd = Command::new(binary);
        for store in stores {
            cmd.arg("--store").arg(store);
        }
        if let Some(mb) = budget {
            cmd.env("SEMLITH_INDEX_MEMORY", mb);
        }
        let mut child = cmd
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let out = std::io::BufReader::new(child.stdout.take().unwrap());
        Self { child, out }
    }

    /// Open the session and list the tools — everything a client does before it
    /// asks a question, and nothing that touches a vector. What the process
    /// holds after this is what an idle server costs.
    fn handshake(&mut self) {
        let _ = self.request(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{}}}"#,
        );
        let _ = self.request(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#);
        // Settle, so the reading is the server at rest rather than the server
        // still parsing what it was just sent.
        thread::sleep(Duration::from_millis(500));
    }

    /// Median of twenty warm searches. The first few are thrown away: they pay
    /// for the model load and the first shard reads, which is a startup cost
    /// and not what a session's queries cost.
    fn median_search(&mut self) -> Duration {
        for i in 0..3 {
            let _ = self.search_request(&format!("a warming question {i}"));
        }
        let mut times = Vec::new();
        for i in 0..20 {
            let started = Instant::now();
            let answer = self.search_request(&format!("how is retry backoff described {i}"));
            times.push(started.elapsed());
            assert!(answer.contains("result"), "a search failed: {answer}");
        }
        times.sort();
        times[times.len() / 2]
    }

    fn search_request(&mut self, query: &str) -> String {
        self.request(&format!(
            r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"semlith_search","arguments":{{"query":"{query}","k":5}}}}}}"#
        ))
    }

    /// Drive real searches to completion, scoped to one store or to all of
    /// them for `None`, and report the largest memory reading seen.
    ///
    /// The model loads on the first search and the vector index on the first
    /// one that needs it, so a reading taken after a single query catches a
    /// process that has not finished growing. Taking the peak of several also
    /// steps around the allocator handing pages back between samples.
    fn warm_peak_rss_kb_on(&mut self, store: Option<&str>) -> u64 {
        const SAMPLES: usize = 4;
        let scope = store
            .map(|s| format!(r#","store":["{s}"]"#))
            .unwrap_or_default();
        let _ = self.request(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
        );
        let mut peak = 0;
        for i in 0..SAMPLES {
            let answer = self.request(&format!(
                r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"semlith_search","arguments":{{"query":"how is backoff described {i}","k":3{scope}}}}}}}"#
            ));
            // A label the server does not know is answered, not refused, so
            // `result` alone would pass a search that read no store at all.
            assert!(
                answer.contains("result") && !answer.contains("no store called"),
                "a search failed: {answer}"
            );
            peak = peak.max(self.rss_kb());
        }
        peak
    }

    /// One request, one response line.
    fn request(&mut self, request: &str) -> String {
        use std::io::{BufRead, Write};
        let stdin = self.child.stdin.as_mut().unwrap();
        writeln!(stdin, "{request}").unwrap();
        stdin.flush().unwrap();

        let mut line = String::new();
        self.out.read_line(&mut line).unwrap();
        assert!(!line.is_empty(), "the server closed instead of answering");
        line
    }

    fn rss_kb(&self) -> u64 {
        let out = Command::new("ps")
            .args(["-o", "rss=", "-p", &self.child.id().to_string()])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .unwrap_or(0)
    }

    fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Every byte of a store's vector index, in whichever layout it is written:
/// one `index.tv` for a store from before 0.7.0, a directory of shards for one
/// created by it.
fn index_bytes(store: &Path) -> u64 {
    let single = store.join("index.tv");
    if single.exists() {
        return fs::metadata(single).map(|m| m.len()).unwrap_or(0);
    }
    fs::read_dir(store.join("index"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

/// The `index_generation` meta key, which counts index rewrites.
fn generation(store: &Path) -> i64 {
    let s = Semlith::open(store, None).unwrap();
    semlith::store::get_meta(s.db(), "index_generation")
        .unwrap()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

struct Watcher {
    child: Child,
    store: std::path::PathBuf,
}

impl Watcher {
    fn start(store: &Path, corpus: &Path) -> Self {
        let feed = fs::File::create(store.join("watch-feed.log")).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_semlith"))
            .arg("--store")
            .arg(store)
            .arg("watch")
            .arg(corpus)
            .stdout(Stdio::from(feed.try_clone().unwrap()))
            .stderr(Stdio::from(feed))
            .spawn()
            .unwrap();
        Self {
            child,
            store: store.to_path_buf(),
        }
    }

    /// The watcher's feed, kept in the store directory (never the watched
    /// corpus, where writing it would be an event of its own). A failed burst
    /// prints it, so the batches that cost the extra rewrite are named.
    fn feed(&self) -> String {
        fs::read_to_string(self.store.join("watch-feed.log")).unwrap_or_default()
    }

    /// Passes the watcher has finished, one summary line in the feed each,
    /// printed after the pass's index write.
    fn passes(&self) -> usize {
        self.feed().matches(" re-embedded, ").count()
    }

    fn wait_for_a_pass_after(&self, passes: usize) {
        let deadline = Instant::now() + Duration::from_secs(60);
        while self.passes() <= passes {
            assert!(
                Instant::now() < deadline,
                "the watcher never finished the pass that indexed the edit:\n{}",
                self.feed()
            );
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// The catch-up pass is over once the model is loaded and nothing more is
    /// being written — measured from the corpus being unchanged, so this is
    /// just a settle.
    fn wait_until_watching(&mut self) {
        let target = generation(&self.store);
        let deadline = Instant::now() + Duration::from_secs(120);
        while Instant::now() < deadline {
            thread::sleep(Duration::from_secs(2));
            if generation(&self.store) == target {
                thread::sleep(Duration::from_secs(3));
                return;
            }
        }
    }

    fn cpu_seconds(&self) -> f32 {
        let out = Command::new("ps")
            .args(["-o", "cputime=", "-p", &self.child.id().to_string()])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        parse_cputime(text.trim())
    }

    fn rss_kb(&self) -> u64 {
        let out = Command::new("ps")
            .args(["-o", "rss=", "-p", &self.child.id().to_string()])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .unwrap_or(0)
    }

    fn stop(mut self) {
        let _ = Command::new("kill")
            .arg("-INT")
            .arg(self.child.id().to_string())
            .status();
        let _ = self.child.wait();
    }
}

/// `ps -o cputime` gives `MM:SS.ss`, or `HH:MM:SS` once it is old enough.
fn parse_cputime(text: &str) -> f32 {
    let mut seconds = 0.0;
    for part in text.split(':') {
        seconds = seconds * 60.0 + part.parse::<f32>().unwrap_or(0.0);
    }
    seconds
}

#[test]
fn cputime_parses_both_shapes() {
    assert!((parse_cputime("0:02.13") - 2.13).abs() < 1e-3);
    assert!((parse_cputime("1:00:00") - 3600.0).abs() < 1e-3);
}
