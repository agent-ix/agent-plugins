# Review modules of other publishers

This procedure is for Agent IX maintainers. It covers a claim to a publisher
name, a change of repository, a new release and a withdrawal. Start each command
by hand. The examples use the publisher `acme`.

The reviewer is not the author of the change. The publisher controls the branch of
the pull request until the merge, so rely only on what is on `main` and what you
check yourself.

## Read the catalogue controller

Run M73 from the trusted, complete maintainer checkout. Configure
`M73_TRUSTED_CHECKOUT` with that checkout's absolute path and
`M73_DATABASE` with the catalogue's private database path outside any checkout.
Keep one authoritative database for the catalogue. Use `make m73
M73_COMMAND=baseline` to read the Git commit and exact catalogue and index
objects from `origin/main`. Refresh the trusted checkout through the ordinary
repository process before starting review.

`m73 history` takes a JSON publisher name and reads its immutable record,
current and historical releases, and withdrawal revisions. `m73 candidate`
takes the exact `Pin` JSON and verifies the Git base and head, catalogue and
index blobs, listing scope, and historical digest and withdrawal constraints.
Set `M73_CANONICAL_IX` to the local clean `ix` executable pinned by the
archive checker, outside the catalogue checkout. The command generates the
canonical index from the immutable candidate catalogue in an isolated
directory and compares the complete index before admitting its native
evidence. The executable is operator configuration.
The existing archive checks supply the independent package evidence.

`m73 inspect` reads a publisher identity from standard input and returns its
current entry states and offering custody. For a native-only publisher, use the
publisher name as the ID and `agent-ix/agent-plugins` as the issuer to read
its retained Git history. `m73 observe` receives an original
event reference and coordinates. `m73 prepare` reserves a distinct effect for
the exact accepted head or requested status revision. `m73 drive` takes the
returned original intent identity, compares the current grant and all provider
coordinates, and reads back the original effect after admission. Each command
expects one typed JSON document, and a held or refused decision exits 2. Keep the
original occurrence and intent keys through a hold or an interrupted reply.
Replacement review retains separate intents for the former review's
supersession and the new review request. A candidate cancellation binds the
original review head and posting and finding disposition. Publication and
candidate cancellation observations join the exact committed provider effect
before changing the catalogue projection.

The current protected owner interface returns a hold. Continue the read-only
checks below as applicable and keep the operation pending until a qualified
provider can admit the current fence. A provider which can compare only the
candidate head is insufficient for the catalogue effect.

## Start each review

1. Check out the pull request and merge `main` into it:

   ```bash
   gh pr checkout <number>
   git fetch origin
   git merge origin/main
   ```

2. List the changed files, and refuse the pull request if it changes another file
   than those in the table:

   ```bash
   git diff --name-status origin/main
   ```

   | Change | Files |
   |---|---|
   | Claim or change of repository | `publishers/acme.md`, `catalog.json`, `ix-index.json` |
   | Release or withdrawal | `catalog.json`, `ix-index.json` |
   | Change of state | `publishers/acme.md` |

3. Read the change to the source list. It has one field per line, unlike
   `ix-index.json`. Refuse a change to an entry of another publisher or module:

   ```bash
   git diff origin/main -- catalog.json
   ```

## Run the change check

This command compares the candidate with `main` and applies the rules for claims,
releases and withdrawals that need no package. Run it from a separate, clean and
complete checkout of `main`, never from the branch of the pull request:

```bash
python3 -I scripts/catalog.py --candidate /review/candidate
```

The candidate is an export of the commit after you merged `main` into it. The
check refuses a pull request that changes another entry, list or file, a publisher
without an active record, a repository of another account, a removed record,
withdrawal or outside listing, a digest that differs from an accepted one, and a
withdrawn version.
The [check workflow](../.github/workflows/check-modules.yml) runs it first. The
steps below explain each rule and what you still decide yourself.

## Finish each review

1. Unless only the state of a publisher changes, generate the index. Do this also
   when the pull request already has one:

   ```bash
   ix marketplace index catalog.json --output-dir . --from-source-list
   ```

   `ix` reads only `ix-index.json`, which also has the `publishers` list. Without
   it, the change reaches no user and the check workflow refuses the commit.
2. Commit your changes, push them and print the full commit ID:

   ```bash
   git add catalog.json ix-index.json
   git commit -m "Record the review"
   git push
   git rev-parse HEAD
   ```

   For a claim or a change of repository, also add `publishers/acme.md`. For a
   change of state, add only that file. If GitHub does not let you push to the
   branch of the publisher, push the same commit to a branch of this repository.
   Open a pull request from it and link the first one.
3. Check that this commit has the index. The first command must print nothing, and
   the second must list `ix-index.json`, except for a change of state:

   ```bash
   git status --short
   git diff --name-only origin/main HEAD
   ```
4. Record the exact full commit, the evidence and the accepted review separately.
5. Submit the original scoped claim, publication or status effect through the
   catalogue controller. The provider admits it only with the current grant,
   base, head, claim and affected entry or status revisions. Read the exact
   committed catalogue and index outcome under the same intent before reporting
   success.

If the candidate, publisher binding, authority or status changes, read the
controller's hold and reconcile the original before selecting new work. A
withdrawal record keeps the original target and digest history.

## Review a claim

1. [Start the review](#start-each-review). The change adds one record and one
   entry in `publishers`.
2. Check the name against the
   [name rules](https://github.com/agent-ix/ix-module/blob/main/spec/functional/FR-003-publisher-names.md).
   Refuse a reserved name, a look-alike and a name with a file in `publishers` on
   `main`. Also refuse a name that would mislead users about who publishes the
   module, such as the name of a known company or a misspelled Agent IX name.
3. Compare the owner and account ID of the repository with the record. The
   repository must be public:

   ```bash
   gh api repos/acme/ix-modules --jq '.owner.login, .owner.id, .visibility'
   ```

4. Read the proof on the default branch. It must name the publisher and this pull
   request:

   ```bash
   gh api repos/acme/ix-modules/contents/ix-publisher.txt -H "Accept: application/vnd.github.raw"
   ```

5. Fill in `Accepted` in the record. Then run the check, which repeats steps 3
   and 4 and compares the record with `publishers` in `catalog.json`. Run it from
   a checkout of `main` with only the record and `catalog.json` of the pull
   request copied into it:

   ```bash
   python3 scripts/catalog.py --check --remote
   ```

6. [Finish the review](#finish-each-review). Before the merge, start the
   [check workflow](check-module-archives.md#start-the-complete-check) for the
   commit. A claim has no package to test.

## Review a change of repository

1. [Start the review](#start-each-review). In the record, only `GitHub account`,
   `Repository`, `Claim` and `Proof` can change. In `catalog.json`, only the
   `repository` of this publisher can change.
2. Read the record on `main`. Its state must be `active`:

   ```bash
   git show origin/main:publishers/acme.md
   ```

3. Do steps 3 to 5 of a claim for the new repository. Compare the account ID with
   the record on `main`. The proof must name the pull request of this change. Refuse
   a proof that names the first claim.
4. Fill in `Accepted` in the record. [Finish the review](#finish-each-review).

## Review a release

For an outside publisher, check ownership and release history before running
the archive check below. Agent IX releases use the same archive check.

1. [Start the review](#start-each-review). Only the entry of this module can
   change.
2. Read the record on `main`, never the one in the pull request. Its state must be
   `active`:

   ```bash
   git show origin/main:publishers/acme.md
   ```

   Then compare its account ID with the present owner of the repository:

   ```bash
   gh api repos/acme/ix-modules --jq '.owner.login, .owner.id, .visibility'
   ```

3. Search the accepted history of the catalog for the module. Refuse the pull
   request if an earlier commit lists the same version and platform with another
   digest. Also refuse a version with an `advisory` or `blocked` withdrawal:

   ```bash
   git log -p origin/main -- catalog.json
   ```

4. Download the packages from a release of the recorded repository and compare
   each digest with `catalog.json`:

   ```bash
   gh release download v0.1.0 --repo acme/ix-modules --pattern '*.tar' --dir packages
   sha256sum packages/hello-0.1.0-linux-x86_64.tar
   ```

   Stop if a digest differs. Do not run the package.
5. Add your GitHub login and the date to the entry, in
   `ix.published`:

   ```json
   "review": { "reviewer": "octocat", "date": "2027-01-15" }
   ```

6. Generate and commit the index. [Check the exact archives](check-module-archives.md)
   for this commit on every listed platform. The check workflow does this in one
   start, with the packages from the release of the recorded repository. Keep downloaded archives out of
   the commit. `ix` gets each package from that release, so its files must stay
   there with the names in `location`.
7. [Finish the review](#finish-each-review). The comment also has the version of
   `ix`, each digest and platform, and the validation and test results.

## Withdraw a release

1. If the request comes from a pull request, [start the review](#start-each-review).
   Then check who asks for the withdrawal:

   ```bash
   gh pr view <number> --json author --jq .author.login
   gh api users/<login> --jq .id
   ```

   The ID must be the account ID in the record on `main`. For an organization, the
   owner of the repository must still have the recorded ID, and this command must
   succeed:

   ```bash
   gh api orgs/acme/public_members/<login>
   ```

   A publisher can withdraw only its own modules. Treat a request of anybody else
   as a report: decide yourself whether the release is unfit, and write the reason
   yourself.
2. For a change to an existing withdrawal, find who made it, in the history of
   `catalog.json` and the pull request of that commit. Only a maintainer can change
   or lift a withdrawal that a maintainer made. A publisher can change or lift one
   that it requested.
3. Choose the status:

   | Status | Use it when | Installed copy |
   |---|---|---|
   | `advisory` | The release has a defect or a vulnerability. | Runs, with a notice |
   | `blocked` | The release is malicious or destroys data. | Does not run |
   | `lifted` | An earlier withdrawal was a mistake. | Runs |

4. Find every digest that the catalog ever listed for that version, on all
   platforms. An entry has only its newest version, so read the history:

   ```bash
   git log -p origin/main -- catalog.json
   ```

5. Add the release to `withdrawals` in `catalog.json` and copy the digests:

   ```json
   {
     "module": "acme/hello",
     "version": "0.1.0",
     "digests": ["sha256:<digest of the package>"],
     "status": "advisory",
     "reason": "Greets the wrong person.",
     "replacement": "0.1.1",
     "revision": 1
   }
   ```

   Leave out `replacement` when no fixed version is listed. Users see `reason`. The
   change check compares the digests with the history of `main`. A release whose
   digest is missing stays installable.
6. To change or lift a withdrawal, edit its entry and raise `revision` by 1. Never
   remove an entry, because that does not lift the withdrawal.
7. Get a review from a second maintainer, who repeats step 4 and compares each
   digest. For `blocked`, you can merge first and get this review afterwards.
8. [Finish the review](#finish-each-review).

A user gets the withdrawal when `ix` next refreshes the catalog.

## Remove a publisher

Remove a publisher that published a malicious release on purpose, or that lost
control of its account. The state in the record stops new releases only, and `ix`
does not read it. Withdraw the releases too.

1. List each module, version and digest of the publisher in the history of
   `catalog.json`.
2. [Withdraw](#withdraw-a-release) each version. Use `blocked` for a malicious one
   and `advisory` for the others.
3. In a second pull request, set `State` in its record to `left`. Keep the record,
   so that the name stays claimed.

A publisher that leaves by its own choice gets the state `left`. Its releases stay
listed.
