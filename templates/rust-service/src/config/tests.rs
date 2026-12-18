use std::collections::HashMap;
use std::time::Duration;

use super::{Config, ConfigError, DEFAULT_HEARTBEAT_EVERY};

fn from(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    Config::from_source(|name| map.get(name).cloned())
}

#[test]
fn defaults_apply_when_nothing_is_set() {
    // Defect: a service without optional variables refuses to start or beats at a random interval.
    let config = from(&[]).unwrap();
    assert_eq!(config.heartbeat_every, DEFAULT_HEARTBEAT_EVERY);
}

#[test]
fn invalid_value_stops_the_start_and_names_the_variable() {
    // Defect: a typo in the deployment is silently replaced by a default and nobody notices.
    // spec: SVC-002.1
    for raw in ["abc", "0", "-5", ""] {
        let err = from(&[("CORI_HEARTBEAT_SECS", raw)]).unwrap_err();
        assert!(err.to_string().contains("CORI_HEARTBEAT_SECS"), "{err}");
    }
    let ok = from(&[("CORI_HEARTBEAT_SECS", "5")]).unwrap();
    assert_eq!(ok.heartbeat_every, Duration::from_secs(5));
}
