---
id: FR-003
title: "Withdraw a listed release"
type: FR
relationships:
  - target: "ix://agent-ix/agent-plugins/FR-002"
    type: requires
  - target: "ix://agent-ix/ix-cli/FR-203"
    type: requires
---

# FR-003: Withdraw a listed release

## Description

When a listed release is not fit to install, a maintainer shall withdraw
it in `catalog.json` with a status, a reason and the digests of its packages.

## Behavior

A publisher can withdraw only its own modules. The request comes from the account
with the ID in the record on `main` or, for an organization, from a public member
of it. An Agent IX maintainer can withdraw every module. A request of anybody else
is a report, on which a maintainer decides.

Only a maintainer can change or lift a withdrawal that a maintainer made. A
publisher can change or lift one that it requested.

The [withdrawal procedure](../../docs/reviewing-modules.md#withdraw-a-release)
gives the steps. `ix` defines the
[effect of each status](ix://agent-ix/ix-cli/FR-203).

| Status | Use |
|---|---|
| `advisory` | The release has a defect or a vulnerability. An installed copy still runs. |
| `blocked` | The release is malicious or destroys data. An installed copy stops. |
| `lifted` | An earlier withdrawal was a mistake. |

A withdrawal names every digest that the catalog ever listed for the version, on
all platforms. The digests come from the history of `catalog.json`, because an
entry has only its newest version. The change check compares them. Its
first `revision` is 1, and each later change to it raises the number. The
catalog shall keep each withdrawal. If a fixed version exists, then the
withdrawal names it as `replacement`, after that version passed its own
[review](./FR-002-review-outside-release.md).

The bytes behind a version never change. A publisher fixes a release with a new
version.

A second maintainer reviews the change and compares the digests with that history.
The change contains the generated index and no change to another list or file. For
`blocked`, a maintainer can merge first and ask for the review after the merge.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-003-AC-1 | Each withdrawal names all digests that the catalog listed for its version, and a reason. | Inspection |
| FR-003-AC-2 | A change to a withdrawal raises its `revision`. No change removes a withdrawal. | Inspection |
| FR-003-AC-3 | A source list with an `advisory`, a `blocked` and a `lifted` withdrawal of an outside publisher gives a valid index that carries them. | Demonstration |
| FR-003-AC-4 | A withdrawal request from an account that is neither a maintainer nor the publisher of the module is not merged as a request of the publisher. A request of a publisher to change or lift a withdrawal of a maintainer is refused. | Demonstration |
| FR-003-AC-5 | A merged withdrawal is in `ix-index.json` of the same commit. | Inspection |
| FR-003-AC-6 | The change check refuses a removed withdrawal, a change without a higher `revision`, a first `revision` other than 1, digests that are not exactly those that `main` ever listed for the version, a `replacement` that `main` does not list or that is the withdrawn version, and a change to another entry, list or file with a withdrawal. | Test |

## Dependencies

- [Effect of a withdrawal in ix](ix://agent-ix/ix-cli/FR-203)
