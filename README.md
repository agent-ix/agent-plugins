# Agent IX plugins

[![IX Skills](https://github.com/agent-ix/agent-plugins/raw/refs/heads/main/assets/ix-skills.svg)](https://github.com/agent-ix/agent-plugins)
[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

One public marketplace for Agent IX's Claude Code and Codex plugins. Register
the marketplace once, then install the plugins you need. The same source
repositories also support direct Copilot CLI installs and OpenCode catalogs.
Each plugin keeps its own source repository, skills, and release lifecycle.

Start with **Quoin** for specification workflows, or **Quire CLI** for direct
Markdown operations. The remaining plugins add assurance workflows, workflow
authoring, engineering team workflows, developer tools, agent evaluation, and
Linear project planning.

## Plugins and modules

This repository holds two things from one source list, [catalog.json](catalog.json):

- **Agent plugins** add skills to Claude Code and Codex. See [Install](#install).
- **ix modules** add commands to `ix`. `ix` reads them from `ix-index.json` at
  the root of this repository, its built-in `official` source (publisher
  `agent-ix`).

The index lists the modules `agent-ix/flow`, `agent-ix/quire`, `agent-ix/quoin`,
`agent-ix/signet`, `agent-ix/assurance` and `agent-ix/fsl`, and the starter set
`agent-ix/starter`: Flow, Quire and Quoin at versions that were tested together. No
released `ix` can install them yet. They need a build with
[ix-cli#109](https://github.com/agent-ix/ix-cli/pull/109), which reads this index,
and [ix-cli#111](https://github.com/agent-ix/ix-cli/pull/111), which installs from
a catalog. Quoin needs Flow and Quire, so `ix install agent-ix/quoin` installs all
three. Its workflows also need the `quoin` and `ix-flow` commands on your `PATH`.
Some commands of `ix assurance` need `quoin`, `quire`, `ix-flow`, `git` or `gh` there.
The `fsl` packages are larger than 128 MiB, so they also need
[ix-cli#117](https://github.com/agent-ix/ix-cli/pull/117).
Quire, Quoin and the starter set have no package for Intel Macs.

A build of `rust-v0.1.1`, or of a later commit before ix-cli#109, refuses this
index with `invalid marketplace index`. Installs from your other catalogs then fail
too. Set `IX_OFFICIAL_CATALOG=off` to leave this source out and keep them working.

To make a module of your own, follow the [publishing guide](docs/publishing-modules.md).

## Plugins

| Group                            | Plugin                                                                     | Plugin version | Purpose                                                       |
| -------------------------------- | -------------------------------------------------------------------------- | -------------- | ------------------------------------------------------------- |
| Specifications and Markdown      | [Quoin](https://github.com/agent-ix/quoin)                                 | 0.40.2 | Author, review, trace, and plan specifications.               |
| Specifications and Markdown      | [Quire CLI](https://github.com/agent-ix/quire-cli)                         | 0.1.3 | Explore, write, validate, link, and trace Markdown artifacts. |
| Engineering assurance            | [Engineering Assurance](https://github.com/agent-ix/engineering-assurance) | 0.14.1 | Prepare governed assurance decisions and evidence.           |
| Workflow authoring and execution | [IX Flow](https://github.com/agent-ix/ix-flow)                             | 0.3.5 | Run and author resumable agent workflows.                     |
| Agent evaluation                 | [CLI Agent Evals](https://github.com/agent-ix/cli-agent-evals)             | 0.1.3          | Run and author coding-agent evaluation suites.                |
| Engineering workflow             | [Dev Team](https://github.com/agent-ix/dev-team)                           | 0.15.0  | Plan, coordinate, and report team delivery.                   |
| Engineering workflow             | [Dev Tools](https://github.com/agent-ix/dev-tools)                         | 0.4.3         | Review, test, coordinate shared builds, backport, audit, and scaffold. |
| Workflow authoring and execution | [ix-relay](https://github.com/agent-ix/ix-relay) | 0.13.2 | Connect team-lead sessions to the ix-relay message bus. |
| Workflow authoring and execution | [Factory Panel](https://github.com/agent-ix/factory-panel) | 0.18.0 | Track leads by host, ticket ownership, scope, machines, escalations, relay and team health (Claude Code only). |
| Project planning                 | [ix-board](https://github.com/agent-ix/ix-board)                           | 0.11.0 | Read ready work, blockers, scope, and project status.         |

The shared marketplace is named **`agent-ix`**. The private holding plugin uses
`agent-ix-private`; private plugins are not listed in this public catalog.
Deprecated `spec-skills` is not distributed here; use Quoin instead.

## Install

Plugin installation adds skills and their supporting files. It does not install
CLI executables, provision services, authenticate agent sessions, or install
Quire modules. Follow each source repository's prerequisites too.

### Claude Code

Run in your terminal:

```bash
claude plugin marketplace add agent-ix/agent-plugins
claude plugin install quoin@agent-ix
```

Inside Claude Code, the equivalents are `/plugin marketplace add
agent-ix/agent-plugins` and `/plugin install quoin@agent-ix`.

### Codex

```bash
codex plugin marketplace add agent-ix/agent-plugins
codex plugin add quoin@agent-ix
```

For either host, replace `quoin` with `quire-cli`, `engineering-assurance`,
`ix-flow`, `ix-relay`, `cli-agent-evals`, `dev-team`, `dev-tools`, `ix-board`, or `factory-panel` (Claude Code only). Every plugin is
optional. Restart the agent session after installation so the plugin loads.

Already installed a plugin from its standalone marketplace? Follow the
[migration guide](docs/migration.md) to avoid loading it twice. Existing
standalone catalogs remain available.

### GitHub Copilot CLI

Install directly from the public source repositories:

```bash
copilot plugin install agent-ix/dev-team
copilot plugin install agent-ix/dev-tools
```

### OpenCode

Add the public skill catalogs to the `skills` array in your `opencode.jsonc`:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "skills": [
    "https://raw.githubusercontent.com/agent-ix/dev-team/main/skills/",
    "https://raw.githubusercontent.com/agent-ix/dev-tools/main/skills/"
  ]
}
```

OpenCode reads each repository's `skills/index.json` and the files it lists.

## Tool prerequisites

| Plugin                | Install separately                                                                                                                                                           |
| --------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Quoin                 | The `quoin` and `ix-flow` CLIs; Quire modules required by the workflow. See [Quoin installation](https://github.com/agent-ix/quoin/blob/main/setup.md).                                 |
| Quire CLI             | The `quire` binary; a declared module for schema, validation, extraction, and trace operations. See [Quire CLI installation](https://github.com/agent-ix/quire-cli/blob/main/setup.md). |
| Engineering Assurance | Its native CLI, Quire module, `quire`, `quoin`, and `ix-flow`. See [assurance installation](https://github.com/agent-ix/engineering-assurance/blob/main/setup.md).                      |
| IX Flow               | The `ix-flow` CLI. See [IX Flow installation](https://github.com/agent-ix/ix-flow/blob/main/setup.md).                                                                                  |
| CLI Agent Evals       | The `cli-evals` executable, tmux, and the authenticated agent CLIs being evaluated. See [eval installation](https://github.com/agent-ix/cli-agent-evals/blob/main/setup.md).            |
| Dev Team              | Linear and the companion `ix-board@agent-ix` plugin and CLI for planning/status; Quoin and Dev Tools for optional review methods. See [Dev Team](https://github.com/agent-ix/dev-team/blob/main/setup.md). |
| ix-board              | Linear access and the `ix-board` CLI. Upgrade all program readers to 0.21.1 before saving [queue or project approvals](https://github.com/agent-ix/ix-board/blob/main/docs/program-approvals.md). See [ix-board installation](https://github.com/agent-ix/ix-board/blob/main/docs/setup.md). |
| ix-relay              | For event-driven recovery, upgrade inbox readers to `agent-msg` 0.13.1 before upgrading `relay-watcher` to 0.13.1. Verify the watcher heartbeat before enabling reminders. See [recovery rollout](https://github.com/agent-ix/ix-relay/blob/main/docs/configuration.md#roll-out-lead-recovery). |
| Factory Panel         | Prometheus, herdr, the `agent-msg`/ix-relay bus, and the `ix-board` CLI, configured through the plugin options. Leads and Scope owners require ix-board 0.24.0 or later. In-flight blocker counts in Scope require ix-board 0.26.0 or later. See [Factory Panel](https://github.com/agent-ix/factory-panel#readme). |
| Dev Tools             | Tool prerequisites vary by skill: Quoin for formal review artifacts, DeepSec for its audit, Cookiecutter and the public Rust template for scaffolding. See [Dev Tools](https://github.com/agent-ix/dev-tools/blob/main/setup.md). |

If a required companion agent plugin is missing, register this marketplace and
install it as `name@agent-ix`. CLI executables and Quire modules have their own
installation steps in each plugin's `setup.md`.

Quire modules and oclif plugins are separate extension systems. They are not
agent-host marketplace entries.

## Community help

After following the relevant `setup.md`, use the [Agent IX Discord](https://discord.gg/k8DVhuYBR2)
only when a reproducible Agent IX product bug still blocks progress. Include
versions, the command or skill, expected and actual behavior, and a sanitized
minimal reproduction. Local credentials, machine setup, third party tools, and
unrelated projects belong with their owners or administrators.

## Updates and maintenance

Both host catalogs are generated from [catalog.json](catalog.json). Every
plugin is pinned to an exact source commit. Refreshing the marketplace picks up
reviewed catalog updates; it does not follow plugin branches automatically.

For Claude, use `claude plugin marketplace update agent-ix` and update
the installed plugin through `/plugin`. For Codex, use `codex plugin marketplace
upgrade agent-ix` and the `/plugins` menu to manage installed plugins.

See [CONTRIBUTING.md](CONTRIBUTING.md) for pin updates, validation, and isolated
installation checks. The [validation workflow](.github/workflows/validate.yml)
is dispatched manually and runs package verification and host installation.

The catalog and tooling are MIT licensed. Each source plugin retains its own
license; listing it does not relicense its contents.
