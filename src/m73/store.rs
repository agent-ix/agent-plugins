use std::{path::Path, time::Duration};

use ix_factory_contracts::Validate;
use ix_trace_rs::implements;
use rusqlite::{Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};

use super::{
    Phase,
    machine::{self, Catalogue, Rejection},
    types::*,
};

const SCHEMA: i64 = 1;

#[derive(Clone, Deserialize, Serialize)]
struct Received {
    original: Ingress,
    attempts: Vec<Decision>,
    settled: Option<Decision>,
}

#[derive(Clone, Deserialize, Serialize)]
struct PublisherOriginal {
    claim: Id,
    revision: u64,
    request: Id,
    decision: Id,
    outcome: PublisherOutcome,
    result: Decision,
}

#[derive(Clone, Deserialize, Serialize)]
struct Intent {
    key: IntentKey,
    permission: Permission,
    expected: Revisions,
    after: Option<IntentKey>,
    state: IntentState,
    attempts: Vec<ProviderOutcome>,
    attempt: u64,
}

#[derive(Clone, Deserialize, Serialize)]
enum IntentState {
    Ready,
    Claimed(Box<DispatchClaim>),
    Committed(Box<EffectWitness>),
}

#[derive(Default, Deserialize, Serialize)]
struct State {
    catalogue: Catalogue,
    ingress: Vec<Received>,
    publisher_outcomes: Vec<PublisherOriginal>,
    intents: Vec<Intent>,
}

/// Catalogue application boundary backed by one SQLite authoritative projection.
pub struct Controller {
    store: Connection,
}

impl Controller {
    /// Open the operator-owned database. Callers must ensure this is the catalogue's one store.
    pub fn open(path: &Path) -> Result<Self, Error> {
        let mut connection = Connection::open(path).map_err(storage)?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(storage)?;
        connection
            .pragma_update(None, "synchronous", "FULL")
            .map_err(storage)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        let schema: i64 = transaction
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(storage)?;
        match schema {
            0 => {
                transaction.execute("CREATE TABLE m73_state (id INTEGER PRIMARY KEY CHECK (id = 1), revision INTEGER NOT NULL, value TEXT NOT NULL)", []).map_err(storage)?;
                let initial = serde_json::to_string(&State::default()).map_err(corrupt)?;
                transaction
                    .execute("INSERT INTO m73_state VALUES (1, 0, ?1)", [initial])
                    .map_err(storage)?;
                transaction
                    .pragma_update(None, "user_version", SCHEMA)
                    .map_err(storage)?;
            }
            SCHEMA => {}
            _ => {
                return Err(Error::new(
                    ErrorCode::StoredData,
                    "unsupported M73 database schema",
                ));
            }
        }
        transaction.commit().map_err(storage)?;
        Ok(Self { store: connection })
    }

    fn update<T>(&mut self, edit: impl FnOnce(&mut State) -> Result<T, Error>) -> Result<T, Error> {
        let transaction = self
            .store
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        let (revision, encoded): (i64, String) = transaction
            .query_row(
                "SELECT revision, value FROM m73_state WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(storage)?;
        let mut state = serde_json::from_str(&encoded).map_err(corrupt)?;
        let result = edit(&mut state)?;
        let updated = serde_json::to_string(&state).map_err(corrupt)?;
        if updated != encoded {
            let next = revision.checked_add(1).ok_or_else(|| {
                Error::new(ErrorCode::StoredData, "catalogue store revision exhausted")
            })?;
            let changed = transaction
                .execute(
                    "UPDATE m73_state SET revision = ?1, value = ?2 WHERE id = 1 AND revision = ?3",
                    rusqlite::params![next, updated, revision],
                )
                .map_err(storage)?;
            if changed != 1 {
                return Err(Error::new(
                    ErrorCode::Store,
                    "catalogue store compare failed",
                ));
            }
        }
        transaction.commit().map_err(storage)?;
        Ok(result)
    }

    /// Authenticate an original issuer before taking ingress custody. Unknown guard evidence remains resumable.
    #[implements("FR-1627-AC-2", "FR-1627-AC-4")]
    pub fn observe(
        &mut self,
        owners: &mut impl Owners,
        input: &Ingress,
    ) -> Result<Delivery, Error> {
        let authority = match owners.authenticate_ingress(input) {
            Read::Verified(authority) if valid_authority(&authority, input) => authority,
            Read::Verified(_) | Read::Conflicting => {
                return Ok(deliver(Decision::Refused {
                    reason: Reason::WrongScope,
                }));
            }
            Read::Unavailable => return Ok(held(Reason::AuthorityUnavailable)),
        };
        self.update(|state| {
            let received = state
                .ingress
                .iter()
                .find(|record| record.original.occurrence == input.occurrence);
            if let Some(record) = received {
                if &record.original != input {
                    return Ok(deliver(Decision::Refused {
                        reason: Reason::IdentityConflict,
                    }));
                }
                if let Some(original) = &record.settled {
                    return Ok(replay(original.clone()));
                }
            }
            match owners.current_ingress(input) {
                Read::Verified(()) => {}
                Read::Unavailable => {
                    return Ok(record_result(state, input, held(unavailable_reason(input))));
                }
                Read::Conflicting => {
                    return Ok(record_result(
                        state,
                        input,
                        deliver(Decision::Refused {
                            reason: Reason::WrongScope,
                        }),
                    ));
                }
            }
            let verified = match owners.ingress(input) {
                Read::Verified(verified) => verified,
                Read::Unavailable => {
                    return Ok(record_result(state, input, held(unavailable_reason(input))));
                }
                Read::Conflicting => {
                    return Ok(record_result(
                        state,
                        input,
                        held(Reason::ConflictingEvidence),
                    ));
                }
            };
            if authority != verified.authority {
                return Ok(record_result(
                    state,
                    input,
                    held(Reason::ConflictingEvidence),
                ));
            }
            if let Err(rejection) = machine::authenticate(input, &verified) {
                return Ok(record_result(state, input, rejected(rejection)));
            }
            if let Some(hold) = check_ingress_joins(state, owners, input, &verified.facts)? {
                return Ok(record_result(state, input, hold));
            }
            let publisher = match &verified.facts {
                Facts::Publisher {
                    decision,
                    revision,
                    outcome,
                } => {
                    if let Err(rejection) =
                        machine::publisher_wire(input, decision, *revision, outcome)
                    {
                        return Ok(record_result(state, input, rejected(rejection)));
                    }
                    if let Some(original) = state.publisher_outcomes.iter().find(|original| {
                        original.claim == input.scope.claim
                            && original.revision == *revision
                            && original.request == input.request
                    }) {
                        let result =
                            if original.decision == *decision && &original.outcome == outcome {
                                replay(original.result.clone())
                            } else {
                                held(Reason::ConflictingEvidence)
                            };
                        return Ok(record_result(state, input, result));
                    }
                    Some((decision, revision, outcome))
                }
                _ => None,
            };
            let mut next = state.catalogue.clone();
            let applied = match machine::apply(&mut next, &verified) {
                Ok(applied) => applied,
                Err(rejection) => return Ok(record_result(state, input, rejected(rejection))),
            };
            let mut intents = Vec::new();
            let mut next_intents = state.intents.clone();
            for permission in applied.permissions {
                let current = match next.revisions(&permission.request.scope) {
                    Ok(current) => current,
                    Err(rejection) => return Ok(record_result(state, input, rejected(rejection))),
                };
                let dependency = intents.last().cloned();
                match insert_intent(&mut next_intents, permission, current, dependency) {
                    Ok(key) => intents.push(key),
                    Err(rejection) => return Ok(record_result(state, input, rejected(rejection))),
                }
            }
            let channel_evidence = project_channel_evidence(input, &next)?;
            state.intents = next_intents;
            state.catalogue = next;
            let result = Decision::Applied {
                transitions: applied.transitions,
                intents,
                evidence: verified.evidence,
                events: project_event(input),
                channel_evidence,
            };
            if let Some((decision, revision, outcome)) = publisher {
                state.publisher_outcomes.push(PublisherOriginal {
                    claim: input.scope.claim.clone(),
                    revision: *revision,
                    request: input.request.clone(),
                    decision: decision.clone(),
                    outcome: outcome.clone(),
                    result: result.clone(),
                });
            }
            Ok(record_result(state, input, deliver(result)))
        })
    }

    /// Reserve one original mutating effect when its separately issued permission is available.
    #[implements("FR-1627-AC-2", "FR-1627-AC-4")]
    pub fn prepare(
        &mut self,
        owners: &mut impl Owners,
        request: &EffectRequest,
    ) -> Result<Delivery, Error> {
        self.update(|state| {
            if let Some(existing) = original_intent(&state.intents, request) {
                return Ok(if &existing.permission.request == request {
                    replay(Decision::Prepared {
                        intent: existing.key.clone(),
                    })
                } else {
                    deliver(Decision::Refused {
                        reason: Reason::IdentityConflict,
                    })
                });
            }
            if matches!(
                &request.effect,
                Effect::RequestReview { .. } | Effect::SupersedeReview { .. }
            ) {
                return Ok(deliver(Decision::Refused {
                    reason: Reason::InvalidReview,
                }));
            }
            if let Err(rejection) =
                machine::validate_effect(&state.catalogue, request, request.scope.expected)
            {
                return Ok(rejected(rejection));
            }
            let permission = match owners.permission(request) {
                Read::Verified(permission) => permission,
                Read::Unavailable => return Ok(held(Reason::PermissionUnavailable)),
                Read::Conflicting => return Ok(held(Reason::ConflictingEvidence)),
            };
            if let Err(rejection) = machine::check_permission(&permission, request) {
                return Ok(rejected(rejection));
            }
            if let Effect::CancelCandidate { plan } = &request.effect
                && let Some(hold) =
                    verify_review_custody(&state.catalogue, owners, &request.scope, &plan.review)
            {
                return Ok(hold);
            }
            match insert_intent(&mut state.intents, permission, request.scope.expected, None) {
                Ok(intent) => Ok(deliver(Decision::Prepared { intent })),
                Err(rejection) => Ok(rejected(rejection)),
            }
        })
    }

    /// Claim the original intent before admission, or reconcile its prior claim without redispatch.
    #[implements("FR-1627-AC-2", "FR-1627-AC-4")]
    pub fn drive(&mut self, owners: &mut impl Owners, key: &IntentKey) -> Result<Delivery, Error> {
        let step = self.update(|state| {
            let Some(index) = state.intents.iter().position(|item| &item.key == key) else {
                return Ok(Step::Return(held(Reason::PermissionUnavailable)));
            };
            let intent = &state.intents[index];
            match &intent.state {
                IntentState::Committed(effect) => {
                    return Ok(Step::Return(replay(Decision::Committed {
                        receipt: effect.receipt.clone(),
                    })));
                }
                IntentState::Claimed(claim) => return Ok(Step::Read(claim.as_ref().clone())),
                IntentState::Ready => {}
            }
            if intent.after.as_ref().is_some_and(|key| {
                !state.intents.iter().any(|prior| {
                    &prior.key == key && matches!(prior.state, IntentState::Committed(_))
                })
            }) {
                return Ok(Step::Return(held(Reason::EvidenceUnavailable)));
            }
            if let Some(result) = current_fence(owners, &state.catalogue, intent) {
                return Ok(Step::Return(result));
            }
            let intent = &mut state.intents[index];
            intent.attempt = intent
                .attempt
                .checked_add(1)
                .ok_or_else(|| Error::new(ErrorCode::StoredData, "dispatch attempt exhausted"))?;
            let claim = DispatchClaim {
                key: key.clone(),
                permission: intent.permission.clone(),
                attempt: intent.attempt,
                catalogue_revision: intent.expected,
            };
            intent.state = IntentState::Claimed(Box::new(claim.clone()));
            Ok(Step::Dispatch(claim))
        })?;
        match step {
            Step::Return(result) => Ok(result),
            Step::Read(claim) => self.update(|state| {
                if find_claim(state, &claim).is_none() {
                    if let Some(receipt) = committed(state, &claim) {
                        return Ok(replay(Decision::Committed {
                            receipt: receipt.receipt.clone(),
                        }));
                    }
                    return Ok(held(Reason::OriginalUncertain));
                }
                let readback = owners.reconcile_or_fence(&claim);
                settle(state, &claim, readback)
            }),
            Step::Dispatch(claim) => self.update(|state| {
                let Some(intent) = find_claim(state, &claim) else {
                    return Ok(held(Reason::OriginalUncertain));
                };
                if let Some(result) = current_fence(owners, &state.catalogue, intent) {
                    // Admission never started. Keep the claimed identity for owner reconciliation.
                    return Ok(result);
                }
                // The catalogue writer transaction fences local state until provider admission.
                // The provider compares current owner authority and exact external coordinates atomically.
                let readback = owners.dispatch_if_current(&claim);
                settle(state, &claim, readback)
            }),
        }
    }

    /// Inspect current publisher/entry state without producing effects or exposing tokens.
    pub fn inspect(&self, claim: &Id) -> Result<Option<PublisherView>, Error> {
        let raw: String = self
            .store
            .query_row("SELECT value FROM m73_state WHERE id = 1", [], |row| {
                row.get(0)
            })
            .map_err(storage)?;
        let state: State = serde_json::from_str(&raw).map_err(corrupt)?;
        let Some(record) = state.catalogue.claim(claim) else {
            return Ok(None);
        };
        let entries = state
            .catalogue
            .entries
            .iter()
            .filter(|entry| &entry.claim == claim)
            .map(|entry| EntryView {
                entry: entry.id.clone(),
                revision: entry.revision,
                phase: entry.phase,
                candidate: entry.candidate.as_ref().map(|item| item.pin.clone()),
                offering: entry.offering.clone(),
                historical_offerings: entry.previous_offerings.clone(),
                is_served: entry.offering.as_ref().is_some_and(|offering| {
                    matches!(offering.condition, Condition::Listed | Condition::Advisory)
                        && (record.phase == Phase::Claimed
                            || (record.phase == Phase::Left && offering.continuation.is_some()))
                }),
            })
            .collect();
        Ok(Some(PublisherView {
            claim: claim.clone(),
            name: record.name.clone(),
            original_owner: record.original.clone(),
            owner: record.owner.clone(),
            revision: record.revision,
            phase: record.phase,
            entries,
        }))
    }
}

fn current_fence(
    owners: &mut impl Owners,
    catalogue: &Catalogue,
    intent: &Intent,
) -> Option<Delivery> {
    if let Err(rejection) =
        machine::validate_effect(catalogue, &intent.permission.request, intent.expected)
    {
        return Some(held(rejection.reason));
    }
    match owners.permission(&intent.permission.request) {
        Read::Verified(permission) if permission == intent.permission => None,
        Read::Verified(_) | Read::Conflicting => Some(held(Reason::ProviderFenceMoved)),
        Read::Unavailable => Some(held(Reason::ProviderFenceUnavailable)),
    }
}

enum Step {
    Return(Delivery),
    Dispatch(DispatchClaim),
    Read(DispatchClaim),
}

fn find_claim<'a>(state: &'a State, claim: &DispatchClaim) -> Option<&'a Intent> {
    state.intents.iter().find(|intent| {
        intent.key == claim.key
            && matches!(&intent.state, IntentState::Claimed(active) if active.as_ref() == claim)
    })
}

fn project_event(input: &Ingress) -> Vec<ProjectedEvent> {
    match input.event {
        Event::E001Proof { .. } | Event::E001Disposition { .. } => Vec::new(),
        _ => vec![ProjectedEvent {
            occurrence: input.occurrence.clone(),
            request: input.request.clone(),
            scope: input.scope.clone(),
            event: input.event.clone(),
        }],
    }
}

#[implements("FR-1627-AC-2", "FR-1627-AC-4")]
fn project_channel_evidence(
    input: &Ingress,
    catalogue: &Catalogue,
) -> Result<Vec<OriginalEvidence>, Error> {
    match &input.event {
        Event::E296 { .. } | Event::E297 { .. } | Event::E298 { .. } | Event::E299 { .. } => {}
        _ => return Ok(Vec::new()),
    }
    let entry = input.scope.entry.as_ref().ok_or_else(|| {
        Error::new(
            ErrorCode::StoredData,
            "applied listing channel has no entry subject",
        )
    })?;
    let Some(revision) = catalogue
        .revisions(&input.scope)
        .map_err(|_| {
            Error::new(
                ErrorCode::StoredData,
                "applied channel has no resulting entry revision",
            )
        })?
        .entry
    else {
        return Err(Error::new(
            ErrorCode::StoredData,
            "applied channel has no resulting entry revision",
        ));
    };
    // Retain the complete normalized, authenticated M73 ingress as the original channel
    // record. Board consumes these bytes opaquely and decodes them under M73's codec.
    let bytes = serde_json::to_vec(input).map_err(corrupt)?;
    if bytes.is_empty() || bytes.len() > 64 * 1024 {
        return Err(Error::new(
            ErrorCode::Input,
            "original channel ingress exceeds the Board evidence bound",
        ));
    }
    let evidence = OriginalEvidence {
        source: SubjectRevision {
            subject: QualifiedRef {
                kind: "catalogue_entry".into(),
                issuer: entry.issuer.clone(),
                issued_id: entry.id.clone(),
            },
            revision: revision.to_string(),
        },
        bytes,
    };
    evidence.validate().map_err(|error| {
        Error::new(
            ErrorCode::Input,
            format!("channel evidence does not satisfy the Board contract: {error}"),
        )
    })?;
    Ok(vec![evidence])
}

fn verify_review_custody(
    catalogue: &Catalogue,
    owners: &mut impl Owners,
    scope: &Scope,
    custody: &ReviewCustody,
) -> Option<Delivery> {
    let Some(item) = scope
        .entry
        .as_ref()
        .and_then(|id| catalogue.entry(id))
        .and_then(|entry| entry.candidate.as_ref())
    else {
        return Some(deliver(Decision::Refused {
            reason: Reason::InvalidReview,
        }));
    };
    let query = ReviewQuery {
        scope: scope.clone(),
        candidate: item.pin.proposal.clone(),
        head: item.pin.head.clone(),
        request: item.request.clone(),
        admission: item.admission.clone(),
    };
    match owners.review_custody(&query) {
        Read::Verified(readback) if &readback == custody => None,
        Read::Verified(_) | Read::Conflicting => Some(held(Reason::ConflictingEvidence)),
        Read::Unavailable => Some(held(Reason::EvidenceUnavailable)),
    }
}

fn check_ingress_joins(
    state: &mut State,
    owners: &mut impl Owners,
    input: &Ingress,
    facts: &Facts,
) -> Result<Option<Delivery>, Error> {
    let (witness, expected) = match facts {
        Facts::Submission {
            review: Some(custody),
            ..
        } => {
            return Ok(verify_review_custody(
                &state.catalogue,
                owners,
                &input.scope,
                custody,
            ));
        }
        Facts::Published {
            effect,
            receipt,
            history,
            version_clear,
            acceptance,
            ..
        } => {
            let Effect::Publish { pin, .. } = &effect.claim.permission.request.effect else {
                return Ok(Some(deliver(Decision::Refused {
                    reason: Reason::InvalidPublication,
                })));
            };
            if receipt != &effect.receipt {
                return Ok(Some(deliver(Decision::Refused {
                    reason: Reason::InvalidPublication,
                })));
            }
            (
                effect,
                Effect::Publish {
                    acceptance: acceptance.clone(),
                    pin: pin.clone(),
                    history: history.clone(),
                    version_clear: version_clear.clone(),
                },
            )
        }
        Facts::Cancelled {
            cancellation,
            effect,
        } => {
            if let Some(result) =
                verify_review_custody(&state.catalogue, owners, &input.scope, &cancellation.review)
            {
                return Ok(Some(result));
            }
            if cancellation.receipt != effect.receipt {
                return Ok(Some(deliver(Decision::Refused {
                    reason: Reason::InvalidStatus,
                })));
            }
            (
                effect,
                Effect::CancelCandidate {
                    plan: Box::new(cancellation.plan()),
                },
            )
        }
        _ => return Ok(None),
    };
    let scope = &witness.claim.permission.request;
    if scope.effect != expected
        || scope.original != input.request
        || scope.scope != input.scope
        || witness.claim.key.original != input.request
    {
        return Ok(Some(deliver(Decision::Refused {
            reason: Reason::WrongScope,
        })));
    }
    if let Some(original) = committed(state, &witness.claim) {
        return Ok((original != witness.as_ref()).then(|| held(Reason::ConflictingEvidence)));
    }
    if find_claim(state, &witness.claim).is_none() {
        return Ok(Some(held(Reason::OriginalUncertain)));
    }
    match owners.reconcile_or_fence(&witness.claim) {
        Read::Verified(ProviderOutcome::Committed { effect }) if effect == *witness => {
            let result = settle(
                state,
                &witness.claim,
                Read::Verified(ProviderOutcome::Committed { effect }),
            )?;
            Ok((!matches!(result.result, Decision::Committed { .. })).then_some(result))
        }
        Read::Verified(_) | Read::Conflicting => Ok(Some(held(Reason::ConflictingEvidence))),
        Read::Unavailable => Ok(Some(held(Reason::OriginalUncertain))),
    }
}

fn committed<'a>(state: &'a State, claim: &DispatchClaim) -> Option<&'a EffectWitness> {
    state.intents.iter().find_map(|intent| match &intent.state {
        IntentState::Committed(effect) if effect.claim == *claim => Some(effect.as_ref()),
        _ => None,
    })
}

fn settle(
    state: &mut State,
    claim: &DispatchClaim,
    readback: Read<ProviderOutcome>,
) -> Result<Delivery, Error> {
    let intent = state
        .intents
        .iter_mut()
        .find(|intent| intent.key == claim.key)
        .ok_or_else(|| Error::new(ErrorCode::StoredData, "original effect disappeared"))?;
    if let IntentState::Committed(effect) = &intent.state {
        return Ok(replay(Decision::Committed {
            receipt: effect.receipt.clone(),
        }));
    }
    if !matches!(&intent.state, IntentState::Claimed(current) if current.as_ref() == claim) {
        return Ok(held(Reason::OriginalUncertain));
    }
    let Read::Verified(result) = readback else {
        return Ok(held(match readback {
            Read::Conflicting => Reason::ConflictingEvidence,
            _ => Reason::OriginalUncertain,
        }));
    };
    let result_claim = match &result {
        ProviderOutcome::Committed { effect } if effect.receipt.valid() => &effect.claim,
        ProviderOutcome::NoEffect {
            claim,
            receipt,
            admission_fence,
        } if receipt.valid() && admission_fence.valid() => claim.as_ref(),
        _ => return Ok(held(Reason::ConflictingEvidence)),
    };
    if result_claim != claim {
        return Ok(held(Reason::ConflictingEvidence));
    }
    let outcome = match &result {
        ProviderOutcome::Committed { effect } => {
            if let Effect::RequestReview { pin } = &claim.permission.request.effect {
                let Some(admission) = effect.admission.as_ref().filter(|admission| {
                    admission.candidate == pin.proposal
                        && admission.head == pin.head
                        && admission.round > 0
                        && admission.review.valid()
                        && admission.request == claim.key.original
                }) else {
                    return Ok(held(Reason::ConflictingEvidence));
                };
                let scope = &claim.permission.request.scope;
                if let Some(candidate) = scope
                    .entry
                    .as_ref()
                    .and_then(|id| {
                        state
                            .catalogue
                            .entries
                            .iter_mut()
                            .find(|entry| &entry.id == id)
                    })
                    .and_then(|entry| entry.candidate.as_mut())
                    .filter(|candidate| {
                        candidate.pin == *pin && candidate.request == admission.request
                    })
                {
                    candidate.admission = Some(admission.clone());
                }
            } else if effect.admission.is_some() {
                return Ok(held(Reason::ConflictingEvidence));
            }
            intent.state = IntentState::Committed(effect.clone());
            deliver(Decision::Committed {
                receipt: effect.receipt.clone(),
            })
        }
        ProviderOutcome::NoEffect { .. } => {
            intent.state = IntentState::Ready;
            held(Reason::VerifiedNoEffect)
        }
    };
    intent.attempts.push(result);
    Ok(outcome)
}

fn original_intent<'a>(intents: &'a [Intent], request: &EffectRequest) -> Option<&'a Intent> {
    intents.iter().find(|intent| {
        intent.key.original == request.original
            && std::mem::discriminant(&intent.permission.request.effect)
                == std::mem::discriminant(&request.effect)
    })
}

fn insert_intent(
    intents: &mut Vec<Intent>,
    permission: Permission,
    expected: Revisions,
    after: Option<IntentKey>,
) -> Result<IntentKey, Rejection> {
    if let Some(original) = original_intent(intents, &permission.request) {
        return if original.permission == permission
            && original.expected == expected
            && original.after == after
        {
            Ok(original.key.clone())
        } else {
            Err(machine::refuse(Reason::IdentityConflict))
        };
    }
    let key = IntentKey {
        original: permission.request.original.clone(),
        permission: permission.reference.clone(),
    };
    if intents.iter().any(|intent| {
        intent.key == key
            || (intent.permission.provider == permission.provider
                && intent.permission.provider_key == permission.provider_key)
            || (intent.key.original == key.original && after.as_ref() != Some(&intent.key))
    }) {
        return Err(machine::refuse(Reason::IdentityConflict));
    }
    intents.push(Intent {
        key: key.clone(),
        permission,
        expected,
        after,
        state: IntentState::Ready,
        attempts: Vec::new(),
        attempt: 0,
    });
    Ok(key)
}

fn valid_authority(authority: &Authority, input: &Ingress) -> bool {
    authority.scope == input.scope
        && authority.grant.valid()
        && authority.grant_revision > 0
        && authority.actor.valid()
        && authority.policy.valid()
        && authority.role == machine::role(&input.event)
        && input.producer.valid()
        && input.occurrence.valid()
        && input.producer.issuer == input.occurrence.issuer
}

fn unavailable_reason(input: &Ingress) -> Reason {
    match input.event {
        Event::E001Disposition { .. } | Event::E295V1 { .. } | Event::E295V2 { .. } => {
            Reason::PublisherDispositionUnbound
        }
        _ => Reason::EvidenceUnavailable,
    }
}

fn record_result(state: &mut State, input: &Ingress, delivery: Delivery) -> Delivery {
    if let Some(record) = state
        .ingress
        .iter_mut()
        .find(|item| item.original.occurrence == input.occurrence)
    {
        record.attempts.push(delivery.result.clone());
        if !matches!(delivery.result, Decision::Held { .. }) {
            record.settled = Some(delivery.result.clone());
        }
    } else {
        let settled =
            (!matches!(delivery.result, Decision::Held { .. })).then(|| delivery.result.clone());
        state.ingress.push(Received {
            original: input.clone(),
            attempts: vec![delivery.result.clone()],
            settled,
        });
    }
    delivery
}

fn rejected(rejection: Rejection) -> Delivery {
    if rejection.pending {
        held(rejection.reason)
    } else {
        deliver(Decision::Refused {
            reason: rejection.reason,
        })
    }
}
fn held(reason: Reason) -> Delivery {
    deliver(Decision::Held { reason })
}
fn deliver(result: Decision) -> Delivery {
    Delivery {
        replay: false,
        result,
    }
}
fn replay(result: Decision) -> Delivery {
    Delivery {
        replay: true,
        result,
    }
}
fn storage(error: rusqlite::Error) -> Error {
    Error::new(ErrorCode::Store, error.to_string())
}
fn corrupt(error: serde_json::Error) -> Error {
    Error::new(ErrorCode::StoredData, error.to_string())
}

#[cfg(test)]
mod projection_tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::m73::machine::Entry;
    use ix_trace_rs::trace;

    fn id(value: &str) -> Id {
        Id {
            issuer: "agent-ix/agent-plugins".into(),
            id: value.into(),
        }
    }

    fn ingress(event: Event) -> Ingress {
        Ingress {
            occurrence: id("occurrence"),
            request: id("request"),
            producer: id("producer"),
            scope: Scope {
                claim: id("claim"),
                entry: Some(id("entry")),
                expected: Revisions {
                    claim: Some(3),
                    entry: Some(8),
                    status: None,
                },
            },
            occurred_at: "2027-01-01T00:00:00Z".into(),
            event,
        }
    }

    fn catalogue() -> Catalogue {
        Catalogue {
            claims: vec![],
            entries: vec![Entry {
                id: id("entry"),
                claim: id("claim"),
                revision: 14,
                phase: Phase::Listed,
                candidate: None,
                offering: None,
                previous_candidates: vec![],
                previous_offerings: vec![],
            }],
            statuses: vec![],
        }
    }

    #[test]
    #[trace("FR-1627-AC-4")]
    fn listing_channels_keep_original_ingress_and_resulting_entry_revision() {
        let events = [
            Event::E296 {
                pin: Pin {
                    proposal: id("proposal"),
                    author: id("author"),
                    catalogue: id("catalogue"),
                    base: String::new(),
                    head: String::new(),
                    source: id("source"),
                    source_commit: String::new(),
                    source_tree: String::new(),
                    manifest_tree: String::new(),
                    index_tree: String::new(),
                    release: Release {
                        module: String::new(),
                        version: String::new(),
                        artifacts: BTreeSet::new(),
                    },
                },
            },
            Event::E297 {
                review: id("review"),
                assessment: id("assessment"),
            },
            Event::E298 {
                acceptance: id("acceptance"),
                publication: id("publication"),
            },
            Event::E299 {
                receipt: id("receipt"),
                action: StatusAction::Advisory,
            },
        ];
        for event in events {
            let input = ingress(event);
            let channels = project_channel_evidence(&input, &catalogue()).unwrap();
            assert_eq!(channels.len(), 1);
            assert_eq!(channels[0].source.subject.kind, "catalogue_entry");
            assert_eq!(channels[0].source.subject.issuer, "agent-ix/agent-plugins");
            assert_eq!(channels[0].source.subject.issued_id, "entry");
            assert_eq!(channels[0].source.revision, "14");
            assert_eq!(
                serde_json::from_slice::<Ingress>(&channels[0].bytes).unwrap(),
                input
            );
            assert!(channels[0].bytes.len() <= 64 * 1024);
        }
    }

    #[test]
    #[trace("FR-1627-AC-2", "FR-1627-AC-4")]
    fn schema_one_applied_decision_without_channel_evidence_reopens_and_replays() {
        struct ReplayOwner(Authority);

        impl Owners for ReplayOwner {
            fn authenticate_ingress(&mut self, _input: &Ingress) -> Read<Authority> {
                Read::Verified(self.0.clone())
            }

            fn ingress(&mut self, _input: &Ingress) -> Read<VerifiedIngress> {
                Read::Unavailable
            }

            fn permission(&mut self, _request: &EffectRequest) -> Read<Permission> {
                Read::Unavailable
            }

            fn reconcile_or_fence(&mut self, _claim: &DispatchClaim) -> Read<ProviderOutcome> {
                Read::Unavailable
            }

            fn review_custody(&mut self, _query: &ReviewQuery) -> Read<ReviewCustody> {
                Read::Unavailable
            }

            fn dispatch_if_current(&mut self, _claim: &DispatchClaim) -> Read<ProviderOutcome> {
                Read::Unavailable
            }
        }

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("m73.sqlite");
        let input = ingress(Event::E299 {
            receipt: id("receipt"),
            action: StatusAction::Advisory,
        });
        let applied = Decision::Applied {
            transitions: vec![Transition {
                row: "legacy-row".into(),
                subject: id("entry"),
                from: Phase::Listed,
                to: Phase::Listed,
            }],
            intents: Vec::new(),
            evidence: Vec::new(),
            events: Vec::new(),
            channel_evidence: Vec::new(),
        };
        let mut legacy = State::default();
        legacy.ingress.push(Received {
            original: input.clone(),
            attempts: Vec::new(),
            settled: Some(applied.clone()),
        });

        let mut legacy_value = serde_json::to_value(&legacy).unwrap();
        legacy_value["ingress"][0]["settled"]
            .as_object_mut()
            .map(|fields| fields.remove("channel_evidence"));
        let legacy_json = serde_json::to_string(&legacy_value).unwrap();

        let controller = Controller::open(&path).unwrap();
        controller
            .store
            .execute(
                "UPDATE m73_state SET value = ?1 WHERE id = 1",
                [legacy_json],
            )
            .unwrap();
        drop(controller);

        let mut controller = Controller::open(&path).unwrap();
        let mut owners = ReplayOwner(Authority {
            actor: id("actor"),
            role: machine::role(&input.event),
            grant: id("grant"),
            grant_revision: 1,
            policy: id("policy"),
            scope: input.scope.clone(),
        });
        let replayed = controller.observe(&mut owners, &input).unwrap();
        assert!(replayed.replay);
        assert_eq!(replayed.result, applied);
    }

    #[test]
    #[trace("FR-1627-AC-2", "FR-1627-AC-4")]
    fn listing_channel_rejects_a_subject_outside_the_board_contract() {
        let long_id = "x".repeat(4097);
        let mut input = ingress(Event::E299 {
            receipt: id("receipt"),
            action: StatusAction::Advisory,
        });
        input.scope.entry = Some(id(&long_id));
        let mut catalogue = catalogue();
        catalogue.entries[0].id = id(&long_id);

        assert!(project_channel_evidence(&input, &catalogue).is_err());
    }
}
