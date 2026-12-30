---
id: M73
title: "M73 plugin publisher and listing machine"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/agent-plugins/subject_m73
  - type: references
    target: ix://agent-ix/agent-plugins/m73_publisher_disposition
  - type: references
    target: ix://agent-ix/agent-plugins/m73_withdrawal_receipt
  - type: consumes
    target: ix://agent-ix/agent-plugins/E294
  - type: consumes
    target: ix://agent-ix/dev-team/E001
  - type: consumes
    target: ix://agent-ix/agent-plugins/E295
  - type: consumes
    target: ix://agent-ix/agent-plugins/E296
  - type: consumes
    target: ix://agent-ix/agent-plugins/E297
  - type: consumes
    target: ix://agent-ix/agent-plugins/E298
  - type: consumes
    target: ix://agent-ix/agent-plugins/E299
operating_contract:
  owner: ix://agent-ix/agent-plugins/FR-1627
  subject: ix://agent-ix/agent-plugins/subject_m73
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Unopened
  terminal_states: ["Withdrawn","Left"]
  actors:
    - id: publisher
      authority: ix://agent-ix/agent-plugins/FR-1627
    - id: evidence_source
      authority: ix://agent-ix/agent-plugins/FR-1627
    - id: maintainer
      authority: ix://agent-ix/agent-plugins/FR-1627
    - id: reviewer
      authority: ix://agent-ix/agent-plugins/FR-1627
    - id: status_authority
      authority: ix://agent-ix/agent-plugins/FR-1627
  transitions:
    - id: t01_unopened_proposed_claim_create
      operation: t01_unopened_proposed_claim_create
      event: ix://agent-ix/agent-plugins/E294
      actor: publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t03_proposed_claimpending_claim_proof
      operation: t03_proposed_claimpending_claim_proof
      event: ix://agent-ix/dev-team/E001
      actor: evidence_source
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t05_claimpending_claimed_claim_recorded
      operation: t05_claimpending_claimed_claim_recorded
      event: ix://agent-ix/dev-team/E001
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t05_claimpending_claimed_e295_activated
      operation: t05_claimpending_claimed_e295_activated
      event: ix://agent-ix/agent-plugins/E295
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t06_claimpending_proposed_claim_refused
      operation: t06_claimpending_proposed_claim_refused
      event: ix://agent-ix/dev-team/E001
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t07_claimed_reviewing_submit
      operation: t07_claimed_reviewing_submit
      event: ix://agent-ix/agent-plugins/E296
      actor: publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t09_reviewing_accepted_review_accept
      operation: t09_reviewing_accepted_review_accept
      event: ix://agent-ix/agent-plugins/E297
      actor: reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t10_reviewing_claimed_review_reject_claimed
      operation: t10_reviewing_claimed_review_reject_claimed
      event: ix://agent-ix/agent-plugins/E297
      actor: reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t10_reviewing_listed_review_reject_listed
      operation: t10_reviewing_listed_review_reject_listed
      event: ix://agent-ix/agent-plugins/E297
      actor: reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t10_reviewing_advisory_review_reject_advisory
      operation: t10_reviewing_advisory_review_reject_advisory
      event: ix://agent-ix/agent-plugins/E297
      actor: reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t10_reviewing_blocked_review_reject_blocked
      operation: t10_reviewing_blocked_review_reject_blocked
      event: ix://agent-ix/agent-plugins/E297
      actor: reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t12_reviewing_reviewing_revision_replace
      operation: t12_reviewing_reviewing_revision_replace
      event: ix://agent-ix/agent-plugins/E296
      actor: publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t12_accepted_reviewing_revision_replace
      operation: t12_accepted_reviewing_revision_replace
      event: ix://agent-ix/agent-plugins/E296
      actor: publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t13_accepted_listed_publish
      operation: t13_accepted_listed_publish
      event: ix://agent-ix/agent-plugins/E298
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t14_listed_reviewing_submit
      operation: t14_listed_reviewing_submit
      event: ix://agent-ix/agent-plugins/E296
      actor: publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t15_listed_advisory_advisory
      operation: t15_listed_advisory_advisory
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t16_listed_blocked_block
      operation: t16_listed_blocked_block
      event: ix://agent-ix/agent-plugins/E299
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t16_advisory_blocked_block
      operation: t16_advisory_blocked_block
      event: ix://agent-ix/agent-plugins/E299
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t17_advisory_listed_restore
      operation: t17_advisory_listed_restore
      event: ix://agent-ix/agent-plugins/E299
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t17_blocked_listed_restore
      operation: t17_blocked_listed_restore
      event: ix://agent-ix/agent-plugins/E299
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t18_listed_withdrawn_withdraw_listing
      operation: t18_listed_withdrawn_withdraw_listing
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t18_advisory_withdrawn_withdraw_listing
      operation: t18_advisory_withdrawn_withdraw_listing
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t18_blocked_withdrawn_withdraw_listing
      operation: t18_blocked_withdrawn_withdraw_listing
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t19_proposed_left_publisher_remove
      operation: t19_proposed_left_publisher_remove
      event: ix://agent-ix/dev-team/E001
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t19_claimpending_left_publisher_remove
      operation: t19_claimpending_left_publisher_remove
      event: ix://agent-ix/dev-team/E001
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t19_claimed_left_publisher_remove
      operation: t19_claimed_left_publisher_remove
      event: ix://agent-ix/dev-team/E001
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t19_claimed_left_e295_removed
      operation: t19_claimed_left_e295_removed
      event: ix://agent-ix/agent-plugins/E295
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t20_claimed_claimed_publisher_move
      operation: t20_claimed_claimed_publisher_move
      event: ix://agent-ix/agent-plugins/E295
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t20_listed_listed_publisher_move
      operation: t20_listed_listed_publisher_move
      event: ix://agent-ix/agent-plugins/E295
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t20_advisory_advisory_publisher_move
      operation: t20_advisory_advisory_publisher_move
      event: ix://agent-ix/agent-plugins/E295
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t20_blocked_blocked_publisher_move
      operation: t20_blocked_blocked_publisher_move
      event: ix://agent-ix/agent-plugins/E295
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t20_reviewing_reviewing_publisher_move
      operation: t20_reviewing_reviewing_publisher_move
      event: ix://agent-ix/agent-plugins/E295
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t20_accepted_reviewing_publisher_move
      operation: t20_accepted_reviewing_publisher_move
      event: ix://agent-ix/agent-plugins/E295
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t23_reviewing_withdrawn_withdraw_entry
      operation: t23_reviewing_withdrawn_withdraw_entry
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t23_accepted_withdrawn_withdraw_entry
      operation: t23_accepted_withdrawn_withdraw_entry
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t24_reviewing_reviewing_prior_advisory
      operation: t24_reviewing_reviewing_prior_advisory
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t24_accepted_accepted_prior_advisory
      operation: t24_accepted_accepted_prior_advisory
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t24_reviewing_reviewing_prior_block
      operation: t24_reviewing_reviewing_prior_block
      event: ix://agent-ix/agent-plugins/E299
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t24_accepted_accepted_prior_block
      operation: t24_accepted_accepted_prior_block
      event: ix://agent-ix/agent-plugins/E299
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t24_reviewing_reviewing_prior_restore
      operation: t24_reviewing_reviewing_prior_restore
      event: ix://agent-ix/agent-plugins/E299
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t24_accepted_accepted_prior_restore
      operation: t24_accepted_accepted_prior_restore
      event: ix://agent-ix/agent-plugins/E299
      actor: maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t25_advisory_reviewing_submit
      operation: t25_advisory_reviewing_submit
      event: ix://agent-ix/agent-plugins/E296
      actor: publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t25_blocked_reviewing_submit
      operation: t25_blocked_reviewing_submit
      event: ix://agent-ix/agent-plugins/E296
      actor: publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t26_reviewing_listed_withdraw_candidate_listed
      operation: t26_reviewing_listed_withdraw_candidate_listed
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t26_accepted_listed_withdraw_candidate_listed
      operation: t26_accepted_listed_withdraw_candidate_listed
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t26_reviewing_advisory_withdraw_candidate_advisory
      operation: t26_reviewing_advisory_withdraw_candidate_advisory
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t26_accepted_advisory_withdraw_candidate_advisory
      operation: t26_accepted_advisory_withdraw_candidate_advisory
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t26_reviewing_blocked_withdraw_candidate_blocked
      operation: t26_reviewing_blocked_withdraw_candidate_blocked
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: t26_accepted_blocked_withdraw_candidate_blocked
      operation: t26_accepted_blocked_withdraw_candidate_blocked
      event: ix://agent-ix/agent-plugins/E299
      actor: status_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: g_claim_create
      evidence:
        - fact: ix://agent-ix/agent-plugins/E294
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_claim_proof
      evidence:
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_claim_recorded
      evidence:
        - fact: ix://agent-ix/agent-plugins/m73_publisher_disposition
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_claim_refused
      evidence:
        - fact: ix://agent-ix/agent-plugins/m73_publisher_disposition
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_e295_activated
      evidence:
        - fact: ix://agent-ix/agent-plugins/E295
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/agent-plugins/m73_publisher_disposition
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_submit
      evidence:
        - fact: ix://agent-ix/agent-plugins/E296
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_review_accept
      evidence:
        - fact: ix://agent-ix/agent-plugins/E297
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_review_reject_claimed
      evidence:
        - fact: ix://agent-ix/agent-plugins/E297
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_review_reject_listed
      evidence:
        - fact: ix://agent-ix/agent-plugins/E297
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_review_reject_advisory
      evidence:
        - fact: ix://agent-ix/agent-plugins/E297
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_review_reject_blocked
      evidence:
        - fact: ix://agent-ix/agent-plugins/E297
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_revision_replace
      evidence:
        - fact: ix://agent-ix/agent-plugins/E296
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_publish
      evidence:
        - fact: ix://agent-ix/agent-plugins/E298
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_advisory
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_block
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_restore
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_withdraw_listing
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_publisher_remove
      evidence:
        - fact: ix://agent-ix/agent-plugins/m73_publisher_disposition
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_publisher_move
      evidence:
        - fact: ix://agent-ix/agent-plugins/E295
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/agent-plugins/m73_publisher_disposition
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_e295_removed
      evidence:
        - fact: ix://agent-ix/agent-plugins/E295
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/agent-plugins/m73_publisher_disposition
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_withdraw_entry
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/agent-plugins/m73_withdrawal_receipt
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_prior_advisory
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_prior_block
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_prior_restore
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/dev-team/E001
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_withdraw_candidate_listed
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/agent-plugins/m73_withdrawal_receipt
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_withdraw_candidate_advisory
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/agent-plugins/m73_withdrawal_receipt
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
    - clause: g_withdraw_candidate_blocked
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
        - fact: ix://agent-ix/agent-plugins/m73_withdrawal_receipt
          authority: ix://agent-ix/agent-plugins/FR-1627
          freshness_rule: ix://agent-ix/agent-plugins/FR-1627-AC-2
      on_unknown: wait-for-evidence
  clocks: []
---

# [M73] M73 plugin publisher and listing machine

[FR-1627](ix://agent-ix/agent-plugins/FR-1627) provides the authority, effects, readback, refusal, reconciliation and source joins for these transitions. Unopened projects the absence of a claim. The ten reviewed states start at Proposed. Each optional evidence field is a snapshot judgement of the exact named composite guard and branch under FR-1627. A missing fact is unknown; a verified event branch excludes its sibling branches even when their branch-specific proof is inapplicable. Discriminating status, offering presence/absence, branch and current revision is required before selecting. A property in this projection does not supply evidence or grant by itself.

`publisher_disposition` comes only from the original scoped [publisher decision readback](publisher-disposition.md). `withdrawal_scope`, `qualified_review_disposition` and `retained_offering_condition` come from the exact [withdrawal receipt](withdrawal-receipt.md) and the owning review and offering records it cites. Bind them under the same current snapshot before evaluating the selected branch. An unreadable retained condition cannot select a candidate-only restoration row. A cancellation retires the candidate's accepted authority within the same local projection commit.

`e295_version` comes from the verified original envelope and `e295_disposition` from the closed v2 codec. For either wire, materialize `original_publisher_outcome_verified` only after authenticating the scoped ingress and joining the event to its protected request and committed original claim outcome. E001 and E295 use the same atomic compare-and-record of the protected outcome binding, local projection and ingress for the original claim, committed decision revision and protected request. A racing first observation rereads the winner and compares the new revision before it records a distinct ingress and replays the outcome. The ingress binds the scoped issuer and occurrence to its source kind, original version, arm, binding and content. Exact ingress replay returns the original outcome. Conflicting reuse of an issuer-qualified occurrence refuses. A separately qualified occurrence for the same protected outcome preserves its ingress and returns the committed projection without another claim advance.

This projection consumes original facts or qualified requests and records an M73 decision. No typed transition grants direct provider execution or publishes another owner's fact. FR-1627 declares the authorization, exact readback and partial-effect handling for requesting provider effects. Owner event declarations live in `spec/events`.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| claim_create | Boolean | 0..1 | |
| claim_proof | Boolean | 0..1 | |
| claim_recorded | Boolean | 0..1 | |
| claim_refused | Boolean | 0..1 | |
| submit | Boolean | 0..1 | |
| review_accept | Boolean | 0..1 | |
| review_reject_claimed | Boolean | 0..1 | |
| review_reject_listed | Boolean | 0..1 | |
| review_reject_advisory | Boolean | 0..1 | |
| review_reject_blocked | Boolean | 0..1 | |
| revision_replace | Boolean | 0..1 | |
| publish | Boolean | 0..1 | |
| advisory | Boolean | 0..1 | |
| block | Boolean | 0..1 | |
| restore | Boolean | 0..1 | |
| withdraw_listing | Boolean | 0..1 | |
| publisher_remove | Boolean | 0..1 | |
| publisher_move | Boolean | 0..1 | |
| publisher_disposition | String | 0..1 | |
| e295_version | String | 0..1 | |
| e295_disposition | String | 0..1 | |
| original_publisher_outcome_verified | Boolean | 0..1 | |
| withdraw_entry | Boolean | 0..1 | |
| withdrawal_scope | String | 0..1 | |
| qualified_review_disposition | Boolean | 0..1 | |
| retained_offering_condition | String | 0..1 | |
| prior_advisory | Boolean | 0..1 | |
| prior_block | Boolean | 0..1 | |
| prior_restore | Boolean | 0..1 | |
| withdraw_candidate_listed | Boolean | 0..1 | |
| withdraw_candidate_advisory | Boolean | 0..1 | |
| withdraw_candidate_blocked | Boolean | 0..1 | |

## Invariants

### g_claim_create

```filament
self.claim_create = true
```

### g_claim_proof

```filament
self.claim_proof = true
```

### g_claim_recorded

```filament
self.original_publisher_outcome_verified = true
  and self.claim_recorded = true and self.publisher_disposition = "claim_recorded"
```

### g_claim_refused

```filament
self.original_publisher_outcome_verified = true
  and self.claim_refused = true and self.publisher_disposition = "claim_refused"
```

### g_e295_activated

```filament
self.e295_version = "2"
  and self.e295_disposition = "activated"
  and self.original_publisher_outcome_verified = true
  and self.claim_recorded = true
  and self.publisher_disposition = "claim_recorded"
```

### g_submit

```filament
self.submit = true
```

### g_review_accept

```filament
self.review_accept = true
```

### g_review_reject_claimed

```filament
self.review_reject_claimed = true
```

### g_review_reject_listed

```filament
self.review_reject_listed = true
```

### g_review_reject_advisory

```filament
self.review_reject_advisory = true
```

### g_review_reject_blocked

```filament
self.review_reject_blocked = true
```

### g_revision_replace

```filament
self.revision_replace = true
```

### g_publish

```filament
self.publish = true
```

### g_advisory

```filament
self.advisory = true
```

### g_block

```filament
self.block = true
```

### g_restore

```filament
self.restore = true
```

### g_withdraw_listing

```filament
self.withdraw_listing = true
```

### g_publisher_remove

```filament
self.original_publisher_outcome_verified = true
  and self.publisher_remove = true and self.publisher_disposition = "removed"
```

### g_publisher_move

```filament
self.publisher_move = true
  and self.publisher_disposition = "source_moved"
  and self.original_publisher_outcome_verified = true
  and (self.e295_version = "1" or (self.e295_version = "2" and self.e295_disposition = "changed"))
```

### g_e295_removed

```filament
self.e295_version = "2"
  and self.e295_disposition = "removed"
  and self.original_publisher_outcome_verified = true
  and self.publisher_remove = true
  and self.publisher_disposition = "removed"
```

### g_withdraw_entry

```filament
self.withdraw_entry = true
  and self.withdrawal_scope = "whole_entry"
  and self.qualified_review_disposition = true
```

### g_prior_advisory

```filament
self.prior_advisory = true
```

### g_prior_block

```filament
self.prior_block = true
```

### g_prior_restore

```filament
self.prior_restore = true
```

### g_withdraw_candidate_listed

```filament
self.withdraw_candidate_listed = true
  and self.withdrawal_scope = "candidate_only"
  and self.qualified_review_disposition = true
  and self.retained_offering_condition = "listed"
```

### g_withdraw_candidate_advisory

```filament
self.withdraw_candidate_advisory = true
  and self.withdrawal_scope = "candidate_only"
  and self.qualified_review_disposition = true
  and self.retained_offering_condition = "advisory"
```

### g_withdraw_candidate_blocked

```filament
self.withdraw_candidate_blocked = true
  and self.withdrawal_scope = "candidate_only"
  and self.qualified_review_disposition = true
  and self.retained_offering_condition = "blocked"
```

## Operations

### t01_unopened_proposed_claim_create

Source M73-T01. Verify G1. Atomically create the authoritative reservation for the exact publisher name, source and account.

Pre: g_claim_create

### t03_proposed_claimpending_claim_proof

Source M73-T03. Verify G2 and bind original exact ownership proof. No claim activation occurs.

Pre: g_claim_proof

### t05_claimpending_claimed_claim_recorded

Source M73-T05. Verify G3 from the original E001 claim_recorded observation. Read the active record, new revision and exact catalogue and index commit.

Pre: g_claim_recorded

### t05_claimpending_claimed_e295_activated

Source M73-T05. Verify the v2 activated outcome against the original request, verified absence of previous ownership, exact active claim revision and catalogue and index commit. Record or read back the same claim outcome as the original E001 route.

Pre: g_e295_activated

### t06_claimpending_proposed_claim_refused

Source M73-T06. Verify G3 from the original E001 claim_refused observation with its durable reason. Retain the proposed claim and the verified no-write outcome.

Pre: g_claim_refused

### t07_claimed_reviewing_submit

Source M73-T07. Verify G4/G5 and current pin. Request the owning review effect once per exact pin and record confirmed identity or unresolved request custody.

Pre: g_submit

### t09_reviewing_accepted_review_accept

Source M73-T09. Verify G6/G7 with exact current independent accepted assessment. Record qualified acceptance.

Pre: g_review_accept

### t10_reviewing_claimed_review_reject_claimed

Source M73-T10. Verify G6/G7 with original exact qualified refusal, then project Claimed from independently confirmed absence or exact existing condition.

Pre: g_review_reject_claimed

### t10_reviewing_listed_review_reject_listed

Source M73-T10. Verify G6/G7 with original exact qualified refusal, then project Listed from independently confirmed absence or exact existing condition.

Pre: g_review_reject_listed

### t10_reviewing_advisory_review_reject_advisory

Source M73-T10. Verify G6/G7 with original exact qualified refusal, then project Advisory from independently confirmed absence or exact existing condition.

Pre: g_review_reject_advisory

### t10_reviewing_blocked_review_reject_blocked

Source M73-T10. Verify G6/G7 with original exact qualified refusal, then project Blocked from independently confirmed absence or exact existing condition.

Pre: g_review_reject_blocked

### t12_reviewing_reviewing_revision_replace

Source M73-T12. Verify G4/G5 with a different current revision and recover prior review custody. Pin replacement, retain old findings and request/read original owning supersession and new review.

Pre: g_revision_replace

### t12_accepted_reviewing_revision_replace

Source M73-T12. Verify G4/G5 with a different current revision and recover prior review custody. Pin replacement, retain old findings and request/read original owning supersession and new review.

Pre: g_revision_replace

### t13_accepted_listed_publish

Source M73-T13. Verify G8 from the exact committed catalogue, index, manifest and accepted pin. Confirm the active publisher and that the candidate's own version is clear of advisory and block. A distinct, independently reviewed fixed version can become the new offering while the old blocked version and its digests remain blocked.

Pre: g_publish

### t14_listed_reviewing_submit

Source M73-T14. Verify G4/G5 and preserve original offering while pinning the new revision under its own review request.

Pre: g_submit

### t15_listed_advisory_advisory

Source M73-T15. Verify G9 on exact offered version and prior status. Preserve serving with the bound advisory.

Pre: g_advisory

### t16_listed_blocked_block

Source M73-T16. Verify G9 and exact authoritative committed block. Disable offering while preserving history.

Pre: g_block

### t16_advisory_blocked_block

Source M73-T16. Verify G9 and exact authoritative committed block. Disable offering while preserving history.

Pre: g_block

### t17_advisory_listed_restore

Source M73-T17. Verify G9/G10/G11 on exact prior cause and authorized restoration. Serve only the proved eligible original offering.

Pre: g_restore

### t17_blocked_listed_restore

Source M73-T17. Verify G9/G10/G11 on exact prior cause and authorized restoration. Serve only the proved eligible original offering.

Pre: g_restore

### t18_listed_withdrawn_withdraw_listing

Source M73-T18. Verify G9 with exact original entry and all applicable digests. Stop serving and keep history.

Pre: g_withdraw_listing

### t18_advisory_withdrawn_withdraw_listing

Source M73-T18. Verify G9 with exact original entry and all applicable digests. Stop serving and keep history.

Pre: g_withdraw_listing

### t18_blocked_withdrawn_withdraw_listing

Source M73-T18. Verify G9 with exact original entry and all applicable digests. Stop serving and keep history.

Pre: g_withdraw_listing

### t19_proposed_left_publisher_remove

Source M73-T19. Qualify the literal E001 `removed` disposition as preactivation cancellation through the original reservation record and verified absence of prior ownership. Close the original reservation and retain the name lock.

Pre: g_publisher_remove

### t19_claimpending_left_publisher_remove

Source M73-T19. Qualify the literal E001 `removed` disposition as preactivation cancellation through the original reservation record and verified absence of prior ownership. Close the original reservation and retain the name lock.

Pre: g_publisher_remove

### t19_claimed_left_publisher_remove

Source M73-T19. Verify G3/G11 from the exact E001 removed disposition. Record the affected entry dispositions for the scoped publisher departure and retain the name lock.

Pre: g_publisher_remove

### t19_claimed_left_e295_removed

Source M73-T19. Match the exact prior active owner and v2 removed outcome to the original protected request and committed claim revision. Verify each affected offering's disposition before recording or reading back the existing removal. Retain the permanent name lock.

Pre: g_e295_removed

### t20_claimed_claimed_publisher_move

Source M73-T20. Qualify the same-account move under FR-001 using the original publisher disposition. Preserve claim identity and change only the exact source binding. This claim-only operation creates no entry or review.

Pre: g_publisher_move

### t20_listed_listed_publisher_move

Source M73-T20. Verify G3/G11 and same-account qualified move under FR-001. Preserve serving record and, if reviewing, invalidate old publisher-dependent proof. A different account is unresolved authority.

Pre: g_publisher_move

### t20_advisory_advisory_publisher_move

Source M73-T20. Verify G3/G11 and same-account qualified move under FR-001. Preserve serving record and, if reviewing, invalidate old publisher-dependent proof. A different account is unresolved authority.

Pre: g_publisher_move

### t20_blocked_blocked_publisher_move

Source M73-T20. Verify G3/G11 and same-account qualified move under FR-001. Preserve serving record and, if reviewing, invalidate old publisher-dependent proof. A different account is unresolved authority.

Pre: g_publisher_move

### t20_reviewing_reviewing_publisher_move

Source M73-T20. Verify G3/G11 and same-account qualified move under FR-001. Preserve serving record and, if reviewing, invalidate old publisher-dependent proof. A different account is unresolved authority.

Pre: g_publisher_move

### t20_accepted_reviewing_publisher_move

Source M73-T20. Verify G3/G11 and a qualified changed publisher binding. Preserve original offering and keep old acceptance for history; requalification requires a new exact bound review.

Pre: g_publisher_move

### t23_reviewing_withdrawn_withdraw_entry

Source M73-T23. Verify G9 and the original whole-entry withdrawal receipt, including the review disposition and independently verified prior offering withdrawal or absent history. D-120 enters Withdrawn after the exact candidate cancellation and all required readbacks.

Pre: g_withdraw_entry

### t23_accepted_withdrawn_withdraw_entry

Source M73-T23. Verify G9 and the original whole-entry withdrawal receipt, including the review disposition and independently verified prior offering withdrawal or absent history. D-120 enters Withdrawn after the exact candidate cancellation and all required readbacks.

Pre: g_withdraw_entry

### t24_reviewing_reviewing_prior_advisory

Source M73-T24. Verify G9 on the exact earlier Listed offering. Project its original advisory and retain the replacement pin.

Pre: g_prior_advisory

### t24_accepted_accepted_prior_advisory

Source M73-T24. Verify G9 on the exact earlier Listed offering. Project its original advisory and retain the replacement pin.

Pre: g_prior_advisory

### t24_reviewing_reviewing_prior_block

Source M73-T24. Verify G9 on the exact earlier Listed or Advisory offering. Stop serving it and keep its block when any independent fixed replacement qualifies under G8.

Pre: g_prior_block

### t24_accepted_accepted_prior_block

Source M73-T24. Verify G9 on the exact earlier Listed or Advisory offering. Stop serving it and keep its block when any independent fixed replacement qualifies under G8.

Pre: g_prior_block

### t24_reviewing_reviewing_prior_restore

Source M73-T24. Verify G9/G10/G11 on the exact earlier Advisory or Blocked offering and lifted cause. Restore only that eligible offering.

Pre: g_prior_restore

### t24_accepted_accepted_prior_restore

Source M73-T24. Verify G9/G10/G11 on the exact earlier Advisory or Blocked offering and lifted cause. Restore only that eligible offering.

Pre: g_prior_restore

### t25_advisory_reviewing_submit

Source M73-T25. Verify G4/G5 for the new exact revision. Preserve the existing condition.

Pre: g_submit

### t25_blocked_reviewing_submit

Source M73-T25. Verify G4/G5 for the new exact revision. Preserve the existing condition.

Pre: g_submit

### t26_reviewing_listed_withdraw_candidate_listed

Source M73-T26. Verify G9 for exact candidate-only withdrawal with an independently read Listed original offering. Retire the candidate and retain earlier status.

Pre: g_withdraw_candidate_listed

### t26_accepted_listed_withdraw_candidate_listed

Source M73-T26. Verify G9 for exact candidate-only withdrawal with an independently read Listed original offering. Retire the candidate and retain earlier status.

Pre: g_withdraw_candidate_listed

### t26_reviewing_advisory_withdraw_candidate_advisory

Source M73-T26. Verify G9 for exact candidate-only withdrawal with an independently read Advisory original offering. Retire the candidate and retain earlier status.

Pre: g_withdraw_candidate_advisory

### t26_accepted_advisory_withdraw_candidate_advisory

Source M73-T26. Verify G9 for exact candidate-only withdrawal with an independently read Advisory original offering. Retire the candidate and retain earlier status.

Pre: g_withdraw_candidate_advisory

### t26_reviewing_blocked_withdraw_candidate_blocked

Source M73-T26. Verify G9 for exact candidate-only withdrawal with an independently read Blocked original offering. Retire the candidate and retain earlier status.

Pre: g_withdraw_candidate_blocked

### t26_accepted_blocked_withdraw_candidate_blocked

Source M73-T26. Verify G9 for exact candidate-only withdrawal with an independently read Blocked original offering. Retire the candidate and retain earlier status.

Pre: g_withdraw_candidate_blocked

## States

| State | Description |
|---|---|
| Unopened | Projection before any qualified E294 occurrence. No claim or provider reservation is established. |
| Proposed | Durable reserved candidate. Verify the exact source proof. |
| ClaimPending | The ownership proof is bound. Await original decision. |
| Claimed | Current active publisher; has no in-flight candidate in this entry projection. |
| Reviewing | An exact pin awaits verified independent disposition. Preserve prior offering if any. |
| Accepted | The exact current pin has independent acceptance and awaits publication. |
| Listed | The exact accepted revision has qualified publication and current active publisher. |
| Advisory | The offering preserves its exact advisory and notice. |
| Blocked | The offering is unavailable and retains its original block. |
| Withdrawn | Terminal exact withdrawal with history preserved. |
| Left | Terminal publisher claim disposition with permanent name lock. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Unopened | Proposed | t01_unopened_proposed_claim_create | g_claim_create | |
| Proposed | ClaimPending | t03_proposed_claimpending_claim_proof | g_claim_proof | |
| ClaimPending | Claimed | t05_claimpending_claimed_claim_recorded | g_claim_recorded | |
| ClaimPending | Claimed | t05_claimpending_claimed_e295_activated | g_e295_activated | |
| ClaimPending | Proposed | t06_claimpending_proposed_claim_refused | g_claim_refused | |
| Claimed | Reviewing | t07_claimed_reviewing_submit | g_submit | |
| Reviewing | Accepted | t09_reviewing_accepted_review_accept | g_review_accept | |
| Reviewing | Claimed | t10_reviewing_claimed_review_reject_claimed | g_review_reject_claimed | |
| Reviewing | Listed | t10_reviewing_listed_review_reject_listed | g_review_reject_listed | |
| Reviewing | Advisory | t10_reviewing_advisory_review_reject_advisory | g_review_reject_advisory | |
| Reviewing | Blocked | t10_reviewing_blocked_review_reject_blocked | g_review_reject_blocked | |
| Reviewing | Reviewing | t12_reviewing_reviewing_revision_replace | g_revision_replace | |
| Accepted | Reviewing | t12_accepted_reviewing_revision_replace | g_revision_replace | |
| Accepted | Listed | t13_accepted_listed_publish | g_publish | |
| Listed | Reviewing | t14_listed_reviewing_submit | g_submit | |
| Listed | Advisory | t15_listed_advisory_advisory | g_advisory | |
| Listed | Blocked | t16_listed_blocked_block | g_block | |
| Advisory | Blocked | t16_advisory_blocked_block | g_block | |
| Advisory | Listed | t17_advisory_listed_restore | g_restore | |
| Blocked | Listed | t17_blocked_listed_restore | g_restore | |
| Listed | Withdrawn | t18_listed_withdrawn_withdraw_listing | g_withdraw_listing | |
| Advisory | Withdrawn | t18_advisory_withdrawn_withdraw_listing | g_withdraw_listing | |
| Blocked | Withdrawn | t18_blocked_withdrawn_withdraw_listing | g_withdraw_listing | |
| Proposed | Left | t19_proposed_left_publisher_remove | g_publisher_remove | |
| ClaimPending | Left | t19_claimpending_left_publisher_remove | g_publisher_remove | |
| Claimed | Left | t19_claimed_left_publisher_remove | g_publisher_remove | |
| Claimed | Left | t19_claimed_left_e295_removed | g_e295_removed | |
| Claimed | Claimed | t20_claimed_claimed_publisher_move | g_publisher_move | |
| Listed | Listed | t20_listed_listed_publisher_move | g_publisher_move | |
| Advisory | Advisory | t20_advisory_advisory_publisher_move | g_publisher_move | |
| Blocked | Blocked | t20_blocked_blocked_publisher_move | g_publisher_move | |
| Reviewing | Reviewing | t20_reviewing_reviewing_publisher_move | g_publisher_move | |
| Accepted | Reviewing | t20_accepted_reviewing_publisher_move | g_publisher_move | |
| Reviewing | Withdrawn | t23_reviewing_withdrawn_withdraw_entry | g_withdraw_entry | |
| Accepted | Withdrawn | t23_accepted_withdrawn_withdraw_entry | g_withdraw_entry | |
| Reviewing | Reviewing | t24_reviewing_reviewing_prior_advisory | g_prior_advisory | |
| Accepted | Accepted | t24_accepted_accepted_prior_advisory | g_prior_advisory | |
| Reviewing | Reviewing | t24_reviewing_reviewing_prior_block | g_prior_block | |
| Accepted | Accepted | t24_accepted_accepted_prior_block | g_prior_block | |
| Reviewing | Reviewing | t24_reviewing_reviewing_prior_restore | g_prior_restore | |
| Accepted | Accepted | t24_accepted_accepted_prior_restore | g_prior_restore | |
| Advisory | Reviewing | t25_advisory_reviewing_submit | g_submit | |
| Blocked | Reviewing | t25_blocked_reviewing_submit | g_submit | |
| Reviewing | Listed | t26_reviewing_listed_withdraw_candidate_listed | g_withdraw_candidate_listed | |
| Accepted | Listed | t26_accepted_listed_withdraw_candidate_listed | g_withdraw_candidate_listed | |
| Reviewing | Advisory | t26_reviewing_advisory_withdraw_candidate_advisory | g_withdraw_candidate_advisory | |
| Accepted | Advisory | t26_accepted_advisory_withdraw_candidate_advisory | g_withdraw_candidate_advisory | |
| Reviewing | Blocked | t26_reviewing_blocked_withdraw_candidate_blocked | g_withdraw_candidate_blocked | |
| Accepted | Blocked | t26_accepted_blocked_withdraw_candidate_blocked | g_withdraw_candidate_blocked | |
