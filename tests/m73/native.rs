use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use agent_plugins_m73::m73::{
    Decision, Effect, EffectRequest, Event, Facts, Id, Ingress, IntentKey, Owners, Phase, Pin,
    PublisherOutcome, Read, Reason, Role, Scope,
    trusted::{HeldOwners, TrustedCatalogue},
};
use ix_trace_rs::trace;
use serde_json::json;

use crate::lab::{
    Lab, LabOwners, activation, applied, claim_proof, entry_id, history, id, ingress, oid, opening,
    owner, permit, pin, scope,
};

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

fn digest(value: char) -> String {
    format!(
        "sha256:{}",
        std::iter::repeat_n(value, 64).collect::<String>()
    )
}

struct NativeFixture {
    directory: tempfile::TempDir,
    ix: PathBuf,
    identity: String,
    before_claim: String,
    main: String,
}

impl NativeFixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let ix = PathBuf::from(
            std::env::var_os("M73_TEST_CANONICAL_IX")
                .expect("provide the pinned clean ix binary in M73_TEST_CANONICAL_IX"),
        );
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
        let repo = directory.path();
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
        std::fs::create_dir(repo.join("scripts")).unwrap();
        let checker = git(
            &identity_repo,
            &[
                "cat-file",
                "blob",
                "refs/remotes/origin/main:scripts/review_modules.py",
            ],
            None,
        );
        std::fs::write(repo.join("scripts/review_modules.py"), checker).unwrap();
        let mut fixture = Self {
            directory,
            ix,
            identity,
            before_claim: String::new(),
            main: String::new(),
        };
        std::fs::write(
            fixture.repo().join("catalog.json"),
            r#"{"name":"agent-ix","plugins":[]}"#,
        )
        .unwrap();
        std::fs::write(
            fixture.repo().join("ix-index.json"),
            r#"{"schema_version":1,"publisher":"agent-ix","entries":[]}"#,
        )
        .unwrap();
        fixture.before_claim = fixture.snapshot(None);
        fixture.write("1.0.0", '1', false, false);
        let first = fixture.snapshot(Some(&fixture.before_claim));
        fixture.write("2.0.0", '2', false, true);
        fixture.main = fixture.snapshot(Some(&first));
        git(
            fixture.repo(),
            &["update-ref", "refs/remotes/origin/main", &fixture.main],
            None,
        );
        fixture
    }
    fn repo(&self) -> &Path {
        self.directory.path()
    }
    fn write(&self, version: &str, marker: char, left: bool, withdrawal: bool) {
        let repo = self.repo();
        let location = "https://github.com/acme/ix-modules";
        let publisher = json!({ "name":"acme", "repository":location });
        let release = |version: &str, marker, command: &str, location: &str| {
            json!({ "version":version,
            "release": { "artifacts":[{ "platform":"linux/x86_64", "digest":digest(marker), "location":location }],
                "dependencies":[], "contributions":[{ "key":{ "kind":"command", "name":command }, "members":[] }] } })
        };
        let mut external = release(version, marker, "plugin", "plugin-linux.tar");
        external["review"] = json!({ "reviewer":"fixture-maintainer", "date":"2027-01-01" });
        let withdrawal = if withdrawal {
            json!([{ "module":"acme/plugin", "version":"1.0.0", "digests":[digest('1')], "status":"blocked", "reason":"qualified original historical release", "revision":1 }])
        } else {
            json!([])
        };
        let source = json!({ "name":"agent-ix", "plugins":[], "publishers":[publisher], "withdrawals":withdrawal,
            "modules":[
                { "group":"Fixture", "description":"Outside module", "ix":{ "module":"plugin", "publisher":"acme", "published":external } },
                { "group":"Fixture", "description":"Independent module", "repo":"agent-ix/unrelated", "ix":{ "module":"unrelated", "published":release("1.0.0", '4', "unrelated", "unrelated-linux.tar") } }
            ] });
        std::fs::write(repo.join("catalog.json"), source.to_string()).unwrap();
        let generated = Command::new(&self.ix)
            .current_dir(repo)
            .env_clear()
            .env("HOME", repo)
            .env("PATH", "/usr/bin:/bin")
            .env("IX_OFFICIAL_CATALOG", "off")
            .env("IX_UPDATE_CHECK", "false")
            .args([
                "marketplace",
                "index",
                "catalog.json",
                "--from-source-list",
                "--output-dir",
                ".",
            ])
            .output()
            .unwrap();
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );
        let state = if left { "left" } else { "active" };
        std::fs::write(repo.join("publishers/acme.md"), format!("# acme\n\n| Field | Value |\n|---|---|\n| GitHub account | acme |\n| Account ID | 1234567 |\n| Repository | {location} |\n| Claim | https://github.com/agent-ix/agent-plugins/pull/42 |\n| Proof | {location}/blob/{}/ix-publisher.txt |\n| Accepted | 2027-01-01 by catalogue-maintainer |\n| State | {state} |\n", oid('a'))).unwrap();
    }
    fn snapshot_object(&self, previous: Option<&str>) -> String {
        let repo = self.repo();
        let mut stage = vec![
            "add",
            "catalog.json",
            "ix-index.json",
            "scripts/review_modules.py",
        ];
        if repo.join("publishers/acme.md").exists() {
            stage.push("publishers/acme.md");
        }
        git(repo, &stage, None);
        let tree = git(repo, &["write-tree"], None);
        let parent = previous.map_or(String::new(), |oid| format!("parent {oid}\n"));
        format!(
            "tree {tree}\n{parent}{}\n\nM73 catalogue fixture\n",
            self.identity
        )
    }
    fn snapshot(&self, previous: Option<&str>) -> String {
        let object = self.snapshot_object(previous);
        git(
            self.repo(),
            &["hash-object", "-w", "-t", "commit", "--stdin"],
            Some(&object),
        )
    }
    fn pin(&self, head: String) -> Pin {
        let mut pin = pin("3.0.0", '3');
        pin.base = self.main.clone();
        pin.manifest_tree = git(
            self.repo(),
            &["rev-parse", &format!("{head}:catalog.json")],
            None,
        );
        pin.index_tree = git(
            self.repo(),
            &["rev-parse", &format!("{head}:ix-index.json")],
            None,
        );
        pin.head = head;
        pin
    }
    fn catalogue(&self) -> TrustedCatalogue {
        let mut catalogue = TrustedCatalogue::open(self.repo()).unwrap();
        catalogue.configure_index_tool(&self.ix).unwrap();
        catalogue
    }
}

#[test]
#[ignore = "requires the clean archive-checker ix executable and an isolated local Git fixture"]
#[trace("FR-1627-AC-2", "FR-1627-AC-3", "FR-1627-AC-4")]
fn native_history_and_exact_candidate_join_independent_owners_at_the_application() {
    let fixture = NativeFixture::new();
    let catalogue = fixture.catalogue();
    let joined = catalogue.history("acme").unwrap();
    assert_eq!(joined.main, fixture.main);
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
    let mut held = catalogue.with_owners(HeldOwners);
    assert_eq!(held.current_ingress(&duplicate), Read::Conflicting);
    fixture.write("3.0.0", '3', false, true);
    let promised = fixture.snapshot_object(Some(&fixture.main));
    let mut pin = pin("3.0.0", '3');
    pin.base = fixture.main.clone();
    pin.head = git(
        fixture.repo(),
        &["hash-object", "-t", "commit", "--stdin"],
        Some(&promised),
    );
    pin.manifest_tree = git(fixture.repo(), &["rev-parse", ":catalog.json"], None);
    pin.index_tree = git(fixture.repo(), &["rev-parse", ":ix-index.json"], None);

    let mut lab = Lab::new();
    let mut claimed = owner();
    claimed.account = Id {
        issuer: "github.com".into(),
        id: "1234567".into(),
    };
    let (mut reserve, mut facts) = opening("reserve");
    reserve.event = Event::E294 {
        name: "acme".into(),
        owner: claimed.clone(),
    };
    if let Facts::Reservation { owner, .. } = &mut facts {
        *owner = claimed.clone();
    }
    applied(
        lab.observe(
            &reserve,
            Role::Publisher,
            claimed.account.clone(),
            Some(facts),
        ),
        Phase::Proposed,
    );
    let (proof, mut facts) = claim_proof();
    if let Facts::Ownership { owner, .. } = &mut facts {
        *owner = claimed.clone();
    }
    applied(
        lab.observe(
            &proof,
            Role::CatalogueController,
            id("controller"),
            Some(facts),
        ),
        Phase::ClaimPending,
    );
    let (activation, mut facts) = activation(false);
    if let Facts::Publisher {
        outcome: PublisherOutcome::ClaimRecorded { current, .. },
        ..
    } = &mut facts
    {
        *current = claimed.clone();
    }
    applied(
        lab.observe(&activation, Role::Maintainer, id("maintainer"), Some(facts)),
        Phase::Claimed,
    );

    let proposal = ingress(
        "native-candidate",
        lab.entry_scope(),
        Event::E296 { pin: pin.clone() },
    );
    let operation = EffectRequest {
        original: proposal.request.clone(),
        scope: proposal.scope.clone(),
        effect: Effect::RequestReview { pin: pin.clone() },
    };
    assert_eq!(held.authenticate_ingress(&proposal), Read::Unavailable);
    assert_eq!(held.permission(&operation), Read::Unavailable);
    let permission = permit(&operation);
    let review_intent = IntentKey {
        original: proposal.request.clone(),
        permission: permission.reference.clone(),
    };
    let mut independent = LabOwners {
        permission: Some(permission.clone()),
        ..LabOwners::default()
    };
    independent.set(
        &proposal,
        Role::Publisher,
        claimed.account.clone(),
        Some(Facts::Submission {
            pin: pin.clone(),
            owner: claimed,
            checked_scope: id("independent-adapter-does-not-own-local-proof"),
            history: history([]),
            review: None,
            permission: Box::new(permission),
            supersession: None,
        }),
    );
    let mut joined = fixture.catalogue().with_owners(independent);
    let pending = lab.controller.observe(&mut joined, &proposal).unwrap();
    assert!(!pending.replay);
    assert_eq!(
        pending.result,
        Decision::Held {
            reason: Reason::EvidenceUnavailable
        }
    );
    assert!(lab.view().entries.is_empty());
    assert_eq!(
        lab.controller
            .drive(&mut joined, &review_intent)
            .unwrap()
            .result,
        Decision::Held {
            reason: Reason::PermissionUnavailable
        }
    );
    lab.reopen();
    assert_eq!(
        git(
            fixture.repo(),
            &["hash-object", "-w", "-t", "commit", "--stdin"],
            Some(&promised)
        ),
        pin.head
    );
    assert_eq!(
        git(
            fixture.repo(),
            &["rev-parse", "refs/remotes/origin/main"],
            None
        ),
        pin.base
    );
    let checked = joined.catalogue().candidate(&pin).unwrap();
    assert_eq!(checked.head, pin.head);
    assert_eq!(checked.release, pin.release);
    assert!(matches!(
        joined.authenticate_ingress(&proposal),
        Read::Verified(_)
    ));
    assert_eq!(joined.current_ingress(&proposal), Read::Verified(()));
    let Read::Verified(readback) = joined.ingress(&proposal) else {
        panic!("native and independent evidence did not join");
    };
    let Facts::Submission {
        checked_scope,
        history,
        ..
    } = readback.facts
    else {
        panic!("unexpected owner record")
    };
    assert_eq!(history.catalogue_revision, pin.base);
    assert_eq!(
        history
            .releases
            .iter()
            .map(|item| item.release.version.as_str())
            .collect::<Vec<_>>(),
        ["1.0.0", "2.0.0"]
    );
    assert!(history.releases.iter().all(|item| item.entry == entry_id()));
    let accepted = lab.controller.observe(&mut joined, &proposal).unwrap();
    assert!(
        matches!(&accepted.result, Decision::Applied { evidence, intents, .. } if evidence.contains(&checked_scope) && evidence.contains(&history.reference) && intents.len() == 1)
    );
    applied(accepted.clone(), Phase::Reviewing);
    let before = lab.entry();
    assert_eq!(before.candidate, Some(pin));

    fixture.write("2.0.0", '2', true, true);
    let left = fixture.snapshot(Some(&fixture.main));
    git(
        fixture.repo(),
        &["update-ref", "refs/remotes/origin/main", &left],
        None,
    );
    let left = TrustedCatalogue::open(fixture.repo())
        .unwrap()
        .history("acme")
        .unwrap();
    assert_eq!(left.publisher.unwrap().state, "left");
    assert_eq!(left.previously_listed.len(), 2);

    lab.reopen();
    let read = |input: &Ingress| {
        let mut owner = LabOwners::default();
        owner.set(
            input,
            Role::Publisher,
            Id {
                issuer: "github.com".into(),
                id: "1234567".into(),
            },
            None,
        );
        fixture.catalogue().with_owners(owner)
    };
    let replay = lab
        .controller
        .observe(&mut read(&proposal), &proposal)
        .unwrap();
    assert!(replay.replay);
    assert_eq!(replay.result, accepted.result);

    let mut altered = proposal.clone();
    altered.occurred_at = "2027-01-02T00:00:00Z".into();
    let conflict = lab
        .controller
        .observe(&mut read(&altered), &altered)
        .unwrap();
    assert_eq!(
        conflict.result,
        Decision::Refused {
            reason: Reason::IdentityConflict
        }
    );

    let mut stale = proposal;
    stale.occurrence = id("fresh-stale-candidate");
    stale.request = id("fresh-stale-request");
    stale.scope = lab.entry_scope();
    let refused = lab.controller.observe(&mut read(&stale), &stale).unwrap();
    assert_eq!(
        refused.result,
        Decision::Refused {
            reason: Reason::WrongScope
        }
    );
    assert_eq!(lab.entry(), before);
}

#[test]
#[ignore = "requires the clean archive-checker ix executable and an isolated local Git fixture"]
#[trace("FR-1627-AC-2", "FR-1627-AC-3")]
fn canonical_index_rejects_unrelated_package_location_or_source_changes_before_owner_read() {
    let fixture = NativeFixture::new();
    fixture.write("3.0.0", '3', false, true);
    let canonical = std::fs::read_to_string(fixture.repo().join("ix-index.json")).unwrap();
    let catalogue = fixture.catalogue();
    let unchanged = fixture.pin(fixture.snapshot(Some(&fixture.main)));
    assert_eq!(
        catalogue.candidate(&unchanged).unwrap().head,
        unchanged.head
    );
    for (before, after) in [
        ("unrelated-linux.tar", "tampered-linux.tar"),
        ("agent-ix/unrelated", "agent-ix/not-the-original"),
    ] {
        assert_eq!(canonical.matches(before).count(), 1);
        std::fs::write(
            fixture.repo().join("ix-index.json"),
            canonical.replacen(before, after, 1),
        )
        .unwrap();
        let pin = fixture.pin(fixture.snapshot(Some(&fixture.main)));
        let error = catalogue.candidate(&pin).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("candidate index differs from canonical catalogue projection"),
            "{error}"
        );
        let proposal = ingress(
            "unrelated-index-tamper",
            Scope {
                entry: Some(entry_id()),
                ..scope(Some(3), None)
            },
            Event::E296 { pin },
        );
        let mut owners = fixture.catalogue().with_owners(HeldOwners);
        assert_eq!(owners.current_ingress(&proposal), Read::Conflicting);
    }
}

#[test]
#[ignore = "requires the clean archive-checker ix executable and an isolated local Git fixture"]
#[trace("FR-1627-AC-2")]
fn authenticated_reservation_replays_after_its_publisher_appears_on_main() {
    let fixture = NativeFixture::new();
    git(
        fixture.repo(),
        &[
            "update-ref",
            "refs/remotes/origin/main",
            &fixture.before_claim,
        ],
        None,
    );
    let mut lab = Lab::new();
    let account = Id {
        issuer: "github.com".into(),
        id: "1234567".into(),
    };
    let (mut reservation, mut facts) = opening("reserve");
    if let Event::E294 { owner, .. } = &mut reservation.event {
        owner.account = account.clone();
    }
    if let Facts::Reservation { owner, .. } = &mut facts {
        owner.account = account.clone();
    }
    let mut independent = LabOwners::default();
    independent.set(&reservation, Role::Publisher, account.clone(), Some(facts));
    let mut catalogue = fixture.catalogue().with_owners(independent);
    let recorded = lab
        .controller
        .observe(&mut catalogue, &reservation)
        .unwrap();
    assert!(applied(recorded.clone(), Phase::Proposed).is_empty());
    let revision = lab.view().revision;

    git(
        fixture.repo(),
        &["update-ref", "refs/remotes/origin/main", &fixture.main],
        None,
    );
    lab.reopen();
    let refreshed = |input: &Ingress| {
        let mut independent = LabOwners::default();
        independent.set(input, Role::Publisher, account.clone(), None);
        fixture.catalogue().with_owners(independent)
    };
    let replay = lab
        .controller
        .observe(&mut refreshed(&reservation), &reservation)
        .unwrap();
    assert!(replay.replay);
    assert_eq!(recorded.result, replay.result);

    let mut fresh = reservation;
    fresh.occurrence = id("fresh-reservation");
    fresh.request = id("fresh-request");
    fresh.scope.claim = id("fresh-claim");
    let refused = lab
        .controller
        .observe(&mut refreshed(&fresh), &fresh)
        .unwrap();
    assert_eq!(
        refused.result,
        Decision::Refused {
            reason: Reason::WrongScope
        }
    );
    assert!(
        lab.controller
            .inspect(&fresh.scope.claim)
            .unwrap()
            .is_none()
    );
    assert_eq!(lab.view().revision, revision);
}
