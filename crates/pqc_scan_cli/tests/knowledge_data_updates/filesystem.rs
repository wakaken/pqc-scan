#![cfg(unix)]

use super::*;

#[test]
fn nonregular_package_input_is_rejected_without_waiting_for_a_pipe_writer() {
    let fixture = Fixture::new();
    let kb = fixture.0.join("kb");
    package(&kb, records());
    let path = kb.join("curated/detection/synthetic-test.yml");
    std::fs::remove_file(&path).unwrap();
    let result = Command::new("mkfifo").arg(&path).output().unwrap();
    assert!(result.status.success());
    let mut child = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "validate"])
        .arg(&kb)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let finished = loop {
        if child.try_wait().unwrap().is_some() {
            break true;
        }
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            break false;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    let result = child.wait_with_output().unwrap();
    assert!(finished, "KB read blocked waiting for a FIFO writer");
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
}
