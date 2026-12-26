---
id: FR-001
title: "Record a publisher outside Agent IX"
type: FR
relationships:
  - target: "ix://agent-ix/ix-module/FR-003"
    type: requires
  - target: "ix://agent-ix/ix-cli/FR-186"
    type: requires
  - target: "ix://agent-ix/ix-cli/FR-202"
    type: references
---

# FR-001: Record a publisher outside Agent IX

## Description

When a publisher outside Agent IX claims a name, the catalog shall accept the
name only with a proof from the GitHub account that the publisher names.

## Behavior

A claim is one pull request. It adds a record, `publishers/<name>.md`, and an
entry with `name` and `repository` in the `publishers` list of `catalog.json`.
The [record template](../../publishers/README.md) has every field.

The name follows the [claim rules of the module contract](ix://agent-ix/ix-module/FR-003).
Agent IX names, their look-alikes and every name with a record are refused.

The proof is the file `ix-publisher.txt` at the root of the default branch of
the claimed repository. It has two lines:

```text
publisher: <name>
claim: <address of the pull request>
```

The repository belongs to the claimed account and is public. The record links to
the proof at a full commit ID.

A GitHub login can pass to another person. The record therefore has the numeric
ID of the account, which does not. A repository whose owner has another ID is
not the repository of the publisher.

The catalog shall keep each record. If a publisher leaves, then the state in its
record becomes `left` and the name stays claimed. A publisher that renames or
moves its repository changes its record with a new proof from the same account
ID.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-001-AC-1 | Each name in the `publishers` list has a record with the same name and repository, and an account ID, claim and proof. | Inspection |
| FR-001-AC-2 | A claim is refused when the proof is absent, names another publisher or another pull request, or is in a repository of another account ID. | Demonstration |
| FR-001-AC-3 | A claim is refused for a reserved name, a look-alike and a name with a record, also a record in state `left`. | Demonstration |
| FR-001-AC-4 | No change deletes a record or gives it to another account ID. | Inspection |

## Dependencies

- [Publisher names](ix://agent-ix/ix-module/FR-003)
- [Official catalog](ix://agent-ix/ix-cli/FR-186)
