---
id: m73_withdrawal_receipt
title: M73 entry withdrawal readback
type: value_object
object: value_object
---

# [m73_withdrawal_receipt] M73 entry withdrawal readback

The catalogue controller records an immutable disposition for the exact original entry and submission. The E299 authority reference resolves this record at its immutable revision. Read back the candidate cancellation and the M45 disposition of the same original review, round and head. Verify the original posting-effect outcome or the authorized transfer of that exact unresolved effect, and the complete carried or discharged finding set. A verified empty finding set must come from the owner readback. If no review was issued, require an independent verified no-review record for the candidate and original request. An unavailable disposition leaves the catalogue operation pending with its original identity.

| Scope | Original proof and projection |
|---|---|
| `whole_entry` | The authorized original cancellation covers the exact entry and candidate. If no version was listed, independently verify complete absent listing history against the catalogue and index. If earlier offerings exist, independently verify their exact status changes and complete digest history. Once all parts are evidenced, record Withdrawn. |
| `candidate_only` | Cancel the exact replacement and preserve the prior offering's immutable identity and current committed status. Read that offering and its status revision after the cancellation. Record Listed, Advisory or Blocked from the verified prior offering. |

An absent or deleted catalogue row cannot establish cancellation or withdrawal. The original provider disposition and related catalogue or index commits must be read back. Partial effects stay with the same request until each applicable owning receipt is present. Earlier blocked digests remain blocked under their recorded status.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| scope | String | 1..1 | |
| entry | JsonObject | 1..1 | |
| candidate | JsonObject | 1..1 | |
| original_request | JsonObject | 1..1 | |
| entry_revision | JsonObject | 1..1 | |
| actor_authority | JsonObject | 1..1 | |
| cancellation_receipt | JsonObject | 1..1 | |
| review_disposition | JsonObject | 1..1 | |
| listing_history | JsonObject | 1..1 | |
| retained_offering_status | JsonObject | 0..1 | |
