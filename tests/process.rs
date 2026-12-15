//! Real processes. This test binary is also the program it starts: `helper` acts
//! on MESSY_HELPER and does nothing in a normal test run.
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use messy_bun::process::{Spec, error_tail, start};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

const HELPER_ARGS: [&str; 4] = ["helper", "--exact", "--nocapture", "--test-threads=1"];

fn me() -> PathBuf {
    std::env::current_exe().unwrap()
}

fn helper_spec(mode: &str, beat: &Path) -> Spec {
    Spec::new(me(), std::env::temp_dir())
        .args(HELPER_ARGS)
        .env("MESSY_HELPER", mode)
        .env("MESSY_BEAT", beat)
}

#[test]
fn helper() {
    let Ok(mode) = std::env::var("MESSY_HELPER") else {
        return;
    };
    let beat = std::env::var_os("MESSY_BEAT").map(PathBuf::from);
    match mode.as_str() {
        // Writes proof of life for a few seconds, so a survivor cannot linger.
        "beat" => {
            let mut file = fs::File::create(beat.unwrap()).unwrap();
            for _ in 0..160 {
                file.write_all(b".").unwrap();
                sleep(Duration::from_millis(50));
            }
        }
        // Starts a grandchild and then only waits. It never reads its input.
        "parent" => {
            Command::new(me())
                .args(HELPER_ARGS)
                .env("MESSY_HELPER", "beat")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map(|mut grandchild| {
                    sleep(Duration::from_secs(30));
                    grandchild.wait()
                })
                .unwrap()
                .unwrap();
        }
        // Stands in for the app: supervises a tree until it is killed from outside.
        "app" => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async {
                let _run = start(&helper_spec("parent", &beat.unwrap())).unwrap();
                sleep(Duration::from_secs(30));
            });
        }
        "report" => {
            for argument in std::env::args().skip(1 + HELPER_ARGS.len()) {
                println!("\n@arg {argument}");
            }
            println!("\n@cwd {}", std::env::current_dir().unwrap().display());
            eprintln!("@err plain failure");
            eprintln!("@err Authorization: Bearer abc");
            std::io::stdout().flush().unwrap();
            std::process::exit(3);
        }
        "stream" => {
            println!("\n@stdout ready");
            eprintln!("@stderr ready");
            std::io::stdout().flush().unwrap();
            let mut input = [0];
            std::io::stdin().read_exact(&mut input).unwrap();
            std::process::exit(i32::from(input[0]));
        }
        "noisy" => {
            for line in 0..4000 {
                eprintln!("line {line}");
            }
            std::process::exit(1);
        }
        _ => {}
    }
    std::process::exit(0);
}

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("messy-bun-{name}-{}", std::process::id()));
    let _ = fs::remove_file(&path);
    path
}

fn length(path: &Path) -> u64 {
    fs::metadata(path).map(|data| data.len()).unwrap_or(0)
}

fn wait_until_beating(path: &Path) {
    let start = Instant::now();
    while length(path) == 0 {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "grandchild never ran"
        );
        sleep(Duration::from_millis(20));
    }
}

fn still_beating(path: &Path) -> bool {
    sleep(Duration::from_millis(150));
    let before = length(path);
    sleep(Duration::from_millis(400));
    length(path) > before
}

/// Control: proves the check can see a survivor. Without supervision the grandchild lives on.
#[test]
fn killing_only_the_direct_child_leaves_the_grandchild_running() {
    let beat = scratch("control");
    let mut parent = Command::new(me())
        .args(HELPER_ARGS)
        .env("MESSY_HELPER", "parent")
        .env("MESSY_BEAT", &beat)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    wait_until_beating(&beat);
    parent.kill().unwrap();
    parent.wait().unwrap();
    assert!(still_beating(&beat));
}

#[tokio::test]
async fn stop_kills_the_whole_tree_within_two_seconds() {
    let beat = scratch("stop");
    let mut run = start(&helper_spec("parent", &beat)).unwrap();
    wait_until_beating(&beat);
    let stopping = Instant::now();
    run.stop().await.unwrap();
    assert!(stopping.elapsed() < Duration::from_secs(2));
    assert!(!still_beating(&beat));
}

#[tokio::test]
async fn stopping_one_tree_leaves_another_run_active() {
    let first = scratch("first-concurrent");
    let second = scratch("second-concurrent");
    let mut first_run = start(&helper_spec("parent", &first)).unwrap();
    let second_run = start(&helper_spec("parent", &second)).unwrap();
    wait_until_beating(&first);
    wait_until_beating(&second);
    first_run.stop().await.unwrap();
    assert!(!still_beating(&first));
    assert!(still_beating(&second));
    drop(second_run);
    assert!(!still_beating(&second));
}

#[tokio::test]
async fn dropping_a_run_kills_the_whole_tree() {
    let beat = scratch("drop");
    let run = start(&helper_spec("parent", &beat)).unwrap();
    wait_until_beating(&beat);
    drop(run);
    assert!(!still_beating(&beat));
}

#[tokio::test]
async fn a_time_limit_covers_input_that_is_never_read() {
    let beat = scratch("limit");
    let mut run = start(&helper_spec("parent", &beat)).unwrap();
    let mut input = run.stdin().unwrap();
    let large = vec![b'x'; 8 * 1024 * 1024];
    let started = Instant::now();
    let result = run
        .finish("Helper", Some(Duration::from_secs(2)), async {
            input.write_all(&large).await
        })
        .await;
    assert_eq!(result.unwrap_err().kind(), ErrorKind::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(4));
    assert!(!still_beating(&beat));
}

/// This is what Stop does in the app: it drops the future that drives the run.
#[tokio::test]
async fn abandoning_a_protocol_exchange_kills_the_tree() {
    let beat = scratch("abandon");
    let run = start(&helper_spec("parent", &beat)).unwrap();
    let exchange = run.finish(
        "Helper",
        None,
        std::future::pending::<std::io::Result<()>>(),
    );
    let waiting = tokio::time::timeout(Duration::from_secs(1), exchange).await;
    assert!(waiting.is_err());
    assert!(length(&beat) > 0, "grandchild never ran");
    assert!(!still_beating(&beat));
}

/// Closing the app runs no destructors, so the operating system has to do the killing.
#[test]
#[cfg(windows)]
fn killing_the_app_kills_the_tree() {
    let beat = scratch("app");
    let mut app = Command::new(me())
        .args(HELPER_ARGS)
        .env("MESSY_HELPER", "app")
        .env("MESSY_BEAT", &beat)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    wait_until_beating(&beat);
    app.kill().unwrap();
    app.wait().unwrap();
    assert!(!still_beating(&beat));
}

#[tokio::test]
async fn arguments_folder_streams_and_exit_status_reach_the_caller() {
    let beat = scratch("report");
    let folder = std::env::temp_dir().canonicalize().unwrap();
    let mut spec = helper_spec("report", &beat).args(["two words", "say \"hi\"", "a&b|c"]);
    spec.cwd = folder.clone();
    let mut run = start(&spec).unwrap();
    let mut output = run.stdout().unwrap();
    let mut errors = run.stderr().unwrap();
    let (mut out, mut err) = (String::new(), String::new());
    let (status, _, _) = tokio::join!(
        run.wait(),
        output.read_to_string(&mut out),
        errors.read_to_string(&mut err)
    );
    assert_eq!(status.unwrap().code(), Some(3));
    for expected in ["@arg two words", "@arg say \"hi\"", "@arg a&b|c"] {
        assert!(out.contains(expected), "{expected} missing in {out}");
    }
    let reported = out
        .lines()
        .find_map(|line| line.strip_prefix("@cwd "))
        .unwrap();
    assert_eq!(Path::new(reported).canonicalize().unwrap(), folder);
    assert!(err.contains("@err plain failure"));
}

#[tokio::test]
async fn a_failed_run_keeps_a_bounded_error_tail_without_credentials() {
    let beat = scratch("noisy");
    let run = start(&helper_spec("noisy", &beat)).unwrap();
    let message = run
        .finish::<()>("Helper", None, async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            Err(std::io::Error::other("failed"))
        })
        .await
        .unwrap_err()
        .to_string();
    assert!(message.starts_with("failed\n") && message.ends_with("line 3999"));
    assert!(message.len() <= 16 * 1024 + 16);
    let secret = &b"ok\nAuthorization: Bearer abc\napi_key=1\nfine"[..];
    assert_eq!(error_tail(secret).await, "ok\nfine");
}

#[test]
fn a_program_that_cannot_start_is_reported_as_never_started() {
    let missing = std::env::temp_dir().join("messy-bun-no-such-program.exe");
    assert!(start(&Spec::new(missing, std::env::temp_dir())).is_err());
    assert!(start(&Spec::new("relative", std::env::temp_dir())).is_err());
}

#[tokio::test]
async fn both_streams_arrive_before_the_child_can_exit() {
    let beat = scratch("stream");
    let mut run = start(&helper_spec("stream", &beat)).unwrap();
    let mut input = run.stdin().unwrap();
    let output = run.stdout().unwrap();
    let errors = BufReader::new(run.stderr().unwrap());

    async fn until_ready(stream: impl tokio::io::AsyncBufRead + Unpin, marker: &str) {
        let mut lines = stream.lines();
        while let Some(line) = lines.next_line().await.unwrap() {
            if line == marker {
                return;
            }
        }
        panic!("process closed its stream before {marker}");
    }

    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(
            until_ready(output, "@stdout ready"),
            until_ready(errors, "@stderr ready")
        );
        input.write_all(&[7]).await.unwrap();
        assert_eq!(run.wait().await.unwrap().code(), Some(7));
    })
    .await
    .expect("the child must send both markers before it receives input");
}

#[tokio::test]
async fn the_error_tail_discards_a_line_whose_prefix_was_trimmed() {
    let mut output = b"Authorization: Bearer ".to_vec();
    output.extend(std::iter::repeat_n(b'x', 16 * 1024));
    output.extend_from_slice(b"\nnext diagnostic\n");

    assert!(error_tail(output.as_slice()).await == "next diagnostic");
}

#[tokio::test]
async fn the_error_tail_stays_bounded_after_decoding_invalid_utf8() {
    let mut output = vec![0xff; 16 * 1024 - 5];
    output.extend_from_slice(b"\nend\n");

    let tail = error_tail(output.as_slice()).await;
    assert!(tail.ends_with("\nend"));
    assert!(tail.len() <= 16 * 1024);
}
