#[path = "m73/lab.rs"]
mod lab;

use agent_plugins_m73::m73::*;
use ix_trace_rs::trace;
use lab::*;

#[test]
#[trace("FR-1627-AC-1", "FR-1627-AC-2")]
fn same_original_recovers_and_settled_observation_stays_immutable() {
    let mut lab = Lab::new();
    let (reserve, facts) = opening("reserve");
    applied(
        lab.observe(
            &reserve,
            Role::CatalogueController,
            id("controller"),
            Some(facts),
        ),
        Phase::Proposed,
    );
    let (input, facts) = claim_proof();
    check_held(
        lab.observe(&input, Role::CatalogueController, id("controller"), None),
        Reason::EvidenceUnavailable,
    );
    let mut changed = input.clone();
    changed.occurred_at = "2027-01-02T00:00:00Z".into();
    check_refused(
        lab.observe(
            &changed,
            Role::CatalogueController,
            id("controller"),
            Some(facts.clone()),
        ),
        Reason::IdentityConflict,
    );
    lab.reopen();
    let appended = lab.observe(
        &input,
        Role::CatalogueController,
        id("controller"),
        Some(facts),
    );
    applied(appended.clone(), Phase::ClaimPending);
    let (input2, facts2) = activation(false);
    applied(
        lab.observe(&input2, Role::Maintainer, id("maintainer"), Some(facts2)),
        Phase::Claimed,
    );
    lab.reopen();
    let replayed = lab.observe(&input, Role::CatalogueController, id("controller"), None);
    assert!(replayed.replay);
    assert_eq!(replayed.result, appended.result);
    assert_eq!(lab.view().revision, 3);
    assert_eq!(lab.owners.calls, 0);
}

#[test]
#[trace("FR-1627-AC-2")]
fn e001_and_e295_project_one_original_in_either_delivery_order() {
    for first_v2 in [false, true] {
        let mut lab = Lab::new();
        let (reserve, facts) = opening("reserve");
        applied(
            lab.observe(
                &reserve,
                Role::CatalogueController,
                id("controller"),
                Some(facts),
            ),
            Phase::Proposed,
        );
        let (proof, facts) = claim_proof();
        applied(
            lab.observe(
                &proof,
                Role::CatalogueController,
                id("controller"),
                Some(facts),
            ),
            Phase::ClaimPending,
        );
        let (first, facts) = activation(first_v2);
        let settlement = lab.observe(&first, Role::Maintainer, id("maintainer"), Some(facts));
        applied(settlement.clone(), Phase::Claimed);
        let (second, facts) = activation(!first_v2);
        let readback = lab.observe(&second, Role::Maintainer, id("maintainer"), Some(facts));
        assert!(readback.replay);
        assert_eq!(readback.result, settlement.result);
        lab.reopen();
        assert!(
            lab.observe(&second, Role::Maintainer, id("maintainer"), None)
                .replay
        );
        assert_eq!(lab.view().revision, 3);
        assert_eq!(lab.owners.calls, 0);
    }
}

#[test]
#[trace("FR-1627-AC-1", "FR-1627-AC-2")]
fn competing_name_and_source_and_unauthenticated_ingress_cannot_reserve() {
    let mut lab = Lab::new();
    let (reserve, facts) = opening("reserve");
    check_held(
        lab.controller.observe(&mut lab.owners, &reserve).unwrap(),
        Reason::AuthorityUnavailable,
    );
    applied(
        lab.observe(
            &reserve,
            Role::CatalogueController,
            id("controller"),
            Some(facts),
        ),
        Phase::Proposed,
    );
    for name in ["acme", "other"] {
        let mut competing = ingress(
            name,
            scope(None, None),
            Event::E294 {
                name: name.into(),
                owner: owner(),
            },
        );
        competing.scope.claim = id(name);
        let facts = Facts::Reservation {
            catalogue_proof: id("authority"),
            history: id("history"),
            name: name.into(),
            owner: owner(),
        };
        check_refused(
            lab.observe(
                &competing,
                Role::CatalogueController,
                id("controller"),
                Some(facts),
            ),
            Reason::Reserved,
        );
        assert!(
            lab.controller
                .inspect(&competing.scope.claim)
                .unwrap()
                .is_none()
        );
    }
}

#[test]
#[trace("FR-1627-AC-1", "FR-1627-AC-3")]
fn rejected_or_cancelled_candidate_keeps_original_block_and_targeted_restoration() {
    let mut lab = Lab::new();
    lab.active();
    let original = lab.listing('1');
    let replacement = pin("2.0.0", '2');
    let (candidate, _) = lab.submit(
        &replacement,
        "replacement",
        None,
        history([original.release.clone()]),
    );
    let block = lab.status(
        StatusAction::Blocked,
        "emergency-block",
        history([original.release.clone()]),
        Phase::Reviewing,
    );
    assert!(!lab.entry().is_served);
    let prior = lab.entry().offering.unwrap();
    let (reject, facts) = lab.assessment(
        &candidate,
        &replacement,
        "reject",
        ReviewResult::Refused {
            findings: Default::default(),
        },
        EarlierOffering::Present {
            offering: Box::new(prior),
            evidence: id("status-readback"),
        },
    );
    applied(
        lab.observe(
            &reject,
            Role::IndependentReviewer,
            id("independent-reviewer"),
            Some(facts),
        ),
        Phase::Blocked,
    );
    let (candidate, _) = lab.submit(
        &replacement,
        "resubmit",
        None,
        history([original.release.clone()]),
    );
    lab.accept(&candidate, &replacement, "independent-fixed-version");
    let receipt = id("candidate-only");
    let input = ingress(
        "cancel",
        lab.entry_scope(),
        Event::E299 {
            receipt: receipt.clone(),
            action: StatusAction::Withdrawn,
        },
    );
    check_held(
        lab.observe(&input, Role::Maintainer, id("maintainer"), None),
        Reason::EvidenceUnavailable,
    );
    let prior = lab.entry().offering.unwrap();
    let facts = Facts::Cancelled {
        cancellation: Cancellation {
            receipt,
            request: input.request.clone(),
            candidate: replacement.proposal.clone(),
            candidate_head: replacement.head,
            candidate_request: candidate.request.clone(),
            review: ReviewCustody::Settled {
                original: id("cancelled-original-review"),
                review: id("review-independent-fixed-version"),
                round: 1,
                candidate: replacement.proposal,
                request: candidate.request,
                findings: Default::default(),
                posting: id("settled-posting"),
            },
            scope: CancellationScope::CandidateOnly {
                retained: Box::new(prior),
                custody: id("original-custody"),
            },
        },
    };
    lab.reopen();
    applied(
        lab.observe(&input, Role::Maintainer, id("maintainer"), Some(facts)),
        Phase::Blocked,
    );
    assert_eq!(
        lab.entry().offering.unwrap().status_receipt,
        Some(block.identity)
    );
    assert!(!lab.entry().is_served);
    lab.status(
        StatusAction::Restored,
        "restore-exact-block",
        history([original.release]),
        Phase::Listed,
    );
    assert!(lab.entry().is_served);
    assert_eq!(lab.owners.calls, 0);
}

#[test]
#[trace("FR-1627-AC-1", "FR-1627-AC-2", "FR-1627-AC-3")]
fn involuntary_departure_waits_for_superseded_historical_version() {
    let mut lab = Lab::new();
    lab.active();
    let old = lab.listing('1');
    let new = pin("2.0.0", '2');
    let (candidate, _) = lab.submit(&new, "new-version", None, history([old.release.clone()]));
    let acceptance = lab.accept(&candidate, &new, "new-review");
    lab.publish(
        &new,
        acceptance,
        "new-publication",
        history([old.release.clone()]),
    );
    let input = ingress(
        "remove",
        scope(Some(3), None),
        Event::E001Disposition {
            decision: id("remove-record"),
            disposition: PublisherAction::Removed,
        },
    );
    let current = status_receipt(
        id("current-advisory"),
        input.request.clone(),
        new.release.clone(),
        1,
        StatusAction::Advisory,
        None,
    );
    let older = status_receipt(
        id("old-block"),
        input.request.clone(),
        old.release.clone(),
        1,
        StatusAction::Blocked,
        None,
    );
    let facts = |dispositions| Facts::Publisher {
        decision: id("remove-record"),
        revision: 4,
        outcome: PublisherOutcome::InvoluntaryDeparture {
            previous: owner(),
            catalogue: catalogue(None),
            history: history([old.release.clone(), new.release.clone()]),
            dispositions,
        },
    };
    check_held(
        lab.observe(
            &input,
            Role::Maintainer,
            id("maintainer"),
            Some(facts(vec![current.clone()])),
        ),
        Reason::IncompleteHistory,
    );
    assert!(lab.entry().is_served);
    let committed = lab.observe(
        &input,
        Role::Maintainer,
        id("maintainer"),
        Some(facts(vec![current, older])),
    );
    applied(committed.clone(), Phase::Left);
    assert_eq!(lab.entry().offering.unwrap().condition, Condition::Advisory);
    assert_eq!(lab.view().revision, 4);
    assert_eq!(
        lab.observe(&input, Role::Maintainer, id("maintainer"), None)
            .result,
        committed.result
    );
}

#[test]
#[trace("FR-1627-AC-1", "FR-1627-AC-2")]
fn whole_entry_cancellation_can_settle_both_review_phases() {
    for accept in [false, true] {
        let mut lab = Lab::new();
        lab.active();
        let pin = pin("1.0.0", '1');
        let (candidate, _) = lab.submit(&pin, "proposal", None, history([]));
        if accept {
            lab.accept(&candidate, &pin, "accepted");
        }
        let receipt = id("full-cancellation");
        let cancelled = ingress(
            "cancel-whole",
            lab.entry_scope(),
            Event::E299 {
                receipt: receipt.clone(),
                action: StatusAction::Withdrawn,
            },
        );
        let facts = Facts::Cancelled {
            cancellation: Cancellation {
                receipt,
                request: cancelled.request.clone(),
                candidate: pin.proposal.clone(),
                candidate_head: pin.head,
                candidate_request: candidate.request.clone(),
                review: ReviewCustody::Settled {
                    original: id("settled-review"),
                    review: id(if accept {
                        "review-accepted"
                    } else {
                        "admitted-review"
                    }),
                    round: 1,
                    candidate: pin.proposal,
                    request: candidate.request,
                    findings: Default::default(),
                    posting: id("settled-posting"),
                },
                scope: CancellationScope::WholeEntry {
                    history: history([]),
                    withdrawn: vec![],
                },
            },
        };
        applied(
            lab.observe(&cancelled, Role::Maintainer, id("maintainer"), Some(facts)),
            Phase::Withdrawn,
        );
        assert!(lab.entry().candidate.is_none());
        assert!(!lab.entry().is_served);
    }
}

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-4")]
fn dispatch_claim_lost_reply_recovers_without_a_second_provider_call() {
    let mut lab = Lab::new();
    lab.active();
    let pin = pin("1.0.0", '1');
    let (_, original) = lab.submit(&pin, "candidate", None, history([]));
    lab.owners.mode = Mode::LostReply;
    check_held(
        lab.controller.drive(&mut lab.owners, &original).unwrap(),
        Reason::OriginalUncertain,
    );
    assert_eq!((lab.owners.calls, lab.owners.writes), (1, 1));
    lab.reopen();
    let settled = lab.controller.drive(&mut lab.owners, &original).unwrap();
    assert_eq!(
        settled.result,
        Decision::Committed {
            receipt: id("committed-original")
        }
    );
    assert!(
        lab.controller
            .drive(&mut lab.owners, &original)
            .unwrap()
            .replay
    );
    assert_eq!((lab.owners.calls, lab.owners.writes), (1, 1));
    assert_eq!(lab.entry().phase, Phase::Reviewing);
}

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-4")]
fn grant_changes_before_and_at_provider_admission_make_no_write() {
    for mode in [Mode::FenceMovesAfterClaim, Mode::ProviderRevoked] {
        let mut lab = Lab::new();
        lab.active();
        let pin = pin("1.0.0", '1');
        let (_, key) = lab.submit(&pin, "candidate", None, history([]));
        lab.owners.mode = mode;
        let before_provider = lab.owners.mode == Mode::FenceMovesAfterClaim;
        check_held(
            lab.controller.drive(&mut lab.owners, &key).unwrap(),
            if before_provider {
                Reason::ProviderFenceMoved
            } else {
                Reason::ConflictingEvidence
            },
        );
        assert_eq!(lab.owners.calls, usize::from(!before_provider));
        assert_eq!(lab.owners.writes, 0);
        lab.reopen();
        check_held(
            lab.controller.drive(&mut lab.owners, &key).unwrap(),
            Reason::OriginalUncertain,
        );
        assert_eq!(lab.owners.calls, usize::from(!before_provider));
    }
}

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-4")]
fn verified_no_effect_is_the_only_retry_path_and_reuses_identity() {
    let mut lab = Lab::new();
    lab.active();
    let pin = pin("1.0.0", '1');
    let (_, original) = lab.submit(&pin, "candidate", None, history([]));
    lab.owners.mode = Mode::NoEffectBeforeAdmission;
    check_held(
        lab.controller.drive(&mut lab.owners, &original).unwrap(),
        Reason::OriginalUncertain,
    );
    check_held(
        lab.controller.drive(&mut lab.owners, &original).unwrap(),
        Reason::VerifiedNoEffect,
    );
    lab.owners.mode = Mode::Normal;
    let result = lab.controller.drive(&mut lab.owners, &original).unwrap();
    assert_eq!(
        result.result,
        Decision::Committed {
            receipt: id("committed-original")
        }
    );
    assert_eq!((lab.owners.calls, lab.owners.writes), (2, 1));
    let ProviderOutcome::Committed { claim, .. } = &lab.owners.replies[0] else {
        panic!("missing original result")
    };
    assert_eq!(claim.key, original);
    assert_eq!(claim.attempt, 2);
}

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-3")]
fn a_move_fences_an_already_prepared_publication_and_invalidates_acceptance() {
    let mut lab = Lab::new();
    lab.active();
    let prior = lab.listing('1');
    let pin = pin("2.0.0", '2');
    let (submitted, _) = lab.submit(&pin, "replacement", None, history([prior.release.clone()]));
    let acceptance = lab.accept(&submitted, &pin, "replacement-review");
    let request = EffectRequest {
        original: id("publish-version-two"),
        scope: lab.entry_scope(),
        effect: Effect::Publish {
            acceptance,
            pin,
            history: history([prior.release.clone()]),
            version_clear: id("clear"),
        },
    };
    lab.owners.permission = Some(permit(&request));
    let result = lab.controller.prepare(&mut lab.owners, &request).unwrap();
    let Decision::Prepared { intent } = result.result else {
        panic!("{result:?}")
    };
    let previous = owner();
    let current = Owner {
        source: id("new-source"),
        account: previous.account.clone(),
    };
    let input = ingress(
        "same-account-move",
        scope(Some(3), None),
        Event::E295V1 {
            previous_owner: previous.clone(),
            current_owner: current.clone(),
        },
    );
    let facts = Facts::Publisher {
        decision: id("same-account-outcome"),
        revision: 4,
        outcome: PublisherOutcome::SourceMoved {
            proof: id("new-source-proof"),
            previous,
            current,
            catalogue: catalogue(None),
        },
    };
    let applied = lab.observe(&input, Role::Maintainer, id("maintainer"), Some(facts));
    let Decision::Applied { transitions, .. } = applied.result else {
        panic!("{applied:?}")
    };
    assert!(
        transitions
            .iter()
            .any(|edge| edge.from == Phase::Accepted && edge.to == Phase::Reviewing)
    );
    check_held(
        lab.controller.drive(&mut lab.owners, &intent).unwrap(),
        Reason::StaleRevision,
    );
    assert_eq!(lab.entry().offering.unwrap().release, prior.release);
    assert!(lab.entry().is_served);
    assert_eq!(lab.owners.calls, 0);
}

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-3")]
fn publication_requires_independent_current_review_and_keeps_the_old_block() {
    let mut lab = Lab::new();
    lab.active();
    let old = lab.listing('1');
    lab.status(
        StatusAction::Blocked,
        "block-old",
        history([old.release.clone()]),
        Phase::Blocked,
    );
    let new = pin("2.0.0", '2');
    let (submitted, _) = lab.submit(&new, "fix-version", None, history([old.release.clone()]));
    let (wrong, mut facts) = lab.assessment(
        &submitted,
        &new,
        "not-independent",
        ReviewResult::Accepted,
        EarlierOffering::Present {
            offering: Box::new(lab.entry().offering.unwrap()),
            evidence: id("offer-proof"),
        },
    );
    if let Facts::Reviewed { assessment, .. } = &mut facts {
        assessment.reviewer = new.author.clone();
    }
    check_refused(
        lab.observe(
            &wrong,
            Role::IndependentReviewer,
            new.author.clone(),
            Some(facts),
        ),
        Reason::InvalidReview,
    );
    assert!(!lab.entry().is_served);
    let acceptance = lab.accept(&submitted, &new, "independent-fixed-review");
    lab.publish(
        &new,
        acceptance,
        "fixed-listing",
        history([old.release.clone()]),
    );
    assert_eq!(lab.entry().offering.unwrap().release, new.release);
    let reverted = pin("1.0.0", '1');
    let (submitted, _) = lab.submit(
        &reverted,
        "blocked-digest-republish",
        None,
        history([old.release.clone(), new.release.clone()]),
    );
    let acceptance = lab.accept(&submitted, &reverted, "blocked-republish-review");
    let publication = id("try-blocked-version");
    let input = ingress(
        "invalid-publication",
        lab.entry_scope(),
        Event::E298 {
            acceptance: acceptance.clone(),
            publication: publication.clone(),
        },
    );
    let facts = Facts::Published {
        receipt: publication,
        acceptance,
        owner: owner(),
        commit: catalogue(Some(&reverted)),
        history: history([old.release.clone(), new.release.clone()]),
        version_clear: id("claimed-clear"),
    };
    check_refused(
        lab.observe(&input, Role::Maintainer, id("maintainer"), Some(facts)),
        Reason::InvalidPublication,
    );
    assert_eq!(lab.entry().offering.unwrap().release, new.release);
    assert!(lab.entry().is_served);
}

#[test]
#[trace("FR-1627-AC-2")]
fn e295_v2_wire_refuses_disposition_with_wrong_owner_shape() {
    let (input, _) = activation(true);
    let wire = serde_json::to_value(&input).unwrap();
    assert_eq!(
        serde_json::from_value::<Ingress>(wire.clone()).unwrap(),
        input
    );
    let mut wrong = wire;
    wrong["event"]["payload"]["previous_owner"] = serde_json::to_value(owner()).unwrap();
    assert!(serde_json::from_value::<Ingress>(wrong).is_err());
}

#[test]
#[trace("FR-1627-AC-2")]
fn racing_first_publisher_observations_share_one_store_commit() {
    let mut lab = Lab::new();
    let (input, facts) = opening("reserve");
    applied(
        lab.observe(
            &input,
            Role::CatalogueController,
            id("controller"),
            Some(facts),
        ),
        Phase::Proposed,
    );
    let (input, facts) = claim_proof();
    applied(
        lab.observe(
            &input,
            Role::CatalogueController,
            id("controller"),
            Some(facts),
        ),
        Phase::ClaimPending,
    );
    let barrier = std::sync::Barrier::new(2);
    let deliveries = std::thread::scope(|scope| {
        let submit = |v2| {
            let path = lab.path();
            let barrier = &barrier;
            scope.spawn(move || {
                let (input, facts) = activation(v2);
                let mut owners = LabOwners::default();
                owners.set(&input, Role::Maintainer, id("maintainer"), Some(facts));
                let mut controller = Controller::open(&path).unwrap();
                barrier.wait();
                controller.observe(&mut owners, &input).unwrap()
            })
        };
        let first = submit(false);
        let second = submit(true);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_ne!(deliveries[0].replay, deliveries[1].replay);
    assert_eq!(deliveries[0].result, deliveries[1].result);
    assert_eq!(lab.view().revision, 3);
}
