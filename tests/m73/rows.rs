use std::collections::BTreeSet;

use agent_plugins_m73::m73::*;
use ix_trace_rs::trace;

use crate::lab::*;

struct DeclaredRow<'a> {
    from: Phase,
    to: Phase,
    identity: &'a str,
    guard: &'a str,
}

fn rows() -> impl Iterator<Item = DeclaredRow<'static>> {
    let source = include_str!("../../spec/machines/publisher-listing/machine.md");
    let (_, table) = source.split_once("## Transitions\n").unwrap();
    table
        .lines()
        .filter(|line| line.starts_with("| "))
        .skip(1)
        .map(|line| {
            let mut fields = line.split('|').map(str::trim).skip(1);
            let phase =
                |raw| serde_json::from_value(serde_json::Value::String(String::from(raw))).unwrap();
            DeclaredRow {
                from: phase(fields.next().unwrap()),
                to: phase(fields.next().unwrap()),
                identity: fields.next().unwrap(),
                guard: fields.next().unwrap(),
            }
        })
}

fn publisher_input(lab: &mut Lab, label: &str, event: Event, facts: Facts) -> Delivery {
    let input = ingress(label, scope(Some(lab.view().revision), None), event);
    lab.observe(&input, Role::Maintainer, id("maintainer"), Some(facts))
}

fn existing_status(row: &DeclaredRow<'_>) -> Option<StatusAction> {
    match (row.from, row.guard, row.to) {
        (Phase::Advisory, _, _) => Some(StatusAction::Advisory),
        (Phase::Blocked, _, _) => Some(StatusAction::Blocked),
        (
            Phase::Reviewing | Phase::Accepted,
            "g_review_reject_advisory" | "g_withdraw_candidate_advisory",
            _,
        ) => Some(StatusAction::Advisory),
        (
            Phase::Reviewing | Phase::Accepted,
            "g_review_reject_blocked" | "g_withdraw_candidate_blocked" | "g_prior_restore",
            _,
        ) => Some(StatusAction::Blocked),
        _ => None,
    }
}

fn needs_offer(row: &DeclaredRow<'_>) -> bool {
    matches!(row.from, Phase::Listed | Phase::Advisory | Phase::Blocked)
        || matches!(
            row.guard,
            "g_review_reject_listed"
                | "g_review_reject_advisory"
                | "g_review_reject_blocked"
                | "g_prior_advisory"
                | "g_prior_block"
                | "g_prior_restore"
                | "g_withdraw_candidate_listed"
                | "g_withdraw_candidate_advisory"
                | "g_withdraw_candidate_blocked"
        )
}

fn reserve(lab: &mut Lab) -> Delivery {
    let (input, facts) = opening("reserve");
    lab.observe(&input, Role::Publisher, owner().account, Some(facts))
}

fn prove(lab: &mut Lab) -> Delivery {
    let (input, facts) = claim_proof();
    lab.observe(
        &input,
        Role::CatalogueController,
        id("controller"),
        Some(facts),
    )
}

fn custody(input: &Ingress, pin: &Pin, admission: Option<ReviewAdmission>) -> ReviewCustody {
    match admission {
        Some(review) => ReviewCustody::Settled {
            original: id("owning-review-settlement"),
            review: review.review,
            round: review.round,
            candidate: pin.proposal.clone(),
            request: input.request.clone(),
            head: pin.head.clone(),
            findings: BTreeSet::new(),
            posting: id("settled-posting"),
        },
        None => ReviewCustody::NoReview {
            original: id("owning-no-review"),
            candidate: pin.proposal.clone(),
            request: input.request.clone(),
            head: pin.head.clone(),
        },
    }
}

struct Scenario {
    lab: Lab,
    original: Option<Pin>,
    pending: Option<(Ingress, Pin, Option<Id>)>,
}

impl Scenario {
    fn new(row: &DeclaredRow<'_>) -> Self {
        let mut lab = Lab::new();
        match row.from {
            Phase::Unopened => {
                return Self {
                    lab,
                    original: None,
                    pending: None,
                };
            }
            Phase::Proposed => {
                applied(reserve(&mut lab), Phase::Proposed);
            }
            Phase::ClaimPending => {
                applied(reserve(&mut lab), Phase::Proposed);
                applied(prove(&mut lab), Phase::ClaimPending);
            }
            _ => lab.active(),
        }
        let original = needs_offer(row).then(|| lab.listing('1'));
        if let Some(action) = existing_status(row) {
            let history = history(original.as_ref().map(|pin| pin.release.clone()));
            lab.status(
                action,
                "fixture-prior-status",
                history,
                if action == StatusAction::Advisory {
                    Phase::Advisory
                } else {
                    Phase::Blocked
                },
            );
        }
        let pending = matches!(row.from, Phase::Reviewing | Phase::Accepted).then(|| {
            let candidate = pin("2.0.0", '2');
            let history = history(original.as_ref().map(|pin| pin.release.clone()));
            let (submission, _) = lab.submit(&candidate, "fixture-candidate", None, history);
            let acceptance = if row.from == Phase::Accepted {
                Some(lab.accept(&submission, &candidate, "fixture-review"))
            } else {
                None
            };
            (submission, candidate, acceptance)
        });
        Self {
            lab,
            original,
            pending,
        }
    }

    fn run(&mut self, row: &DeclaredRow<'_>) -> Delivery {
        let lab = &mut self.lab;
        let history = history(self.original.as_ref().map(|pin| pin.release.clone()));
        match row.guard {
            "g_claim_create" => reserve(lab),
            "g_claim_proof" => prove(lab),
            "g_claim_recorded" | "g_e295_activated" => {
                let (input, facts) = activation(row.guard == "g_e295_activated");
                lab.observe(&input, Role::Maintainer, id("maintainer"), Some(facts))
            }
            "g_claim_refused" => {
                let decision = id("refusal-decision");
                publisher_input(
                    lab,
                    "refuse-claim",
                    Event::E001Disposition {
                        decision: decision.clone(),
                        disposition: PublisherAction::ClaimRefused,
                    },
                    Facts::Publisher {
                        decision,
                        revision: 3,
                        outcome: PublisherOutcome::ClaimRefused {
                            proof: id("exact-proof"),
                            original_attempt: id("request-reserve"),
                            reason: "claim refused independently".into(),
                        },
                    },
                )
            }
            "g_publisher_remove" | "g_e295_removed" => {
                let decision = id("removal-decision");
                let mut input = ingress(
                    "depart",
                    scope(Some(lab.view().revision), None),
                    Event::E001Disposition {
                        decision: decision.clone(),
                        disposition: PublisherAction::Removed,
                    },
                );
                if row.guard == "g_e295_removed" {
                    input.event = Event::E295V2 {
                        payload: E295Payload {
                            occurred_at: input.occurred_at.clone(),
                            claim: claim_id(),
                            claim_revision: 4,
                            request: input.request.clone(),
                            evidence: vec![decision.clone()],
                            disposition: E295Disposition::Removed {
                                previous_owner: owner(),
                            },
                        },
                    };
                }
                let outcome = if row.from == Phase::Claimed {
                    PublisherOutcome::VoluntaryDeparture {
                        previous: owner(),
                        catalogue: catalogue(None),
                        offerings: vec![],
                    }
                } else {
                    PublisherOutcome::CancelReservation {
                        reservation: id("request-reserve"),
                        no_prior_owner: id("complete-absent-owner"),
                    }
                };
                lab.observe(
                    &input,
                    Role::Maintainer,
                    id("maintainer"),
                    Some(Facts::Publisher {
                        decision,
                        revision: lab.view().revision + 1,
                        outcome,
                    }),
                )
            }
            "g_publisher_move" => {
                let previous = owner();
                let current = Owner {
                    account: previous.account.clone(),
                    source: id("moved-source"),
                };
                publisher_input(
                    lab,
                    "move",
                    Event::E295V1 {
                        previous_owner: previous.clone(),
                        current_owner: current.clone(),
                    },
                    Facts::Publisher {
                        decision: id("move-decision"),
                        revision: 4,
                        outcome: PublisherOutcome::SourceMoved {
                            proof: id("move-proof"),
                            previous,
                            current,
                            catalogue: catalogue(None),
                        },
                    },
                )
            }
            "g_submit" => {
                lab.submit(&pin("3.0.0", '3'), "submit", None, history);
                lab.last_delivery.clone().unwrap()
            }
            "g_revision_replace" => {
                let (previous, pin, _) = self.pending.as_ref().unwrap();
                let admission = lab.admitted(previous);
                lab.submit(
                    &crate::lab::pin("3.0.0", '3'),
                    "replace",
                    Some(custody(previous, pin, Some(admission))),
                    history,
                );
                lab.last_delivery.clone().unwrap()
            }
            "g_review_accept" => {
                let (submission, pin, _) = self.pending.as_ref().unwrap();
                lab.accept(submission, pin, "approve");
                lab.last_delivery.clone().unwrap()
            }
            "g_review_reject_claimed"
            | "g_review_reject_listed"
            | "g_review_reject_advisory"
            | "g_review_reject_blocked" => {
                let (submission, pin, _) = self.pending.as_ref().unwrap();
                let prior =
                    lab.entry()
                        .offering
                        .map_or(EarlierOffering::Absent { history }, |offering| {
                            EarlierOffering::Present {
                                offering: Box::new(offering),
                                evidence: id("prior-proof"),
                            }
                        });
                let (input, facts) = lab.assessment(
                    submission,
                    pin,
                    "reject",
                    ReviewResult::Refused {
                        findings: BTreeSet::from([id("finding")]),
                    },
                    prior,
                );
                lab.observe(
                    &input,
                    Role::IndependentReviewer,
                    id("independent-reviewer"),
                    Some(facts),
                )
            }
            "g_publish" => {
                let (_, pin, acceptance) = self.pending.as_ref().unwrap();
                lab.publish(pin, acceptance.clone().unwrap(), "publish", history);
                lab.last_delivery.clone().unwrap()
            }
            "g_advisory" | "g_block" | "g_restore" | "g_withdraw_listing" | "g_prior_advisory"
            | "g_prior_block" | "g_prior_restore" => {
                let action = match row.guard {
                    "g_advisory" | "g_prior_advisory" => StatusAction::Advisory,
                    "g_block" | "g_prior_block" => StatusAction::Blocked,
                    "g_restore" | "g_prior_restore" => StatusAction::Restored,
                    _ => StatusAction::Withdrawn,
                };
                lab.status(action, "scoped-status", history, row.to);
                lab.last_delivery.clone().unwrap()
            }
            "g_withdraw_entry"
            | "g_withdraw_candidate_listed"
            | "g_withdraw_candidate_advisory"
            | "g_withdraw_candidate_blocked" => {
                let (submission, pin, _) = self.pending.as_ref().unwrap();
                let pre_review = row.guard == "g_withdraw_entry" && row.from == Phase::Reviewing;
                let admitted = (!pre_review).then(|| lab.admitted(submission));
                let scope = lab.entry().offering.map_or(
                    CancellationScope::WholeEntry {
                        history,
                        withdrawn: vec![],
                    },
                    |offering| CancellationScope::CandidateOnly {
                        retained: Box::new(offering),
                        custody: id("original-status"),
                    },
                );
                let receipt = id("receipt-request-cancel");
                let input = ingress(
                    "cancel",
                    lab.entry_scope(),
                    Event::E299 {
                        receipt: receipt.clone(),
                        action: StatusAction::Withdrawn,
                    },
                );
                lab.cancel(
                    &input,
                    Cancellation {
                        receipt,
                        request: input.request.clone(),
                        candidate: pin.proposal.clone(),
                        candidate_head: pin.head.clone(),
                        candidate_request: submission.request.clone(),
                        review: custody(submission, pin, admitted),
                        scope,
                    },
                )
            }
            other => panic!("missing production case for {other}"),
        }
    }
}

#[test]
#[trace("FR-1627-AC-1", "FR-1627-AC-2", "FR-1627-AC-3", "FR-1627-AC-4")]
fn published_table_cases_select_the_exact_edge_from_original_ingress() {
    let declared: Vec<_> = rows().collect();
    assert_eq!(declared.len(), 49);
    for row in declared {
        let mut scenario = Scenario::new(&row);
        let delivery = scenario.run(&row);
        assert!(!delivery.replay, "{}", row.identity);
        let Decision::Applied {
            transitions,
            intents,
            events,
            ..
        } = delivery.result
        else {
            panic!("{}: {delivery:?}", row.identity);
        };
        assert!(
            transitions.contains(&Transition {
                row: row.identity.into(),
                subject: if row.identity.starts_with("t20") && row.from != Phase::Claimed
                    || !matches!(
                        row.guard,
                        "g_claim_create"
                            | "g_claim_proof"
                            | "g_claim_recorded"
                            | "g_e295_activated"
                            | "g_claim_refused"
                            | "g_publisher_remove"
                            | "g_e295_removed"
                            | "g_publisher_move"
                    ) {
                    entry_id()
                } else {
                    claim_id()
                },
                from: row.from,
                to: row.to
            }),
            "{}: {transitions:?}",
            row.identity
        );
        assert_eq!(
            intents.len(),
            match row.guard {
                "g_submit" => 1,
                "g_revision_replace" => 2,
                _ => 0,
            },
            "{} effect count",
            row.identity
        );
        let publisher = scenario.lab.view();
        let projection = if transitions
            .iter()
            .any(|edge| edge.row == row.identity && edge.subject == entry_id())
        {
            publisher.entries.first().unwrap().phase
        } else {
            publisher.phase
        };
        assert_eq!(projection, row.to, "{} persisted phase", row.identity);
        match row.guard {
            "g_claim_proof" | "g_claim_recorded" | "g_claim_refused" | "g_publisher_remove" => {
                assert!(events.is_empty())
            }
            _ => assert_eq!(events.len(), 1, "{} event count", row.identity),
        }
        if matches!(row.guard, "g_submit" | "g_revision_replace") {
            assert_eq!(
                scenario.lab.entry().candidate.unwrap().release.version,
                "3.0.0"
            );
        }
        if row.guard.starts_with("g_withdraw_candidate_")
            || row.guard.starts_with("g_review_reject_")
        {
            let entry = scenario.lab.entry();
            assert!(entry.candidate.is_none());
            assert_eq!(
                entry.offering.as_ref().map(|offer| offer.release.clone()),
                scenario.original.map(|original| original.release)
            );
            assert_eq!(
                entry.is_served,
                matches!(row.to, Phase::Listed | Phase::Advisory)
            );
        }
        if row.guard == "g_publisher_move" {
            assert_eq!(publisher.owner.source, id("moved-source"));
        }
    }
}
