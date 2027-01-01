use std::{cell::Cell, collections::BTreeSet, path::PathBuf};

use agent_plugins_m73::m73::*;
use tempfile::TempDir;

pub fn id(raw: &str) -> Id {
    Id {
        issuer: "catalogue.lab".into(),
        id: raw.into(),
    }
}
pub fn oid(value: char) -> String {
    std::iter::repeat_n(value, 40).collect()
}

#[derive(Default)]
pub struct LabOwners {
    pub allowed: Option<(Ingress, Authority)>,
    pub facts: Option<Facts>,
    pub permission: Option<Permission>,
    pub replies: Vec<ProviderOutcome>,
    pub calls: usize,
    pub writes: usize,
    pub mode: Mode,
    pub permission_reads: Cell<usize>,
}

#[derive(Default, PartialEq)]
pub enum Mode {
    #[default]
    Normal,
    LostReply,
    NoEffectBeforeAdmission,
    FenceMovesAfterClaim,
    ProviderRevoked,
}

impl LabOwners {
    pub fn set(&mut self, input: &Ingress, role: Role, actor: Id, facts: Option<Facts>) {
        self.allowed = Some((input.clone(), authority(input.scope.clone(), role, actor)));
        self.facts = facts;
    }
}

impl Owners for LabOwners {
    fn authenticate_ingress(&mut self, original: &Ingress) -> Read<Authority> {
        self.allowed
            .as_ref()
            .filter(|(allowed, _)| allowed == original)
            .map_or(Read::Unavailable, |(_, authority)| {
                Read::Verified(authority.clone())
            })
    }
    fn ingress(&mut self, original: &Ingress) -> Read<VerifiedIngress> {
        match (self.authenticate_ingress(original), &self.facts) {
            (Read::Verified(authority), Some(facts)) => Read::Verified(VerifiedIngress {
                original: original.clone(),
                authority,
                evidence: vec![id("authentic-observation")],
                facts: facts.clone(),
            }),
            _ => Read::Unavailable,
        }
    }
    fn permission(&mut self, request: &EffectRequest) -> Read<Permission> {
        self.permission_reads.set(self.permission_reads.get() + 1);
        if self.mode == Mode::FenceMovesAfterClaim && self.permission_reads.get() > 1 {
            return Read::Conflicting;
        }
        self.permission
            .as_ref()
            .filter(|permission| &permission.request == request)
            .map_or(Read::Unavailable, |permission| {
                Read::Verified(permission.clone())
            })
    }
    fn read_original(&mut self, claim: &DispatchClaim) -> Read<ProviderOutcome> {
        if self.mode == Mode::NoEffectBeforeAdmission {
            return Read::Verified(ProviderOutcome::NoEffect {
                claim: claim.clone(),
                receipt: id("sealed-no-effect"),
            });
        }
        self.replies.iter().find(|result| matches!(result, ProviderOutcome::Committed { claim: original, .. } if original == claim))
            .map_or(Read::Unavailable, |outcome| Read::Verified(outcome.clone()))
    }
    fn dispatch_if_current(&mut self, claim: &DispatchClaim) -> Read<ProviderOutcome> {
        self.calls += 1;
        if self.mode == Mode::NoEffectBeforeAdmission {
            return Read::Unavailable;
        }
        if self.mode == Mode::ProviderRevoked || self.permission.as_ref() != Some(&claim.permission)
        {
            return Read::Conflicting;
        }
        if self.replies.iter().any(|result| {
            matches!(result, ProviderOutcome::Committed { claim: previous, .. }
            if previous.permission.provider_key == claim.permission.provider_key)
        }) {
            return Read::Conflicting;
        }
        self.writes += 1;
        let result = ProviderOutcome::Committed {
            claim: claim.clone(),
            receipt: id("committed-original"),
        };
        self.replies.push(result.clone());
        if self.mode == Mode::LostReply {
            Read::Unavailable
        } else {
            Read::Verified(result)
        }
    }
}

fn authority(scope: Scope, role: Role, actor: Id) -> Authority {
    Authority {
        actor,
        role,
        grant: id("grant"),
        grant_revision: 1,
        policy: id("policy"),
        scope,
    }
}

pub fn permit(request: &EffectRequest) -> Permission {
    Permission {
        reference: id(&format!("permission-{}", request.original.id)),
        authority: authority(request.scope.clone(), Role::Maintainer, id("maintainer")),
        request: request.clone(),
        provider: id("provider"),
        provider_key: id(&format!("lookup-{}", request.original.id)),
        provider_revision: id("provider-cut"),
    }
}

pub fn owner() -> Owner {
    Owner {
        account: id("account"),
        source: id("source"),
    }
}
pub fn claim_id() -> Id {
    id("claim")
}
pub fn entry_id() -> Id {
    id("entry")
}

pub fn catalogue(pin: Option<&Pin>) -> CatalogueCommit {
    CatalogueCommit {
        repository: id("repo"),
        base: pin.map_or_else(|| oid('a'), |pin| pin.base.clone()),
        head: pin.map_or_else(|| oid('b'), |pin| pin.head.clone()),
        commit: oid('c'),
        manifest_tree: pin.map_or_else(|| oid('d'), |pin| pin.manifest_tree.clone()),
        index_tree: pin.map_or_else(|| oid('e'), |pin| pin.index_tree.clone()),
    }
}

pub fn pin(version: &str, marker: char) -> Pin {
    Pin {
        proposal: id(&format!("pr-{version}")),
        author: id("author"),
        catalogue: id("repo"),
        base: oid('a'),
        head: oid(marker),
        source: owner().source,
        source_commit: oid(marker),
        source_tree: oid('c'),
        manifest_tree: oid('d'),
        index_tree: oid('e'),
        release: Release {
            module: "acme/plugin".into(),
            version: version.into(),
            artifacts: BTreeSet::from([Artifact {
                platform: "linux/x86_64".into(),
                digest: format!(
                    "sha256:{}",
                    std::iter::repeat_n(marker, 64).collect::<String>()
                ),
            }]),
        },
    }
}

pub fn history(releases: impl IntoIterator<Item = Release>) -> HistoryCut {
    HistoryCut {
        reference: id("history"),
        catalogue_revision: oid('a'),
        releases: releases
            .into_iter()
            .map(|release| ListedRelease {
                entry: entry_id(),
                release,
            })
            .collect(),
    }
}

pub fn scope(claim: Option<u64>, entry: Option<(u64, Option<u64>)>) -> Scope {
    Scope {
        claim: claim_id(),
        entry: entry.map(|_| entry_id()),
        expected: Revisions {
            claim,
            entry: entry.map(|(rev, _)| rev),
            status: entry.and_then(|(_, status)| status),
        },
    }
}

pub fn ingress(label: &str, scope: Scope, event: Event) -> Ingress {
    Ingress {
        occurrence: id(label),
        request: id(&format!("request-{label}")),
        producer: id("producer"),
        scope,
        occurred_at: "2027-01-01T00:00:00Z".into(),
        event,
    }
}

pub fn opening(label: &str) -> (Ingress, Facts) {
    (
        ingress(
            label,
            scope(None, None),
            Event::E294 {
                name: "acme".into(),
                owner: owner(),
            },
        ),
        Facts::Reservation {
            catalogue_proof: id("authority-catalogue"),
            history: id("authority-history"),
            name: "acme".into(),
            owner: owner(),
        },
    )
}

pub fn claim_proof() -> (Ingress, Facts) {
    (
        ingress(
            "proof",
            scope(Some(1), None),
            Event::E001Proof {
                proof: id("exact-proof"),
            },
        ),
        Facts::Ownership {
            proof: id("exact-proof"),
            original_claim: id("request-reserve"),
            owner: owner(),
            name: "acme".into(),
            proof_commit: oid('c'),
            default_head: oid('d'),
        },
    )
}

pub fn activation(v2: bool) -> (Ingress, Facts) {
    let decision = id("original-activation");
    let mut input = ingress(
        if v2 {
            "activation-v2"
        } else {
            "activation-e001"
        },
        scope(Some(2), None),
        Event::E001Disposition {
            decision: decision.clone(),
            disposition: PublisherAction::ClaimRecorded,
        },
    );
    input.request = id("activation-request");
    if v2 {
        input.event = Event::E295V2 {
            payload: E295Payload {
                occurred_at: input.occurred_at.clone(),
                claim: claim_id(),
                claim_revision: 3,
                request: input.request.clone(),
                evidence: vec![decision.clone()],
                disposition: E295Disposition::Activated {
                    current_owner: owner(),
                },
            },
        };
    }
    (
        input,
        Facts::Publisher {
            decision,
            revision: 3,
            outcome: PublisherOutcome::ClaimRecorded {
                proof: id("exact-proof"),
                current: owner(),
                catalogue: catalogue(None),
            },
        },
    )
}

pub struct Lab {
    pub controller: Controller,
    pub owners: LabOwners,
    path: PathBuf,
    _directory: TempDir,
}

impl Lab {
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }
    pub fn new() -> Self {
        let directory = TempDir::new().unwrap();
        let path = directory.path().join("controller.sqlite3");
        Self {
            controller: Controller::open(&path).unwrap(),
            owners: LabOwners::default(),
            path,
            _directory: directory,
        }
    }
    pub fn reopen(&mut self) {
        self.controller = Controller::open(&self.path).unwrap();
    }
    pub fn observe(
        &mut self,
        input: &Ingress,
        role: Role,
        actor: Id,
        facts: Option<Facts>,
    ) -> Delivery {
        self.owners.set(input, role, actor, facts);
        self.controller.observe(&mut self.owners, input).unwrap()
    }
    pub fn active(&mut self) {
        let (reserve, facts) = opening("reserve");
        applied(
            self.observe(
                &reserve,
                Role::CatalogueController,
                id("controller"),
                Some(facts),
            ),
            Phase::Proposed,
        );
        let (input, facts) = claim_proof();
        applied(
            self.observe(
                &input,
                Role::CatalogueController,
                id("controller"),
                Some(facts),
            ),
            Phase::ClaimPending,
        );
        let (input, facts) = activation(false);
        applied(
            self.observe(&input, Role::Maintainer, id("maintainer"), Some(facts)),
            Phase::Claimed,
        );
    }
    pub fn view(&self) -> PublisherView {
        self.controller.inspect(&claim_id()).unwrap().unwrap()
    }
    pub fn entry(&self) -> EntryView {
        self.view().entries.into_iter().next().unwrap()
    }
    pub fn entry_scope(&self) -> Scope {
        let view = self.view();
        let state = view.entries.first();
        Scope {
            claim: view.claim,
            entry: Some(entry_id()),
            expected: Revisions {
                claim: Some(view.revision),
                entry: state.map(|entry| entry.revision),
                status: state.and_then(|entry| {
                    entry
                        .offering
                        .as_ref()
                        .map(|offering| offering.status_revision)
                }),
            },
        }
    }
    pub fn submit(
        &mut self,
        pin: &Pin,
        label: &str,
        old: Option<ReviewCustody>,
        history: HistoryCut,
    ) -> (Ingress, IntentKey) {
        let input = ingress(label, self.entry_scope(), Event::E296 { pin: pin.clone() });
        let effect = old.as_ref().map_or_else(
            || Effect::RequestReview { pin: pin.clone() },
            |prior| Effect::SupersedeAndRequestReview {
                pin: pin.clone(),
                prior: prior.clone(),
            },
        );
        let intent = EffectRequest {
            original: input.request.clone(),
            scope: input.scope.clone(),
            effect,
        };
        let permission = permit(&intent);
        self.owners.permission = Some(permission.clone());
        let owner = self.view().owner;
        let keys = applied(
            self.observe(
                &input,
                Role::Publisher,
                owner.account.clone(),
                Some(Facts::Submission {
                    pin: pin.clone(),
                    owner,
                    checked_scope: id("verified-candidate"),
                    history,
                    review: old,
                    permission: Box::new(permission),
                }),
            ),
            Phase::Reviewing,
        );
        (input, keys.into_iter().next().unwrap())
    }
    pub fn assessment(
        &mut self,
        input: &Ingress,
        pin: &Pin,
        label: &str,
        outcome: ReviewResult,
        prior: EarlierOffering,
    ) -> (Ingress, Facts) {
        let review = id(&format!("review-{label}"));
        let identity = id(&format!("assessment-{label}"));
        let event = ingress(
            label,
            self.entry_scope(),
            Event::E297 {
                review: review.clone(),
                assessment: identity.clone(),
            },
        );
        let assessment = Assessment {
            identity,
            admission: ReviewAdmission {
                review,
                request: input.request.clone(),
                candidate: pin.proposal.clone(),
                head: pin.head.clone(),
                round: 1,
            },
            pin: pin.clone(),
            reviewer: id("independent-reviewer"),
            required_method: id("method"),
            evidence: id("independent-proof"),
            covered: pin.release.artifacts.clone(),
            outcome,
        };
        (
            event,
            Facts::Reviewed {
                assessment,
                owner: self.view().owner,
                prior,
            },
        )
    }
    pub fn accept(&mut self, input: &Ingress, pin: &Pin, label: &str) -> Id {
        let prior = self.entry().offering.map_or_else(
            || EarlierOffering::Absent {
                history: history([]),
            },
            |offering| EarlierOffering::Present {
                offering: Box::new(offering),
                evidence: id("status-proof"),
            },
        );
        let (approved, facts) = self.assessment(input, pin, label, ReviewResult::Accepted, prior);
        let Facts::Reviewed { assessment, .. } = &facts else {
            unreachable!()
        };
        let identity = assessment.identity.clone();
        applied(
            self.observe(
                &approved,
                Role::IndependentReviewer,
                id("independent-reviewer"),
                Some(facts),
            ),
            Phase::Accepted,
        );
        identity
    }
    pub fn publish(&mut self, pin: &Pin, acceptance: Id, label: &str, history: HistoryCut) {
        let receipt = id(&format!("publication-{label}"));
        let input = ingress(
            label,
            self.entry_scope(),
            Event::E298 {
                acceptance: acceptance.clone(),
                publication: receipt.clone(),
            },
        );
        let owner = self.view().owner;
        applied(
            self.observe(
                &input,
                Role::Maintainer,
                id("maintainer"),
                Some(Facts::Published {
                    receipt,
                    acceptance,
                    owner,
                    commit: catalogue(Some(pin)),
                    history,
                    version_clear: id("current-eligible-version"),
                }),
            ),
            Phase::Listed,
        );
    }
    pub fn listing(&mut self, marker: char) -> Pin {
        let pin = pin("1.0.0", marker);
        let (proposal, _) = self.submit(&pin, "submit-initial", None, history([]));
        let approval = self.accept(&proposal, &pin, "first-review");
        self.publish(&pin, approval, "first-publish", history([]));
        pin
    }
    pub fn status(
        &mut self,
        action: StatusAction,
        label: &str,
        history: HistoryCut,
        phase: Phase,
    ) -> StatusReceipt {
        let offering = self.entry().offering.unwrap();
        let receipt_id = id(label);
        let input = ingress(
            label,
            self.entry_scope(),
            Event::E299 {
                receipt: receipt_id.clone(),
                action,
            },
        );
        let receipt = status_receipt(
            receipt_id,
            input.request.clone(),
            offering.release.clone(),
            offering.status_revision,
            action,
            offering.status_receipt,
        );
        applied(
            self.observe(
                &input,
                Role::Maintainer,
                id("maintainer"),
                Some(Facts::Status {
                    receipt: receipt.clone(),
                    history,
                }),
            ),
            phase,
        );
        receipt
    }
}

pub fn status_receipt(
    identity: Id,
    request: Id,
    release: Release,
    expected: u64,
    action: StatusAction,
    lifted_cause: Option<Id>,
) -> StatusReceipt {
    StatusReceipt {
        identity,
        request,
        target: ListedRelease {
            entry: entry_id(),
            release,
        },
        expected,
        resulting: expected + 1,
        action,
        reason: "original scope".into(),
        lifted_cause,
        current_custody: id("offering-custody"),
        catalogue: catalogue(None),
    }
}

pub fn applied(result: Delivery, phase: Phase) -> Vec<IntentKey> {
    let Decision::Applied {
        transitions,
        intents,
        ..
    } = result.result
    else {
        panic!("expected {phase:?}: {result:?}")
    };
    assert_eq!(transitions.last().unwrap().to, phase, "{transitions:?}");
    intents
}

pub fn check_held(result: Delivery, reason: Reason) {
    assert_eq!(result.result, Decision::Held { reason });
}
pub fn check_refused(result: Delivery, reason: Reason) {
    assert_eq!(result.result, Decision::Refused { reason });
}
