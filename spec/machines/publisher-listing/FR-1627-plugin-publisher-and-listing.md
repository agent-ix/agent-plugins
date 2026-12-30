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

M73 governs one publisher claim and the lifecycle of each catalogue entry bound to it. The authority is `agent-plugins`. The machine uses the factory operating contract at `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`, the SWM-1545 types at `e8dc67c2fc852e5a40e6972e90e30474cb48d043`, and event catalogue SWM-1546 at `a747e88cd9bf216fd0fdbfc311beca1443ad97b0`. [M73](ix://agent-ix/agent-plugins/M73) and [subject](ix://agent-ix/agent-plugins/subject_m73) define the typed projection.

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
| Listed | Current offering has exact committed publication evidence and an eligible active publisher. |
| Advisory | Current offering retains its advisory and notice. |
| Blocked | Offering is unavailable for new use, with a retained reason and history. |
| Withdrawn | Terminal entry or abandoned proposal with its exact withdrawal and history retained. |
| Left | Terminal claim projection. Release histories and the permanent name binding remain. |

```mermaid
stateDiagram-v2
    [*] --> Proposed: E294 bound reservation
    Proposed --> ClaimPending: E001 verified ownership
    ClaimPending --> Claimed: E295 recorded
    ClaimPending --> Proposed: E295 refused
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
    Proposed --> Left: E295 exact removal
    ClaimPending --> Left: E295 exact removal
    Claimed --> Left: E295 exact removal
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
| G3 | Protected maintainer capability, original disposition, expected revision and exact authoritative decision/commit proven. E295 must carry or unambiguously bind the right branch. A refusal requires a durable decision receipt and reason. | Hold with the unavailable read or wire branch. Never infer a refusal from no answer. |
| G4 | Publisher capability authorizes the exact current active claim and entry at the protected base. Account identity, claim revision and repository/source all match. | Protected read unavailable holds. A verified different or inactive publisher refuses. |
| G5 | Full source commit/tree, candidate head, catalogue delta, old digest history, candidate manifest and generated index validated; each outside entry is isolated to its allowed catalogue scope. | Hold for any unavailable history, proof or pin. Known invalid scope, mutable pin, digest substitution or unchanged revision under a fresh occurrence refuses. |
| G6 | Independently authorized catalogue reviewer, segregated from publisher and candidate author, uses the exact valid review subject and original M45 evidence; completion covers the whole governed diff and review method. | Hold on unavailable independence or method evidence. A verified conflict refuses. |
| G7 | E297 binds the exact current candidate head and source/tree revision, authorized review, covered target/digest evidence and current publisher binding. Review accepts only with the required satisfactory validation and native isolated target tests or a separately declared allowed method. | Refuse a stale or wrong head or publisher. Hold incomplete, unknown or unavailable review and identify the missing evidence. |
| G8 | E298 binds the currently Accepted candidate and its immutable accepted identity. Current authority, approvals, full history, status, active publisher, index generation and exact catalogue/manifest/index commit all independently read back. A prior blocked offering must first have an exact allowed restoration. The resulting listing preserves all status dispositions applicable to its exact version and digests. | Hold when evidence is unavailable; refuse a wrong, stale or blocked candidate. Never serve a publication merely because its commit was requested. |
| G9 | E299 binds exact original entry, current status revision and authority, reason and complete historical digest set when a version has been listed. Publishers can initiate advisory or withdrawal of their own entries. Blocking and restoration require an authorized maintainer effect. Audit emergency block and its later independent review duty. Withdrawal before publication may target the exact candidate with independently proven empty listing history. | Hold on missing evidence, refuse a stale, mismatched or unauthorized change. Missing digest data does not prove empty history. |
| G10 | Authoritative record links the restoration to the exact advisory/block cause now lifted, with current active publisher and eligible original served revision. FR-003 `lifted` projects as E299 `restored`. | Preserve existing status and serving record. |
| G11 | Continued eligibility requires an independently verified active successor binding, or withdrawal first. FR-001 supports a same-account repo move with new exact claim proof. An account change requires a separately declared and verified authority that reconciles the permanent name promise, and has no current supported path. Withdrawal-first can remove the claim without creating a new owner. | Preserve the committed owner and history. Hold when successor authority is unavailable; refuse removal while a live entry requires custody and no qualified successor exists. For independently known loss of eligibility, withhold eligibility to serve while retaining history and reconcile the owned status effect. |

## Transitions

A state change below applies only after qualified evidence. Refusals and holds have no provider effect. Audit the exact input, reason and expected/current revisions. E189 and E196 are independently authorized requests or readbacks under the requirements that own them. M73 never fabricates or emits them, and does not treat a request as committed review evidence. M74 can read publication evidence for its own E300.

| Row | From → To | Original event and guard | Effect or disposition |
|---|---|---|---|
| T01 | Absent → Proposed | E294, G1 | Reserve source and name and record the one proposed claim. |
| T02 | Absent → Absent | E294, G1 false/unknown | Refuse a known competing claim; hold an unreadable reservation. No extra claim. |
| T03 | Proposed → ClaimPending | E001, G2 | Bind exact verified ownership proof. |
| T04 | Proposed → Proposed | E001, G2 false/unknown | Record missing or wrong proof. |
| T05 | ClaimPending → Claimed | E295 claim recorded, G3 | Confirm active publisher record, bound catalogue/index commit and permanent owner identity. |
| T06 | ClaimPending → Proposed | E295 claim refused, G3 | Record exact refusal evidence and reason, keep the candidate context. A proved refusal carries no owner write. |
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
| T19 | Proposed, ClaimPending or Claimed → Left | E295 removed, G3/G11 | Close reservation or mark authoritative publisher record left as appropriate. Verify no other entry requires an active publisher. |
| T20 | Listed, Advisory, Blocked or Reviewing → same phase, Accepted → Reviewing | E295 source moved or authorized succession, G3/G11 | Reconcile exact active authority. A changed binding invalidates an in-flight acceptance and returns that candidate to Reviewing for a fresh exact pin/review; existing offering requires G11. A removed publisher with no qualifying successor or withdrawal holds/refuses. |
| T21 | Any recorded state → same | Authenticated exact replay, identity collision or stale revision | Replay original disposition without effects. Refuse content collision/stale attempt; hold unreadable original. |
| T22 | Withdrawn or Left → same | Fresh input of any kind | Refuse terminal mutation. A distinct subject must pass independent reservation checks including permanent claim history. |
| T23 | Reviewing or Accepted → Withdrawn | E299 withdrawn, G9, D-120 | Abandon the exact original entry/submission. If an earlier version is offered, whole-entry withdrawal requires its original offering and full digest history also in the bound scope. A candidate-only cancellation cannot change the earlier offering. |
| T24 | Reviewing or Accepted → same phase | E299 advisory, blocked or restored covering exact earlier offering, G9 and G10/G11 as applicable | Apply the source conditions of T15–T17 to the retained offering. Advisory starts from Listed. Block starts from Listed or Advisory. Restore starts from Advisory or Blocked. Preserve the replacement candidate and refuse publication while the prior offering is blocked. |
| T25 | Advisory or Blocked → Reviewing | E296, G4/G5 | Begin replacement; preserve earlier offering's condition. |
| T26 | Reviewing or Accepted → Listed, Advisory or Blocked | E299 withdrawn covering exact candidate only while earlier offering exists, G9 | Retire that candidate and retain prior offering's actual condition. |

A withdrawal-first sequence applies T18/T23 to the live entry, then settles the separately scoped publisher record once every live entry guard is clear. Terminal entry state does not prevent the authority recording a change to its distinct publisher record. The typed machine records the finite positive path and binding-specific self-loops. T02/T04/T08/T11/T21/T22 name protocol dispositions; no state or provider write occurs there.

## Protected effects and readback

| Effect | Authority and reservation | Exact readback and partial result |
|---|---|---|
| Reserve, activate, move or mark publisher left | Catalogue controller reserves the exact name/source lock, expected claim revision and provider lookup key. The owning maintainer commits the scoped publisher change only with qualified claim proof and current control. | Read exact provider decision or immutable catalogue and generated-index commit with the expected field delta. A retained reservation or one written file alone does not prove activation. Reconcile the original attempt before releasing its lock or requesting another write. |
| Pin candidate and initiate review or supersession | Agent-plugins pins only the exact candidate and separately requests the exact owning review/supersession effects under the current grant, keyed by original pin and review identity. A new review never inherits an earlier acceptance. | Record the original review and, if supersession was needed, its exact original disposition. An unresolved supersession stays visibly in custody. Preserve verified results if only one of the effects completes. Continue against the original remaining effect rather than redispatching the completed one. |
| Publish exact release or change status | Authorized maintainer and repository adapter consume a distinct protected permission for the exact accepted pin or targeted status revision. Publisher status requests establish no maintainer write authority. | Read back the immutable catalogue/index commit, complete changed entry/status, resulting eligibility and exact manifest/digest set. Preserve original serving condition and protect no-new-use on known block or lost authority. Reconcile original provider result on loss. |

Use the common decision, intent, receipt and process-move sequence for these effects. Bind the original event, effect intent, provider identity, original idempotency key and independently known provider lookup coordinate before dispatch. Release only the reservation owned by the settled attempt. A state projection consuming an authoritative original fact performs no second provider write.

## E295 catalogue correction proposal

Current [E295](ix://agent-ix/agent-plugins/E295) version 1 has mandatory `previous_owner:Principal` and `current_owner:Principal`. A pair of existing principals does not identify the terminal disposition, claim attempt or exact record/commit. A self-pair would be ambiguous among replay, refusal and move. First activation has no previous owner, while removal has no new one. M73 does not invent either or infer a branch. Until the catalogue owner approves a version and codec, hold an E295-dependent operation without qualifying authoritative branch evidence and report `publisher_disposition_unbound`. The structural machine and bounded proof show the qualified event path, with this production join held.

Proposed E295 version 2 keeps the original semantic ID, name, authority and M73 consumer. Use a closed discriminator `disposition`, exactly one branch, and common required `claim:Publisher` referring to the durable record, `request:EventRef` identifying the exact protected attempt or opening occurrence, `record_revision:Revision` for the authoritative decision record, and nonempty `evidence:EvidenceRef[]` for the exact original attempt, expected prior state, authority and commit/readback or refusal. No new event ID. Enforce forbidden branch fields so no owner can be smuggled into an otherwise valid branch.

| Disposition | Additional required fields | Forbidden fields | Proof and rows |
|---|---|---|---|
| `claim_recorded` | `current_owner:Principal`, `current_source:SourceEntityRef` | `previous_owner`, `previous_source`, `reason` | Original E294 and verified E001 ownership proof, previously unclaimed snapshot, exact active publisher and index commit. T05. |
| `claim_refused` | `reason:Reason` | `previous_owner`, `current_owner`, `previous_source`, `current_source` | Original pending attempt and exact durable maintainer refusal with no owner write. T06. |
| `source_moved` | `previous_owner:Principal`, `current_owner:Principal`, `previous_source:SourceEntityRef`, `current_source:SourceEntityRef` | `reason` | Same verified provider account on both owner references under FR-001, different exact repositories, new default-branch claim proof, active resulting record and index commit. G11. T20. |
| `removed` | `previous_source:SourceEntityRef`, `reason:Reason` | `current_owner`, `current_source` | `previous_owner:Principal` is required for a previously active record and forbidden for a preactivation abandonment, resolved against the exact prior record. Prove right to dispose, left or terminated reservation readback and withdrawal-first for live entries. T19/T20. |

For a closed codec, distinguish `removed` shapes by required `prior:enum(proposed,claim_pending,active)`, so an active removal requires `previous_owner` using the original account, and either preactivation removal forbids it. `request` binds the authentic original request or the protecting E004 for that exact intent when a Board-managed reservation supplies the operation authority. Claim activation or refusal evidence also joins original E294. Provider dispatch and decision evidence remain separately attributable. The evidence owner must resolve the existing shared logical types or explicitly approve their branch codecs. An actual successor beyond supported same-account repo movement is a separate authority decision. It cannot be inferred from E295 alongside the current claim promise. After catalogue approval, revise canonical E295, requiredness/proposal trace and the M73 extraction/model pin together; version 1 cannot silently decode as version 2 or acknowledge a version 2 operation by replay.

## Events, clocks and scope

M73 consumes exact [E001](ix://agent-ix/dev-team/E001) evidence and defines [E294](ix://agent-ix/agent-plugins/E294) through [E299](ix://agent-ix/agent-plugins/E299) in the canonical event directory. E294 and E296 start authorized inputs. E295 and E297–E299 require their original scoped dispositions. Project the original occurrence and own only agent-plugins facts. Review joins are [E189](ix://agent-ix/dev-team/E189) and [E196](ix://agent-ix/ix-board/E196). Release-set publication remains [E300](ix://agent-ix/ix-board/E300), which M74 may decide from independent evidence.

M73 has no clock. M68 owns the review duty, the shared M57 scheduler owns the exact E248 check cadence fact, and M14 owns any resulting Coordinator obligation/disposition. Preserve M73 pending review custody and offering when the duty is overdue. Absence or expiry never grants a review, release, withdrawal or transfer. No reinstall, upgrade, rollout, host activation, installed-version inventory or assumptions about the host result enter this machine. D-119 follows the D-126 provisional scope decision subject to owner override. Any later host-install lifecycle requires its own owner and machine. D-120 is T23.

## Invariants

1. A source has at most one active claim and a publisher name remains bound to its historical account. A pending reservation prevents competing activation.
2. New eligibility requires the currently approved and exact listed revision, current active publisher evidence and an exact committed catalogue/index listing.
3. A blocked or withdrawn offering is unavailable. Pending replacement preserves the original offering and its status. A review rejection cannot restore an older blocked or stale state.
4. Independence, original event identity, selected revision and source/tree are separate checks. Replays, stale revisions and unknown authority cannot write a second effect or substitute a different original. Withdrawal retains auditable history and covers only its proven original scope.
5. M73 emits only its owned facts and cannot manufacture a review request/supersession, release-set confirmation or host-install outcome.

## Existing behavior and disposition

| Source at `fad4083174afffefdd93398f4438115084bac637` | Disposition |
|---|---|
| FR-001 and `scripts/catalog.py` ownership extraction, default-branch claim verification, publisher review, checked generation | Keep durable identity and reservations, permanent account binding, native evidence and same-account move. Map native confirmed active/left and protected analysis to M73; request or qualify any missing owned effects. Current voluntary-left releases stay listed and clients ignore the record's left flag. Preserve historical entries. Whether legacy client selection must change, or removal must first withdraw every offering, remains an owner qualification decision. Current product behavior alone cannot prove G11 for a still-served offering. |
| FR-002, `scripts/catalog.py` review_release/review_change and `scripts/review_modules.py` | Keep the isolated delta/history/checksum/target/package evidence and exact independently reviewed head. Assign explicit review/publish phases and read back normalized native evidence. Do not treat catalogue validation or a trusted verifier run by itself as independent review or confirmed commit. |
| FR-003 and `scripts/catalog.py` review_withdrawals | Keep authority, original release, all digests, strictly advanced revisions, notices/history and independent emergency review duty. `lifted` maps to E299 restored with exact cause and maintainer effect. Publisher requests may precede that effect. D-120 adds exact unlisted-abandonment state. |
| CONTRIBUTING own-plugin pin, review and release steps | Keep declared scoped review and listing evidence as specified in T3 §9.7. Separate subsequent verified host actions; T3 §9.7 keeps publisher, catalogue, review and withdrawal capabilities. |

## Assessment and open source joins

The state graph and guarded paths cover all reviewed states, both D-120 exits, exact withdrawals and no-effect handling. The bounded model in `spec/formal/M73.fsl` checks graph reachability, nonterminal exits, finite evidence combinations and safety. It does not establish live provider capability, deployment compatibility, cross-owner registration or end-to-end qualification.

Run `fsl check spec/formal/M73.fsl` and `fsl run spec/formal/M73.run.json` from the repository root. The checked run uses FSL 0.4.1, returns `true` and checks 46 typed edges, 81 review combinations, 1,485 publication combinations, 45 serving combinations and 405 whole-entry withdrawal combinations, plus earlier-offering status choices and named claim, move and replay cases.

1. E295 version 2 branch shape awaits the catalogue owner and exact codec. In the pinned version, report the explicit hold for unbound dispositions.
2. Exact Board M45 review request, supersession and reviewer/candidate proof readback with the E294–E299 adapter still need cross-owner qualification. Review requests keep the owning authority and cannot satisfy G6/G7 alone.
3. Resolve legacy voluntary-left eligibility against G11 with the owner. D-120 terminal marking of unlisted proposals requires authoritative E299 history, which the current version-based FR-003 recorder alone does not establish. If that evidence cannot be read, hold and name it.
4. Independent Quoin assessment and design review are pending, together with recorded decisions on the source joins. D-119/D-126 scope and D-120 intent are explicit.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1627-AC-1 | The projection has all ten reviewed states, both D-120 abandonment exits and exact current offering custody. Terminal records preserve history and the permanent name lock. | Typed machine and bounded FSL |
| FR-1627-AC-2 | Every guard uses original scoped authority and immutable coordinates under one current snapshot. Unknown, stale, unauthorized, competing and replay inputs cannot authorize a duplicate or unsupported write. | Inspection and bounded FSL |
| FR-1627-AC-3 | Only the exact independently accepted pin and verified publication or restoration can establish eligibility. An active publisher is required, and a blocked offering cannot be served. | Inspection and bounded FSL |
| FR-1627-AC-4 | M73 owns only its catalogue facts and records readback of independent externally owned effects. Clocks, review duty and host-install behavior remain with their owning authorities. | Cross-owner review |

## Dependencies

The native catalogue requires the existing publisher claim, outside-release review and withdrawal authorities in [FR-001](../../functional/FR-001-claim-publisher-name.md), [FR-002](../../functional/FR-002-review-outside-release.md) and [FR-003](../../functional/FR-003-withdraw-release.md). The I-53 review, merge and closure specifications in SWM-1611 through SWM-1615 govern their separate provider effects. M73 uses independently qualified review and supersession readbacks. Its common operating contract is pinned in the typed machine.
