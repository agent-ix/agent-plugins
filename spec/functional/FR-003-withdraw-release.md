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

The publisher of the module or an Agent IX maintainer can start a withdrawal.
The [withdrawal procedure](../../docs/reviewing-modules.md#withdraw-a-release)
gives the steps. `ix` defines the
[effect of each status](ix://agent-ix/ix-cli/FR-203).

| Status | Use |
|---|---|
| `advisory` | The release has a defect or a vulnerability. An installed copy still runs. |
| `blocked` | The release is malicious or destroys data. An installed copy stops. |
| `lifted` | An earlier withdrawal was a mistake. |

A withdrawal names every digest that the catalog listed for the version. Its
first `revision` is 1, and each later change to it raises the number. The
catalog shall keep each withdrawal. If a fixed version exists, then the
withdrawal names it as `replacement`, after that version passed its own
[review](./FR-002-review-outside-release.md).

The bytes behind a version never change. A publisher fixes a release with a new
version.

A second maintainer reviews the change. For `blocked`, a maintainer can merge
first and ask for the review after the merge.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-003-AC-1 | Each withdrawal names all digests that the catalog listed for its version, and a reason. | Inspection |
| FR-003-AC-2 | A change to a withdrawal raises its `revision`. No change removes a withdrawal. | Inspection |
| FR-003-AC-3 | A source list with an `advisory`, a `blocked` and a `lifted` withdrawal of an outside publisher gives a valid index that carries them. | Demonstration |

## Dependencies

- [Effect of a withdrawal in ix](ix://agent-ix/ix-cli/FR-203)
