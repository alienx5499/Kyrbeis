//! GitConfig and Secret: configuration errors name only the variable.
//! proves MIR-5.3, MIR-5.4, MIR-5.5

use kyrbeis_ledger::AppError;
use kyrbeis_mirror::error::MirrorError;
use kyrbeis_mirror::git_config::GitConfig;
use kyrbeis_mirror::secret::Secret;

const FAKE_TOKEN: &str = "fake-token-7f3a9c1e-not-real";

fn lookup<'a>(
    repo: Option<&'a str>,
    token: Option<&'a str>,
) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| match name {
        "KYRBEIS_MIRROR_REPO" => repo.map(str::to_string),
        "KYRBEIS_MIRROR_TOKEN" => token.map(str::to_string),
        _ => None,
    }
}

fn texts(e: MirrorError) -> [String; 3] {
    let app: AppError = e.into();
    [format!("{e:?}"), format!("{app:?}"), format!("{app}")]
}

#[test]
fn from_lookup_reads_both_variables() {
    let c = GitConfig::from_lookup(lookup(Some("acme/ledger-mirror"), Some(FAKE_TOKEN))).unwrap();
    assert_eq!(c.repo(), "acme/ledger-mirror");
    assert_eq!(c.api_base(), "https://api.github.com");
}

#[test]
fn missing_repo_names_only_the_repo_variable() {
    let e = GitConfig::from_lookup(lookup(None, Some(FAKE_TOKEN))).unwrap_err();
    assert_eq!(e, MirrorError::Config("KYRBEIS_MIRROR_REPO"));
    for t in texts(e) {
        assert!(t.contains("KYRBEIS_MIRROR_REPO"), "{t}");
        assert!(!t.contains(FAKE_TOKEN), "{t}");
    }
}

#[test]
fn missing_token_names_only_the_token_variable() {
    let e = GitConfig::from_lookup(lookup(Some("acme/mirror"), None)).unwrap_err();
    assert_eq!(e, MirrorError::Config("KYRBEIS_MIRROR_TOKEN"));
    for t in texts(e) {
        assert!(t.contains("KYRBEIS_MIRROR_TOKEN"), "{t}");
        assert!(!t.contains("acme"), "{t}");
    }
}

#[test]
fn bad_repo_names_only_the_variable_never_the_value() {
    let bad = [
        "noslash",
        "a/b/c",
        "/name",
        "owner/",
        "",
        "ow ner/name",
        "owner/na$me",
        "owner/na;me-secretvalue",
        "owner\\name",
    ];
    for repo in bad {
        let e = GitConfig::new(
            repo.to_string(),
            FAKE_TOKEN.to_string(),
            "https://x.test".into(),
        )
        .unwrap_err();
        assert_eq!(e, MirrorError::Config("KYRBEIS_MIRROR_REPO"), "{repo}");
        for t in texts(e) {
            assert!(!t.contains("secretvalue") && !t.contains(FAKE_TOKEN), "{t}");
        }
        let e2 = GitConfig::from_lookup(lookup(Some(repo), Some(FAKE_TOKEN))).unwrap_err();
        assert_eq!(e2, MirrorError::Config("KYRBEIS_MIRROR_REPO"), "{repo}");
    }
}

#[test]
fn good_repo_forms_are_accepted() {
    for repo in ["a/b", "Owner_1.x/name-2.git", "o/.n"] {
        GitConfig::new(
            repo.to_string(),
            FAKE_TOKEN.to_string(),
            "https://x.test".into(),
        )
        .unwrap_or_else(|_| panic!("{repo}"));
    }
}

#[test]
fn debug_hides_the_token() {
    let s = Secret::new(FAKE_TOKEN.to_string());
    assert_eq!(format!("{s:?}"), "Secret(..)");
    assert_eq!(format!("{s:#?}"), "Secret(..)");

    let c = GitConfig::new(
        "acme/mirror".into(),
        FAKE_TOKEN.to_string(),
        "https://x.test".into(),
    )
    .unwrap();
    for t in [format!("{c:?}"), format!("{c:#?}")] {
        assert!(!t.contains(FAKE_TOKEN), "{t}");
        assert!(t.contains("acme/mirror"), "{t}");
    }
}

#[test]
fn new_keeps_given_api_base() {
    let c = GitConfig::new("a/b".into(), FAKE_TOKEN.into(), "http://127.0.0.1:1".into()).unwrap();
    assert_eq!(c.api_base(), "http://127.0.0.1:1");
}
