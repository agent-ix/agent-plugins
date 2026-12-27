#!/usr/bin/env python3
"""Generate host catalogs and verify their public, pinned source packages."""

import argparse
import json
import os
import re
import subprocess
import tempfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HOST_FILES = (".claude-plugin/marketplace.json", ".agents/plugins/marketplace.json")


def load_inventory(root=ROOT):
    data = json.loads((root / "catalog.json").read_text())
    if data["name"] != "agent-ix":
        raise ValueError("Use the shared Agent IX marketplace name: agent-ix")
    names = set()
    for plugin in data["plugins"]:
        name = plugin["name"]
        if not re.fullmatch(r"[a-z][a-z0-9-]*", name) or name in names:
            raise ValueError(f"Invalid or duplicate plugin name: {name}")
        names.add(name)
        if not re.fullmatch(r"agent-ix/[a-z][a-z0-9-]*", plugin["repo"]):
            raise ValueError(f"Expected an Agent IX repository: {name}")
        if plugin["visibility"] != "public":
            raise ValueError(f"Private plugins cannot enter this catalog: {name}")
        if not re.fullmatch(r"[0-9a-f]{40}", plugin["sha"]):
            raise ValueError(f"Pin an exact source commit: {name}")
        codex = plugin.get("codex", True)
        if not isinstance(codex, bool):
            raise ValueError(f"Declare codex as true or false: {name}")
        if not codex and "codex_skills" in plugin:
            raise ValueError(f"codex_skills conflicts with codex false: {name}")
        if not plugin["skills"] and codex:
            raise ValueError(f"Declare expected skills: {name}")
        for key in ("skills", "codex_skills"):
            listed = plugin.get(key, plugin["skills"])
            if not isinstance(listed, list) or len(set(listed)) != len(listed):
                raise ValueError(f"Declare distinct expected skills: {name}")
    check_exact_pins(data)
    return data


RECORD_FIELDS = (
    "GitHub account",
    "Account ID",
    "Repository",
    "Claim",
    "Proof",
    "Accepted",
    "State",
)
CLAIM = r"https://github\.com/agent-ix/agent-plugins/pull/[1-9][0-9]*"


def publisher_record(name, root):
    """Read the record that binds a publisher name to one GitHub account."""
    path = root / "publishers" / f"{name}.md"
    if not path.is_file():
        raise ValueError(f"Publisher has no record: {path.name}")
    text = path.read_text()
    # Every line that a reader sees as a table row counts, also a repeated one.
    header, rule, *rows = [
        line for line in text.splitlines() if line.lstrip().startswith("|")
    ] + [""] * 2
    rows = [
        re.fullmatch(r"\| ([^|\s][^|]*?) \| ([^|\s][^|]*?) \|", line)
        for line in rows
        if line
    ]
    if (
        not text.startswith(f"# {name}\n")
        or (header, rule) != ("| Field | Value |", "|---|---|")
        or None in rows
        or [row[1] for row in rows] != list(RECORD_FIELDS)
    ):
        raise ValueError(f"Publisher record does not follow the template: {name}")
    record = {row[1]: row[2] for row in rows}
    repository = record["Repository"]
    account = re.escape(record["GitHub account"])
    for key, pattern in {
        "Account ID": r"[1-9][0-9]*",
        "Repository": rf"https://github\.com/(?i:{account})/[A-Za-z0-9._-]+",
        "Claim": CLAIM,
        "Proof": rf"{re.escape(repository)}/blob/[0-9a-f]{{40}}/ix-publisher\.txt",
        "Accepted": r"[0-9]{4}-[0-9]{2}-[0-9]{2} by \S+",
        "State": r"active|left",
    }.items():
        if not re.fullmatch(pattern, record[key]):
            raise ValueError(f"Invalid {key} in the publisher record: {name}")
    return record


def publisher_records(data, root=ROOT):
    """Match the listed publishers with their records, one for one."""
    listed = {item["name"]: item["repository"] for item in data.get("publishers", [])}
    if len(listed) != len(data.get("publishers", [])):
        raise ValueError("Duplicate publisher")
    kept = {path.stem for path in (root / "publishers").glob("*.md")} - {"README"}
    if kept != set(listed):
        raise ValueError(
            f"Publisher list and records differ: {sorted(kept ^ set(listed))}"
        )
    records = {name: publisher_record(name, root) for name in listed}
    for name, record in records.items():
        if record["Repository"] != listed[name]:
            raise ValueError(f"Publisher repository differs from its record: {name}")
    return records


def verify_claim(name, record):
    """Compare a claim with the public repository of the publisher."""
    repository = record["Repository"].removeprefix("https://github.com/")
    metadata = public_repository(repository)
    if str(metadata["owner"]["id"]) != record["Account ID"]:
        raise ValueError(f"Repository belongs to another account: {name}")
    commit = record["Proof"].split("/blob/")[1].split("/")[0]
    expected = f"publisher: {name}\nclaim: {record['Claim']}\n"
    for revision in (commit, "HEAD"):
        with urllib.request.urlopen(
            f"https://raw.githubusercontent.com/{repository}/{revision}/ix-publisher.txt",
            timeout=30,
        ) as response:
            if response.read(4096).decode() != expected:
                raise ValueError(f"Proof does not name this claim: {name}")


def git(root, *args):
    return subprocess.run(
        ["git", "-C", str(root), *args], check=True, capture_output=True, text=True
    ).stdout


def listings(data):
    """Index the module entries of a source list by publisher and module."""
    found = {}
    for entry in [*data.get("plugins", []), *data.get("modules", [])]:
        if "ix" in entry:
            publisher = entry["ix"].get("publisher", "agent-ix")
            module = f"{publisher}/{entry['ix']['module']}"
            if module in found:
                raise ValueError(f"Duplicate module: {module}")
            found[module] = entry
    return found


def check_exact_pins(data):
    """Refuse a release that needs an exact version that this catalog does not list."""
    published = {
        module: entry["ix"]["published"]
        for module, entry in listings(data).items()
        if "published" in entry["ix"]
    }
    for module, listed in published.items():
        for needed in listed["release"].get("dependencies", []):
            pin = re.fullmatch(
                r"=\s*([0-9]+\.[0-9]+\.[0-9]+(?:[-+]\S+)?)", needed["version"]
            )
            if not pin or "source" in needed:
                continue
            present = published.get(needed["module"], {}).get("version")
            if present != pin[1]:
                raise ValueError(
                    f"{module} {listed['version']} pins {needed['module']} {pin[1]}, "
                    f"but the catalog lists {present or 'no release'}"
                )


def listed_digests(root):
    """Collect every digest that a commit of main listed for a release."""
    if git(root, "rev-parse", "--is-shallow-repository").strip() != "false":
        raise ValueError("Check out the complete history of main")
    found = {}
    commits = git(root, "log", "--full-history", "--format=%H", "--", "catalog.json")
    for commit in commits.split():
        data = json.loads(git(root, "show", f"{commit}:catalog.json"))
        for module, entry in listings(data).items():
            published = entry["ix"].get("published")
            for artifact in published["release"]["artifacts"] if published else []:
                release = found.setdefault((module, published["version"]), {})
                release.setdefault(artifact["platform"], set()).add(artifact["digest"])
    return found


def changed_files(base, candidate):
    """Compare the tracked files of main with every file of the candidate."""
    names = set(filter(None, git(base, "ls-files", "-z").split("\0")))
    for path in candidate.rglob("*"):
        name = path.relative_to(candidate).as_posix()
        if name.split("/")[0] != ".git" and (path.is_symlink() or not path.is_dir()):
            names.add(name)

    def content(path):
        if path.is_symlink():
            return path.readlink()
        return (path.stat().st_mode & 0o111, path.read_bytes()) if path.exists() else ()

    changed = {
        name for name in names if content(base / name) != content(candidate / name)
    }
    for name in changed:
        if (candidate / name).is_symlink():
            raise ValueError(f"Refusing symlink: {name}")
    return changed


def only_changes(files, allowed, before, after, keys):
    """Refuse a change that also touches another file or another list."""
    if other := files - allowed:
        raise ValueError(f"Change of another file, or main not merged: {sorted(other)}")
    for key in before.keys() | after.keys():
        if key not in keys and before.get(key) != after.get(key):
            raise ValueError(f"Change of another list: {key}")


def review_publishers(accepted, proposed):
    """Apply the rules for a claim, a change of repository and a change of state."""
    if gone := accepted.keys() - proposed.keys():
        raise ValueError(
            f"Publisher record removed, or main not merged: {sorted(gone)}"
        )
    changed = [name for name in proposed if proposed[name] != accepted.get(name)]
    for name in changed:
        old, new = accepted.get(name), proposed[name]
        if old is None:
            if new["State"] != "active":
                raise ValueError(f"A claim starts in state active: {name}")
        elif new["Account ID"] != old["Account ID"]:
            raise ValueError(f"A name never passes to another account: {name}")
        elif new["State"] != old["State"]:
            if {**new, "State": old["State"]} != old:
                raise ValueError(f"Change the state of a publisher alone: {name}")
        elif old["State"] != "active":
            raise ValueError(f"Publisher left: {name}")
        elif new["Repository"] != old["Repository"] and new["Claim"] == old["Claim"]:
            raise ValueError(f"A new repository needs its own claim: {name}")
        if new["State"] == "active":
            verify_claim(name, new)
    return changed


def review_withdrawals(before, after, digests):
    """Compare each new or changed withdrawal with the history of the catalog."""
    old, new = (
        {
            (item["module"], item["version"]): item
            for item in data.get("withdrawals", [])
        }
        for data in (before, after)
    )
    if len(new) != len(after.get("withdrawals", [])):
        raise ValueError("Duplicate withdrawal")
    if gone := old.keys() - new.keys():
        raise ValueError(f"Withdrawal removed, or main not merged: {sorted(gone)}")
    for key, item in new.items():
        if item == old.get(key):
            continue
        name = "@".join(key)
        if key in old and item["revision"] <= old[key]["revision"]:
            raise ValueError(f"Raise the revision of the withdrawal: {name}")
        if key not in old and item["revision"] != 1:
            raise ValueError(f"The first revision of a withdrawal is 1: {name}")
        listed = set().union(*digests.get(key, {}).values())
        if not listed or set(item["digests"]) != listed:
            raise ValueError(f"Name every listed digest of {name}: {sorted(listed)}")
        if "replacement" in item:
            replacement = (key[0], item["replacement"])
            if replacement == key or replacement not in digests:
                raise ValueError(f"The replacement of {name} is not another listing")
    return {key for key, item in new.items() if item["status"] != "lifted"}


def review_release(module, entry, accepted):
    """Apply the rules for one release of a publisher outside Agent IX."""
    publisher = module.split("/")[0]
    record = accepted.get(publisher)
    if record is None or record["State"] != "active":
        raise ValueError(f"No active publisher record on main: {publisher}")
    verify_claim(publisher, record)
    review = entry["ix"]["published"].get("review", {})
    if not review.get("reviewer") or not re.fullmatch(
        r"[0-9]{4}-[0-9]{2}-[0-9]{2}", review.get("date", "")
    ):
        raise ValueError(f"No review record: {module}")


def review_change(candidate, base=ROOT):
    """Check a proposed catalog against main, without reading a package."""
    files = changed_files(base, candidate)
    before = load_inventory(base)
    after = load_inventory(candidate)
    accepted = publisher_records(before, base)
    digests = listed_digests(base)
    generated = {"catalog.json", "ix-index.json"}

    publishers = review_publishers(accepted, publisher_records(after, candidate))
    if publishers:
        if len(publishers) != 1:
            raise ValueError(f"Change one publisher at a time: {publishers}")
        record = f"publishers/{publishers[0]}.md"
        only_changes(files, {record, *generated}, before, after, {"publishers"})
    withdrawn = review_withdrawals(before, after, digests)
    if before.get("withdrawals", []) != after.get("withdrawals", []):
        only_changes(files, generated, before, after, {"withdrawals"})

    old, new = listings(before), listings(after)
    changed = [
        name for name in old.keys() | new.keys() if old.get(name) != new.get(name)
    ]
    if any(not name.startswith("agent-ix/") for name in changed):
        if len(changed) != 1:
            raise ValueError(f"Change one outside module at a time: {sorted(changed)}")
        only_changes(files, generated, before, after, {"plugins", "modules"})
        for key in ("plugins", "modules"):
            kept = [
                [
                    e
                    for e in data.get(key, [])
                    if e not in (old.get(changed[0]), new.get(changed[0]))
                ]
                for data in (before, after)
            ]
            if kept[0] != kept[1]:
                raise ValueError(f"Change of another entry of {key}")
    for module in changed:
        entry = new.get(module)
        outside = not module.startswith("agent-ix/")
        if entry is None or "published" not in entry["ix"]:
            if outside:
                raise ValueError(f"An outside entry keeps its release: {module}")
            continue
        if outside:
            review_release(module, entry, accepted)
        published = entry["ix"]["published"]
        release = (module, published["version"])
        if release in withdrawn:
            raise ValueError(f"Version is withdrawn: {'@'.join(release)}")
        for artifact in published["release"]["artifacts"]:
            known = digests.get(release, {}).get(artifact["platform"], set())
            if known - {artifact["digest"]}:
                raise ValueError(
                    f"Replaced a listed digest: {'@'.join(release)} {artifact['platform']}"
                )
    for name in sorted([*publishers, *changed]):
        print(f"Change follows the listing rules: {name}", flush=True)


def catalogs(data):
    claude = {
        "name": data["name"],
        "owner": {"name": "Agent IX"},
        "metadata": {"description": data["description"]},
        "plugins": [],
    }
    codex = {
        "name": data["name"],
        "interface": {"displayName": "Agent IX Public Plugins"},
        "plugins": [],
    }
    for plugin in data["plugins"]:
        pin = {"sha": plugin["sha"]}
        if plugin.get("release"):
            pin["ref"] = plugin["release"]
        claude["plugins"].append(
            {
                "name": plugin["name"],
                "source": {"source": "github", "repo": plugin["repo"], **pin},
                "description": plugin["description"],
                "category": "productivity",
            }
        )
        if not plugin.get("codex", True):
            continue
        codex["plugins"].append(
            {
                "name": plugin["name"],
                "source": {
                    "source": "url",
                    "url": f"https://github.com/{plugin['repo']}.git",
                    **pin,
                },
                "policy": {"installation": "AVAILABLE", "authentication": "ON_INSTALL"},
                "category": "Productivity",
            }
        )
    return dict(zip(HOST_FILES, (claude, codex)))


def generate(data, root=ROOT, check=False):
    for filename, catalog in catalogs(data).items():
        path = root / filename
        text = json.dumps(catalog, indent=2) + "\n"
        if check:
            if not path.exists() or path.read_text() != text:
                raise ValueError(
                    f"Generated catalog is stale: {filename}; run make generate"
                )
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)


def public_repository(repo):
    """Anonymous access is intentional: personal credentials must not mask privacy."""
    request = urllib.request.Request(
        f"https://api.github.com/repos/{repo}",
        headers={
            "User-Agent": "agent-ix-catalog",
            "Accept": "application/vnd.github+json",
        },
    )
    with urllib.request.urlopen(request, timeout=30) as response:
        metadata = json.load(response)
    if metadata["private"] or metadata["archived"]:
        raise ValueError(f"Repository must be public and active: {repo}")
    return metadata


def validate_package(plugin, source):
    root = source.resolve()
    portable = root / "plugin.json"
    # A plugin may ship a different skill set to Codex than to Claude; `codex_skills`
    # names the Codex set and defaults to `skills`.
    # `"codex": false` marks a Claude-only plugin: no Codex entry or manifest.
    manifests = [(root / ".claude-plugin/plugin.json", plugin["skills"])]
    if plugin.get("codex", True):
        manifests.append(
            (
                root / ".codex-plugin/plugin.json",
                plugin.get("codex_skills", plugin["skills"]),
            )
        )
    if portable.exists():
        manifests.append((portable, plugin["skills"]))
    for path, expected_skills in manifests:
        manifest = json.loads(path.read_text())
        if manifest["name"] != plugin["name"]:
            raise ValueError(f"Manifest identity mismatch: {path}")
        if manifest.get("version", plugin["version"]) != plugin["version"]:
            raise ValueError(f"Manifest version mismatch: {path}")
        skill_path = root / manifest.get("skills", "./skills/")
        if not skill_path.resolve().is_relative_to(root):
            raise ValueError(f"Skill path leaves package: {path}")
        # Portable packages discover root skills; overlays may use another directory.
        discovered = {p.parent.name for p in skill_path.glob("*/SKILL.md")}
        if discovered != set(expected_skills):
            raise ValueError(
                f"Unexpected skill inventory in {path}: {sorted(discovered)}"
            )
        for skill in skill_path.glob("*/SKILL.md"):
            if not skill.resolve().is_relative_to(root):
                raise ValueError(f"Skill symlink leaves package: {skill}")
            text = skill.read_text()
            if not re.match(r"\A---\r?\n", text) or not re.search(
                r"(?m)^name:\s*\S+", text
            ):
                raise ValueError(f"Skill frontmatter is missing: {skill}")
    subprocess.run(["claude", "plugin", "validate", str(root)], check=True)


def verify_remote(data):
    # Ignore git credential helpers and URL rewrites so only public access passes.
    env = {
        **os.environ,
        "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_CONFIG_SYSTEM": os.devnull,
        "GIT_TERMINAL_PROMPT": "0",
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_CONFIG_COUNT": "0",
    }
    with tempfile.TemporaryDirectory(prefix="agent-ix-sources-") as directory:
        for plugin in data["plugins"]:
            public_repository(plugin["repo"])
            source = Path(directory) / plugin["name"]
            subprocess.run(["git", "init", "--quiet", str(source)], check=True, env=env)
            subprocess.run(
                [
                    "git",
                    "-C",
                    str(source),
                    "-c",
                    "credential.helper=",
                    "fetch",
                    "--quiet",
                    "--depth=1",
                    f"https://github.com/{plugin['repo']}.git",
                    plugin["sha"],
                ],
                check=True,
                env=env,
                timeout=180,
            )
            subprocess.run(
                ["git", "-C", str(source), "checkout", "--quiet", "FETCH_HEAD"],
                check=True,
                env=env,
            )
            if plugin.get("release"):
                tagged = subprocess.check_output(
                    [
                        "git",
                        "-C",
                        str(source),
                        "ls-remote",
                        f"https://github.com/{plugin['repo']}.git",
                        f"refs/tags/{plugin['release']}",
                        f"refs/tags/{plugin['release']}^{{}}",
                    ],
                    text=True,
                    env=env,
                    timeout=60,
                ).splitlines()
                if not tagged or tagged[-1].split()[0] != plugin["sha"]:
                    raise ValueError(
                        f"Release tag does not match pin: {plugin['name']}"
                    )
            validate_package(plugin, source)
            print(
                f"Verified public source: {plugin['name']}@{plugin['sha']}", flush=True
            )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check", action="store_true", help="Reject stale generated catalogs"
    )
    parser.add_argument(
        "--remote", action="store_true", help="Verify public pinned packages"
    )
    parser.add_argument(
        "--candidate",
        type=Path,
        metavar="DIRECTORY",
        help="Check a proposed change against this checkout of main and stop",
    )
    args = parser.parse_args()
    if args.candidate:
        review_change(args.candidate.resolve(strict=True))
        return
    data = load_inventory()
    records = publisher_records(data)
    generate(data, check=args.check)
    if args.remote:
        for name, record in records.items():
            if record["State"] == "active":
                verify_claim(name, record)
            else:
                print(f"Publisher left, claim not checked: {name}", flush=True)
        verify_remote(data)


if __name__ == "__main__":
    main()
