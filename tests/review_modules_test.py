"""Local release review with real archives from the pinned Rust ix."""

import copy
import importlib.util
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
