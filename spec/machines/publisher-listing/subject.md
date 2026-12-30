---
id: subject_m73
title: "M73 publisher claim and catalogue entry"
type: entity
object: entity
---

# [subject_m73] M73 publisher claim and catalogue entry

The prospective claim and its optional catalogue entry form a projection of authoritative repository and effect records. The permanent publisher claim names its provider account, original source and durable name lock. Its current active revision can serve several entries. The entry indexes the exact offered revision and condition separately from an in-flight candidate. Its local projection cannot create a new owner or delete listing, review and digest history.

Unopened has a prospective subject identity and authoritative proof of the reservation state. T01 establishes the claim ID and claim revision. Each subsequent selected claim move uses both exact coordinates.

Resolving a value uses the issuing authority and immutable revision. The common envelope carries the original authenticated occurrence. Role, task and capability references resolve their issuer and immutable declared definition. An unset optional value requires an authoritative absent disposition when absence is used as evidence.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| subject_id | String | 1..1 | identity |
| publisher_name | String | 1..1 | |
| original_source | JsonObject | 1..1 | |
| provider_account | JsonObject | 1..1 | |
| claim_id | JsonObject | 0..1 | |
| expected_claim_revision | JsonObject | 0..1 | |
| current_publisher_binding | JsonObject | 0..1 | |
| claim_record | JsonObject | 0..1 | |
| publisher_disposition | JsonObject | 0..1 | |
| catalogue_entry | JsonObject | 0..1 | |
| expected_entry_revision | JsonObject | 0..1 | |
| entry_candidate | JsonObject | 0..1 | |
| immutable_candidate_pin | JsonObject | 0..1 | |
| current_review_subject | JsonObject | 0..1 | |
| accepted_review | JsonObject | 0..1 | |
| current_offering | JsonObject | 0..1 | |
| continuing_offering_authority | JsonObject | 0..1 | |
| offering_status | String | 0..1 | |
| offering_status_revision | JsonObject | 0..1 | |
| catalogue_commit | JsonObject | 0..1 | |
| manifest_tree | JsonObject | 0..1 | |
| index_tree | JsonObject | 0..1 | |
| original_occurrence | JsonObject | 0..1 | |
| withdrawal_receipt | JsonObject | 0..1 | |
| declared_actor_grant | JsonObject | 0..1 | |
| declared_role_definition | JsonObject | 0..1 | |
| declared_task_kind | JsonObject | 0..1 | |
| original_disposition | JsonObject | 0..1 | |
