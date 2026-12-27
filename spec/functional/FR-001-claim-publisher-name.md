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

The generated index carries the `publishers` list. A maintainer therefore
generates `ix-index.json` and commits it with a claim or a change of repository.
The archive check shall refuse a commit whose index does not have the proposed
list, also when the commit changes no module.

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

The catalog check shall compare the `publishers` list with the records, one for
one, and refuse a record that does not follow the template exactly, also when a
field is repeated or `State` is written in another way. Before a merge, the
remote check shall also compare each active record with the public repository:
its owner ID, and the proof both at the recorded commit and on the default
branch. A commit ID alone is not proof, because GitHub also shows the commits of
a fork under the address of the original repository. The publisher therefore
keeps `ix-publisher.txt` in place.

The catalog shall keep each record. If a publisher leaves, then the state in its
record becomes `left` and the name stays claimed. Its releases stay listed. Only
an Agent IX maintainer changes the state.

One check compares the proposed files with `main` and applies the rules of this
requirement that need no judgment. A maintainer still decides whether a name
misleads users.

### Change of repository

A publisher that renames or moves its repository opens a pull request that
changes its record. The new repository has its own `ix-publisher.txt`, whose
`claim` line names this pull request and not the first claim. The reviewer
compares the account ID of the new repository with the record on `main`. Only the
account login, repository, claim, proof and acceptance can change in the record.

### Removal

A maintainer removes a publisher that published a malicious release on purpose or
lost control of its account. The state becomes `left`, and a maintainer
[withdraws](./FR-003-withdraw-release.md) every release of the publisher that the
catalog ever listed: `blocked` for a malicious one and `advisory` for the others.
The state alone does not stop an installation, because `ix` does not read it.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-001-AC-1 | Each name in the `publishers` list has a record with the same name and repository, and an account ID, claim and proof. | Inspection |
| FR-001-AC-2 | A claim is refused when the proof is absent, names another publisher or another pull request, or is in a repository of another account ID. | Demonstration |
| FR-001-AC-3 | A claim is refused for a reserved name, a look-alike and a name with a record, also a record in state `left`. | Demonstration |
| FR-001-AC-4 | No change deletes a record or gives it to another account ID. | Inspection |
| FR-001-AC-5 | A change of repository is refused when the proof is absent from the new repository, names the first claim, or is in a repository of an account ID other than the one in the record on `main`. | Demonstration |
| FR-001-AC-6 | After a removal, the state is `left` and each release of the publisher that the catalog ever listed has an `advisory` or `blocked` withdrawal. | Inspection |
| FR-001-AC-7 | The catalog check refuses a listed publisher without a record, a record without a listed publisher, a different repository, a missing, repeated or malformed field, a `State` other than exactly `active` or `left`, and a duplicate name. | Test |
| FR-001-AC-8 | The remote check refuses an active record when the repository has another owner ID or when the proof at the recorded commit or on the default branch is not exactly the two lines of this claim. | Test |
| FR-001-AC-9 | The change check compares a claim or a change of repository with `main`. It refuses a deleted record, another account ID, a changed repository with the first claim, a change to a record in state `left` other than its state, and any other file or list in the same change. | Test |
| FR-001-AC-10 | For a claim that changes no module, the archive check accepts the commit with the generated index and selects no package. It refuses the commit with the index of `main`. | Test |

## Dependencies

- [Publisher names](ix://agent-ix/ix-module/FR-003)
- [Official catalog](ix://agent-ix/ix-cli/FR-186)
