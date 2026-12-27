# Publish an ix module

An ix module adds commands to `ix`. This guide takes a module from an empty
directory to an entry in the official catalog. It uses the publisher `acme`,
which owns the public repository `github.com/acme/ix-modules`.

The official catalog does not take entries of other publishers yet, because the
[publisher terms](publisher-terms.md) are a draft. You can already build, test and
share a module from [your own catalog](#share-it-from-your-own-catalog).

You need `ix`, a GitHub account and Linux or macOS. No SDK is necessary.

## Choose how ix runs your program

Each command of a module uses one of two modes:

| Mode | Use it when | What your program does |
|---|---|---|
| `passthrough` | You have a command-line tool, or want to start quickly. | Reads its arguments and writes to the terminal. |
| `structured` | You want `ix` to render results and progress. | Exchanges JSON lines with `ix`. |

## Write a passthrough module

The [passthrough example](../examples/passthrough) has three files.
`ix module new acme/hello` creates a similar directory.

`ix-module.toml` names the module and its commands:

```toml
manifest_version = 1
id = "acme/hello"
version = "0.1.0"

[compatibility]
host = ">=0.1.0"
platforms = ["linux/x86_64", "linux/aarch64", "macos/x86_64", "macos/aarch64"]

[[commands]]
root = "hello"

[[commands.routes]]
path = []
help = "Greet someone"
executable = { entrypoint = "bin/hello", mode = "passthrough" }
arguments = [{ name = "name", kind = "positional", help = "Who to greet" }]
```

`platforms` lists every platform that you publish a package for, as
`<os>/<architecture>`. `ix` refuses the module on every other platform, also when
you validate, test or package it. If the list does not have the platform of your
machine, add it.

`bin/hello` is the program. It can be a script or a binary, in any language:

```sh
#!/bin/sh
echo "Hello, ${1:-world}."
```

`ix-module-test.toml` has at least one case for each command:

```toml
[[cases]]
name = "greets by name"
command = ["hello"]
arguments = ["Ada"]
expect = { exit = 0 }
```

Check the directory:

```bash
ix module validate examples/passthrough
ix module test examples/passthrough
```

`validate` reads the files and starts nothing. `test` runs each case.

## Write a structured module

The [structured example](../examples/structured) is a Rust program that counts
words. Its only dependency is a JSON library.

`ix` writes one JSON line to standard input:

```json
{"protocol_version":1,"request_id":"r1","message":{"invoke":{"command_path":["count","words"],"argv":["one two"]}}}
```

The program answers with two lines on standard output. It repeats the
`request_id` in each line and then exits with status 0:

```json
{"protocol_version":1,"request_id":"r1","message":{"ready":{}}}
{"protocol_version":1,"request_id":"r1","message":{"terminal":{"status":"ok","payload":{"words":2}}}}
```

Send `ready` within five seconds. A command that fails sends a `terminal` line
with the status `refused`, `invalid` or `internal` and a `message`. Write
nothing else to standard output. The
[protocol reference](https://github.com/agent-ix/ix-module/blob/main/spec/functional/FR-002-structured-executable-protocol.md)
has the other messages: progress, diagnostics, cancellation and requests to `ix`.

The manifest declares the protocol version and the mode:

```toml
[compatibility]
host = ">=0.1.0"
protocols = [1]
platforms = ["linux/x86_64", "linux/aarch64", "macos/x86_64", "macos/aarch64"]
```

```toml
executable = { entrypoint = "bin/count", mode = "structured" }
```

Build the program, copy it into the module directory and check that directory:

```bash
cd examples/structured
cargo build --release
mkdir -p module/bin
cp target/release/count module/bin/count
ix module validate module
ix module test module
```

## Package it

The output directory must exist:

```bash
mkdir -p dist
ix module package examples/passthrough --output-dir dist
```

`dist` then has the package, `hello-0.1.0-linux-x86_64.tar`, and `ix-index.json`
with its digest. Run the command once for each platform, with
`--platform <os/arch>`, on a directory with the program for that platform. The
manifest must list that platform. Then check each package, because users install
the package and not the directory:

```bash
ix module validate dist/hello-0.1.0-linux-x86_64.tar
ix module test dist/hello-0.1.0-linux-x86_64.tar
```

A published version never changes. To change one byte, raise the version.

## Share it from your own catalog

`dist` is a complete catalog. Put its files in the root of a public repository,
and users add it with the name of the repository:

```bash
ix marketplace add acme/ix-modules
ix install acme/hello
```

This short form expects that the publisher name is your GitHub account name in
lowercase. For another name, users give the address and the publisher:

```bash
ix marketplace add acme --publisher acme --kind https \
  --location https://raw.githubusercontent.com/acme-org/ix-modules/HEAD/ix-index.json
```

## Claim your name

A claim binds a publisher name to one GitHub account, permanently.

The name has lowercase letters, digits and hyphens, starts with a letter and is
at most 55 characters long. Names of Agent IX, such as `ix-tools`, and names that
look like them, such as `agent-1x`, are reserved. The
[name rules](https://github.com/agent-ix/ix-module/blob/main/spec/functional/FR-003-publisher-names.md)
give the full list. A name with a file in [`publishers`](../publishers) is taken.

1. Open a pull request that adds `publishers/acme.md` from the
   [template](../publishers/README.md), without `Claim` and `Proof`. In the same
   pull request, add your entry to `publishers` in `catalog.json`:

   ```json
   { "name": "acme", "repository": "https://github.com/acme/ix-modules" }
   ```

   This command prints your account ID:

   ```bash
   gh api users/acme --jq .id
   ```

2. Commit `ix-publisher.txt` to the root of the default branch of your
   repository, with the address of that pull request:

   ```text
   publisher: acme
   claim: https://github.com/agent-ix/agent-plugins/pull/<number>
   ```

   Keep this file in place after the claim. The catalog check reads it again.

3. Add the address of the pull request and the link to the file, at its full
   commit ID, to your record. The reviewer fills in `Accepted` and adds
   `ix-index.json`.

### Move your repository

The new repository must belong to the same GitHub account ID. After the move, `ix`
downloads every listed version from the new repository.

1. In the new repository, create the GitHub release `v<version>` again for each
   version that the catalog lists. Attach the same package files under the same
   names. A user cannot install a listed version whose files are missing or
   different.
2. Open a pull request that changes `Repository` in your record and `repository`
   in your entry of `publishers`.
3. Commit `ix-publisher.txt` to the new repository. Its `claim` line has the
   address of this pull request. A file with the address of your first claim is
   refused.
4. Change `Claim` and `Proof` in your record. If your account has a new name,
   also change `GitHub account`.

## List a release

1. Create a GitHub release in the repository of your record. Its tag is `v` and
   the version, such as `v0.1.0`. Attach each package and keep it there, because
   `ix` downloads it from this release. Before you change the repository,
   [create the release again](#move-your-repository) in the new one.
2. Open a pull request that adds an entry to `modules` in `catalog.json`. Copy
   `release` from the entry in `dist/ix-index.json`:

   ```json
   {
     "name": "hello",
     "group": "Community",
     "description": "Greet someone.",
     "ix": {
       "module": "hello",
       "publisher": "acme",
       "published": {
         "version": "0.1.0",
         "release": {
           "artifacts": [
             {
               "platform": "linux/x86_64",
               "digest": "sha256:<digest of the package>",
               "location": "hello-0.1.0-linux-x86_64.tar"
             }
           ],
           "dependencies": [],
           "contributions": [
             { "key": { "kind": "command", "name": "hello" }, "members": [] }
           ]
         }
       }
     }
   }
   ```

   `location` is the file name of the package in the GitHub release. `ix` takes the
   repository from your entry in `publishers` and refuses an entry that names
   another one in `packages`.

   Change no other file and no other entry. The reviewer adds the review record
   and `ix-index.json`.
3. Link the GitHub release and your source commit in the pull request.

A maintainer of Agent IX runs `ix module validate` and `ix module test` on each
package, adds the review record and merges. A commit that you push after the check
needs a new check. There is no promised response time. Each new version needs a new
review.

## What users should know

A module runs as the user who starts it and can read the files of that user. The
digest proves that a user has the reviewed package. The review does not prove
that the program is harmless. Say in your README what your module reads, writes
and sends.

## Withdraw a release

Open a pull request that adds the release to `withdrawals` in `catalog.json`. The
[withdrawal steps](reviewing-modules.md#withdraw-a-release) explain the fields.
Open it from the GitHub account of your record or, for an organization, from the
account of a public member.

You can later change or lift a withdrawal that you requested. Only a maintainer
can change or lift one that a maintainer made.
