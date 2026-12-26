# Review modules of other publishers

This procedure is for Agent IX maintainers. It covers a claim to a publisher
name, a new release and a withdrawal. Start each command by hand. The examples
use the publisher `acme` and pull request 123.

The reviewer is not the author of the change.

## Review a claim

1. Check the name against the
   [name rules](https://github.com/agent-ix/ix-module/blob/main/spec/functional/FR-003-publisher-names.md).
   Refuse a reserved name, a look-alike and a name with a file in `publishers`.
   Also refuse a name that would mislead users about who publishes the module,
   such as the name of a known company or a misspelled Agent IX name.
2. Compare the owner and account ID of the repository with the record. The
   repository must be public:

   ```bash
   gh api repos/acme/ix-modules --jq '.owner.login, .owner.id, .visibility'
   ```

3. Read the proof on the default branch. It must name the publisher and this pull
   request:

   ```bash
   gh api repos/acme/ix-modules/contents/ix-publisher.txt -H "Accept: application/vnd.github.raw"
   ```

4. Check that the record links to the same file at a full commit ID, and that
   `publishers` in `catalog.json` has the same name and repository.
5. Fill in `Accepted` in the record and merge.

## Review a release

Do step 5 on a disposable machine without credentials, because it runs the code
of the publisher.

1. Check that the record of the publisher has the state `active`. Run the
   command of step 2 of a claim again and compare the account ID.
2. Check that no accepted digest changes. Search the history of the catalog for
   the module, and refuse the pull request if an earlier commit lists the same
   version and platform with another digest:

   ```bash
   git log -p --follow -- catalog.json
   ```

3. Download the packages from a release of the recorded repository and compare
   each digest with `catalog.json`:

   ```bash
   gh release download v0.1.0 --repo acme/ix-modules --pattern '*.tar' --dir packages
   sha256sum packages/hello-0.1.0-linux-x86_64.tar
   ```

   Stop if a digest differs. Do not run the package.
4. Validate each package for its platform. The module, version and contributions
   in the report must be those of the entry:

   ```bash
   ix module validate packages/hello-0.1.0-linux-x86_64.tar --platform linux/x86_64 --json
   ```

5. Test each package on its platform:

   ```bash
   ix module test packages/hello-0.1.0-linux-x86_64.tar
   ```

6. Add your GitHub login and the date to the entry, in `ix.published`:

   ```json
   "review": { "reviewer": "octocat", "date": "2027-01-15" }
   ```

7. Generate the index and read its diff. Only this module may change:

   ```bash
   ix marketplace index catalog.json --output-dir . --from-source-list
   git diff ix-index.json
   ```

8. Comment on the pull request with the version of `ix`, each digest and
   platform, and the result of steps 4 and 5. Then merge.

If a later push changes a digest, start again at step 1.

## Withdraw a release

1. Choose the status:

   | Status | Use it when | Installed copy |
   |---|---|---|
   | `advisory` | The release has a defect or a vulnerability. | Runs, with a notice |
   | `blocked` | The release is malicious or destroys data. | Does not run |
   | `lifted` | An earlier withdrawal was a mistake. | Runs |

2. Add the release to `withdrawals` in `catalog.json`. List the digest of every
   platform of that version:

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

   Leave out `replacement` when no fixed version is listed. Users see `reason`.
3. To change or lift a withdrawal, edit its entry and raise `revision` by 1. Never
   remove an entry, because that does not lift the withdrawal.
4. Generate the index and read its diff, as for a release.
5. Get a review from a second maintainer and merge. For `blocked`, you can merge
   first and get the review afterwards.

A user gets the withdrawal when `ix` next refreshes the catalog. If the publisher
itself caused the problem, set the state in its record to `left`. This keeps its
name claimed.
