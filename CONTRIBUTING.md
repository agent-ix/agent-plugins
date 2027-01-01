# Maintain the public catalog

Edit `catalog.json`, then run `make generate`. Do not edit the two generated
marketplace files by hand. Claude uses `.claude-plugin/marketplace.json`; Codex
uses `.agents/plugins/marketplace.json` with its native source and policy fields.

## Add or update a plugin

1. Confirm the source repository is public and active using anonymous access.
   Keep private repositories and deprecated plugins out of this catalog.
2. Review the source changes. Pin a full commit SHA; include `release` only when
   that tag resolves to the same commit. A release label is not a moving fallback.
3. Record the plugin manifest version and expected skill directory names. A
   changed skill or plugin manifest needs a new plugin version so host caches
   detect the update. CLI package versions may have separate release lifecycles.
4. Run `make generate`, `make verify`, and `make smoke`. Verification fetches
   every pinned package anonymously and checks manifest identities, versions,
   expected skills, and Claude validation. Installation checks use temporary
   Claude and Codex configuration directories and do not run model sessions.
5. Open a catalog PR with the source commit, release label if present, changed
   behavior, prerequisite changes, and verification results. Publish the source
   commit before publishing the catalog pin. Keep catalog updates reviewable.

Use Python 3.11 or newer, git, Ruff 0.16.10, Claude Code, and Codex CLI.
Install Ruff in your development environment with `python3 -m pip install ruff==0.16.10`. The initial tested
host versions are the latest Claude Code (CI installs it on every run) and Codex CLI 0.160.0.

The manual validation workflow runs the same gates. It needs no private repo
credentials or model API keys. Host installation and network availability are
separate checks from schema validation.

## Cross-advertise

Put this badge beside the Discord badge in a plugin README:

```markdown
[![IX Skills](https://github.com/agent-ix/agent-plugins/raw/refs/heads/main/assets/ix-skills.svg)](https://github.com/agent-ix/agent-plugins)
```

Link related public plugins and explain the CLI/module prerequisites separately
from agent plugin installation. Use explicit `plugin@agent-ix` install
identities in Claude and Codex examples.

## ix modules

An `ix` object in `catalog.json` names the module for a `plugins` entry, or for a
`modules` entry that is not an agent plugin. The index lists it only once
`ix.published` records a `version` and a `release` (artifacts with their
platforms and digests, dependencies and contributions) for archives that exist.
Never invent a digest and never edit `ix-index.json` by hand. Generate it:

```bash
make index
```

This runs `ix marketplace index catalog.json --output-dir . --from-source-list`.
Set `IX` to use an `ix` that is not on your `PATH`.

The generator adds the repository and tag of each release to the index. Released
`ix` versions refuse an index with a field they do not know, so use only these
fields:

| Field in `catalog.json` | Content |
|---|---|
| `publishers` | Publishers other than `agent-ix`: `name` and `repository` (HTTPS address) of each. |
| `withdrawals` | Withdrawn releases: `module` (`publisher/name`), `version`, `digests`, `status` (`advisory`, `blocked` or `lifted`), `reason`, an optional `replacement` version and `revision`, a positive integer. |
| `ix.publisher` | Publisher of an entry that is not from `agent-ix`. `publishers` must list it. |
| `ix.published.review` | `reviewer` and `date` (`YYYY-MM-DD`) of the review of this release. |

The packages stay in a GitHub release, and `ix` gets them there. The `location` of
an artifact is the file name of the release asset, with no directory. Keep each
listed release and its files.

An Agent IX entry needs `repo`. If its packages are not in the release `v<version>`
of that repository, it also needs `packages`, beside `ix` and not in it:

```json
"packages": { "repository": "agent-ix/ix-cli", "tag": "<tag of the release>" }
```

Raise `revision` with every change to a withdrawal, also when only its reason or
replacement changes. An index that repeats a revision with different content is
invalid. Keep every withdrawal in the list: to remove one does not lift it. Only
status `lifted` with a higher `revision` lifts a withdrawal. The generator reads
one list, so it cannot find these mistakes.

The index format also has `assignments`. This catalog cannot use it, and the
generator refuses it.

Before merging any new or changed published entry, run the
[archive check](docs/check-module-archives.md)
on each listed platform. A maintainer starts it by hand. The check uses a
pinned Rust `ix` to compare both source lists, validate the named archives and
run each digest's native cases on a fresh machine. Follow the
[review procedure](docs/reviewing-modules.md) for a claim, a release or a
withdrawal of another publisher. The [publishing guide](docs/publishing-modules.md)
has the steps for the publisher.

The maintainer procedure uses the M73 catalogue controller for publisher
reservations, reviews, publication and withdrawal status. The manifest and
archive checks supply evidence to that procedure.

### Release the starter set

[`modules/starter`](modules/starter/ix-module.toml) is the manifest of
`agent-ix/starter`. It names the commands of Flow, Quire and Quoin. The
`dependencies` of its entry in `catalog.json` pin their exact versions (`=0.4.1`).
Any other pins need a new version of the set, also when the manifest stays the same.
The catalog lists one version of each module, so a pull request that lists a new Flow,
Quire or Quoin also releases a new starter set. `make check` refuses an exact pin of a
version that the catalog does not list.

1. Raise `version` in the manifest and package it for each of its platforms:

   ```bash
   mkdir -p dist
   for platform in linux/x86_64 linux/aarch64 macos/aarch64; do
     ix module package modules/starter --output-dir dist --platform "$platform"
   done
   ```

2. Copy `version` and the artifacts from `dist/ix-index.json` to the `starter` entry,
   and pin versions that the catalog lists. Set the tag in `packages` to
   `starter-v<version>`. Run `make index`.
3. Test the pinned versions together on every platform that the set lists, before the
   pull request that lists the set merges. On a machine of each platform, put `ix` in an
   empty directory, and beside it a directory `ix-catalog` with the new `ix-index.json`
   and the packages of the four modules. Set `IX_CONFIG_ROOT` to a new empty directory:
   with a catalog that an earlier `ix` cached, the new `ix-catalog` is not read. Without
   a network, run `ix install agent-ix/starter --offline` and then `ix modules`,
   `ix flow --version`, `ix quire --version` and `ix quoin --version`. The run passes
   if `ix modules` lists the new version of the set and the three versions equal its
   pins. Record the platform, the machine and the versions in the pull request. If a
   platform has no passing run, wait for the run, or remove its artifacts from the entry
   and run `make index` again. Emulation counts only for Linux.
4. After the review, create the release with the same package files, run the
   [archive check](docs/check-module-archives.md) and merge:

   ```bash
   gh release create starter-v<version> dist/starter-*.tar \
     --repo agent-ix/agent-plugins --target <reviewed commit> --latest=false
   ```
