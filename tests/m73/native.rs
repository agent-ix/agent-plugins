use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use agent_plugins_m73::m73::{
    EffectRequest, Event, Ingress, Owners, Read, Scope, trusted::TrustedCatalogue,
};
use ix_trace_rs::trace;
use serde_json::json;

use crate::lab::{id, ingress, oid, owner, pin};

fn git(repository: &Path, args: &[&str], input: Option<&str>) -> String {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(args)
        .stdout(Stdio::piped())
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .spawn()
        .unwrap();
    if let Some(text) = input {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{args:?}: {}", result.status);
    String::from_utf8(result.stdout).unwrap().trim().to_owned()
}

fn write_fixture(repository: &Path, version: &str, digest: &str, left: bool, withdrawal: bool) {
    let location = "https://github.com/acme/ix-modules";
    let publisher = json!({ "name":"acme", "repository":location });
    let artifacts = json!([{ "platform":"linux/x86_64", "digest":digest }]);
    let release = json!({ "version":version, "release":{"artifacts":artifacts} });
    let withdrawal = if withdrawal {
        json!([{ "module":"acme/plugin", "version":"1.0.0", "digests":[format!("sha256:{}", oid('1') + &"1".repeat(24))],
            "status":"blocked", "reason":"qualified original historical release", "revision":1 }])
    } else {
        json!([])
    };
    let source = json!({ "name":"agent-ix", "plugins":[], "publishers":[publisher], "withdrawals":withdrawal,
        "modules":[{ "ix":{ "module":"plugin", "publisher":"acme", "published":release } }] });
    let index = json!({ "schema_version":1, "publisher":"agent-ix", "publishers":[publisher], "withdrawals":withdrawal,
        "entries":[{ "name":"plugin", "publisher":"acme", "version":version, "release":{"artifacts":artifacts} }] });
    std::fs::write(repository.join("catalog.json"), source.to_string()).unwrap();
    std::fs::write(repository.join("ix-index.json"), index.to_string()).unwrap();
    let state = if left { "left" } else { "active" };
    std::fs::write(repository.join("publishers/acme.md"), format!("# acme\n\n| Field | Value |\n|---|---|\n| GitHub account | acme |\n| Account ID | 1234567 |\n| Repository | {location} |\n| Claim | https://github.com/agent-ix/agent-plugins/pull/42 |\n| Proof | {location}/blob/{}/ix-publisher.txt |\n| Accepted | 2027-01-01 by catalogue-maintainer |\n| State | {state} |\n", oid('a'))).unwrap();
}

fn snapshot(repository: &Path, identity: &str, previous: Option<&str>) -> String {
    git(
        repository,
        &["add", "catalog.json", "ix-index.json", "publishers/acme.md"],
        None,
    );
    let tree = git(repository, &["write-tree"], None);
    let parent = previous.map_or(String::new(), |oid| format!("parent {oid}\n"));
    let object = format!("tree {tree}\n{parent}{identity}\n\nM73 catalogue fixture\n");
    git(
        repository,
        &["hash-object", "-w", "-t", "commit", "--stdin"],
        Some(&object),
    )
}

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-3", "FR-1627-AC-4")]
fn native_git_history_supplies_retained_claim_and_historical_status_and_checks_candidate_scope() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    // Reuse the local trusted checkout's existing Git identity headers for inert test objects.
    let identity_repo = std::env::var_os("M73_TEST_TRUSTED_CHECKOUT")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from);
    let upstream = git(
        &identity_repo,
        &["cat-file", "commit", "refs/remotes/origin/main"],
        None,
    );
    let identity = upstream
        .lines()
        .filter(|line| line.starts_with("author ") || line.starts_with("committer "))
        .take(2)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(identity.lines().count(), 2);
    git(repo, &["init", "-q"], None);
    git(
        repo,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/agent-ix/agent-plugins.git",
        ],
        None,
    );
    std::fs::create_dir(repo.join("publishers")).unwrap();
    let digest = |value| {
        format!(
            "sha256:{}",
            std::iter::repeat_n(value, 64).collect::<String>()
        )
    };
    write_fixture(repo, "1.0.0", &digest('1'), false, false);
    let first = snapshot(repo, &identity, None);
    write_fixture(repo, "2.0.0", &digest('2'), false, true);
    let second = snapshot(repo, &identity, Some(&first));
    git(
        repo,
        &["update-ref", "refs/remotes/origin/main", &second],
        None,
    );
    let mut owners = TrustedCatalogue::open(repo).unwrap();
    let joined = owners.history("acme").unwrap();
    assert_eq!(joined.main, second);
    assert_eq!(joined.publisher.as_ref().unwrap().account_id, "1234567");
    assert_eq!(
        joined
            .current
            .iter()
            .map(|item| item.version.as_str())
            .collect::<Vec<_>>(),
        ["2.0.0"]
    );
    assert_eq!(joined.previously_listed.len(), 2);
    assert_eq!(joined.withdrawals[0].status, "blocked");
    assert!(joined.withdrawals[0].digests.contains(&digest('1')));
    let duplicate = ingress(
        "duplicate",
        Scope {
            claim: id("acme"),
            entry: None,
            expected: Default::default(),
        },
        Event::E294 {
            name: "acme".into(),
            owner: owner(),
        },
    );
    assert_eq!(owners.authenticate_ingress(&duplicate), Read::Conflicting);

    write_fixture(repo, "3.0.0", &digest('3'), false, true);
    let candidate = snapshot(repo, &identity, Some(&second));
    let mut pin = pin("3.0.0", '3');
    pin.base = second;
    pin.head = candidate.clone();
    pin.manifest_tree = git(
        repo,
        &["rev-parse", &format!("{candidate}:catalog.json")],
        None,
    );
    pin.index_tree = git(
        repo,
        &["rev-parse", &format!("{candidate}:ix-index.json")],
        None,
    );
    let checked = owners.candidate(&pin).unwrap();
    assert_eq!(checked.head, candidate);
    assert_eq!(checked.release, pin.release);
    let ingress: Ingress = ingress(
        "candidate",
        duplicate.scope.clone(),
        Event::E296 { pin: pin.clone() },
    );
    assert_eq!(owners.authenticate_ingress(&ingress), Read::Unavailable);
    let operation = EffectRequest {
        original: ingress.request,
        scope: ingress.scope,
        effect: agent_plugins_m73::m73::Effect::RequestReview { pin: pin.clone() },
    };
    assert_eq!(owners.permission(&operation), Read::Unavailable);
    pin.index_tree = oid('f');
    assert!(owners.candidate(&pin).is_err());

    write_fixture(repo, "2.0.0", &digest('2'), true, true);
    let left = snapshot(repo, &identity, Some(&owners.baseline().main));
    git(
        repo,
        &["update-ref", "refs/remotes/origin/main", &left],
        None,
    );
    let left = TrustedCatalogue::open(repo)
        .unwrap()
        .history("acme")
        .unwrap();
    assert_eq!(left.publisher.unwrap().state, "left");
    assert_eq!(left.previously_listed.len(), 2);
}
