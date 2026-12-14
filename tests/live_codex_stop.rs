//! Isolated test binary so the process snapshot contains only this run's children.
#![cfg(windows)]

use messy_bun::codex;
use messy_bun::discovery::{self, Tool};
use tokio::process::Command;

#[tokio::test]
#[ignore = "needs a signed-in Codex account and uses quota"]
async fn a_live_turn_streams_an_answer_and_stop_removes_its_process_tree() {
    use std::cell::Cell;
    use std::time::{Duration, Instant};

    let exe = discovery::find(Tool::Codex).unwrap();
    let folder = std::env::temp_dir();
    let options = codex::TurnOptions::default();
    let mut answer = String::new();
    codex::inspect(
        &exe,
        &folder,
        None,
        &options,
        "Reply with exactly MESSY_BUN_CODEX_OK. Do not use tools.",
        |update| {
            if let codex::Update::Text(text) = update {
                answer.push_str(text);
            }
        },
    )
    .await
    .unwrap();
    assert_eq!(answer.trim(), "MESSY_BUN_CODEX_OK");

    let streaming = Cell::new(false);
    let waiting_since = Instant::now();
    let (ids, cancelled_at) = {
        let turn = codex::inspect(
            &exe,
            &folder,
            None,
            &options,
            "Count from 1 to 5000, one number per line. Do not use tools.",
            |update| {
                if let codex::Update::Text(text) = update {
                    streaming.set(streaming.get() || !text.is_empty());
                }
            },
        );
        let snapshot = async {
            while !streaming.get() {
                assert!(
                    waiting_since.elapsed() < Duration::from_secs(90),
                    "no streamed answer"
                );
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
            // Walk down from this test process so other Codex sessions are excluded.
            let script = format!(
                "$all = Get-CimInstance Win32_Process -ErrorAction Stop; \
                 function Walk($parent) {{ foreach ($child in $all.Where({{$_.ParentProcessId -eq $parent}})) {{ \
                 if ($child.ProcessId -ne $PID) {{ '{{0}} {{1}}' -f $child.ProcessId, ($child.CommandLine -like '*app-server*'); Walk $child.ProcessId }} }} }}; \
                 Walk {}",
                std::process::id()
            );
            let output = Command::new("powershell")
                .args(["-NoProfile", "-Command", &script])
                .output()
                .await
                .unwrap();
            assert!(output.status.success());
            let snapshot = String::from_utf8_lossy(&output.stdout);
            assert!(
                snapshot.lines().any(|line| line.ends_with(" True")),
                "no Codex App Server running before Stop"
            );
            let ids: Vec<u32> = snapshot
                .lines()
                .map(|line| line.split_whitespace().next().unwrap().parse().unwrap())
                .collect();
            (ids, Instant::now())
        };
        tokio::select! {
            result = turn => panic!("turn completed before Stop: {result:?}"),
            seen = snapshot => seen,
        }
    };
    let ids = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let script = format!("if (Get-Process -Id {ids} -ErrorAction SilentlyContinue) {{ exit 1 }}");
    loop {
        let gone = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .status()
            .await
            .unwrap()
            .success();
        assert!(
            cancelled_at.elapsed() < Duration::from_secs(2),
            "Codex process tree did not stop within two seconds"
        );
        if gone {
            println!(
                "Codex streamed a reply and stopped in {:?}",
                cancelled_at.elapsed()
            );
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}
