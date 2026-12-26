---
id: FR-002
title: "Review the exact packages of a listed release"
type: FR
relationships:
  - target: "ix://agent-ix/agent-plugins/FR-001"
    type: requires
  - target: "ix://agent-ix/ix-cli/FR-136"
    type: requires
  - target: "ix://agent-ix/ix-cli/FR-137"
    type: requires
  - target: "ix://agent-ix/ix-cli/FR-186"
    type: requires
---

# FR-002: Review the exact packages of a listed release

## Description

When a change lists a release of a publisher outside Agent IX, a reviewer shall
check the exact packages that it names before merge.

## Behavior

The reviewer is an Agent IX maintainer who did not write the change. The
[review procedure](../../docs/reviewing-modules.md) gives the commands. The
reviewer starts each one by hand. No workflow starts the check from a pull
request, a merge or a commit.

The reviewer shall refuse the change unless all of these are true:

- The publisher has a record in state `active`, and the owner of its repository
  still has the recorded account ID.
- Each package comes from a release of the recorded repository.
- The SHA-256 digest of each package equals the digest in `catalog.json`.
- `ix module validate` accepts each package for its platform and reports the
  module, version and contributions that the entry names.
- `ix module test` passes for each package on its platform.
- No earlier commit of the catalog lists the same module, version and platform
  with another digest.

`ix module test` runs the code of the publisher. The reviewer runs it on a
disposable machine that has no credentials.

Before merge, the reviewer records the name and date in `ix.published.review`
of the entry, and the `ix` version, digests and results in a comment on the pull
request. A new push that changes a digest needs a new check.

The review identifies the bytes and shows that they work. It does not show that
the code is harmless, and `ix` does not confine a module.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-002-AC-1 | Each published entry with a `publisher` has a `review` with reviewer and date, and its pull request has the recorded result for every digest. | Inspection |
| FR-002-AC-2 | A package whose bytes differ from the listed digest is refused before any of its code runs. | Demonstration |
| FR-002-AC-3 | A change that gives an accepted module, version and platform another digest is refused. | Demonstration |
| FR-002-AC-4 | No workflow starts on `push`, `pull_request`, `pull_request_target`, `merge_group` or `schedule`. | Inspection |

## Dependencies

- [Module validation](ix://agent-ix/ix-cli/FR-136)
- [Module test cases](ix://agent-ix/ix-cli/FR-137)
- [Official catalog](ix://agent-ix/ix-cli/FR-186)
