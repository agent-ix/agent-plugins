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

When a change adds or updates a published module, the reviewer shall check the
exact packages it names before merge. This applies to Agent IX and outside releases.

## Behavior

The reviewer is an Agent IX maintainer who did not write the change. The
[review procedure](../../docs/reviewing-modules.md) gives the commands. The
reviewer starts the check by hand. No workflow starts the check from a pull
request, a merge or a commit.

The reviewer shall refuse the change unless all of these are true:

- For an outside publisher, its record on `main` has the state `active`, and the owner of
  its repository still has the account ID of that record. The reviewer does not
  use a record from the pull request.
- An outside release changes only its entry in `catalog.json` and the generated
  index compared with `main`.
- Each outside package comes from a release of the recorded repository.
- The SHA-256 digest of each package equals the digest in `catalog.json`.
- `ix module validate` accepts each package for its platform and reports the
  module, version and contributions that the entry names.
- `ix module test` passes for each package on its platform.
- No earlier commit of the catalog lists the same module, version and platform
  with another digest, and the version has no `advisory` or `blocked` withdrawal.

The [change check](../../docs/reviewing-modules.md#run-the-change-check) shall
apply every condition above that does not need the packages: the record and the
owner, the scope of the change, the review record, the digest history and the
withdrawals. It reads the complete history of `catalog.json` on `main` and refuses
a shallow checkout. It also refuses to remove the entry or the release of an
outside module, because a [withdrawal](./FR-003-withdraw-release.md) stops a
release and the listing stays. The check workflow runs it first.

`ix module test` runs the code of the publisher. The reviewer runs it on a
disposable machine that has no credentials.

The local check shall use a trusted, pinned `ix` to generate the index for
`main` and for the proposed source list. Each new or changed listing requires
all its packages beside the proposed index. The check shall refuse missing or
changed bytes and mismatched validation reports before starting any module.
Each fresh machine shall test one selected digest for its own platform and
then be discarded. The reviewer shall collect passing results for every
listed platform of every changed entry.

One manual start of the [check workflow](../../.github/workflows/check-modules.yml)
shall do the complete archive check for one commit. The check downloads each
selected package from one release of the recorded repository. For an Agent IX
entry this is the release `v<version>` of its `repo`. If the packages come from
another place, the entry names it in `packages`, with the `repository` of Agent IX
and the `tag` of the release. For another publisher it is the release
`v<version>` of the `repository` in the `publishers` list on `main`, never one
that the change proposes, and its entry cannot have `packages`. A failed download
stops the check and names the module and the address. After every package validates, the check lists one native test for each
package, and the workflow starts a separate fresh machine for each test. The
workflow uses the checker from `main` and the pinned `ix`, and gives the tested
module no credential.

Before merge, the reviewer records the name and date in `ix.published.review`
of the entry, generates `ix-index.json` and commits both. `ix` reads only the
index, so a release or withdrawal has no effect without it. A comment on the pull
request has the full commit ID, the `ix` version, the digests and the results.

The reviewer merges only the commit in that comment. If anybody else pushes a
commit after the check started, then the reviewer repeats the whole check, also
when no digest changed. The same rule applies to the review of a claim, a change of
repository and a withdrawal.

The review identifies the bytes and shows that they work. It does not show that
the code is harmless, and `ix` does not confine a module.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-002-AC-1 | Each published entry with a `publisher` has a `review` with reviewer and date, and its pull request has the recorded result for every digest. | Inspection |
| FR-002-AC-2 | A package whose bytes differ from the listed digest is refused before any of its code runs. | Demonstration |
| FR-002-AC-3 | A change that gives an accepted module, version and platform another digest is refused. | Demonstration |
| FR-002-AC-4 | No workflow starts on `push`, `pull_request`, `pull_request_target`, `merge_group` or `schedule`. | Inspection |
| FR-002-AC-5 | An outside release pull request that also changes a publisher record, another entry or another file is refused even with a generated index. | Demonstration |
| FR-002-AC-6 | The merged commit is the one in the recorded result, and its index is the one that `ix` generates from its `catalog.json`. | Inspection |
| FR-002-AC-7 | Adding or updating an entry in either list selects every package of that entry. An unchanged listing and an unpublished name select none. | Test |
| FR-002-AC-8 | For both Agent IX and outside releases, a missing archive, a stale index or a mismatch of module, version, platform or contributions in any selected archive stops the check before any test starts. | Test |
| FR-002-AC-9 | A fresh machine validates all selected packages and tests only the requested native digest. The check fails for a digest with no unique native match or a failed native case. | Test |
| FR-002-AC-10 | With `--fetch`, each selected package comes from the release of the recorded repository. An Agent IX entry with `packages` uses the repository and tag that it names. A publisher that only the change names, a repository outside Agent IX for an Agent IX entry, and `packages` with another publisher or with missing, unknown or malformed fields are refused before a download. A failed download names the module and address, and a downloaded package whose digest differs stops the check. | Test |
| FR-002-AC-11 | A successful validation lists one native test with platform, digest and machine for each selected package, and none for an unchanged catalog. A failed validation lists none. | Test |
| FR-002-AC-12 | The change check refuses an outside release without an active record on `main`, with another owner of the repository, without a review record, or with a change to another entry, list or file. It refuses to remove an outside entry or its release. It accepts the release that keeps all these rules. | Test |
| FR-002-AC-13 | For Agent IX and outside releases, the change check refuses another digest for a module, version and platform that any commit of `main` listed, and a version with an `advisory` or `blocked` withdrawal. It refuses a checkout without the complete history. | Test |
| FR-002-AC-14 | With an accepted publisher, the archive check of an outside release fetches its packages from the recorded repository, validates them and passes the native test, and the generated index names the publisher. | Test |

## Dependencies

- [Module validation](ix://agent-ix/ix-cli/FR-136)
- [Module test cases](ix://agent-ix/ix-cli/FR-137)
- [Official catalog](ix://agent-ix/ix-cli/FR-186)
