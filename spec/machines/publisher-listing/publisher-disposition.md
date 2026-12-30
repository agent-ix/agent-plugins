---
id: m73_publisher_disposition
title: M73 publisher decision readback
type: value_object
object: value_object
---

# [m73_publisher_disposition] M73 publisher decision readback

The catalogue controller owns this immutable record. Its owning adapter reports it through E001 with the fact key `m73.publisher_disposition` and the exact record revision. Resolve the value against the original protected operation, capability, prior claim revision and provider readback. The complete record binds the original decision even when no state write occurred.

| Disposition | Original proof |
|---|---|
| `claim_recorded` | The original claim and ownership proof, verified absence of an active claim before the decision, and the exact authorized commit containing the new active claim, catalogue and generated index. |
| `claim_refused` | The exact pending attempt and attributable maintainer refusal with its reason and verified absence of this attempt's owner write. |
| `source_moved` | The exact previous and new repositories, both under the same historical provider-account ID, the new claim proof, and the precise active claim and index commit. E295 v1 may corroborate the principal pair for this branch. |
| `removed` | The exact authorized cancellation of a preactivation reservation or catalogue/index commit marking an active claim left. Verify the departure kind and all affected entry dispositions. |

The adapter assigns the tag from the recorded result and verifies each branch against its declared prior state. A closed pull request, an unverified missing record, and a principal pair by themselves supply no publisher disposition. Replay preserves the original record and occurrence.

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
