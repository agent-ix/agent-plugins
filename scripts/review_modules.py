#!/usr/bin/env python3
"""Review a separate catalog checkout with a trusted ix host. Never import PR code."""

import argparse
import hashlib
import json
import os
import platform
import shutil
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
IX_REVISION = "16d40919df6d1e56007f27124eece22a0ab00f2c"


def regular_file(root, location):
    """Only read ordinary files below this checkout, including in subdirectories."""
    path = root
    for part in location.split("/"):
        if part in ("", ".", ".."):
            raise ValueError(f"Invalid package location: {location!r}")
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


def stage(root, artifact, archive):
    location = artifact["location"]
    source = regular_file(root, location)
    with source.open("rb") as incoming, archive.open("xb") as output:
        shutil.copyfileobj(incoming, output)
    check_digest(archive, artifact)


def check_digest(archive, artifact):
    with archive.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    if f"sha256:{digest}" != artifact["digest"]:
        raise ValueError(f"Digest mismatch: {artifact['location']!r}")


def native_platform():
    system = {"darwin": "macos"}.get(sys.platform, sys.platform)
    machine = platform.machine()
    return f"{system}/{'aarch64' if machine == 'arm64' else machine}"


def review(ix, base, candidate, test_native):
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
        for number, (artifact, expected) in enumerate(
            changed_packages(previous, entries)
        ):
            archive = work / f"{number}.tar"
            stage(candidate, artifact, archive)
            packages.append((archive, artifact, expected))

        if not packages:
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

        if not test_native:
            print("Validation only. Native tests required for every listed platform.")
            return
        if not any(expected["platform"] == native for _, _, expected in packages):
            raise ValueError(f"No changed package for this host ({native})")
        for archive, artifact, expected in packages:
            if expected["platform"] != native:
                print("Needs native test", expected["platform"], artifact["digest"])
                continue
            # An earlier case is publisher code, so check the snapshot again.
            check_digest(archive, artifact)
            run_ix(ix, work, "module", "test", archive)
            print(
                "Tested",
                expected["module"],
                expected["version"],
                native,
                artifact["digest"],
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
        action="store_true",
        help="Run publisher code on a disposable, credential-free host",
    )
    args = parser.parse_args()
    try:
        review(
            args.ix.resolve(strict=True),
            ROOT,
            args.candidate.resolve(strict=True),
            args.test_native,
        )
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Module review failed: {error}\n")


if __name__ == "__main__":
    main()
