use std::time::{Duration, SystemTime};

use super::{beat, is_fresh};

#[test]
fn fresh_heartbeat_is_healthy_and_old_one_is_not() {
    // Defect: a hung service is reported healthy, or a working one gets restarted.
    // spec: SVC-001.1
    let dir = std::env::temp_dir().join(format!("cori-health-unit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("heartbeat");
    beat(&file).unwrap();
    let now = SystemTime::now();
    let max_age = Duration::from_mins(5);
    assert!(is_fresh(&file, now, max_age));
    assert!(!is_fresh(&file, now + Duration::from_mins(6), max_age));
    assert!(!is_fresh(&dir.join("missing"), now, max_age));
    std::fs::remove_dir_all(&dir).unwrap();
}
