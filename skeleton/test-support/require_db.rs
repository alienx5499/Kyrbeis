//! Shared by the Db_Test skip helpers through `#[path]` (H8.1).
//!
//! A Db_Test skips when its database URLs are unset, unless Require_Db_Mode
//! (`KYRBEIS_REQUIRE_DB=1`) is on: then a missing URL panics, so a green run
//! means the database tests really ran. The lookup is a parameter so tests
//! never touch the process environment.
#![allow(dead_code)]

/// Variable that switches Require_Db_Mode on when it is `1`.
pub const REQUIRE_DB_VAR: &str = "KYRBEIS_REQUIRE_DB";

/// True when every name in `names` is set. When one is unset: panics under
/// Require_Db_Mode, otherwise prints a skip notice and returns false.
pub fn database_configured<F>(lookup: F, names: &[&str]) -> bool
where
    F: Fn(&str) -> Option<String>,
{
    let missing: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| lookup(n).is_none())
        .collect();
    if missing.is_empty() {
        return true;
    }
    let list = missing.join(", ");
    if lookup(REQUIRE_DB_VAR).as_deref() == Some("1") {
        panic!("{REQUIRE_DB_VAR}=1 but not set: {list}");
    }
    println!("skipped: {list} not set");
    false
}

/// `database_configured` over the process environment.
pub fn env_database_configured(names: &[&str]) -> bool {
    database_configured(|k| std::env::var(k).ok(), names)
}
