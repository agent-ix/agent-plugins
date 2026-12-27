#!/usr/bin/env python3
"""Review a separate catalog checkout with a trusted ix host. Never import PR code."""

import argparse
import hashlib
import json
import os
import platform
import re
import stat
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
IX_REVISION = "2b29c0488e974e575bb0ba88a86cc1879d44741f"
# Largest package that ix downloads.
MAX_PACKAGE = 128 * 1024 * 1024
# Fresh hosted machine for the native test of each platform.
RUNNERS = {
    "linux/x86_64": "ubuntu-24.04",
    "linux/aarch64": "ubuntu-24.04-arm",
    "macos/x86_64": "macos-15-intel",
    "macos/aarch64": "macos-15",
}


def regular_location(location):
    """Refuse a location that can leave the directory it is relative to."""
    parts = location.split("/")
    if any(part in ("", ".", "..") for part in parts):
        raise ValueError(f"Invalid package location: {location!r}")
    return parts


def regular_file(root, location):
    """Only read ordinary files below this checkout, including in subdirectories."""
    path = root
    for part in regular_location(location):
        path = path / part
        if path.is_symlink():
            raise ValueError(f"Refusing symlink: {path}")
    if not stat.S_ISREG(path.stat().st_mode):
        raise ValueError(f"Expected a regular file: {path}")
    return path


def run_ix(ix, directory, *args):
    """Keep tool state and inherited configuration outside both checkouts."""
    return subprocess.run(
        [ix, *args],
        check=True,
        cwd=directory,
        env={
            "HOME": str(directory),
            "PATH": os.defpath,
            "IX_OFFICIAL_CATALOG": "off",
            "IX_UPDATE_CHECK": "false",
        },
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE if "--json" in args else subprocess.DEVNULL,
    ).stdout


def project(ix, root, directory):
    directory.mkdir()
    source = regular_file(root, "catalog.json")
    run_ix(
        ix,
        directory,
        "marketplace",
        "index",
        source,
        "--from-source-list",
        "--output-dir",
        directory,
    )
    index = (directory / "ix-index.json").read_bytes()
    return index, json.loads(index)["entries"]


def identity(entry):
    return f"{entry.get('publisher', 'agent-ix')}/{entry['name']}", entry["version"]


def changed_packages(previous, proposed):
    """Compare whole published entries, including listing metadata and review."""
    accepted = {identity(entry): entry for entry in previous}
    for entry in proposed:
        module, version = identity(entry)
        before = accepted.get((module, version))
        if before == entry:
            continue
        accepted_artifacts = before["release"]["artifacts"] if before else []
        prior = {item["platform"]: item["digest"] for item in accepted_artifacts}
        for artifact in entry["release"]["artifacts"]:
            target = artifact["platform"]
            if target in prior and prior[target] != artifact["digest"]:
                raise ValueError(
                    f"Replaced accepted digest: {module} {version} {target}"
                )
            if not artifact.get("location"):
                raise ValueError(f"Missing location: {module} {version} {target}")
            yield (
                artifact,
                {
                    "module": module,
                    "version": version,
                    "platform": target,
                    "contributions": entry["release"]["contributions"],
                },
            )


def package_source(entry, outside):
    """Name the repository and release tag that supply the packages of one entry."""
    listing = entry["ix"]
    publisher = listing.get("publisher", "agent-ix")
    module = f"{publisher}/{listing['module']}"
    tag = f"v{listing['published']['version']}"
    if publisher != "agent-ix":
        if "packages" in entry:
            raise ValueError(f"Only an Agent IX entry can name packages: {module}")
        if publisher not in outside:
            raise ValueError(f"No accepted repository for {module}")
        return module, outside[publisher], tag
    repository = entry.get("repo")
    if "packages" in entry:
        packages = entry["packages"]
        if not isinstance(packages, dict) or set(packages) != {"repository", "tag"}:
            raise ValueError(f"packages needs repository and tag only: {module}")
        repository, tag = packages["repository"], packages["tag"]
        if not isinstance(tag, str) or not re.fullmatch(r"[A-Za-z0-9._+-]+", tag):
            raise ValueError(f"Invalid release tag for {module}")
    if not isinstance(repository, str) or not re.fullmatch(
        r"agent-ix/[a-z][a-z0-9-]*", repository
    ):
        raise ValueError(f"Expected an Agent IX repository for {module}")
    return module, repository, tag


def package_sources(base, candidate):
    """Name the release that supplies the packages of each published module.

    The candidate names repositories of agent-ix only. An outside publisher uses
    the repository that main already accepted for it.
    """
    accepted = json.loads(regular_file(base, "catalog.json").read_bytes())
    outside = {
        item["name"]: item["repository"].removeprefix("https://github.com/")
        for item in accepted.get("publishers", [])
    }
    proposed = json.loads(regular_file(candidate, "catalog.json").read_bytes())
    found = {}
    for entry in [*proposed.get("plugins", []), *proposed.get("modules", [])]:
        if "published" in entry.get("ix", {}):
            module, repository, tag = package_source(entry, outside)
            found[module] = (repository, tag)
    return found


def download(module, source, location, packages):
    """Read one public release asset. The caller verifies its digest."""
    repository, tag = source
    name = location.rsplit("/", 1)[-1]
    url = (
        f"https://github.com/{repository}/releases/download/"
        f"{urllib.parse.quote(tag, safe='')}/{urllib.parse.quote(name)}"
    )
    target = packages / location
    target.parent.mkdir(parents=True, exist_ok=True)
    try:
        with urllib.request.urlopen(url, timeout=120) as response:
            content = response.read(MAX_PACKAGE + 1)
    except OSError as error:
        raise ValueError(f"Cannot download {module} from {url}: {error}") from error
    if len(content) > MAX_PACKAGE:
        raise ValueError(f"Package exceeds {MAX_PACKAGE} bytes: {url}")
    target.write_bytes(content)


def stage(root, artifact, archive):
    location = artifact["location"]
    source = regular_file(root, location)
    digest = hashlib.sha256()
    with source.open("rb") as incoming, archive.open("xb") as output:
        for chunk in iter(lambda: incoming.read(1024 * 1024), b""):
            digest.update(chunk)
            output.write(chunk)
    if f"sha256:{digest.hexdigest()}" != artifact["digest"]:
        raise ValueError(f"Digest mismatch: {artifact['location']!r}")


def native_tests(packages):
    """List one fresh machine for each package that needs a native test."""
    tests = []
    for _, artifact, expected in packages:
        runner = RUNNERS.get(expected["platform"])
        if runner is None:
            raise ValueError(f"No machine tests {expected['platform']}")
        tests.append(
            {
                "module": expected["module"],
                "platform": expected["platform"],
                "digest": artifact["digest"],
                "runner": runner,
            }
        )
    return tests


def native_platform():
    system = {"darwin": "macos"}.get(sys.platform, sys.platform)
    machine = platform.machine()
    return f"{system}/{'aarch64' if machine == 'arm64' else machine}"


def review(ix, base, candidate, test_native, fetch=False, plan=None):
    if candidate.samefile(base) or ix.is_relative_to(candidate):
        raise ValueError("Keep the candidate separate from the trusted checkout and ix")
    with tempfile.TemporaryDirectory(prefix="ix-review-") as scratch:
        work = Path(scratch)
        host = json.loads(run_ix(ix, work, "version", "--json"))
        if host.get("revision") != IX_REVISION or host.get("source_state") != "clean":
            raise ValueError(f"Expected a clean ix built from {IX_REVISION}")
        print(f"ix {host['version']} at {IX_REVISION}", flush=True)
        _, previous = project(ix, base, work / "base")
        generated, entries = project(ix, candidate, work / "proposed")
        index = candidate / "ix-index.json"
        if entries or previous or index.exists() or index.is_symlink():
            if regular_file(candidate, index.name).read_bytes() != generated:
                raise ValueError("Stale ix-index.json: regenerate it from catalog.json")

        # Snapshot and check the complete delta before letting any package run.
        packages = []
        changed = list(changed_packages(previous, entries))
        supply = candidate
        if fetch and changed:
            supply = work / "packages"
            supply.mkdir()
            sources = package_sources(base, candidate)
        for number, (artifact, expected) in enumerate(changed):
            archive = work / f"{number}.tar"
            if fetch:
                regular_location(artifact["location"])
                module = expected["module"]
                download(module, sources[module], artifact["location"], supply)
            stage(supply, artifact, archive)
            packages.append((archive, artifact, expected))

        if not packages and test_native is None:
            if plan is not None:
                plan.write_text("[]")
            print("No new or changed published modules.")
            return

        native = native_platform()
        for archive, artifact, expected in packages:
            target = expected["platform"]
            report = json.loads(
                run_ix(
                    ix,
                    work,
                    "module",
                    "validate",
                    archive,
                    "--platform",
                    target,
                    "--json",
                )
            )
            for field, value in expected.items():
                if report.get(field) != value:
                    raise ValueError(
                        f"{artifact['location']}: wrong {field} in validation report"
                    )
            print(
                "Validated",
                expected["module"],
                expected["version"],
                target,
                artifact["digest"],
                flush=True,
            )

        if plan is not None:
            plan.write_text(json.dumps(native_tests(packages)))
        if test_native is None:
            print("Validation only. Native tests required for every listed platform.")
            return
        # Publisher code could rewrite another archive owned by this account.
        # Start only one archive per disposable host, after the whole preflight.
        selected = [
            (archive, expected)
            for archive, artifact, expected in packages
            if expected["platform"] == native and artifact["digest"] == test_native
        ]
        if len(selected) != 1:
            raise ValueError(f"Select exactly one changed digest for {native}")
        archive, expected = selected[0]
        run_ix(ix, work, "module", "test", archive)
        print(
            "Tested",
            expected["module"],
            expected["version"],
            native,
            test_native,
            flush=True,
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--ix", type=Path, required=True, help="Trusted Rust ix executable"
    )
    parser.add_argument(
        "--candidate", type=Path, required=True, help="Separate candidate checkout"
    )
    parser.add_argument(
        "--test-native",
        metavar="SHA256_DIGEST",
        help="Run one exact native package on a fresh, credential-free disposable host",
    )
    parser.add_argument(
        "--fetch",
        action="store_true",
        help="Download each changed package from the release of its recorded repository",
    )
    parser.add_argument(
        "--plan",
        type=Path,
        metavar="FILE",
        help="Write the native tests that the change needs as JSON",
    )
    args = parser.parse_args()
    try:
        review(
            args.ix.resolve(strict=True),
            ROOT,
            args.candidate.resolve(strict=True),
            args.test_native,
            args.fetch,
            args.plan,
        )
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Module review failed: {error}\n")


if __name__ == "__main__":
    main()
