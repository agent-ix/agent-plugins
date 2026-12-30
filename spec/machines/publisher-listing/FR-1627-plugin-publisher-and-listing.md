---
id: FR-1627
title: "Plugin publisher and listing"
type: FR
relationships:
  - type: references
    target: ix://agent-ix/agent-plugins/M73
  - type: references
    target: ix://agent-ix/agent-plugins/subject_m73
  - type: references
    target: ix://agent-ix/dev-team/FR-1546
---

# [FR-1627] Plugin publisher and listing

## Description

M73 governs one publisher claim and the lifecycle of each catalogue entry bound to it. The authority is `agent-plugins`. The machine uses the factory operating contract at `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`, the SWM-1545 types at `e8dc67c2fc852e5a40e6972e90e30474cb48d043`, and event catalogue SWM-1546 at `cd1cee9331329fbda2945eda0a3e3c216cd04d75`. [M73](ix://agent-ix/agent-plugins/M73) and [subject](ix://agent-ix/agent-plugins/subject_m73) define the typed projection.

## Identity and custody

- A claim has a stable publisher name, an issuer-qualified repository identity, a provider-account identity, a durable claim ID and an advancing record revision. A login and URL are display coordinates. Preserve the permanent historical lock on the publisher name, even after it leaves. Serialize competing reservations and active source bindings at the authoritative catalogue. A claim can govern several entries. They share the authoritative publisher record and cannot acquire separate ownership by committing a listing.
- An entry binds its issuer-qualified catalogue entry ID to the claim. Its candidate pins the proposal or pull request ID and immutable head, source repository and commit/tree, release module/version and complete target/digest manifest, canonical catalogue base and proposed manifest and index trees. A source tag or branch name is only evidence for the resolved immutable source. A contrary change to the pin, governed diff, applicable proof or publisher binding invalidates review qualification.
- Distinguish the in-flight candidate from the current offering. The latter binds the exact accepted revision, catalogue and index commit, approved manifest, recorded display status and status revision. During replacement review or acceptance, preserve the offering and its exact recorded status. An emergency block remains possible then. A withdrawal affects the original target named by its proof. Keep prior claims, reviews, listings, digests and withdrawal records for audit.
- Verify guards against authoritative readback. Apply each accepted effect with the expected current record/index revisions and applicable ownership locks. Re-read the committed result before reporting success and retain the canonical occurrence and original disposition. On concurrency, a stale candidate or record must be reconciled against the new truth. An unavailable result holds pending. Read the exact original after a timeout before any reattempt with the same idempotency key. An unattributed or contradictory result holds for reconciliation. Verified no-effect permits a reattempt only under the common effect contract. No new effect follows from a duplicate or stale occurrence.

## States

| State | Durable meaning |
|---|---|
| Proposed | Registered claim candidate under the authoritative name/source reservation, awaiting complete ownership proof. The absence of a claim is outside this machine. |
| ClaimPending | Ownership evidence verified, decision pending. |
| Claimed | Active durable publisher record with no current entry candidate in review. Other entries may independently use this claim. |
| Reviewing | Exact revision pinned and review requested or awaiting a verified independent review. An earlier offering may remain in force. |
| Accepted | Exact current candidate has independent accepted evidence. Publication is pending. An earlier offering may remain in force. |
| Listed | Current offering has exact committed publication evidence and eligible serving custody. An exact prior offering can retain that custody under the declared voluntary-departure rule. |
| Advisory | Current offering retains its advisory and notice. |
| Blocked | Offering is unavailable for new use, with a retained reason and history. |
| Withdrawn | Terminal entry or abandoned proposal with its exact withdrawal and history retained. |
| Left | Terminal claim projection. Release histories and the permanent name binding remain. |

```mermaid
stateDiagram-v2
    [*] --> Proposed: E294 bound reservation
    Proposed --> ClaimPending: E001 verified ownership
    ClaimPending --> Claimed: E295 activated or E001 claim recorded
    ClaimPending --> Proposed: E001 claim refused
    Claimed --> Reviewing: E296 exact submission
    Reviewing --> Accepted: E297 qualified acceptance
    Reviewing --> Claimed: E297 refusal, no prior offering
    Accepted --> Listed: E298 verified publication
    Listed --> Reviewing: E296 replacement
    Advisory --> Reviewing: E296 replacement
    Blocked --> Reviewing: E296 replacement
    Accepted --> Reviewing: Exact revision or active binding changes
    Listed --> Advisory: E299 advisory
    Listed --> Blocked: E299 block
    Advisory --> Blocked: E299 block
    Advisory --> Listed: E299 restore
    Blocked --> Listed: E299 restore
    Listed --> Withdrawn: E299 exact withdrawal
    Advisory --> Withdrawn: E299 exact withdrawal
    Blocked --> Withdrawn: E299 exact withdrawal
    Reviewing --> Withdrawn: E299 D-120
    Accepted --> Withdrawn: E299 D-120
    Proposed --> Left: E001 exact removal
    ClaimPending --> Left: E001 exact removal
    Claimed --> Left: E295 removed or E001 exact removal
    Withdrawn --> [*]
    Left --> [*]
```

The transition table includes the revision-specific loops and projection of the earlier offering after a replacement ends.

## Actors and guards

Roles and task kinds are issuer-qualified, versioned declarations. Resolve the applicable policy and principal/capability bindings at the attempted effect. Publisher, catalogue maintainer and independent reviewer below name capabilities. No literal profile or task name alone authorizes an effect.

| Guard | Verified condition and authority | Missing, unknown or contradictory |
|---|---|---|
| G1 | Authorized E294 origin and exact source/account. Catalogue proves the name and source reservation can be created, including namespace checks and full history. | Hold for catalogue evidence. Known collision refuses and names the verified current claimant. |
| G2 | FR-001 proof matches exact claim, provider-account ID, public repository, claim PR and full proof commit on the repository's default branch; anonymous read validates the required file contents. E001 refers to that exact proof occurrence. | Preserve Proposed and name the missing proof. A wrong proof refuses; a temporary unresolved read can be retried with the original identity. |
| G3 | Protected maintainer capability, original disposition, expected revision and exact authoritative decision or commit proven through the catalogue controller's [publisher decision readback](publisher-disposition.md). A refusal requires a durable decision receipt and reason. | Hold with `publisher_disposition_unbound` when the exact decision is unavailable. A missing answer supplies no refusal evidence. |
| G4 | Publisher capability authorizes the exact current active claim and entry at the protected base. Account identity, claim revision and repository/source all match. | Protected read unavailable holds. A verified different or inactive publisher refuses. |
| G5 | Full source commit/tree, candidate head, catalogue delta, old digest history, candidate manifest and generated index validated; each outside entry is isolated to its allowed catalogue scope. | Hold for any unavailable history, proof or pin. Known invalid scope, mutable pin, digest substitution or unchanged revision under a fresh occurrence refuses. |
| G6 | Independently authorized catalogue reviewer, segregated from publisher and candidate author, uses the exact valid review subject and original M45 evidence; completion covers the whole governed diff and review method. | Hold on unavailable independence or method evidence. A verified conflict refuses. |
| G7 | E297 binds the exact current candidate head and source/tree revision, authorized review, covered target/digest evidence and current publisher binding. Review accepts only with the required satisfactory validation and native isolated target tests or a separately declared allowed method. | Refuse a stale or wrong head or publisher. Hold incomplete, unknown or unavailable review and identify the missing evidence. |
| G8 | E298 binds the currently Accepted candidate and its immutable accepted identity. Current authority, approvals, full history, the candidate's own status, active publisher, index generation and exact catalogue, manifest and index commit all independently read back. An independently approved fixed version may replace a blocked predecessor when the exact new version and its digests qualify. Reused blocked digests fail this check. The predecessor retains its recorded block. | Hold when evidence is unavailable. Refuse a wrong or stale candidate, or one whose own version has an advisory or block. Serving starts only on verified publication. |
| G9 | E299 binds the exact original entry, current status revision, authority, reason and complete historical digest set for each listed version in scope. A publisher can request and seek changes to its own eligible withdrawal under FR-003. Changes to a maintainer's disposition require maintainer authority. Record the qualified maintainer effect separately from the request. Audit emergency block and its later independent review duty. For candidate abandonment, verify the exact [withdrawal receipt](withdrawal-receipt.md) and review disposition. | Hold on missing evidence. Refuse a stale, mismatched or unauthorized change. Empty listing history requires complete verification. |
| G10 | Authoritative record links the restoration to the exact advisory/block cause now lifted, with current active publisher and eligible original served revision. FR-003 `lifted` projects as E299 `restored`. | Preserve existing status and serving record. |
| G11 | A move requires an independently verified same-account successor under FR-001 and new exact claim proof. For a verified voluntary departure, the exact previously listed offerings and their statuses may continue under the recorded departure disposition. New publication and restoration require an active publisher. For involuntary removal verify the complete FR-001 advisory or block dispositions. | Preserve the committed owner and history. Hold when departure or successor evidence is unavailable. A raw `left` flag cannot establish the scope or eligibility of any offering. |

## Transitions

A state change below applies only after qualified evidence. Refusals and holds have no provider effect. Audit the exact input, reason and expected/current revisions. E189 and E196 are independently authorized requests or readbacks under the requirements that own them. M73 never fabricates or emits them, and does not treat a request as committed review evidence. M74 can read publication evidence for its own E300.

| Row | From → To | Original event and guard | Effect or disposition |
|---|---|---|---|
| T01 | Absent → Proposed | E294, G1 | Reserve source and name and record the one proposed claim. |
| T02 | Absent → Absent | E294, G1 false/unknown | Refuse a known competing claim; hold an unreadable reservation. No extra claim. |
| T03 | Proposed → ClaimPending | E001, G2 | Bind exact verified ownership proof. |
| T04 | Proposed → Proposed | E001, G2 false/unknown | Record missing or wrong proof. |
| T05 | ClaimPending → Claimed | E295 v2 `activated` or E001 publisher disposition `claim_recorded`, G3 | Confirm absence of prior ownership, the active publisher record, the bound catalogue/index commit and permanent owner identity. |
| T06 | ClaimPending → Proposed | E001 publisher disposition `claim_refused`, G3 | Record exact refusal evidence and reason, keep the candidate context. A proved refusal carries no owner write. |
| T07 | Claimed → Reviewing | E296, G4/G5 | Pin exact candidate and request the owning review effect. |
| T08 | Claimed → Claimed | E296, G4/G5 false/unknown | Refuse wrong publisher/revision/scope, or hold a missing proof, without issuing a review request. |
| T09 | Reviewing → Accepted | E297 accepted, G6/G7 | Store exact independent acceptance, separate from publication. |
| T10 | Reviewing → Claimed, Listed, Advisory or Blocked | E297 refused, G6/G7 | Record qualified findings and end that candidate. Restore the projection of the unchanged offering if there was one, including its current block or advisory. |
| T11 | Reviewing → Reviewing | E297, G6/G7 false/unknown or incomplete | Preserve candidate, refuse wrong revision/independence, hold unknown or incomplete evidence. |
| T12 | Reviewing or Accepted → Reviewing | E296 new exact revision, G4/G5 | Pin replacement, keep old review/findings. Request or read exact M45 supersession and request a new review. An old acceptance never qualifies the new pin. Hold still-open earlier review custody until owning reconciliation is recorded. |
| T13 | Accepted → Listed | E298, G8 | Confirm publication with the exact repository/index commit and update current offering. |
| T14 | Listed → Reviewing | E296, G4/G5 | Begin replacement; keep original offering and its condition until a qualified change. |
| T15 | Listed → Advisory | E299 advisory, G9 | Retain offering and named notice. |
| T16 | Listed or Advisory → Blocked | E299 blocked, G9 | Stop serving that offering and keep its record. |
| T17 | Advisory or Blocked → Listed | E299 restored, G9/G10/G11 | Restore exact eligible offering after lift. |
| T18 | Listed, Advisory or Blocked → Withdrawn | E299 withdrawn, G9 | Remove eligibility for the exact original offering, retain all history, names and digests. |
| T19 | Proposed, ClaimPending or Claimed → Left | E001 publisher disposition `removed`, or E295 v2 `removed` for Claimed, G3/G11 | Close reservation or mark the authoritative publisher record left. The E295 path requires a prior active owner. Verify the recorded custody outcome for each affected entry. |
| T20 | Claimed, Listed, Advisory, Blocked or Reviewing → same phase, Accepted → Reviewing | E295 v2 `changed` or qualified v1 pair, each joined to publisher disposition `source_moved`, G3/G11 | Reconcile the exact same-account move. The claim-only row changes publisher custody without creating an entry or review. A changed binding invalidates an in-flight acceptance and returns that candidate to Reviewing for a fresh exact pin and review. An existing offering retains its verified status. |
| T21 | Any recorded state → same | Authenticated exact replay, second observation of the same protected publisher outcome, identity collision or stale revision | Return the committed disposition and preserve the original ingress record of each qualified observation. Refuse different content under the same issuer-qualified occurrence or a stale attempt whose outcome cannot qualify. Hold unreadable original evidence. |
| T22 | Withdrawn or Left → same | Fresh input of any kind | Refuse terminal mutation. A distinct subject must pass independent reservation checks including permanent claim history. |
| T23 | Reviewing or Accepted → Withdrawn | E299 withdrawn, G9, D-120 | Verify the whole-entry withdrawal receipt. Preserve the original review disposition and the cancelled candidate. Where an earlier version is offered, verify its separate withdrawal and full digest history before entering Withdrawn. |
| T24 | Reviewing or Accepted → same phase | E299 advisory, blocked or restored covering exact earlier offering, G9 and G10/G11 as applicable | Apply T15–T17 to the retained offering and preserve the replacement candidate. A fixed replacement follows its own publication checks and preserves the predecessor's status. |
| T25 | Advisory or Blocked → Reviewing | E296, G4/G5 | Begin replacement; preserve earlier offering's condition. |
| T26 | Reviewing or Accepted → Listed, Advisory or Blocked | E299 withdrawn covering exact candidate only while earlier offering exists, G9 | Verify the candidate-only withdrawal receipt and its original review disposition. Retire that candidate and select the prior offering's exact independently verified condition. |

The publisher projection and each entry have different protected identities. The controller reads every affected entry before settling departure under T19. An exact voluntary departure may retain eligible published offerings. An involuntary removal requires the recorded FR-001 status dispositions. The typed machine records the finite positive path and binding-specific self-loops. T02/T04/T08/T11/T21/T22 record protocol dispositions without a state or provider write.

## Protected effects and readback

| Effect | Authority and reservation | Exact readback and partial result |
|---|---|---|
| Reserve, activate, move or mark publisher left | Catalogue controller reserves the exact name/source lock, expected claim revision and provider lookup key. The owning maintainer commits the scoped publisher change only with qualified claim proof and current control. | Read exact provider decision or immutable catalogue and generated-index commit with the expected field delta. A retained reservation or one written file alone does not prove activation. Reconcile the original attempt before releasing its lock or requesting another write. |
| Pin candidate and initiate review or supersession | Agent-plugins pins only the exact candidate and separately requests M45 operations under the exact declared Board review authority, keyed by original pin and review identity. A publisher's E296 cannot itself issue E189. A new review requires its own approval for the pinned candidate. | Record the original E191 and protected reviewer/head/findings evidence. When needed, settle the earlier review with exact E196 supersession or the E420 cancellation appropriate to the operation. Preserve verified results if only one effect completes, and reconcile the remaining original effect. |
| Publish exact release or change status | Authorized maintainer and repository adapter consume a distinct protected permission for the exact accepted pin or targeted status revision. Publisher status requests establish no maintainer write authority. | Read back the immutable catalogue/index commit, complete changed entry/status, resulting eligibility and exact manifest/digest set. Preserve original serving condition and protect no-new-use on known block or lost authority. Reconcile original provider result on loss. |

Use the common decision, intent, receipt and process-move sequence for these effects. Bind the original event, effect intent, provider identity, original idempotency key and independently known provider lookup coordinate before dispatch. Release only the reservation owned by the settled attempt. A state projection consuming an authoritative original fact performs no second provider write.

## Publisher decision evidence

[E295](ix://agent-ix/agent-plugins/E295) v2 binds the exact `claim`, `claim_revision`, protected `request`, and nonempty `evidence` to one closed arm: `activated` (current owner), `changed` (both owners), or `removed` (previous owner). Validate the original wire version, maintainer authority and [publisher decision readback](publisher-disposition.md) before selecting a transition. A missing authoritative disposition yields `publisher_disposition_unbound`. The v1 principal pair retains its original meaning and can corroborate only an independently verified same-account move.

Claims refused before activation use E001 `claim_refused`. A proposal withdrawn before activation uses literal E001 `removed`, with a verified reservation cancellation and absence of prior ownership selecting the preactivation branch. E295 v2 `removed` requires a prior active owner and settled offering custody. Activation and active departure can also be observed through original E001 readback.

E001 and E295 use one atomic compare-and-record operation keyed by the exact claim, committed decision revision and protected request. The winning transaction records the original protected outcome, the local projection and the qualified ingress together. Racing first observations compare the same protected record revision. The loser rereads the committed outcome and compares the new revision before recording its ingress. A different qualified observation of the same protected outcome returns that projection without advancing the claim or repeating the mutation.

Identify an ingress by its authenticated issuer and occurrence identifier. Keep its source kind, original schema version, disposition arm, exact binding and content under that identity. Exact delivery replay returns the original result. Reuse of the same issuer-qualified identity with conflicting content refuses and preserves the original record. A different issuer with the same raw occurrence number has a separate identity and must independently qualify.

## Events, clocks and scope

M73 consumes exact [E001](ix://agent-ix/dev-team/E001) evidence and defines [E294](ix://agent-ix/agent-plugins/E294) through [E299](ix://agent-ix/agent-plugins/E299) in the canonical event directory. E294 and E296 start authorized inputs. E295 and E297–E299 require their original scoped dispositions. Project the original occurrence and own only agent-plugins facts. M45 independently owns [E189](ix://agent-ix/dev-team/E189) request admission, [E191](ix://agent-ix/ix-board/E191) attributable review evidence, [E196](ix://agent-ix/ix-board/E196) supersession and [E420](ix://agent-ix/ix-board/E420) cancellation at Board `973d0794450660a3eb46e27c3a9940b0a8c28863`. M02's Quoin E018/E019 and M74's catalogue evidence concern their own subjects. A verified M73 listing supplies evidence to M74, whose Board release authorization owns the separate E300 decision.

M73 has no clock. M68 owns the review duty, the shared M57 scheduler owns the exact E248 check cadence fact, and M14 owns any resulting Coordinator obligation/disposition. Preserve M73 pending review custody and offering when the duty is overdue. Absence or expiry never grants a review, release, withdrawal or transfer. No reinstall, upgrade, rollout, host activation, installed-version inventory or assumptions about the host result enter this machine. D-119 follows the D-126 provisional scope decision subject to owner override. Any later host-install lifecycle requires its own owner and machine. D-120 is T23.

## Invariants

1. A source has at most one active claim and a publisher name remains bound to its historical account. A pending reservation prevents competing activation.
2. New publication and restoration require current active publisher evidence and the exact approved publication. Existing offering eligibility uses the original status and exact continued custody, including the explicit FR-001 voluntary-departure path.
3. A blocked or withdrawn offering is unavailable. Pending replacement preserves the original offering and its status. A review rejection cannot restore an older blocked or stale state.
4. Independence, original event identity, selected revision and source/tree are separate checks. Replays, stale revisions and unknown authority cannot write a second effect or substitute a different original. Withdrawal retains auditable history and covers only its proven original scope.
5. M73 emits only its owned facts and cannot manufacture a review request/supersession, release-set confirmation or host-install outcome.

## Existing behavior and disposition

| Source at `fad4083174afffefdd93398f4438115084bac637` | Disposition |
|---|---|
| FR-001 and `scripts/catalog.py` ownership extraction, default-branch claim verification, publisher review, checked generation | Keep durable identity and reservations, permanent account binding, native evidence, same-account move and the recorded custody of releases upon voluntary departure. Map confirmed active/left and protected decisions to M73. Require exact departure proof to distinguish retained publication from involuntary removal with complete FR-001 dispositions. |
| FR-002, `scripts/catalog.py` review_release/review_change and `scripts/review_modules.py` | Keep the isolated delta/history/checksum/target/package evidence and exact independently reviewed head. Assign explicit review/publish phases and read back normalized native evidence. Do not treat catalogue validation or a trusted verifier run by itself as independent review or confirmed commit. |
| FR-003 and `scripts/catalog.py` review_withdrawals | Keep request ownership, maintainer effect, original release and digest history, advancing revisions, and independent emergency review duty. `lifted` maps to E299 restored with exact cause. Preserve blocks on the old version while reviewing a distinct fixed version. Extend the specification with the D-120 original candidate cancellation receipt. The existing version-withdrawal record continues to require a listed digest history. |
| CONTRIBUTING own-plugin pin, review and release steps | Keep declared scoped review and listing evidence as specified in T3 §9.7. Separate subsequent verified host actions; T3 §9.7 keeps publisher, catalogue, review and withdrawal capabilities. |

## Assessment and open source joins

The state graph and guarded paths cover all reviewed states, both D-120 exits, exact withdrawals and no-effect handling. The bounded model in `spec/formal/M73.fsl` checks graph reachability, nonterminal exits, finite evidence combinations and safety. It does not establish live provider capability, deployment compatibility, cross-owner registration or end-to-end qualification.

Run `fsl check spec/formal/M73.fsl` and `fsl run spec/formal/M73.run.json` from the repository root. FSL 0.4.0 returns `true` for the 49-edge model. The bounded checks vary original review and publisher authority, exact candidate version and status, earlier offering condition, withdrawal scope, history and custody. They also exercise claim-only movement, qualified voluntary departure, both orders of racing E001 and E295 observations, exact and conflicting ingress replay, and stale and unreadable evidence.

1. D-120 closes both Reviewing and Accepted under T23 with an exact whole-entry receipt. If an earlier offering should persist, T26 settles only the candidate and records the actual retained offering condition. The existing FR-003 version recorder needs a separate protected candidate-cancellation receipt to qualify an unpublished proposal. Unknown ownership or review custody holds.
2. E295 v2 projects the three catalogue-defined protected publisher outcomes. Version 1 retains pair semantics and E001 retains the independent original decision path. FR-001 voluntary departure retains only the evidenced prior offering scope. FR-003 status history remains independent of candidate acceptance and replacement.
3. Cross-owner code qualification remains for the catalogue adapter's M45 effect readbacks and the separate M74 release authorization. The published M45 sources define the review evidence, supersession and cancellation boundaries. M02 design decisions remain separate from the exact accepted catalogue candidate.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1627-AC-1 | The projection has all ten reviewed states, both D-120 abandonment exits and exact current offering custody. Terminal records preserve history and the permanent name lock. | Typed machine and bounded FSL |
| FR-1627-AC-2 | Every guard uses original scoped authority and immutable coordinates under one current snapshot. Unknown, stale, unauthorized, competing and replay inputs cannot authorize a duplicate or unsupported write. | Inspection and bounded FSL |
| FR-1627-AC-3 | Initial publication and restoration require the exact independently accepted pin, verified provider effect and an active publisher. The exact prior offering may retain eligibility under a verified voluntary departure. A blocked offering cannot be served. | Inspection and bounded FSL |
| FR-1627-AC-4 | M73 owns only its catalogue facts and records readback of independent externally owned effects. Clocks, review duty and host-install behavior remain with their owning authorities. | Cross-owner review |

## Dependencies

The native catalogue requires the existing publisher claim, outside-release review and withdrawal authorities in [FR-001](../../functional/FR-001-claim-publisher-name.md), [FR-002](../../functional/FR-002-review-outside-release.md) and [FR-003](../../functional/FR-003-withdraw-release.md). The I-53 review, merge and closure specifications in SWM-1611 through SWM-1615 govern their separate provider effects. M73 uses independently qualified review and supersession readbacks. Its common operating contract is pinned in the typed machine.
