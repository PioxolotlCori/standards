//! End-to-end: the real binary, started the way the container starts it.

use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_cori-service-template");

fn health(heartbeat: &Path) -> bool {
    Command::new(BIN)
        .arg("health")
        .env("CORI_HEARTBEAT", heartbeat)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}

#[test]
fn running_service_is_healthy_and_a_missing_heartbeat_is_not() {
    // Defect: the container healthcheck reports a dead service as healthy, or a live one as dead.
    // spec: SVC-001.1
    let dir = std::env::temp_dir().join(format!("cori-health-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let heartbeat = dir.join("heartbeat");
    assert!(!health(&heartbeat), "healthy before the service ever ran");

    let mut service = Command::new(BIN)
        .env("CORI_HEARTBEAT", &heartbeat)
        .env("RUST_LOG", "debug")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // The first heartbeat is written immediately; wait for its log line instead of sleeping.
    let stdout = BufReader::new(service.stdout.take().unwrap());
    let beat = stdout
        .lines()
        .map(Result::unwrap)
        .find(|l| l.contains("heartbeat written"));
    assert!(beat.is_some(), "service exited before the first heartbeat");
    assert!(health(&heartbeat), "running service reported unhealthy");

    service.kill().unwrap();
    service.wait().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!health(&heartbeat), "healthy without a heartbeat file");
}

#[test]
fn invalid_configuration_stops_the_start() {
    // Defect: the service starts with a broken deployment value and fails later in a confusing way.
    // spec: SVC-002.1
    let output = Command::new(BIN)
        .env("CORI_HEARTBEAT_SECS", "soon")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("CORI_HEARTBEAT_SECS"));
}

#[cfg(unix)]
#[test]
fn sigterm_stops_the_service_cleanly_and_in_time() {
    // Defect: `docker stop` kills the service after the grace period, or it exits with an error code on SIGTERM.
    // spec: SVC-003.1
    use std::time::{Duration, Instant};

    let dir = std::env::temp_dir().join(format!("cori-sigterm-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut service = Command::new(BIN)
        .env("CORI_HEARTBEAT", dir.join("heartbeat"))
        .env("RUST_LOG", "debug")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // Signal only after the first heartbeat: the handlers are installed before the first tick.
    let mut stdout = BufReader::new(service.stdout.take().unwrap()).lines();
    let beat = stdout
        .by_ref()
        .map(Result::unwrap)
        .find(|l| l.contains("heartbeat written"));
    assert!(beat.is_some(), "service exited before the first heartbeat");

    // `kill` from the system instead of libc: the standard forbids `unsafe`.
    let sent = Command::new("kill")
        .args(["-TERM", &service.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success(), "kill -TERM failed");
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        if let Some(status) = service.try_wait().unwrap() {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "still running 10 s after SIGTERM"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    drop(stdout);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(status.success(), "exit after SIGTERM: {status}");
}
