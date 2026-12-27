"""Local release review with real archives from the pinned Rust ix."""

import copy
import importlib.util
import io
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "review_modules", ROOT / "scripts/review_modules.py"
)
gate = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gate)


@pytest.fixture
def ix():
    """Use the trusted host supplied for this manual review suite."""
    if "IX_REVIEW_BIN" not in os.environ:
        pytest.skip("Set IX_REVIEW_BIN for the local Rust ix integration suite")
    return Path(os.environ["IX_REVIEW_BIN"]).resolve(strict=True)


@pytest.fixture
def catalogs(tmp_path, ix):
    """Build two real platform archives from the repository's greeting example."""
    base = tmp_path / "base"
    candidate = tmp_path / "candidate"
    base.mkdir()
    candidate.mkdir()
    (base / "catalog.json").write_text('{"plugins":[]}')
    module = tmp_path / "hello"
    shutil.copytree(ROOT / "examples/passthrough", module)
    manifest = module / "ix-module.toml"
    manifest.write_text(manifest.read_text().replace("acme/hello", "agent-ix/hello"))
    native = gate.native_platform()
    foreign = "linux/aarch64" if native != "linux/aarch64" else "linux/x86_64"
    for target in (native, foreign):
        gate.run_ix(
            ix,
            tmp_path,
            "module",
            "package",
            module,
            "--platform",
            target,
            "--output-dir",
            candidate,
        )
    entry = json.loads((candidate / "ix-index.json").read_bytes())["entries"][0]
    listing = {
        "name": "hello",
        "repo": "agent-ix/hello",
        "group": "Tools",
        "description": "Greet someone.",
        "ix": {
            "module": "hello",
            "published": {"version": entry["version"], "release": entry["release"]},
        },
    }
    return base, candidate, listing


def native_digest(listing):
    return next(
        item["digest"]
        for item in listing["ix"]["published"]["release"]["artifacts"]
        if item["platform"] == gate.native_platform()
    )


def generate(ix, candidate, listing, section="modules", *, extra=()):
    data = {"plugins": [], section: [listing, *extra]}
    source = candidate / "catalog.json"
    source.write_text(json.dumps(data))
    gate.run_ix(
        ix,
        candidate.parent,
        "marketplace",
        "index",
        source,
        "--from-source-list",
        "--output-dir",
        candidate,
    )


class TestModuleReview:
    """A reviewer gates the exact bytes projected from the candidate source list."""

    @pytest.mark.trace("FR-002-AC-7", "FR-002-AC-9")
    @pytest.mark.parametrize("section", ["plugins", "modules"])
    def test_checks_both_archives_and_tests_only_native(
        self, ix, catalogs, capsys, section
    ):
        """Fresh entries in either section exercise validation and one native test."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing, section)
        gate.review(ix, base, candidate, native_digest(listing))
        evidence = capsys.readouterr().out
        for artifact in listing["ix"]["published"]["release"]["artifacts"]:
            assert (
                f"Validated agent-ix/hello 0.1.0 {artifact['platform']} {artifact['digest']}"
                in evidence
            )
        assert evidence.count("Tested ") == 1
        assert (
            f"Tested agent-ix/hello 0.1.0 {gate.native_platform()} {native_digest(listing)}"
            in evidence
        )

    @pytest.mark.trace("FR-002-AC-8")
    def test_wrong_platform_stops_validation(self, ix, catalogs):
        """A valid archive cannot be relabelled for a platform its manifest excludes."""
        base, candidate, listing = catalogs
        release = listing["ix"]["published"]["release"]
        release["artifacts"][0]["platform"] = "freebsd/x86_64"
        generate(ix, candidate, listing)
        with pytest.raises(subprocess.CalledProcessError) as error:
            gate.review(ix, base, candidate, None)
        assert error.value.cmd[1:3] == ["module", "validate"]
        assert error.value.cmd[-2] == "freebsd/x86_64"

    @pytest.mark.trace("FR-002-AC-8", "FR-002-AC-9")
    def test_later_mismatch_prevents_first_native_launch(
        self, ix, catalogs, tmp_path, capsys
    ):
        """The first native program must never start if a later identity is wrong."""
        base, candidate, listing = catalogs
        marker = tmp_path / "launched"
        module = tmp_path / "hello"
        (module / "bin" / "hello").write_text(
            f"#!{sys.executable}\nfrom pathlib import Path\nPath({str(marker)!r}).touch()\n"
        )
        stage = tmp_path / "native"
        stage.mkdir()
        gate.run_ix(ix, tmp_path, "module", "package", module, "--output-dir", stage)
        release = json.loads((stage / "ix-index.json").read_bytes())["entries"][0][
            "release"
        ]
        listing["ix"]["published"]["release"] = release
        artifact = release["artifacts"][0]
        shutil.copyfile(stage / artifact["location"], candidate / artifact["location"])
        later = copy.deepcopy(listing)
        later["ix"]["module"] = later["name"] = "zulu"
        generate(ix, candidate, listing, extra=[later])
        with pytest.raises(ValueError, match="wrong module"):
            gate.review(ix, base, candidate, native_digest(listing))
        assert "Validated agent-ix/hello" in capsys.readouterr().out
        assert not marker.exists()
        # Prove the launch detector on the identical approved bytes.
        generate(ix, candidate, listing)
        gate.review(ix, base, candidate, native_digest(listing))
        assert marker.is_file()

    @pytest.mark.trace("FR-002-AC-9")
    @pytest.mark.parametrize("selection", ["foreign", "unknown"])
    def test_only_a_listed_native_digest_can_run(self, ix, catalogs, selection):
        """An unknown digest or a digest listed only on another target must fail."""
        base, candidate, listing = catalogs
        digest = "sha256:" + "0" * 64
        if selection == "foreign":
            # The greeting script has identical bytes on both targets.
            artifacts = listing["ix"]["published"]["release"]["artifacts"]
            artifacts[:] = [
                a for a in artifacts if a["platform"] != gate.native_platform()
            ]
            digest = artifacts[0]["digest"]
        generate(ix, candidate, listing)
        with pytest.raises(ValueError, match="Select exactly one"):
            gate.review(ix, base, candidate, digest)

    @pytest.mark.trace("FR-002-AC-7", "FR-002-AC-8")
    def test_rechecks_an_updated_listing_but_skips_unchanged_entries(
        self, ix, catalogs, capsys
    ):
        """A listing-only edit reopens every selected archive even at the same version."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing)
        shutil.copyfile(candidate / "catalog.json", base / "catalog.json")
        artifact = listing["ix"]["published"]["release"]["artifacts"][-1]
        (candidate / artifact["location"]).unlink()
        gate.review(ix, base, candidate, None)
        assert "No new or changed" in capsys.readouterr().out
        listing["description"] = "Updated description."
        generate(ix, candidate, listing)
        with pytest.raises(FileNotFoundError):
            gate.review(ix, base, candidate, native_digest(listing))
        assert "Tested" not in capsys.readouterr().out

    @pytest.mark.trace("FR-002-AC-2", "FR-002-AC-8")
    def test_symlink_is_not_an_archive(self, ix, catalogs, tmp_path):
        """A pointer into another checkout cannot stand in for a regular archive."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing)
        artifact = listing["ix"]["published"]["release"]["artifacts"][0]
        path = candidate / artifact["location"]
        target = path.rename(tmp_path / "outside.tar")
        path.symlink_to(target)
        with pytest.raises(ValueError, match="Refusing symlink"):
            gate.review(ix, base, candidate, native_digest(listing))

    @pytest.mark.trace("FR-002-AC-2", "FR-002-AC-8")
    def test_corrupt_archive_stops_the_whole_batch(self, ix, catalogs, capsys):
        """The final digest must pass before even the first package is validated."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing)
        artifact = listing["ix"]["published"]["release"]["artifacts"][-1]
        with (candidate / artifact["location"]).open("ab") as archive:
            archive.write(b"changed")
        with pytest.raises(ValueError, match="Digest mismatch"):
            gate.review(ix, base, candidate, native_digest(listing))
        assert "Validated" not in capsys.readouterr().out

    @pytest.mark.trace("FR-002-AC-3")
    def test_accepted_digest_is_immutable(self, ix, catalogs):
        """A different digest on an accepted version and target is refused."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing)
        shutil.copyfile(candidate / "catalog.json", base / "catalog.json")
        listing["ix"]["published"]["release"]["artifacts"][0]["digest"] = (
            "sha256:" + "0" * 64
        )
        generate(ix, candidate, listing)
        with pytest.raises(ValueError, match="Replaced accepted digest"):
            gate.review(ix, base, candidate, native_digest(listing))

    @pytest.mark.trace("FR-002-AC-6", "FR-002-AC-8")
    def test_stale_index_is_refused(self, ix, catalogs):
        """A source-list change without its generated index cannot pass."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing)
        (candidate / "ix-index.json").write_text("{}")
        with pytest.raises(ValueError, match="Stale ix-index"):
            gate.review(ix, base, candidate, native_digest(listing))

    @pytest.mark.trace("FR-002-AC-8")
    @pytest.mark.parametrize("field", ["module", "version", "contributions"])
    def test_wrong_manifest_is_refused(self, ix, catalogs, field):
        """A valid digest cannot authorize a package under a different listing."""
        base, candidate, listing = catalogs
        published = listing["ix"]["published"]
        if field == "module":
            listing["ix"]["module"] = "different"
        elif field == "version":
            published["version"] = "0.2.0"
        else:
            published["release"]["contributions"][0]["key"]["name"] = "different"
        generate(ix, candidate, listing)
        with pytest.raises(ValueError, match=f"wrong {field}"):
            gate.review(ix, base, candidate, native_digest(listing))

    @pytest.mark.trace("FR-002-AC-9")
    def test_fixture_failure_stops_native_review(self, ix, catalogs, tmp_path):
        """Only native execution fails for an archive containing a failing case."""
        base, candidate, listing = catalogs
        suite = tmp_path / "hello" / "ix-module-test.toml"
        suite.write_text(suite.read_text().replace("exit = 0", "exit = 5"))
        (candidate / "ix-index.json").unlink()
        for archive in candidate.glob("*.tar"):
            archive.unlink()
        gate.run_ix(
            ix, tmp_path, "module", "package", suite.parent, "--output-dir", candidate
        )
        listing["ix"]["published"]["release"] = json.loads(
            (candidate / "ix-index.json").read_bytes()
        )["entries"][0]["release"]
        generate(ix, candidate, listing)
        gate.review(ix, base, candidate, None)
        with pytest.raises(subprocess.CalledProcessError) as error:
            gate.review(ix, base, candidate, native_digest(listing))
        assert error.value.cmd[1:3] == ["module", "test"]

    @pytest.mark.trace("FR-002-AC-10", "FR-002-AC-11")
    def test_fetches_release_packages_and_plans_each_native_test(
        self, ix, catalogs, tmp_path, monkeypatch
    ):
        """One start reads the exact release assets and lists a machine for each."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing)
        release = tmp_path / "release"
        release.mkdir()
        for archive in candidate.glob("*.tar"):
            archive.rename(release / archive.name)
        requested = serve(monkeypatch, release)
        plan = tmp_path / "plan.json"
        gate.review(ix, base, candidate, None, fetch=True, plan=plan)
        artifacts = listing["ix"]["published"]["release"]["artifacts"]
        assert requested == [
            f"https://github.com/agent-ix/hello/releases/download/v0.1.0/{a['location']}"
            for a in artifacts
        ]
        assert json.loads(plan.read_text()) == [
            {
                "module": "agent-ix/hello",
                "platform": a["platform"],
                "digest": a["digest"],
                "runner": gate.RUNNERS[a["platform"]],
            }
            for a in artifacts
        ]
        assert list(candidate.glob("*.tar")) == []

        (release / artifacts[-1]["location"]).write_bytes(b"replaced")
        plan.unlink()
        with pytest.raises(ValueError, match="Digest mismatch"):
            gate.review(ix, base, candidate, None, fetch=True, plan=plan)
        assert not plan.exists()

    @pytest.mark.trace("FR-002-AC-10", "FR-002-AC-11")
    def test_fetches_from_the_release_that_the_entry_names(
        self, ix, catalogs, tmp_path, monkeypatch
    ):
        """A module can be released by another repository under its own tag."""
        base, candidate, listing = catalogs
        listing["packages"] = {"repository": "agent-ix/host", "tag": "hello-v0.1.0"}
        generate(ix, candidate, listing)
        release = tmp_path / "release"
        release.mkdir()
        for archive in candidate.glob("*.tar"):
            archive.rename(release / archive.name)
        requested = serve(monkeypatch, release)
        plan = tmp_path / "plan.json"
        gate.review(ix, base, candidate, None, fetch=True, plan=plan)
        artifacts = listing["ix"]["published"]["release"]["artifacts"]
        address = "https://github.com/agent-ix/host/releases/download/hello-v0.1.0/"
        assert requested == [address + a["location"] for a in artifacts]
        assert len(json.loads(plan.read_text())) == len(artifacts)

        missing = artifacts[0]["location"]
        (release / missing).unlink()
        plan.unlink()
        with pytest.raises(ValueError, match="agent-ix/hello from .*" + missing):
            gate.review(ix, base, candidate, None, fetch=True, plan=plan)
        assert not plan.exists()

    @pytest.mark.trace("FR-002-AC-14")
    def test_accepted_outside_publisher_can_be_listed(
        self, ix, catalogs, tmp_path, monkeypatch, capsys
    ):
        """A module of another publisher passes the whole archive check."""
        base, candidate, listing = catalogs
        shutil.rmtree(candidate)
        candidate.mkdir()
        module = tmp_path / "hello"
        manifest = module / "ix-module.toml"
        manifest.write_text(
            manifest.read_text().replace("agent-ix/hello", "acme/hello")
        )
        gate.run_ix(
            ix, tmp_path, "module", "package", module, "--output-dir", candidate
        )
        published = json.loads((candidate / "ix-index.json").read_bytes())["entries"][0]
        listing["ix"] = {
            "module": "hello",
            "publisher": "acme",
            "published": {
                "version": published["version"],
                "release": published["release"],
                "review": {"reviewer": "octocat", "date": "2027-01-15"},
            },
        }
        address = "https://github.com/acme/ix-modules"
        publishers = [{"name": "acme", "repository": address}]
        (base / "catalog.json").write_text(
            json.dumps({"plugins": [], "publishers": publishers})
        )
        source = candidate / "catalog.json"
        source.write_text(
            json.dumps({"plugins": [], "modules": [listing], "publishers": publishers})
        )
        for catalog in (base, candidate):
            gate.run_ix(
                ix,
                tmp_path,
                "marketplace",
                "index",
                catalog / "catalog.json",
                "--from-source-list",
                "--output-dir",
                catalog,
            )
        release = tmp_path / "release"
        release.mkdir()
        for archive in candidate.glob("*.tar"):
            archive.rename(release / archive.name)
        requested = serve(monkeypatch, release)
        digest = native_digest(listing)
        gate.review(ix, base, candidate, digest, fetch=True)
        assert all(
            url.startswith(f"{address}/releases/download/v0.1.0/") for url in requested
        )
        assert f"Tested acme/hello 0.1.0 {gate.native_platform()} {digest}" in (
            capsys.readouterr().out
        )
        index = json.loads((candidate / "ix-index.json").read_bytes())
        assert index["publishers"] == publishers
        assert index["entries"][0]["publisher"] == "acme"

    @pytest.mark.trace("FR-001-AC-10")
    def test_claim_needs_its_generated_index(self, ix, catalogs, tmp_path):
        """A new publisher changes the index before it lists a module."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing)
        accepted = (candidate / "ix-index.json").read_bytes()
        data = json.loads((candidate / "catalog.json").read_bytes())
        (base / "catalog.json").write_text(json.dumps(data))
        address = "https://github.com/acme/ix-modules"
        data["publishers"] = [{"name": "acme", "repository": address}]
        (candidate / "catalog.json").write_text(json.dumps(data))
        plan = tmp_path / "plan.json"
        with pytest.raises(ValueError, match="Stale ix-index"):
            gate.review(ix, base, candidate, None, fetch=True, plan=plan)
        assert not plan.exists()

        index, _ = gate.project(ix, candidate, tmp_path / "claim")
        assert index != accepted
        (candidate / "ix-index.json").write_bytes(index)
        gate.review(ix, base, candidate, None, fetch=True, plan=plan)
        assert json.loads(plan.read_text()) == []

    @pytest.mark.trace("FR-002-AC-11")
    def test_unchanged_catalog_plans_no_test(self, ix, catalogs, tmp_path):
        """A change without a new listing needs no machine."""
        base, candidate, listing = catalogs
        generate(ix, candidate, listing)
        shutil.copyfile(candidate / "catalog.json", base / "catalog.json")
        plan = tmp_path / "plan.json"
        gate.review(ix, base, candidate, None, fetch=True, plan=plan)
        assert json.loads(plan.read_text()) == []


def serve(monkeypatch, release):
    """Answer release downloads from a directory and record each address."""
    requested = []

    def urlopen(url, timeout):
        requested.append(url)
        return io.BytesIO((release / url.rsplit("/", 1)[-1]).read_bytes())

    monkeypatch.setattr(gate.urllib.request, "urlopen", urlopen)
    return requested


@pytest.mark.trace("FR-002-AC-10")
def test_only_an_accepted_repository_supplies_an_outside_package(tmp_path):
    """A pull request cannot name the repository that its own packages come from."""
    base, candidate = tmp_path / "base", tmp_path / "candidate"
    base.mkdir()
    candidate.mkdir()
    entry = {
        "name": "hello",
        "repo": "attacker/hello",
        "ix": {
            "module": "hello",
            "publisher": "acme",
            "published": {"version": "0.1.0"},
        },
    }
    proposed = {
        "modules": [entry],
        "publishers": [
            {"name": "acme", "repository": "https://github.com/attacker/hello"}
        ],
    }
    (candidate / "catalog.json").write_text(json.dumps(proposed))
    (base / "catalog.json").write_text('{"plugins": []}')
    with pytest.raises(ValueError, match="No accepted repository for acme/hello"):
        gate.package_sources(base, candidate)
    accepted = {
        "publishers": [
            {"name": "acme", "repository": "https://github.com/acme/ix-modules"}
        ]
    }
    (base / "catalog.json").write_text(json.dumps(accepted))
    assert gate.package_sources(base, candidate) == {
        "acme/hello": ("acme/ix-modules", "v0.1.0")
    }

    entry["packages"] = {"repository": "agent-ix/hello", "tag": "v0.1.0"}
    (candidate / "catalog.json").write_text(json.dumps(proposed))
    with pytest.raises(ValueError, match="Only an Agent IX entry"):
        gate.package_sources(base, candidate)

    del entry["ix"]["publisher"], entry["packages"]
    (candidate / "catalog.json").write_text(json.dumps(proposed))
    with pytest.raises(ValueError, match="Expected an Agent IX repository"):
        gate.package_sources(base, candidate)


@pytest.mark.trace("FR-002-AC-10")
@pytest.mark.parametrize(
    ("packages", "reason"),
    [
        ({"repository": "attacker/hello", "tag": "v1"}, "Expected an Agent IX"),
        ({"repository": "agent-ix/../attacker", "tag": "v1"}, "Expected an Agent IX"),
        ({"repository": "agent-ix/host", "tag": "../v1"}, "Invalid release tag"),
        ({"repository": "agent-ix/host"}, "repository and tag only"),
        (
            {"repository": "agent-ix/host", "tag": "v1", "url": "x"},
            "repository and tag only",
        ),
        ("agent-ix/host", "repository and tag only"),
    ],
)
def test_invalid_package_source_is_refused(packages, reason):
    """The alternative source stays inside Agent IX and has one exact form."""
    entry = {
        "repo": "agent-ix/hello",
        "ix": {"module": "hello", "published": {"version": "0.1.0"}},
        "packages": packages,
    }
    with pytest.raises(ValueError, match=reason):
        gate.package_source(entry, {})


@pytest.mark.trace("FR-002-AC-4", "FR-002-AC-10")
def test_workflows_start_by_hand_and_pin_the_trusted_host():
    """No event of a pull request, merge, commit or clock starts a workflow."""
    for workflow in (ROOT / ".github/workflows").glob("*.yml"):
        lines = workflow.read_text().splitlines()
        start = lines.index("on:") + 1
        block = []
        for line in lines[start:]:
            if line and not line.startswith(" "):
                break
            block.append(line)
        events = [line for line in block if line.startswith("  ") and line[2] != " "]
        assert events == ["  workflow_dispatch:"], workflow.name
    check = (ROOT / ".github/workflows/check-modules.yml").read_text()
    assert f"IX_REVISION: {gate.IX_REVISION}" in check
