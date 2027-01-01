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
        lab.observe(&reserve, Role::Publisher, owner().account, Some(facts)),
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
            lab.observe(&reserve, Role::Publisher, owner().account, Some(facts)),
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
    let (unrelated, unrelated_facts) = opening("unrelated-actor");
    check_refused(
        lab.observe(
            &unrelated,
            Role::Publisher,
            id("different-account"),
            Some(unrelated_facts),
        ),
        Reason::InvalidPublisher,
    );
    applied(
        lab.observe(&reserve, Role::Publisher, owner().account, Some(facts)),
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
            lab.observe(&competing, Role::Publisher, owner().account, Some(facts)),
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
    lab.admitted(&candidate);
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
    let receipt = id("receipt-request-cancel");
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
    let admission = lab.admitted(&candidate);
    let cancellation = Cancellation {
        receipt,
        request: input.request.clone(),
        candidate: replacement.proposal.clone(),
        candidate_head: replacement.head.clone(),
        candidate_request: candidate.request.clone(),
        review: ReviewCustody::Settled {
            original: id("cancelled-original-review"),
            review: admission.review,
            round: 1,
            candidate: replacement.proposal,
            request: candidate.request,
            head: replacement.head,
            findings: Default::default(),
            posting: id("settled-posting"),
        },
        scope: CancellationScope::CandidateOnly {
            retained: Box::new(prior),
            custody: id("original-custody"),
        },
    };
    lab.reopen();
    applied(lab.cancel(&input, cancellation), Phase::Blocked);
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
    assert_eq!(lab.owners.calls, 5);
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
        let admission = lab.admitted(&candidate);
        let receipt = id("receipt-request-cancel-whole");
        let cancelled = ingress(
            "cancel-whole",
            lab.entry_scope(),
            Event::E299 {
                receipt: receipt.clone(),
                action: StatusAction::Withdrawn,
            },
        );
        let cancellation = Cancellation {
            receipt,
            request: cancelled.request.clone(),
            candidate: pin.proposal.clone(),
            candidate_head: pin.head.clone(),
            candidate_request: candidate.request.clone(),
            review: ReviewCustody::Settled {
                original: id("settled-review"),
                review: admission.review,
                round: 1,
                candidate: pin.proposal,
                request: candidate.request,
                head: pin.head,
                findings: Default::default(),
                posting: id("settled-posting"),
            },
            scope: CancellationScope::WholeEntry {
                history: history([]),
                withdrawn: vec![],
            },
        };
        applied(lab.cancel(&cancelled, cancellation), Phase::Withdrawn);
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
    let ProviderOutcome::Committed { effect } = &lab.owners.replies[0] else {
        panic!("missing original result")
    };
    assert_eq!(effect.claim.key, original);
    assert_eq!(effect.claim.attempt, 2);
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
    assert_eq!(lab.owners.calls, 3);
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
    let request = EffectRequest {
        original: id("try-blocked-version"),
        scope: lab.entry_scope(),
        effect: Effect::Publish {
            acceptance,
            pin: reverted,
            history: history([old.release.clone(), new.release.clone()]),
            version_clear: id("claimed-clear"),
        },
    };
    lab.owners.permission = Some(permit(&request));
    check_refused(
        lab.controller.prepare(&mut lab.owners, &request).unwrap(),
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
        lab.observe(&input, Role::Publisher, owner().account, Some(facts)),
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

#[path = "m73/rows.rs"]
mod rows;

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-3")]
fn publication_joins_the_exact_admitted_effect_and_original_readback() {
    let mut lab = Lab::new();
    lab.active();
    let pin = pin("1.0.0", '1');
    let (candidate, _) = lab.submit(&pin, "proposal", None, history([]));
    let acceptance = lab.accept(&candidate, &pin, "candidate-review");
    let original = id("publish-request");
    let release_history = history([]);
    let eligibility = id("exact-version-status");
    let request = EffectRequest {
        original: original.clone(),
        scope: lab.entry_scope(),
        effect: Effect::Publish {
            acceptance: acceptance.clone(),
            pin: pin.clone(),
            history: release_history.clone(),
            version_clear: eligibility.clone(),
        },
    };
    let permission = permit(&request);
    let key = IntentKey {
        original: original.clone(),
        permission: permission.reference.clone(),
    };
    let receipt = provider_receipt(&request);
    let fake = EffectWitness {
        claim: DispatchClaim {
            key,
            permission,
            attempt: 1,
            catalogue_revision: request.scope.expected,
        },
        receipt: receipt.clone(),
        admission: None,
    };
    let mut input = ingress(
        "publication",
        request.scope.clone(),
        Event::E298 {
            acceptance: acceptance.clone(),
            publication: receipt.clone(),
        },
    );
    input.request = original;
    let facts = |effect| Facts::Published {
        effect: Box::new(effect),
        receipt: receipt.clone(),
        acceptance: acceptance.clone(),
        owner: owner(),
        commit: catalogue(Some(&pin)),
        history: release_history.clone(),
        version_clear: eligibility.clone(),
    };
    check_held(
        lab.observe(
            &input,
            Role::Maintainer,
            id("maintainer"),
            Some(facts(fake)),
        ),
        Reason::OriginalUncertain,
    );
    assert!(lab.entry().offering.is_none());
    let effect = lab.apply_effect(&request);
    let mut incoherent = effect.clone();
    incoherent.receipt = id("unrelated-provider-result");
    let mut wrong = input.clone();
    wrong.occurrence = id("wrong-publication-receipt");
    check_refused(
        lab.observe(
            &wrong,
            Role::Maintainer,
            id("maintainer"),
            Some(facts(incoherent)),
        ),
        Reason::InvalidPublication,
    );
    assert!(lab.entry().offering.is_none());
    applied(
        lab.observe(
            &input,
            Role::Maintainer,
            id("maintainer"),
            Some(facts(effect)),
        ),
        Phase::Listed,
    );
    assert_eq!(lab.entry().offering.unwrap().release, pin.release);
    assert_eq!((lab.owners.calls, lab.owners.writes), (2, 2));
}

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-4")]
fn supersession_settles_separately_and_only_missing_admission_is_reconciled() {
    let mut lab = Lab::new();
    lab.active();
    let old = pin("1.0.0", '1');
    let (original, _) = lab.submit(&old, "old-candidate", None, history([]));
    let admitted = lab.admitted(&original);
    let review = ReviewCustody::Transferred {
        original: id("exact-m45-transfer"),
        review: admitted.review,
        round: admitted.round,
        candidate: old.proposal.clone(),
        request: original.request,
        head: old.head,
        findings: std::collections::BTreeSet::from([id("carried-finding")]),
        posting: id("transferred-posting"),
    };
    let replacement = pin("2.0.0", '2');
    let (input, admission) = lab.submit(&replacement, "replacement", Some(review), history([]));
    let supersession = IntentKey {
        original: input.request.clone(),
        permission: lab
            .owners
            .additional_permissions
            .last()
            .unwrap()
            .reference
            .clone(),
    };
    check_held(
        lab.controller.drive(&mut lab.owners, &admission).unwrap(),
        Reason::EvidenceUnavailable,
    );
    assert_eq!(lab.owners.calls, 1);
    assert!(matches!(
        lab.controller
            .drive(&mut lab.owners, &supersession)
            .unwrap()
            .result,
        Decision::Committed { .. }
    ));
    lab.owners.mode = Mode::LostReply;
    check_held(
        lab.controller.drive(&mut lab.owners, &admission).unwrap(),
        Reason::OriginalUncertain,
    );
    lab.reopen();
    assert!(
        lab.controller
            .drive(&mut lab.owners, &supersession)
            .unwrap()
            .replay
    );
    assert!(matches!(
        lab.controller
            .drive(&mut lab.owners, &admission)
            .unwrap()
            .result,
        Decision::Committed { .. }
    ));
    let mut original_keys: Vec<_> = lab
        .owners
        .replies
        .iter()
        .filter_map(|result| match result {
            ProviderOutcome::Committed { effect } if effect.claim.key.original == input.request => {
                Some(effect.claim.permission.provider_key.clone())
            }
            _ => None,
        })
        .collect();
    original_keys.sort();
    original_keys.dedup();
    assert_eq!(original_keys.len(), 2);
    assert_eq!((lab.owners.calls, lab.owners.writes), (3, 3));
}

#[test]
#[trace("FR-1627-AC-1", "FR-1627-AC-2", "FR-1627-AC-3")]
fn historical_version_status_advances_without_replacing_the_current_offering() {
    let mut lab = Lab::new();
    lab.active();
    let old = lab.listing('1');
    let new = pin("2.0.0", '2');
    let (candidate, _) = lab.submit(&new, "replacement", None, history([old.release.clone()]));
    let acceptance = lab.accept(&candidate, &new, "replacement-review");
    lab.publish(
        &new,
        acceptance,
        "new-publish",
        history([old.release.clone()]),
    );
    let future = pin("3.0.0", '3');
    lab.submit(
        &future,
        "another-candidate",
        None,
        history([old.release.clone(), new.release.clone()]),
    );
    let before = lab.entry();
    let mark = id("old-emergency-block");
    let input = ingress(
        "target-old",
        lab.entry_scope(),
        Event::E299 {
            receipt: mark.clone(),
            action: StatusAction::Blocked,
        },
    );
    let receipt = status_receipt(
        mark,
        input.request.clone(),
        old.release.clone(),
        1,
        StatusAction::Blocked,
        None,
    );
    let request = EffectRequest {
        original: input.request.clone(),
        scope: input.scope.clone(),
        effect: Effect::Status {
            target: receipt.target.clone(),
            action: receipt.action,
            status_revision: receipt.expected,
            lifted_cause: None,
            commit: receipt.catalogue.clone(),
        },
    };
    lab.apply_effect(&request);
    let result = lab.observe(
        &input,
        Role::Maintainer,
        id("maintainer"),
        Some(Facts::Status {
            receipt: receipt.clone(),
            history: history([old.release.clone(), new.release]),
        }),
    );
    assert!(
        matches!(result.result, Decision::Applied { transitions, events, .. } if transitions.is_empty() && events.len() == 1)
    );
    let after = lab.entry();
    assert_eq!(after.phase, Phase::Reviewing);
    assert_eq!(before.candidate, after.candidate);
    assert_eq!(before.offering, after.offering);
    assert_eq!(after.historical_offerings[0].condition, Condition::Blocked);
    assert_eq!(after.historical_offerings[0].status_revision, 2);
    assert_eq!(
        after.historical_offerings[0].status_receipt,
        Some(receipt.identity)
    );
}

#[test]
#[trace("FR-1627-AC-2")]
fn departure_dispatch_refuses_a_missing_historical_release_disposition() {
    let mut lab = Lab::new();
    lab.active();
    let old = lab.listing('1');
    let new = pin("2.0.0", '2');
    let (candidate, _) = lab.submit(&new, "replacement", None, history([old.release.clone()]));
    let acceptance = lab.accept(&candidate, &new, "replacement-review");
    lab.publish(
        &new,
        acceptance,
        "new-publish",
        history([old.release.clone()]),
    );
    let calls = lab.owners.calls;
    let original = id("leave-provider-effect");
    let current = status_receipt(
        id("current-advisory"),
        original.clone(),
        new.release.clone(),
        1,
        StatusAction::Advisory,
        None,
    );
    let older = status_receipt(
        id("old-block"),
        original.clone(),
        old.release.clone(),
        1,
        StatusAction::Blocked,
        None,
    );
    let request = |dispositions| EffectRequest {
        original: original.clone(),
        scope: scope(Some(3), None),
        effect: Effect::Publisher {
            action: PublisherAction::Removed,
            owner: owner(),
            successor: None,
            proof: id("departure-authority"),
            commit: catalogue(None),
            departure: Some(Box::new(DeparturePlan::Involuntary {
                history: history([old.release.clone(), new.release.clone()]),
                dispositions,
            })),
        },
    };
    let incomplete = request(vec![current.clone()]);
    lab.owners.permission = Some(permit(&incomplete));
    check_held(
        lab.controller
            .prepare(&mut lab.owners, &incomplete)
            .unwrap(),
        Reason::IncompleteHistory,
    );
    assert_eq!(lab.owners.calls, calls);
    lab.apply_effect(&request(vec![current, older]));
    assert_eq!(lab.owners.calls, calls + 1);
}

#[test]
#[trace("FR-1627-AC-2")]
fn wrong_head_and_incomplete_finding_custody_cannot_cancel_candidate() {
    let mut lab = Lab::new();
    lab.active();
    let pin = pin("1.0.0", '1');
    let (candidate, _) = lab.submit(&pin, "proposal", None, history([]));
    let admission = lab.admitted(&candidate);
    let make_review = |head, findings| ReviewCustody::Settled {
        original: id("m45-cancelled"),
        review: admission.review.clone(),
        round: 1,
        candidate: pin.proposal.clone(),
        request: candidate.request.clone(),
        head,
        findings,
        posting: id("original-posting"),
    };
    let original = id("cancel-candidate-request");
    let plan = |review| EffectRequest {
        original: original.clone(),
        scope: lab.entry_scope(),
        effect: Effect::CancelCandidate {
            plan: Box::new(CancellationPlan {
                candidate_request: candidate.request.clone(),
                candidate: pin.proposal.clone(),
                candidate_head: pin.head.clone(),
                review,
                scope: CancellationScope::WholeEntry {
                    history: history([]),
                    withdrawn: vec![],
                },
            }),
        },
    };
    let wrong_head = plan(make_review(oid('2'), Default::default()));
    let missing_finding = plan(make_review(pin.head.clone(), Default::default()));
    lab.owners.review_record = Some(make_review(
        pin.head.clone(),
        std::collections::BTreeSet::from([id("owner-kept-finding")]),
    ));
    lab.owners.permission = Some(permit(&wrong_head));
    check_refused(
        lab.controller
            .prepare(&mut lab.owners, &wrong_head)
            .unwrap(),
        Reason::InvalidReview,
    );
    lab.owners.permission = Some(permit(&missing_finding));
    check_held(
        lab.controller
            .prepare(&mut lab.owners, &missing_finding)
            .unwrap(),
        Reason::ConflictingEvidence,
    );
    assert_eq!(lab.entry().candidate, Some(pin));
    assert_eq!(lab.owners.calls, 1);
}

#[test]
#[trace("FR-1627-AC-1", "FR-1627-AC-3")]
fn voluntary_departure_preserves_exact_advisory_offering() {
    let mut lab = Lab::new();
    lab.active();
    let original = lab.listing('1');
    lab.status(
        StatusAction::Advisory,
        "preexisting-advisory",
        history([original.release]),
        Phase::Advisory,
    );
    let offering = lab.entry().offering.unwrap();
    let input = ingress(
        "voluntary",
        scope(Some(3), None),
        Event::E001Disposition {
            decision: id("departure"),
            disposition: PublisherAction::Removed,
        },
    );
    let facts = Facts::Publisher {
        decision: id("departure"),
        revision: 4,
        outcome: PublisherOutcome::VoluntaryDeparture {
            previous: owner(),
            catalogue: catalogue(None),
            offerings: vec![DepartureOffering {
                entry: entry_id(),
                offering: offering.clone(),
                authority: id("voluntary-custody"),
            }],
        },
    };
    applied(
        lab.observe(&input, Role::Maintainer, id("maintainer"), Some(facts)),
        Phase::Left,
    );
    let entry = lab.entry();
    assert!(entry.is_served);
    let exact = entry.offering.unwrap();
    assert_eq!(exact.condition, Condition::Advisory);
    assert_eq!(offering.status_receipt, exact.status_receipt);
    assert_eq!(exact.continuation, Some(id("voluntary-custody")));
}

#[path = "m73/native.rs"]
mod native;

#[test]
#[trace("FR-1627-AC-2", "FR-1627-AC-4")]
fn an_interleaved_absence_read_cannot_overtake_a_lost_committed_reply() {
    use std::sync::{Arc, Mutex, mpsc};

    #[derive(Default)]
    struct ProviderLedger {
        committed: Option<EffectWitness>,
        sealed: Vec<DispatchClaim>,
        writes: usize,
    }
    struct ContendedOwner {
        evidence: LabOwners,
        ledger: Arc<Mutex<ProviderLedger>>,
        dispatch_gate: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
    }
    impl Owners for ContendedOwner {
        fn authenticate_ingress(&mut self, input: &Ingress) -> Read<Authority> {
            self.evidence.authenticate_ingress(input)
        }
        fn ingress(&mut self, input: &Ingress) -> Read<VerifiedIngress> {
            self.evidence.ingress(input)
        }
        fn permission(&mut self, request: &EffectRequest) -> Read<Permission> {
            self.evidence.permission(request)
        }
        fn review_custody(&mut self, query: &ReviewQuery) -> Read<ReviewCustody> {
            self.evidence.review_custody(query)
        }
        fn reconcile_or_fence(&mut self, claim: &DispatchClaim) -> Read<ProviderOutcome> {
            let mut ledger = self.ledger.lock().unwrap();
            if let Some(effect) = &ledger.committed {
                return Read::Verified(ProviderOutcome::Committed {
                    effect: Box::new(effect.clone()),
                });
            }
            ledger.sealed.push(claim.clone());
            Read::Verified(ProviderOutcome::NoEffect {
                claim: Box::new(claim.clone()),
                receipt: id("no-effect"),
                admission_fence: id("closed-original-admission"),
            })
        }
        fn dispatch_if_current(&mut self, claim: &DispatchClaim) -> Read<ProviderOutcome> {
            let (started, resume) = self
                .dispatch_gate
                .take()
                .expect("one provider invocation only");
            started.send(()).unwrap();
            resume.recv().unwrap();
            let mut ledger = self.ledger.lock().unwrap();
            assert!(
                !ledger.sealed.contains(claim),
                "a stale source read was allowed to race admission"
            );
            let Read::Verified(ProviderOutcome::Committed { effect }) =
                self.evidence.dispatch_if_current(claim)
            else {
                panic!("fixture admission rejected")
            };
            ledger.committed = Some(*effect);
            ledger.writes += 1;
            Read::Unavailable
        }
    }
    let mut lab = Lab::new();
    lab.active();
    let candidate = pin("1.0.0", '1');
    let (_, original) = lab.submit(&candidate, "proposal", None, history([]));
    let mut first = Controller::open(&lab.path()).unwrap();
    let mut sibling = Controller::open(&lab.path()).unwrap();
    let permission = lab.owners.permission.clone();
    let ledger = Arc::new(Mutex::new(ProviderLedger::default()));
    let (entered_send, entered_wait) = mpsc::channel();
    let (resume_send, resume_wait) = mpsc::channel();
    let (sibling_send, sibling_wait) = mpsc::channel();
    let (admission, observation) = std::thread::scope(|scope| {
        let mut caller = ContendedOwner {
            evidence: LabOwners {
                permission: permission.clone(),
                ..LabOwners::default()
            },
            ledger: Arc::clone(&ledger),
            dispatch_gate: Some((entered_send, resume_wait)),
        };
        let first_key = original.clone();
        let admission = scope.spawn(move || first.drive(&mut caller, &first_key).unwrap());
        entered_wait.recv().unwrap();
        let mut reconciler = ContendedOwner {
            evidence: LabOwners {
                permission,
                ..LabOwners::default()
            },
            ledger: Arc::clone(&ledger),
            dispatch_gate: None,
        };
        let second_key = original.clone();
        let observation = scope.spawn(move || {
            sibling_send.send(()).unwrap();
            sibling.drive(&mut reconciler, &second_key).unwrap()
        });
        sibling_wait.recv().unwrap();
        resume_send.send(()).unwrap();
        (admission.join().unwrap(), observation.join().unwrap())
    });
    check_held(admission, Reason::OriginalUncertain);
    assert!(matches!(observation.result, Decision::Committed { .. }));
    let ledger = ledger.lock().unwrap();
    assert_eq!(ledger.writes, 1);
    assert!(ledger.sealed.is_empty());
}
