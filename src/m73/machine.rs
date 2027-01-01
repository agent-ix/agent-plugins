use std::collections::BTreeSet;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::types::*;

include!(concat!(env!("OUT_DIR"), "/m73_rows.rs"));

pub(crate) struct Row {
    from: Phase,
    to: Phase,
    id: &'static str,
    rule: Rule,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Claim {
    pub id: Id,
    pub revision: u64,
    pub phase: Phase,
    pub name: String,
    pub original: Owner,
    pub owner: Owner,
    pub reservation: Id,
    pub proof: Option<Id>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Candidate {
    pub pin: Pin,
    pub request: Id,
    pub claim_revision: u64,
    pub admission: Option<ReviewAdmission>,
    pub acceptance: Option<Assessment>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Entry {
    pub id: Id,
    pub claim: Id,
    pub revision: u64,
    pub phase: Phase,
    pub candidate: Option<Candidate>,
    pub offering: Option<Offering>,
    pub previous_candidates: Vec<Candidate>,
    pub previous_offerings: Vec<Offering>,
}

impl Entry {
    fn target(&self, release: &Release) -> Option<&Offering> {
        self.offering
            .iter()
            .chain(self.previous_offerings.iter().rev())
            .find(|item| &item.release == release)
    }

    fn target_mut(&mut self, release: &Release) -> Option<&mut Offering> {
        self.offering
            .iter_mut()
            .chain(self.previous_offerings.iter_mut().rev())
            .find(|item| &item.release == release)
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub(crate) struct Catalogue {
    pub claims: Vec<Claim>,
    pub entries: Vec<Entry>,
    pub statuses: Vec<StatusReceipt>,
}

/// Failures returned before any projection reads as applied.
pub(crate) struct Rejection {
    pub reason: Reason,
    pub pending: bool,
}

type Result<T> = std::result::Result<T, Rejection>;

pub(crate) fn refuse(reason: Reason) -> Rejection {
    Rejection {
        reason,
        pending: false,
    }
}
pub(crate) fn hold(reason: Reason) -> Rejection {
    Rejection {
        reason,
        pending: true,
    }
}

fn require(test: bool, reason: Reason) -> Result<()> {
    if test { Ok(()) } else { Err(refuse(reason)) }
}

fn advance(revision: u64) -> Result<u64> {
    revision
        .checked_add(1)
        .ok_or_else(|| hold(Reason::ConflictingEvidence))
}

fn take(
    subject: &Id,
    phase: &mut Phase,
    rule: Rule,
    transitions: &mut Vec<Transition>,
) -> Result<()> {
    let row = ROWS
        .iter()
        .find(|row| row.from == *phase && row.rule == rule)
        .ok_or_else(|| {
            refuse(if matches!(phase, Phase::Withdrawn | Phase::Left) {
                Reason::Terminal
            } else {
                Reason::WrongPhase
            })
        })?;
    transitions.push(Transition {
        row: row.id.into(),
        subject: subject.clone(),
        from: row.from,
        to: row.to,
    });
    *phase = row.to;
    Ok(())
}

fn oid(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

impl Pin {
    pub(crate) fn valid(&self) -> bool {
        [
            self.base.as_str(),
            &self.head,
            &self.source_commit,
            &self.source_tree,
            &self.manifest_tree,
            &self.index_tree,
        ]
        .into_iter()
        .all(oid)
            && [&self.proposal, &self.author, &self.catalogue, &self.source]
                .into_iter()
                .all(Id::valid)
            && self.release.valid()
    }
}

impl Release {
    fn valid(&self) -> bool {
        let mut platforms = BTreeSet::new();
        self.module
            .split_once('/')
            .is_some_and(|(namespace, name)| !namespace.is_empty() && !name.is_empty())
            && !self.version.is_empty()
            && !self.artifacts.is_empty()
            && self.artifacts.iter().all(|artifact| {
                !artifact.platform.is_empty()
                    && !artifact.digest.is_empty()
                    && platforms.insert(&artifact.platform)
            })
    }
}

impl CatalogueCommit {
    pub(crate) fn valid(&self) -> bool {
        self.repository.valid()
            && [
                &self.base,
                &self.head,
                &self.commit,
                &self.manifest_tree,
                &self.index_tree,
            ]
            .into_iter()
            .all(|value| oid(value))
    }

    fn matches(&self, pin: &Pin) -> bool {
        self.valid()
            && self.repository == pin.catalogue
            && self.base == pin.base
            && self.head == pin.head
            && self.manifest_tree == pin.manifest_tree
            && self.index_tree == pin.index_tree
    }
}

impl Catalogue {
    pub(crate) fn claim(&self, id: &Id) -> Option<&Claim> {
        self.claims.iter().find(|claim| &claim.id == id)
    }

    pub(crate) fn entry(&self, id: &Id) -> Option<&Entry> {
        self.entries.iter().find(|entry| &entry.id == id)
    }

    pub(crate) fn revisions(&self, scope: &Scope) -> Result<Revisions> {
        let claim = self.claim(&scope.claim);
        let entry = scope.entry.as_ref().and_then(|id| self.entry(id));
        require(
            entry.is_none_or(|entry| entry.claim == scope.claim),
            Reason::WrongScope,
        )?;
        Ok(Revisions {
            claim: claim.map(|item| item.revision),
            entry: entry.map(|item| item.revision),
            status: entry.and_then(|item| {
                item.offering
                    .as_ref()
                    .map(|offering| offering.status_revision)
            }),
        })
    }

    pub(crate) fn check_scope(&self, scope: &Scope) -> Result<()> {
        require(
            self.revisions(scope)? == scope.expected,
            Reason::StaleRevision,
        )
    }

    fn listed_history(&self, claim: &Id, entry: Option<&Id>) -> BTreeSet<ListedRelease> {
        self.entries
            .iter()
            .filter(|item| &item.claim == claim && entry.is_none_or(|id| id == &item.id))
            .flat_map(|item| {
                item.previous_offerings
                    .iter()
                    .chain(&item.offering)
                    .map(|offering| ListedRelease {
                        entry: item.id.clone(),
                        release: offering.release.clone(),
                    })
            })
            .collect()
    }

    fn verify_history(&self, claim: &Id, entry: Option<&Id>, history: &HistoryCut) -> Result<()> {
        if !history.reference.valid()
            || !oid(&history.catalogue_revision)
            || !self
                .listed_history(claim, entry)
                .is_subset(&history.releases)
        {
            return Err(hold(Reason::IncompleteHistory));
        }
        require(
            history.releases.iter().all(|item| {
                item.entry.valid()
                    && item.release.valid()
                    && entry.is_none_or(|id| id == &item.entry)
                    && self
                        .entry(&item.entry)
                        .is_none_or(|known| &known.claim == claim)
            }),
            Reason::WrongScope,
        )
    }

    fn entry_mut(&mut self, id: &Id) -> Result<&mut Entry> {
        self.entries
            .iter_mut()
            .find(|item| &item.id == id)
            .ok_or_else(|| refuse(Reason::WrongScope))
    }

    fn claim_mut(&mut self, id: &Id) -> Result<&mut Claim> {
        self.claims
            .iter_mut()
            .find(|item| &item.id == id)
            .ok_or_else(|| refuse(Reason::WrongScope))
    }
}

pub(crate) fn role(event: &Event) -> Role {
    match event {
        Event::E294 { .. } | Event::E296 { .. } => Role::Publisher,
        Event::E001Proof { .. } => Role::CatalogueController,
        Event::E001Disposition { .. }
        | Event::E295V1 { .. }
        | Event::E295V2 { .. }
        | Event::E298 { .. }
        | Event::E299 { .. } => Role::Maintainer,
        Event::E297 { .. } => Role::IndependentReviewer,
    }
}

pub(crate) fn authenticate(input: &Ingress, proof: &VerifiedIngress) -> Result<()> {
    require(
        input == &proof.original
            && input.occurrence.valid()
            && input.occurrence.issuer == input.producer.issuer
            && input.request.valid()
            && input.producer.valid()
            && input.scope.claim.valid()
            && input.scope.entry.as_ref().is_none_or(Id::valid)
            && !input.occurred_at.is_empty(),
        Reason::InvalidInput,
    )?;
    require(
        proof.authority.role == role(&input.event)
            && proof.authority.scope == input.scope
            && proof.authority.actor.valid()
            && proof.authority.grant.valid()
            && proof.authority.grant_revision > 0
            && proof.authority.policy.valid()
            && !proof.evidence.is_empty()
            && proof.evidence.iter().all(Id::valid),
        Reason::WrongScope,
    )
}

pub(crate) fn publisher_wire(
    input: &Ingress,
    decision: &Id,
    revision: u64,
    outcome: &PublisherOutcome,
) -> Result<Rule> {
    let action = outcome.action();
    match (&input.event, outcome) {
        (
            Event::E001Disposition {
                decision: stated,
                disposition,
            },
            _,
        ) if stated == decision && *disposition == action => Ok(match action {
            PublisherAction::ClaimRecorded => Rule::ClaimRecorded,
            PublisherAction::ClaimRefused => Rule::ClaimRefused,
            PublisherAction::Removed => Rule::PublisherRemove,
            PublisherAction::SourceMoved => return Err(refuse(Reason::UnsupportedWire)),
        }),
        (
            Event::E295V1 {
                previous_owner,
                current_owner,
            },
            PublisherOutcome::SourceMoved {
                previous, current, ..
            },
        ) if previous_owner == previous && current_owner == current => Ok(Rule::PublisherMove),
        (Event::E295V2 { payload }, _)
            if payload.claim == input.scope.claim
                && payload.occurred_at == input.occurred_at
                && payload.claim_revision == revision
                && payload.request == input.request
                && !payload.evidence.is_empty()
                && payload.evidence.iter().all(Id::valid)
                && payload.evidence.contains(decision) =>
        {
            match (&payload.disposition, outcome) {
                (
                    E295Disposition::Activated { current_owner },
                    PublisherOutcome::ClaimRecorded { current, .. },
                ) if current_owner == current => Ok(Rule::ClaimRecordedV2),
                (
                    E295Disposition::Changed {
                        previous_owner,
                        current_owner,
                    },
                    PublisherOutcome::SourceMoved {
                        previous, current, ..
                    },
                ) if previous_owner == previous && current_owner == current => {
                    Ok(Rule::PublisherMove)
                }
                (
                    E295Disposition::Removed { previous_owner },
                    PublisherOutcome::VoluntaryDeparture { previous, .. }
                    | PublisherOutcome::InvoluntaryDeparture { previous, .. },
                ) if previous_owner == previous => Ok(Rule::PublisherRemoveV2),
                _ => Err(refuse(Reason::UnsupportedWire)),
            }
        }
        _ => Err(refuse(Reason::UnsupportedWire)),
    }
}

fn name_valid(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && name.replace('-', "") != "agentix"
}

fn candidate(entry: &Entry) -> Result<&Candidate> {
    entry
        .candidate
        .as_ref()
        .ok_or_else(|| refuse(Reason::WrongPhase))
}

fn retire(entry: &mut Entry) {
    if let Some(candidate) = entry.candidate.take() {
        entry.previous_candidates.push(candidate);
    }
}

fn check_review_custody(custody: &ReviewCustody, item: &Candidate) -> Result<()> {
    let (candidate, request, head, original) = match custody {
        ReviewCustody::NoReview {
            original,
            candidate,
            request,
            head,
        } => {
            require(
                item.admission.is_none() && item.acceptance.is_none(),
                Reason::InvalidReview,
            )?;
            (candidate, request, head, original)
        }
        ReviewCustody::Settled {
            original,
            review,
            round,
            candidate,
            request,
            head,
            findings,
            posting,
        }
        | ReviewCustody::Transferred {
            original,
            review,
            round,
            candidate,
            request,
            head,
            findings,
            posting,
        } => {
            require(
                *round > 0 && review.valid() && posting.valid() && findings.iter().all(Id::valid),
                Reason::InvalidReview,
            )?;
            require(
                item.admission.as_ref().is_some_and(|admission| {
                    admission.review == *review
                        && admission.round == *round
                        && admission.request == *request
                        && admission.candidate == *candidate
                        && admission.head == *head
                }),
                Reason::InvalidReview,
            )?;
            (candidate, request, head, original)
        }
    };
    require(
        candidate == &item.pin.proposal
            && request == &item.request
            && head == &item.pin.head
            && original.valid(),
        Reason::InvalidReview,
    )
}

fn check_prior(cat: &Catalogue, entry: &Entry, readback: &EarlierOffering) -> Result<Phase> {
    match (readback, &entry.offering) {
        (EarlierOffering::Present { offering, evidence }, Some(current))
            if offering.as_ref() == current && evidence.valid() =>
        {
            Ok(current.condition.phase())
        }
        (EarlierOffering::Absent { history }, None) => {
            cat.verify_history(&entry.claim, Some(&entry.id), history)?;
            Ok(Phase::Claimed)
        }
        _ => Err(hold(Reason::ConflictingEvidence)),
    }
}

fn next_status(action: StatusAction) -> (Condition, Rule) {
    match action {
        StatusAction::Advisory => (Condition::Advisory, Rule::Advisory),
        StatusAction::Blocked => (Condition::Blocked, Rule::Block),
        StatusAction::Restored => (Condition::Listed, Rule::Restore),
        StatusAction::Withdrawn => (Condition::Withdrawn, Rule::WithdrawListing),
    }
}

fn validate_status(
    readback: &StatusReceipt,
    target: &ListedRelease,
    offering: Option<&Offering>,
) -> Result<()> {
    require(
        &readback.target == target
            && readback.identity.valid()
            && readback.request.valid()
            && !readback.reason.trim().is_empty()
            && readback.current_custody.valid()
            && readback.catalogue.valid()
            && advance(readback.expected)? == readback.resulting,
        Reason::InvalidStatus,
    )?;
    if let Some(current) = offering {
        require(
            readback.expected == current.status_revision,
            Reason::StaleRevision,
        )?;
        require(
            match readback.action {
                StatusAction::Advisory => current.condition == Condition::Listed,
                StatusAction::Blocked => {
                    matches!(current.condition, Condition::Listed | Condition::Advisory)
                }
                StatusAction::Restored => {
                    matches!(current.condition, Condition::Advisory | Condition::Blocked)
                        && current.status_receipt.is_some()
                        && current.status_receipt == readback.lifted_cause
                }
                StatusAction::Withdrawn => current.condition != Condition::Withdrawn,
            },
            Reason::InvalidStatus,
        )?;
    }
    Ok(())
}

fn record_status(offer: &mut Offering, receipt: &StatusReceipt) {
    offer.condition = next_status(receipt.action).0;
    offer.status_receipt = Some(receipt.identity.clone());
    offer.status_revision = receipt.resulting;
}

fn scoped_history_receipts(
    cat: &Catalogue,
    history: &HistoryCut,
    receipts: &[StatusReceipt],
    actions: &[StatusAction],
) -> Result<()> {
    let observed: BTreeSet<_> = receipts.iter().map(|receipt| &receipt.target).collect();
    if observed.len() != receipts.len() || !observed.into_iter().eq(history.releases.iter()) {
        return Err(hold(Reason::IncompleteHistory));
    }
    for receipt in receipts {
        let offering = cat.entry(&receipt.target.entry).and_then(|entry| {
            entry
                .offering
                .iter()
                .chain(&entry.previous_offerings)
                .find(|offering| offering.release == receipt.target.release)
        });
        validate_status(receipt, &receipt.target, offering)?;
        require(actions.contains(&receipt.action), Reason::InvalidStatus)?;
    }
    Ok(())
}

fn check_voluntary_offerings(
    cat: &Catalogue,
    claim: &Id,
    offerings: &[DepartureOffering],
) -> Result<()> {
    let retained: Vec<_> = cat
        .entries
        .iter()
        .filter(|entry| &entry.claim == claim)
        .filter_map(|entry| {
            entry
                .offering
                .as_ref()
                .map(|offering| (&entry.id, offering))
        })
        .collect();
    if retained.len() != offerings.len()
        || !retained.into_iter().all(|(entry, offering)| {
            offerings.iter().any(|receipt| {
                &receipt.entry == entry
                    && &receipt.offering == offering
                    && receipt.authority.valid()
            })
        })
    {
        return Err(hold(Reason::IncompleteHistory));
    }
    Ok(())
}

fn check_involuntary_offerings(
    cat: &Catalogue,
    claim: &Id,
    catalogue: &CatalogueCommit,
    original: &Id,
    history: &HistoryCut,
    dispositions: &[StatusReceipt],
) -> Result<()> {
    cat.verify_history(claim, None, history)?;
    require(
        history.catalogue_revision == catalogue.base,
        Reason::StaleRevision,
    )?;
    scoped_history_receipts(
        cat,
        history,
        dispositions,
        &[StatusAction::Advisory, StatusAction::Blocked],
    )?;
    require(
        dispositions
            .iter()
            .all(|receipt| &receipt.request == original && &receipt.catalogue == catalogue),
        Reason::InvalidStatus,
    )
}

pub(crate) struct Applied {
    pub transitions: Vec<Transition>,
    pub permissions: Vec<Permission>,
}

#[implements("FR-1627-AC-1", "FR-1627-AC-2", "FR-1627-AC-3")]
pub(crate) fn apply(cat: &mut Catalogue, verified: &VerifiedIngress) -> Result<Applied> {
    let input = &verified.original;
    let scope = &input.scope;
    cat.check_scope(scope)?;
    let mut transitions = Vec::new();
    let mut permissions = Vec::new();
    match (&input.event, &verified.facts) {
        (
            Event::E294 { name, owner },
            Facts::Reservation {
                catalogue_proof,
                history,
                name: confirmed,
                owner: bound,
            },
        ) => {
            require(
                scope.entry.is_none()
                    && name == confirmed
                    && owner == bound
                    && verified.authority.actor == owner.account
                    && owner.account.valid()
                    && owner.source.valid()
                    && name_valid(name)
                    && catalogue_proof.valid()
                    && history.valid(),
                Reason::InvalidPublisher,
            )?;
            require(
                cat.claim(&scope.claim).is_none()
                    && !cat.claims.iter().any(|claim| {
                        claim.name == *name
                            || (claim.owner.source == owner.source && claim.phase != Phase::Left)
                    }),
                Reason::Reserved,
            )?;
            let mut phase = Phase::Unopened;
            take(
                &scope.claim,
                &mut phase,
                Rule::ClaimCreate,
                &mut transitions,
            )?;
            cat.claims.push(Claim {
                id: scope.claim.clone(),
                revision: 1,
                phase,
                name: name.clone(),
                original: owner.clone(),
                owner: owner.clone(),
                reservation: input.request.clone(),
                proof: None,
            });
        }
        (
            Event::E001Proof { proof },
            Facts::Ownership {
                proof: confirmed,
                original_claim,
                owner,
                name,
                proof_commit,
                default_head,
            },
        ) => {
            let claim = cat.claim_mut(&scope.claim)?;
            require(
                scope.entry.is_none()
                    && proof == confirmed
                    && proof.valid()
                    && &claim.reservation == original_claim
                    && &claim.owner == owner
                    && &claim.name == name
                    && oid(proof_commit)
                    && oid(default_head),
                Reason::InvalidPublisher,
            )?;
            take(
                &claim.id,
                &mut claim.phase,
                Rule::ClaimProof,
                &mut transitions,
            )?;
            claim.proof = Some(proof.clone());
            claim.revision = advance(claim.revision)?;
        }
        (
            _,
            Facts::Publisher {
                decision,
                revision,
                outcome,
            },
        ) => {
            let rule = publisher_wire(input, decision, *revision, outcome)?;
            apply_publisher(cat, input, rule, *revision, outcome, &mut transitions)?;
        }
        (
            Event::E296 { pin },
            Facts::Submission {
                pin: verified_pin,
                owner,
                checked_scope,
                history,
                review,
                permission: permit,
                supersession,
            },
        ) => {
            require(
                pin == verified_pin && pin.valid() && checked_scope.valid(),
                Reason::InvalidPin,
            )?;
            let claim = cat
                .claim(&scope.claim)
                .ok_or_else(|| refuse(Reason::WrongScope))?;
            require(
                claim.phase == Phase::Claimed
                    && &claim.owner == owner
                    && pin.source == owner.source
                    && verified.authority.actor == owner.account
                    && pin
                        .release
                        .module
                        .split_once('/')
                        .is_some_and(|(namespace, _)| namespace == claim.name),
                Reason::InvalidPublisher,
            )?;
            let claim_revision = claim.revision;
            let entry_id = scope
                .entry
                .as_ref()
                .ok_or_else(|| refuse(Reason::WrongScope))?;
            cat.verify_history(&scope.claim, Some(entry_id), history)?;
            require(history.catalogue_revision == pin.base, Reason::InvalidPin)?;
            let old = cat
                .entry(entry_id)
                .and_then(|entry| entry.candidate.as_ref());
            let rule = if let Some(old) = old {
                require(
                    old.pin != *pin
                        && (old.pin.head != pin.head
                            || old.pin.source != pin.source
                            || old.pin.base != pin.base
                            || old.pin.source_tree != pin.source_tree
                            || old.pin.manifest_tree != pin.manifest_tree
                            || old.pin.index_tree != pin.index_tree
                            || old.claim_revision != claim_revision),
                    Reason::InvalidPin,
                )?;
                let review = review
                    .as_ref()
                    .ok_or_else(|| hold(Reason::EvidenceUnavailable))?;
                check_review_custody(review, old)?;
                match (review, supersession) {
                    (ReviewCustody::NoReview { .. }, None) => {}
                    (ReviewCustody::NoReview { .. }, Some(_)) => {
                        return Err(refuse(Reason::InvalidReview));
                    }
                    (_, Some(permission)) => {
                        let expected = EffectRequest {
                            original: input.request.clone(),
                            scope: scope.clone(),
                            effect: Effect::SupersedeReview {
                                replacement: pin.clone(),
                                prior: review.clone(),
                            },
                        };
                        check_permission(permission, &expected)?;
                        permissions.push(permission.as_ref().clone());
                    }
                    (_, None) => return Err(hold(Reason::PermissionUnavailable)),
                }
                Rule::RevisionReplace
            } else {
                require(
                    review.is_none() && supersession.is_none(),
                    Reason::InvalidReview,
                )?;
                Rule::Submit
            };
            let expected = EffectRequest {
                original: input.request.clone(),
                scope: scope.clone(),
                effect: Effect::RequestReview { pin: pin.clone() },
            };
            check_permission(permit, &expected)?;
            if cat.entry(entry_id).is_none() {
                cat.entries.push(Entry {
                    id: entry_id.clone(),
                    claim: scope.claim.clone(),
                    revision: 0,
                    phase: Phase::Claimed,
                    candidate: None,
                    offering: None,
                    previous_candidates: Vec::new(),
                    previous_offerings: Vec::new(),
                });
            }
            let entry = cat.entry_mut(entry_id)?;
            take(&entry.id, &mut entry.phase, rule, &mut transitions)?;
            retire(entry);
            entry.candidate = Some(Candidate {
                pin: pin.clone(),
                request: input.request.clone(),
                claim_revision,
                admission: None,
                acceptance: None,
            });
            entry.revision = advance(entry.revision)?;
            permissions.push(permit.as_ref().clone());
        }
        (
            Event::E297 { review, assessment },
            Facts::Reviewed {
                assessment: verdict,
                owner,
                prior,
            },
        ) => {
            let claim = cat
                .claim(&scope.claim)
                .ok_or_else(|| refuse(Reason::WrongScope))?;
            let entry_id = scope
                .entry
                .as_ref()
                .ok_or_else(|| refuse(Reason::WrongScope))?;
            let entry = cat
                .entry(entry_id)
                .ok_or_else(|| refuse(Reason::WrongScope))?;
            let item = candidate(entry)?;
            require(
                claim.phase == Phase::Claimed
                    && &claim.owner == owner
                    && item.claim_revision == claim.revision,
                Reason::InvalidPublisher,
            )?;
            require(
                review == &verdict.admission.review
                    && assessment == &verdict.identity
                    && review.valid()
                    && assessment.valid()
                    && verdict.admission.round > 0
                    && item.admission.as_ref() == Some(&verdict.admission)
                    && verdict.admission.request == item.request
                    && verdict.admission.candidate == item.pin.proposal
                    && verdict.admission.head == item.pin.head
                    && verdict.pin == item.pin
                    && verdict.reviewer == verified.authority.actor
                    && verdict.reviewer != owner.account
                    && verdict.reviewer != item.pin.author
                    && verdict.required_method.valid()
                    && verdict.evidence.valid()
                    && verdict.covered == item.pin.release.artifacts,
                Reason::InvalidReview,
            )?;
            let rule = match &verdict.outcome {
                ReviewResult::Accepted => Rule::ReviewAccept,
                ReviewResult::Refused { findings } => {
                    require(findings.iter().all(Id::valid), Reason::InvalidReview)?;
                    match check_prior(cat, entry, prior)? {
                        Phase::Claimed => Rule::ReviewRejectClaimed,
                        Phase::Listed => Rule::ReviewRejectListed,
                        Phase::Advisory => Rule::ReviewRejectAdvisory,
                        Phase::Blocked => Rule::ReviewRejectBlocked,
                        _ => return Err(hold(Reason::ConflictingEvidence)),
                    }
                }
            };
            let entry = cat.entry_mut(entry_id)?;
            take(&entry.id, &mut entry.phase, rule, &mut transitions)?;
            if let Some(item) = entry.candidate.as_mut() {
                item.acceptance = Some(verdict.clone());
            }
            if rule != Rule::ReviewAccept {
                retire(entry);
            }
            entry.revision = advance(entry.revision)?;
        }
        (
            Event::E298 {
                acceptance,
                publication,
            },
            Facts::Published {
                effect: _,
                receipt,
                acceptance: approved,
                owner,
                commit,
                history,
                version_clear,
            },
        ) => {
            let id = scope
                .entry
                .as_ref()
                .ok_or_else(|| refuse(Reason::WrongScope))?;
            let claim = cat
                .claim(&scope.claim)
                .ok_or_else(|| refuse(Reason::WrongScope))?;
            let entry = cat.entry(id).ok_or_else(|| refuse(Reason::WrongScope))?;
            let item = candidate(entry)?;
            require(
                claim.phase == Phase::Claimed
                    && &claim.owner == owner
                    && item.claim_revision == claim.revision,
                Reason::InvalidPublisher,
            )?;
            require(
                acceptance == approved
                    && publication == receipt
                    && receipt.valid()
                    && version_clear.valid()
                    && item
                        .acceptance
                        .as_ref()
                        .is_some_and(|verdict| &verdict.identity == acceptance)
                    && commit.matches(&item.pin),
                Reason::InvalidPublication,
            )?;
            let release = item.pin.release.clone();
            verify_publication_history(cat, scope, id, &item.pin, history)?;
            let entry = cat.entry_mut(id)?;
            take(&entry.id, &mut entry.phase, Rule::Publish, &mut transitions)?;
            let offering = Offering {
                acceptance: acceptance.clone(),
                release,
                catalogue: commit.clone(),
                condition: Condition::Listed,
                status_revision: 1,
                status_receipt: None,
                continuation: None,
            };
            if let Some(previous) = entry.offering.replace(offering) {
                entry.previous_offerings.push(previous);
            }
            retire(entry);
            entry.revision = advance(entry.revision)?;
        }
        (
            Event::E299 { receipt, action },
            Facts::Status {
                receipt: record,
                history,
            },
        ) => {
            require(
                receipt == &record.identity
                    && action == &record.action
                    && input.request == record.request,
                Reason::InvalidStatus,
            )?;
            apply_status(cat, scope, record, history, &mut transitions)?;
        }
        (
            Event::E299 {
                receipt,
                action: StatusAction::Withdrawn,
            },
            Facts::Cancelled {
                cancellation,
                effect: _,
            },
        ) => {
            require(
                receipt == &cancellation.receipt && input.request == cancellation.request,
                Reason::InvalidStatus,
            )?;
            cancel(cat, scope, cancellation, &mut transitions)?;
        }
        (Event::E001Disposition { .. } | Event::E295V1 { .. } | Event::E295V2 { .. }, _) => {
            return Err(hold(Reason::PublisherDispositionUnbound));
        }
        _ => return Err(refuse(Reason::ConflictingEvidence)),
    }
    Ok(Applied {
        transitions,
        permissions,
    })
}

fn current_status(cat: &Catalogue, status: &StatusReceipt) -> Option<StatusAction> {
    cat.statuses
        .iter()
        .filter(|known| known.target == status.target)
        .max_by_key(|known| known.resulting)
        .map(|known| known.action)
}

fn verify_publication_history(
    cat: &Catalogue,
    scope: &Scope,
    id: &Id,
    pin: &Pin,
    history: &HistoryCut,
) -> Result<()> {
    cat.verify_history(&scope.claim, Some(id), history)?;
    let release = &pin.release;
    require(
        history.catalogue_revision == pin.base
            && !cat.statuses.iter().any(|status| {
                status.target.entry == *id
                    && matches!(
                        current_status(cat, status),
                        Some(
                            StatusAction::Advisory
                                | StatusAction::Blocked
                                | StatusAction::Withdrawn
                        )
                    )
                    && (status.target.release.version == release.version
                        || status.target.release.artifacts.iter().any(|old| {
                            release.artifacts.iter().any(|new| old.digest == new.digest)
                        }))
            })
            && history
                .releases
                .iter()
                .filter(|old| old.release.version == release.version)
                .all(|old| &old.release == release),
        Reason::InvalidPublication,
    )
}

fn apply_publisher(
    cat: &mut Catalogue,
    input: &Ingress,
    rule: Rule,
    revision: u64,
    outcome: &PublisherOutcome,
    transitions: &mut Vec<Transition>,
) -> Result<()> {
    let scope = &input.scope;
    let claim = cat
        .claim(&scope.claim)
        .ok_or_else(|| refuse(Reason::WrongScope))?;
    require(
        scope.entry.is_none() && advance(claim.revision)? == revision,
        Reason::StaleRevision,
    )?;
    match outcome {
        PublisherOutcome::ClaimRecorded {
            proof,
            current,
            catalogue,
        } => {
            require(
                claim.proof.as_ref() == Some(proof) && current == &claim.owner && catalogue.valid(),
                Reason::InvalidPublisher,
            )?;
        }
        PublisherOutcome::ClaimRefused {
            proof,
            original_attempt,
            reason,
        } => {
            require(
                claim.proof.as_ref() == Some(proof)
                    && original_attempt == &claim.reservation
                    && !reason.trim().is_empty(),
                Reason::InvalidPublisher,
            )?;
        }
        PublisherOutcome::SourceMoved {
            proof,
            previous,
            current,
            catalogue,
        } => {
            require(
                &claim.owner == previous
                    && previous.account == current.account
                    && previous.source != current.source
                    && proof.valid()
                    && claim.proof.as_ref() != Some(proof)
                    && catalogue.valid(),
                Reason::InvalidPublisher,
            )?;
            require(
                !cat.claims.iter().any(|other| {
                    other.id != claim.id
                        && other.phase != Phase::Left
                        && other.owner.source == current.source
                }),
                Reason::Reserved,
            )?;
            for entry in cat
                .entries
                .iter_mut()
                .filter(|entry| entry.claim == scope.claim && entry.phase != Phase::Withdrawn)
            {
                take(
                    &entry.id,
                    &mut entry.phase,
                    Rule::PublisherMove,
                    transitions,
                )?;
                if let Some(item) = entry.candidate.as_mut() {
                    if item.acceptance.is_some() {
                        entry.previous_candidates.push(item.clone());
                    }
                    item.acceptance = None;
                }
                entry.revision = advance(entry.revision)?;
            }
        }
        PublisherOutcome::CancelReservation {
            reservation,
            no_prior_owner,
        } => {
            require(
                matches!(claim.phase, Phase::Proposed | Phase::ClaimPending)
                    && reservation == &claim.reservation
                    && no_prior_owner.valid(),
                Reason::InvalidPublisher,
            )?;
        }
        PublisherOutcome::VoluntaryDeparture {
            previous,
            catalogue,
            offerings,
        } => {
            require(
                claim.phase == Phase::Claimed && &claim.owner == previous && catalogue.valid(),
                Reason::InvalidPublisher,
            )?;
            check_voluntary_offerings(cat, &scope.claim, offerings)?;
            let affected: Vec<_> = cat
                .entries
                .iter_mut()
                .filter(|entry| entry.claim == scope.claim)
                .collect();
            for entry in affected {
                if let Some(offering) = &mut entry.offering {
                    let proof = offerings
                        .iter()
                        .find(|proof| {
                            proof.entry == entry.id
                                && &proof.offering == offering
                                && proof.authority.valid()
                        })
                        .ok_or_else(|| hold(Reason::EvidenceUnavailable))?;
                    offering.continuation = Some(proof.authority.clone());
                }
                retire(entry);
                entry.phase = entry
                    .offering
                    .as_ref()
                    .map_or(Phase::Claimed, |offering| offering.condition.phase());
                entry.revision = advance(entry.revision)?;
            }
        }
        PublisherOutcome::InvoluntaryDeparture {
            previous,
            catalogue,
            history,
            dispositions,
        } => {
            require(
                claim.phase == Phase::Claimed
                    && &claim.owner == previous
                    && catalogue.valid()
                    && history.catalogue_revision == catalogue.base,
                Reason::InvalidPublisher,
            )?;
            check_involuntary_offerings(
                cat,
                &scope.claim,
                catalogue,
                &input.request,
                history,
                dispositions,
            )?;
            for entry in cat
                .entries
                .iter_mut()
                .filter(|entry| entry.claim == scope.claim)
            {
                for offering in entry
                    .offering
                    .iter_mut()
                    .chain(&mut entry.previous_offerings)
                {
                    if let Some(receipt) = dispositions.iter().find(|receipt| {
                        receipt.target.entry == entry.id
                            && receipt.target.release == offering.release
                    }) {
                        record_status(offering, receipt);
                    }
                }
                retire(entry);
                entry.phase = entry
                    .offering
                    .as_ref()
                    .map_or(Phase::Claimed, |offering| offering.condition.phase());
                entry.revision = advance(entry.revision)?;
            }
            cat.statuses.extend(dispositions.iter().cloned());
        }
    }
    let claim = cat.claim_mut(&scope.claim)?;
    take(&claim.id, &mut claim.phase, rule, transitions)?;
    claim.revision = revision;
    match outcome {
        PublisherOutcome::SourceMoved { proof, current, .. } => {
            claim.owner = current.clone();
            claim.proof = Some(proof.clone());
        }
        PublisherOutcome::ClaimRefused { .. } => claim.proof = None,
        _ => {}
    }
    Ok(())
}

fn apply_status(
    cat: &mut Catalogue,
    scope: &Scope,
    receipt: &StatusReceipt,
    history: &HistoryCut,
    transitions: &mut Vec<Transition>,
) -> Result<()> {
    let id = scope
        .entry
        .as_ref()
        .ok_or_else(|| refuse(Reason::WrongScope))?;
    let claim = cat
        .claim(&scope.claim)
        .ok_or_else(|| refuse(Reason::WrongScope))?;
    let entry = cat.entry(id).ok_or_else(|| refuse(Reason::WrongScope))?;
    let offered = entry
        .target(&receipt.target.release)
        .ok_or_else(|| refuse(Reason::InvalidStatus))?;
    let target = &receipt.target;
    require(&target.entry == id, Reason::WrongScope)?;
    cat.verify_history(&scope.claim, Some(id), history)?;
    require(
        history.releases.contains(target) && history.catalogue_revision == receipt.catalogue.base,
        Reason::InvalidStatus,
    )?;
    validate_status(receipt, target, Some(offered))?;
    if receipt.action == StatusAction::Restored {
        require(claim.phase == Phase::Claimed, Reason::InvalidPublisher)?;
    }
    let current = entry
        .offering
        .as_ref()
        .is_some_and(|offer| offer.release == target.release);
    let rule = if current && matches!(entry.phase, Phase::Reviewing | Phase::Accepted) {
        Some(match next_status(receipt.action).1 {
            Rule::Advisory => Rule::PriorAdvisory,
            Rule::Block => Rule::PriorBlock,
            Rule::Restore => Rule::PriorRestore,
            _ => return Err(refuse(Reason::InvalidStatus)),
        })
    } else {
        current.then(|| next_status(receipt.action).1)
    };
    let entry = cat.entry_mut(id)?;
    if let Some(rule) = rule {
        take(&entry.id, &mut entry.phase, rule, transitions)?;
    }
    record_status(
        entry
            .target_mut(&target.release)
            .ok_or_else(|| hold(Reason::ConflictingEvidence))?,
        receipt,
    );
    entry.revision = advance(entry.revision)?;
    cat.statuses.push(receipt.clone());
    Ok(())
}

fn cancel(
    cat: &mut Catalogue,
    scope: &Scope,
    receipt: &Cancellation,
    transitions: &mut Vec<Transition>,
) -> Result<()> {
    require(receipt.receipt.valid(), Reason::InvalidStatus)?;
    let rule = check_cancellation(cat, scope, &receipt.request, &receipt.plan())?;
    let id = scope
        .entry
        .as_ref()
        .ok_or_else(|| refuse(Reason::WrongScope))?;
    let entry = cat.entry_mut(id)?;
    take(&entry.id, &mut entry.phase, rule, transitions)?;
    retire(entry);
    entry.revision = advance(entry.revision)?;
    if let CancellationScope::WholeEntry { withdrawn, .. } = &receipt.scope {
        for offering in entry
            .offering
            .iter_mut()
            .chain(&mut entry.previous_offerings)
        {
            if let Some(status) = withdrawn
                .iter()
                .find(|status| status.target.release == offering.release)
            {
                record_status(offering, status);
            }
        }
        cat.statuses.extend(withdrawn.iter().cloned());
    }
    Ok(())
}

fn check_cancellation(
    cat: &Catalogue,
    scope: &Scope,
    original: &Id,
    plan: &CancellationPlan,
) -> Result<Rule> {
    let id = scope
        .entry
        .as_ref()
        .ok_or_else(|| refuse(Reason::WrongScope))?;
    let entry = cat.entry(id).ok_or_else(|| refuse(Reason::WrongScope))?;
    require(
        matches!(entry.phase, Phase::Reviewing | Phase::Accepted),
        Reason::WrongPhase,
    )?;
    let item = candidate(entry)?;
    require(
        plan.candidate == item.pin.proposal
            && plan.candidate_request == item.request
            && plan.candidate_head == item.pin.head,
        Reason::InvalidStatus,
    )?;
    check_review_custody(&plan.review, item)?;
    match &plan.scope {
        CancellationScope::WholeEntry { history, withdrawn } => {
            cat.verify_history(&scope.claim, Some(id), history)?;
            scoped_history_receipts(cat, history, withdrawn, &[StatusAction::Withdrawn])?;
            require(
                withdrawn.iter().all(|status| {
                    &status.request == original
                        && status.catalogue.base == history.catalogue_revision
                }),
                Reason::InvalidStatus,
            )?;
            Ok(Rule::WithdrawEntry)
        }
        CancellationScope::CandidateOnly { retained, custody } => {
            if entry.offering.as_ref() != Some(retained.as_ref()) || !custody.valid() {
                return Err(hold(Reason::ConflictingEvidence));
            }
            match retained.condition {
                Condition::Listed => Ok(Rule::WithdrawCandidateListed),
                Condition::Advisory => Ok(Rule::WithdrawCandidateAdvisory),
                Condition::Blocked => Ok(Rule::WithdrawCandidateBlocked),
                Condition::Withdrawn => Err(refuse(Reason::InvalidStatus)),
            }
        }
    }
}

pub(crate) fn check_permission(permission: &Permission, request: &EffectRequest) -> Result<()> {
    require(
        permission.request == *request
            && request.original.valid()
            && permission.reference.valid()
            && permission.provider.valid()
            && permission.provider_key.valid()
            && permission.provider_revision.valid()
            && permission.authority.scope == request.scope
            && permission.authority.grant.valid()
            && permission.authority.actor.valid()
            && permission.authority.policy.valid()
            && permission.authority.grant_revision > 0
            && permission.authority.role == Role::Maintainer,
        Reason::WrongScope,
    )
}

pub(crate) fn validate_effect(
    cat: &Catalogue,
    request: &EffectRequest,
    expected: Revisions,
) -> Result<()> {
    require(
        cat.revisions(&request.scope)? == expected,
        Reason::StaleRevision,
    )?;
    let claim = cat
        .claim(&request.scope.claim)
        .ok_or_else(|| refuse(Reason::WrongScope))?;
    let entry = request.scope.entry.as_ref().and_then(|id| cat.entry(id));
    match &request.effect {
        Effect::Publisher {
            action,
            owner,
            successor,
            proof,
            commit,
            departure,
        } => {
            require(
                entry.is_none()
                    && request.scope.entry.is_none()
                    && commit.valid()
                    && &claim.owner == owner
                    && proof.valid(),
                Reason::WrongScope,
            )?;
            require(
                match action {
                    PublisherAction::ClaimRecorded | PublisherAction::ClaimRefused => {
                        claim.phase == Phase::ClaimPending
                    }
                    PublisherAction::SourceMoved => claim.phase == Phase::Claimed,
                    PublisherAction::Removed => matches!(
                        claim.phase,
                        Phase::Proposed | Phase::ClaimPending | Phase::Claimed
                    ),
                },
                Reason::WrongPhase,
            )?;
            match (action, successor) {
                (PublisherAction::SourceMoved, Some(next)) => {
                    require(
                        next.account == owner.account
                            && next.source != owner.source
                            && next.source.valid()
                            && claim.proof.as_ref() != Some(proof),
                        Reason::InvalidPublisher,
                    )?;
                    require(
                        !cat.claims.iter().any(|other| {
                            other.id != claim.id
                                && other.phase != Phase::Left
                                && other.owner.source == next.source
                        }),
                        Reason::Reserved,
                    )?;
                }
                (PublisherAction::ClaimRecorded | PublisherAction::ClaimRefused, None) => {
                    require(
                        claim.proof.as_ref() == Some(proof),
                        Reason::InvalidPublisher,
                    )?;
                }
                (PublisherAction::Removed, None) => {}
                _ => return Err(refuse(Reason::InvalidPublisher)),
            }
            if *action == PublisherAction::Removed && claim.phase == Phase::Claimed {
                match departure.as_deref() {
                    Some(DeparturePlan::Voluntary { history, offerings }) => {
                        cat.verify_history(&claim.id, None, history)?;
                        require(
                            history.catalogue_revision == commit.base,
                            Reason::StaleRevision,
                        )?;
                        check_voluntary_offerings(cat, &claim.id, offerings)?;
                    }
                    Some(DeparturePlan::Involuntary {
                        history,
                        dispositions,
                    }) => {
                        check_involuntary_offerings(
                            cat,
                            &claim.id,
                            commit,
                            &request.original,
                            history,
                            dispositions,
                        )?;
                    }
                    None => return Err(hold(Reason::IncompleteHistory)),
                }
            } else {
                require(departure.is_none(), Reason::InvalidPublisher)?;
            }
        }
        Effect::RequestReview { pin }
        | Effect::SupersedeReview {
            replacement: pin, ..
        } => {
            require(
                claim.phase == Phase::Claimed
                    && entry.is_some_and(|entry| {
                        entry.phase == Phase::Reviewing
                            && entry.candidate.as_ref().is_some_and(|item| {
                                &item.pin == pin
                                    && item.claim_revision == claim.revision
                                    && item.request == request.original
                            })
                    }),
                Reason::InvalidPin,
            )?;
            if let Effect::SupersedeReview { prior, .. } = &request.effect {
                let old = entry
                    .and_then(|entry| entry.previous_candidates.last())
                    .ok_or_else(|| refuse(Reason::InvalidReview))?;
                check_review_custody(prior, old)?;
            }
        }
        Effect::CancelCandidate { plan } => {
            check_cancellation(cat, &request.scope, &request.original, plan)?;
        }
        Effect::Publish {
            acceptance,
            pin,
            history,
            version_clear,
        } => {
            require(
                version_clear.valid()
                    && claim.phase == Phase::Claimed
                    && entry.is_some_and(|entry| {
                        entry.phase == Phase::Accepted
                            && entry.candidate.as_ref().is_some_and(|item| {
                                &item.pin == pin
                                    && item.claim_revision == claim.revision
                                    && item
                                        .acceptance
                                        .as_ref()
                                        .is_some_and(|verdict| &verdict.identity == acceptance)
                            })
                    }),
                Reason::InvalidPublication,
            )?;
            let id = request
                .scope
                .entry
                .as_ref()
                .ok_or_else(|| refuse(Reason::WrongScope))?;
            verify_publication_history(cat, &request.scope, id, pin, history)?;
        }
        Effect::Status {
            target,
            action,
            status_revision,
            lifted_cause,
            commit,
        } => {
            require(
                commit.valid()
                    && entry.is_some_and(|entry| {
                        entry.id == target.entry
                            && entry.target(&target.release).is_some_and(|offering| {
                                offering.release == target.release
                                    && offering.status_revision == *status_revision
                                    && match action {
                                        StatusAction::Advisory => {
                                            offering.condition == Condition::Listed
                                        }
                                        StatusAction::Blocked => matches!(
                                            offering.condition,
                                            Condition::Listed | Condition::Advisory
                                        ),
                                        StatusAction::Restored => {
                                            claim.phase == Phase::Claimed
                                                && lifted_cause.is_some()
                                                && &offering.status_receipt == lifted_cause
                                                && matches!(
                                                    offering.condition,
                                                    Condition::Advisory | Condition::Blocked
                                                )
                                        }
                                        StatusAction::Withdrawn => {
                                            offering.condition != Condition::Withdrawn
                                        }
                                    }
                            })
                    }),
                Reason::InvalidStatus,
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-1627-AC-1", "FR-1627-AC-2")]
    fn generated_rows_match_the_independent_formal_edges() {
        let formal = include_str!("../../spec/formal/M73.fsl");
        let expected: BTreeSet<_> = formal
            .lines()
            .filter_map(|line| {
                let edge = line.trim().strip_prefix("Edge {source: Phase::")?;
                let (source, rest) = edge.split_once(", target: Phase::").unwrap();
                let (target, rule) = rest.split_once(", rule: Rule::").unwrap();
                let (rule, _) = rule.split_once('}').unwrap();
                Some((source.to_string(), target.to_string(), rule.to_string()))
            })
            .collect();
        let actual: BTreeSet<_> = ROWS
            .iter()
            .map(|row| {
                (
                    format!("{:?}", row.from),
                    format!("{:?}", row.to),
                    format!("{:?}", row.rule),
                )
            })
            .collect();
        assert_eq!(expected.len(), 49);
        assert_eq!(expected, actual);
        let subject = Id {
            issuer: "formal".into(),
            id: "subject".into(),
        };
        for row in ROWS {
            let mut phase = row.from;
            let mut transitions = Vec::new();
            assert!(take(&subject, &mut phase, row.rule, &mut transitions).is_ok());
            assert_eq!(
                transitions,
                [Transition {
                    row: row.id.into(),
                    subject: subject.clone(),
                    from: row.from,
                    to: row.to
                }]
            );
            assert_eq!(phase, row.to);
        }
        for forbidden in [Phase::Unopened, Phase::Withdrawn, Phase::Left] {
            let mut phase = forbidden;
            let mut transitions = Vec::new();
            assert!(take(&subject, &mut phase, Rule::Publish, &mut transitions).is_err());
            assert_eq!(phase, forbidden);
            assert!(transitions.is_empty());
        }
    }
}
