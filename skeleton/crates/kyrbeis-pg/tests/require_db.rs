//! Require_Db_Mode: a missing database URL fails the run instead of skipping
//! (H8.1). The helper takes a lookup closure, so no process env is touched.
use crate::common::require_db::{REQUIRE_DB_VAR, database_configured};
use std::collections::HashMap;
use std::panic::catch_unwind;

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |k| map.get(k).cloned()
}

const NAMES: [&str; 2] = ["DATABASE_URL", "KYRBEIS_SANDBOX_DATABASE_URL"];

#[test]
fn pg_tests_fail_when_required_db_missing() {
    // proves H8.1
    // Mode on, one name unset: panic, and the message names the variable.
    let lookup = env(&[(REQUIRE_DB_VAR, "1"), ("DATABASE_URL", "x")]);
    let err = catch_unwind(|| database_configured(&lookup, &NAMES)).expect_err("must panic");
    let text = err
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| err.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    assert!(text.contains("KYRBEIS_SANDBOX_DATABASE_URL"), "{text}");

    // Mode on, every name unset: panic.
    let lookup = env(&[(REQUIRE_DB_VAR, "1")]);
    assert!(catch_unwind(|| database_configured(&lookup, &NAMES)).is_err());

    // Mode off, name unset: skip (false), no panic.
    let lookup = env(&[("DATABASE_URL", "x")]);
    assert!(!database_configured(&lookup, &NAMES));
    let lookup = env(&[(REQUIRE_DB_VAR, "0")]);
    assert!(!database_configured(&lookup, &NAMES));

    // All names set: run, in either mode.
    let all = [("DATABASE_URL", "x"), ("KYRBEIS_SANDBOX_DATABASE_URL", "y")];
    assert!(database_configured(env(&all), &NAMES));
    let mut on = all.to_vec();
    on.push((REQUIRE_DB_VAR, "1"));
    assert!(database_configured(env(&on), &NAMES));
}
