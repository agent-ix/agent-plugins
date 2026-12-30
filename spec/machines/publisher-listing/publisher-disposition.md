---
id: m73_publisher_disposition
title: M73 publisher decision readback
type: value_object
object: value_object
---

# [m73_publisher_disposition] M73 publisher decision readback

The catalogue controller owns this immutable record. Its owning adapter reports it through E001 with the fact key `m73.publisher_disposition` and the exact record revision. E295 v2 points to the same record using the committed claim revision, original request and source evidence. Resolve either observation against the same protected operation, capability, prior claim revision and original provider readback. The complete record binds the original decision even when no state write occurred.

| Disposition | Original proof |
|---|---|
| `claim_recorded` | The original claim and ownership proof, verified absence of an active claim before the decision, and the exact authorized commit containing the new active claim, catalogue and generated index. |
| `claim_refused` | The exact pending attempt and attributable maintainer refusal with its reason and verified absence of this attempt's owner write. |
| `source_moved` | The exact previous and new repositories, both under the same historical provider-account ID, the new claim proof, and the precise active claim and index commit. E295 v1 may corroborate the principal pair for this branch. |
| `removed` | The exact authorized cancellation of a preactivation reservation or catalogue/index commit marking an active claim left. Verify the departure kind and all affected entry dispositions. |

The adapter assigns the normalized branch from the recorded result and its verified prior state. Literal E001 `removed` selects preactivation reservation cancellation only when the original record proves that cancellation and absence of prior ownership. E295 v2 uses `activated` for `claim_recorded`, `changed` for `source_moved` and `removed` for the departure of a prior active owner. Require the original authoritative decision and proof for each branch.

The catalogue controller uses the same atomic compare-and-record transaction for either wire. Compare the expected protected record revision and commit the outcome binding for the exact claim, committed decision revision and protected request with its local projection and winning ingress. A racing observation that loses the compare rereads the winner and compares the new revision before recording its distinct ingress and returning the existing projection.

Each ingress record retains the scoped issuer-qualified occurrence, source event kind, original schema version, arm, binding and content. An exact replay returns the original result. Conflicting reuse of the same issuer-qualified occurrence refuses and retains the original ingress. A separately qualified ingress identity for the same protected outcome returns the same projection without another protected or local state advance.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| disposition | String | 1..1 | |
| claim | JsonObject | 1..1 | |
| original_request | JsonObject | 1..1 | |
| previous_revision | JsonObject | 1..1 | |
| decision_revision | JsonObject | 1..1 | |
| actor_authority | JsonObject | 1..1 | |
| disposition_proof | JsonObject | 1..1 | |
