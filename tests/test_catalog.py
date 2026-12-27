import contextlib
import copy
import importlib.util
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

try:
    import pytest
except ModuleNotFoundError:
    # `make test` runs these tests with the standard library only.
    pytest = SimpleNamespace(
        mark=SimpleNamespace(trace=lambda *criteria: lambda test: test)
    )

SPEC = importlib.util.spec_from_file_location(
    "catalog", Path(__file__).parents[1] / "scripts/catalog.py"
)
catalog = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(catalog)


class CatalogTests(unittest.TestCase):
    def setUp(self):
        self.data = catalog.load_inventory()

    def rejected_inventory(self, mutate):
        data = copy.deepcopy(self.data)
        mutate(data)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "catalog.json").write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                catalog.load_inventory(root)

    def test_exact_pin_of_an_unlisted_version_is_rejected(self):
        def release(data, module):
            return catalog.listings(data)[f"agent-ix/{module}"]["ix"]["published"]

        # A new Flow, Quire or Quoin needs a new starter set in the same change.
        for module in ("flow", "quire", "quoin"):
            with self.subTest(module=module):
                self.rejected_inventory(
                    lambda d, name=module: release(d, name).update(version="99.0.0")
                )
        self.rejected_inventory(
            lambda d: release(d, "starter")["release"]["dependencies"].append(
                {"module": "agent-ix/absent", "version": "=1.0.0"}
            )
        )
        # A range or a pin in another source is not a pin in this catalog.
        data = copy.deepcopy(self.data)
        release(data, "starter")["release"]["dependencies"] += [
            {"module": "agent-ix/absent", "version": ">=1.0.0"},
            {"module": "acme/tool", "version": "=1.0.0", "source": "acme"},
        ]
        catalog.check_exact_pins(data)

    def test_private_entry_is_rejected(self):
        self.rejected_inventory(lambda d: d["plugins"][0].update(visibility="private"))

    def test_duplicate_identity_is_rejected(self):
        self.rejected_inventory(lambda d: d["plugins"].append(d["plugins"][0]))

    def test_moving_source_is_rejected(self):
        self.rejected_inventory(lambda d: d["plugins"][0].update(sha="main"))

    def test_duplicate_codex_skill_is_rejected(self):
        self.rejected_inventory(
            lambda d: d["plugins"][0].update(codex_skills=["doctor", "doctor"])
        )

    def test_empty_skills_with_codex_enabled_is_rejected(self):
        self.rejected_inventory(lambda d: d["plugins"][0].update(skills=[]))

    def test_codex_skills_with_codex_disabled_is_rejected(self):
        self.rejected_inventory(
            lambda d: d["plugins"][0].update(codex=False, codex_skills=["doctor"])
        )

    def test_non_boolean_codex_is_rejected(self):
        self.rejected_inventory(lambda d: d["plugins"][0].update(codex="no"))

    def test_package_with_skills_but_empty_declaration_is_rejected(self):
        plugin = {"name": "p", "version": "1", "skills": [], "codex": False}
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / ".claude-plugin").mkdir()
            (root / ".claude-plugin/plugin.json").write_text(
                json.dumps({"name": "p", "version": "1"})
            )
            (root / "skills/x").mkdir(parents=True)
            (root / "skills/x/SKILL.md").write_text("---\nname: x\n---\n")
            with self.assertRaises(ValueError):
                catalog.validate_package(plugin, root)

    def test_skill_less_claude_only_plugin_is_accepted(self):
        data = copy.deepcopy(self.data)
        plugin = {**data["plugins"][0], "name": "panel-mod", "skills": []}
        plugin["codex"] = False
        # Two entries cannot name one module.
        plugin.pop("ix")
        data["plugins"].append(plugin)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "catalog.json").write_text(json.dumps(data))
            loaded = catalog.load_inventory(root)
        generated = catalog.catalogs(loaded)
        claude, codex = (generated[name] for name in catalog.HOST_FILES)
        self.assertIn("panel-mod", [p["name"] for p in claude["plugins"]])
        self.assertNotIn("panel-mod", [p["name"] for p in codex["plugins"]])

    def test_duplicate_skill_is_rejected_even_when_codex_disabled(self):
        self.rejected_inventory(
            lambda d: d["plugins"][0].update(skills=["a", "a"], codex=False)
        )

    def test_wrong_marketplace_identity_is_rejected(self):
        self.rejected_inventory(lambda d: d.update(name="agent-ix-private"))

    def test_stale_generated_catalog_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            catalog.generate(self.data, root)
            path = root / catalog.HOST_FILES[0]
            data = json.loads(path.read_text())
            data["plugins"].pop()
            path.write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                catalog.generate(self.data, root, check=True)

    def test_hosts_expose_same_pins_with_native_source_formats(self):
        generated = catalog.catalogs(self.data)
        claude, codex = (generated[name] for name in catalog.HOST_FILES)
        self.assertEqual(claude["name"], codex["name"])
        claude_plugins = {plugin["name"]: plugin for plugin in claude["plugins"]}
        codex_plugins = {plugin["name"]: plugin for plugin in codex["plugins"]}
        claude_only = {
            p["name"] for p in self.data["plugins"] if p.get("codex") is False
        }
        self.assertEqual(set(claude_plugins) - claude_only, set(codex_plugins))
        for name, right in codex_plugins.items():
            left = claude_plugins[name]
            self.assertEqual(left["source"]["sha"], right["source"]["sha"])
            self.assertEqual(
                right["source"]["url"],
                f"https://github.com/{left['source']['repo']}.git",
            )
            self.assertEqual(left["source"]["source"], "github")
            self.assertEqual(right["source"]["source"], "url")
            self.assertEqual(right["policy"]["installation"], "AVAILABLE")


class PublisherRecordTests(unittest.TestCase):
    """The publisher list and its records agree."""

    COMMIT = "a" * 40
    LISTED = [{"name": "acme", "repository": "https://github.com/acme/ix-modules"}]
    RECORD = f"""# acme

| Field | Value |
|---|---|
| GitHub account | acme |
| Account ID | 1234567 |
| Repository | https://github.com/acme/ix-modules |
| Claim | https://github.com/agent-ix/agent-plugins/pull/7 |
| Proof | https://github.com/acme/ix-modules/blob/{COMMIT}/ix-publisher.txt |
| Accepted | 2027-01-15 by octocat |
| State | active |
"""

    def records(self, listed, files):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "publishers").mkdir()
            (root / "publishers/README.md").write_text("# Publisher records")
            for name, text in files.items():
                (root / f"publishers/{name}.md").write_text(text)
            return catalog.publisher_records({"publishers": listed}, root)

    @pytest.mark.trace("FR-001-AC-1", "FR-001-AC-7")
    def test_complete_record_is_accepted(self):
        records = self.records(self.LISTED, {"acme": self.RECORD})
        self.assertEqual(records["acme"]["Account ID"], "1234567")
        self.assertEqual(self.records([], {}), {})

    @pytest.mark.trace("FR-001-AC-1", "FR-001-AC-7")
    def test_list_and_records_must_match(self):
        with self.assertRaisesRegex(ValueError, "differ: \\['acme'\\]"):
            self.records(self.LISTED, {})
        with self.assertRaisesRegex(ValueError, "differ: \\['acme'\\]"):
            self.records([], {"acme": self.RECORD})
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            self.records(self.LISTED * 2, {"acme": self.RECORD})
        moved = [{"name": "acme", "repository": "https://github.com/acme/other"}]
        with self.assertRaisesRegex(ValueError, "differs from its record"):
            self.records(moved, {"acme": self.RECORD})

    @pytest.mark.trace("FR-001-AC-7")
    def test_incomplete_or_foreign_record_is_refused(self):
        for old, new, reason in [
            ("| Account ID | 1234567 |\n", "", "template"),
            ("# acme", "# other", "template"),
            ("1234567", "acme", "Account ID"),
            ("github.com/acme/ix-modules |", "github.com/other/x |", "Repository"),
            ("pull/7", "issues/7", "Claim"),
            (self.COMMIT, "main", "Proof"),
            ("active", "gone", "State"),
            # A reader must not see another value than the check uses.
            ("| active |", "| Active |", "State"),
            ("| Account ID |", "| Account ID | 7654321 |\n| Account ID |", "template"),
            ("| State |", "|State|left|\n| State |", "template"),
            ("| State | active |", "| State |  |", "template"),
            ("| Field | Value |", "| Field | Text |", "template"),
        ]:
            with (
                self.subTest(reason=reason, new=new),
                self.assertRaisesRegex(ValueError, reason),
            ):
                self.records(self.LISTED, {"acme": self.RECORD.replace(old, new)})

    def claimed(self, answers, owner=1234567):
        """Check the claim against a repository with one answer for each revision."""
        record = self.records(self.LISTED, {"acme": self.RECORD})["acme"]
        base = "https://raw.githubusercontent.com/acme/ix-modules"
        requested = []

        def urlopen(url, timeout):
            requested.append(url)
            return io.BytesIO(answers[url].encode())

        answers = {
            f"{base}/{revision}/ix-publisher.txt": content
            for revision, content in answers.items()
        }
        with (
            mock.patch.object(
                catalog, "public_repository", return_value={"owner": {"id": owner}}
            ) as repository,
            mock.patch.object(catalog.urllib.request, "urlopen", urlopen),
        ):
            catalog.verify_claim("acme", record)
        repository.assert_called_once_with("acme/ix-modules")
        self.assertEqual(requested, list(answers))

    PROOF = "publisher: acme\nclaim: https://github.com/agent-ix/agent-plugins/pull/7\n"

    @pytest.mark.trace("FR-001-AC-2", "FR-001-AC-8")
    def test_claim_needs_the_recorded_account(self):
        proofs = {self.COMMIT: self.PROOF, "HEAD": self.PROOF}
        self.claimed(proofs)
        with self.assertRaisesRegex(ValueError, "another account"):
            self.claimed(proofs, owner=7654321)

    @pytest.mark.trace("FR-001-AC-2", "FR-001-AC-8")
    def test_claim_needs_the_proof_at_the_commit_and_on_the_default_branch(self):
        for wrong in (
            self.PROOF.replace("acme", "other"),
            self.PROOF.replace("pull/7", "pull/8"),
            self.PROOF + "publisher: other\n",
        ):
            for revision in (self.COMMIT, "HEAD"):
                with (
                    self.subTest(revision=revision, wrong=wrong),
                    self.assertRaisesRegex(ValueError, "does not name"),
                ):
                    self.claimed(
                        {self.COMMIT: self.PROOF, "HEAD": self.PROOF, revision: wrong}
                    )

    @pytest.mark.trace("FR-001-AC-8")
    def test_remote_check_verifies_active_records_and_names_the_others(self):
        """The command itself reads each active claim and is not silent on others."""
        for state, verified in (("active", ["acme"]), ("left", [])):
            output = io.StringIO()
            with (
                self.subTest(state=state),
                mock.patch.object(sys, "argv", ["catalog.py", "--check", "--remote"]),
                mock.patch.object(
                    catalog,
                    "publisher_records",
                    return_value={"acme": {"State": state}},
                ),
                mock.patch.object(catalog, "verify_claim") as verify,
                mock.patch.object(catalog, "verify_remote"),
                contextlib.redirect_stdout(output),
            ):
                catalog.main()
            self.assertEqual([call.args[0] for call in verify.call_args_list], verified)
            self.assertEqual("not checked: acme" in output.getvalue(), not verified)


if __name__ == "__main__":
    unittest.main()


class ChangeTests(unittest.TestCase):
    """A proposed catalog is compared with a real checkout of main."""

    ACME = PublisherRecordTests.LISTED[0]
    RECORD = PublisherRecordTests.RECORD
    ONE, TWO = "sha256:" + "1" * 64, "sha256:" + "2" * 64

    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.main = Path(directory.name) / "main"
        self.candidate = Path(directory.name) / "candidate"
        self.main.mkdir()
        self.git("init", "--quiet")
        (self.main / "publishers").mkdir()
        (self.main / "README.md").write_text("main")
        self.data = {"name": "agent-ix", "plugins": [], "modules": []}
        self.data |= {"publishers": [], "withdrawals": []}
        self.verified = []
        patch = mock.patch.object(
            catalog, "verify_claim", lambda name, record: self.verified.append(name)
        )
        patch.start()
        self.addCleanup(patch.stop)

    def git(self, *args):
        identity = ("-c", "user.name=t", "-c", "user.email=t@example.test")
        catalog.subprocess.run(
            ["git", "-C", str(self.main), *identity, *args],
            check=True,
            capture_output=True,
        )

    def merge(self, data=None, record=None):
        """Commit to main, then start the next candidate from that commit."""
        self.data = copy.deepcopy(data or self.data)
        (self.main / "catalog.json").write_text(json.dumps(self.data))
        if record:
            (self.main / "publishers/acme.md").write_text(record)
        self.git("add", "--all")
        self.git("commit", "--quiet", "--allow-empty", "--message", "main")
        shutil.rmtree(self.candidate, ignore_errors=True)
        ignore = shutil.ignore_patterns(".git")
        shutil.copytree(self.main, self.candidate, ignore=ignore)

    def entry(self, digest=ONE, version="0.1.0", publisher="acme", module="hello"):
        listing = {"module": module, "publisher": publisher}
        if publisher == "agent-ix":
            del listing["publisher"]
        artifacts = [{"platform": "linux/x86_64", "digest": digest}]
        listing["published"] = {
            "version": version,
            "release": {"artifacts": artifacts},
            "review": {"reviewer": "octocat", "date": "2027-01-15"},
        }
        return {"name": module, "ix": listing}

    def withdrawal(self, **fields):
        item = {"module": "acme/hello", "version": "0.1.0", "digests": [self.ONE]}
        return item | {"status": "advisory", "reason": "r", "revision": 1} | fields

    def check(self, reason=None, record=None, **lists):
        """Propose lists or a record. Expect success, or one reason to refuse."""
        (self.candidate / "catalog.json").write_text(json.dumps(self.data | lists))
        if record:
            (self.candidate / "publishers/acme.md").write_text(record)
        self.verified.clear()
        with contextlib.redirect_stdout(io.StringIO()):
            if reason is None:
                return catalog.review_change(self.candidate, self.main)
            with self.assertRaisesRegex(ValueError, reason):
                catalog.review_change(self.candidate, self.main)

    @pytest.mark.trace("FR-001-AC-9")
    def test_claim_changes_only_its_record_and_list(self):
        self.merge()
        self.check(publishers=[self.ACME], record=self.RECORD)
        self.assertEqual(self.verified, ["acme"])
        self.check(
            "another list: modules",
            publishers=[self.ACME],
            modules=[{"name": "x"}],
        )
        (self.candidate / "scripts").mkdir()
        (self.candidate / "scripts/catalog.py").write_text("pass")
        self.check("another file.*scripts/catalog.py", publishers=[self.ACME])

    @pytest.mark.trace("FR-001-AC-9")
    def test_recorded_publisher_keeps_its_name_and_account(self):
        self.merge({**self.data, "publishers": [self.ACME]}, self.RECORD)
        self.check("another account", record=self.RECORD.replace("1234567", "7654321"))
        moved = self.RECORD.replace("ix-modules", "tools")
        address = {**self.ACME, "repository": "https://github.com/acme/tools"}
        self.check("its own claim", publishers=[address], record=moved)
        self.check(publishers=[address], record=moved.replace("/pull/7 ", "/pull/9 "))
        self.assertEqual(self.verified, ["acme"])
        left = self.RECORD.replace("| active |", "| left |")
        self.check("state of a publisher alone", record=left.replace("/7 ", "/9 "))
        self.check(record=left)
        (self.candidate / "publishers/acme.md").unlink()
        self.check("record removed", publishers=[])

        self.merge(record=left)
        self.check("Publisher left", record=left.replace("/pull/7 ", "/pull/9 "))

    @pytest.mark.trace("FR-002-AC-12")
    def test_outside_release_changes_only_its_entry(self):
        other = self.entry(module="other", publisher="agent-ix")
        self.merge(
            {**self.data, "publishers": [self.ACME], "modules": [other]}, self.RECORD
        )
        (self.candidate / "ix-index.json").write_text("{}")
        self.check(modules=[other, self.entry()])
        self.assertEqual(self.verified, ["acme"])

        self.check("one outside module", modules=[self.entry()])
        extra = {"name": "bundle"}
        self.check("another entry", modules=[other, extra, self.entry()])
        unreviewed = self.entry()
        del unreviewed["ix"]["published"]["review"]
        self.check("No review record", modules=[other, unreviewed])
        self.check("No active publisher", modules=[other, self.entry(publisher="zeta")])
        (self.candidate / "README.md").write_text("changed")
        self.check("another file.*README.md", modules=[other, self.entry()])

        self.merge({**self.data, "modules": [other, self.entry()]})
        unlisted = self.entry()
        del unlisted["ix"]["published"]
        for modules in ([other], [other, unlisted]):
            self.check("keeps its release", modules=modules)
        # An Agent IX entry has no other owner, so its removal is no listing change.
        self.check(modules=[self.entry()])

        self.merge(
            {**self.data, "modules": [other]},
            self.RECORD.replace("| active |", "| left |"),
        )
        self.check("No active publisher", modules=[other, self.entry()])

    @pytest.mark.trace("FR-002-AC-12")
    def test_outside_release_needs_the_present_owner(self):
        self.merge({**self.data, "publishers": [self.ACME]}, self.RECORD)
        with mock.patch.object(
            catalog, "verify_claim", side_effect=ValueError("another account")
        ):
            self.check("another account", modules=[self.entry()])

    @pytest.mark.trace("FR-002-AC-13")
    def test_listed_digest_and_withdrawal_bind_every_release(self):
        for publisher in ("acme", "agent-ix"):
            with self.subTest(publisher=publisher):
                old = self.entry(publisher=publisher)
                new = self.entry(self.TWO, "0.2.0", publisher)
                self.merge(
                    {**self.data, "publishers": [self.ACME], "modules": [old]},
                    self.RECORD,
                )
                # Main no longer lists 0.1.0, so only its history has the digest.
                self.merge({**self.data, "modules": [new], "withdrawals": []})
                self.check(modules=[old])
                self.check(
                    "Replaced a listed digest",
                    modules=[self.entry(self.TWO, "0.1.0", publisher)],
                )
                module = f"{publisher}/hello"
                for status in ("advisory", "blocked"):
                    self.merge(
                        {
                            **self.data,
                            "withdrawals": [
                                self.withdrawal(module=module, status=status)
                            ],
                        }
                    )
                    self.check("Version is withdrawn", modules=[old])

    @pytest.mark.trace("FR-002-AC-13")
    def test_shallow_main_is_refused(self):
        self.merge()
        self.merge()
        shallow = self.main.with_name("shallow")
        catalog.subprocess.run(
            ["git", "clone", "--quiet", "--depth=1", self.main.as_uri(), str(shallow)],
            check=True,
            capture_output=True,
        )
        self.main = shallow
        self.check("complete history")

    @pytest.mark.trace("FR-003-AC-6")
    def test_withdrawal_names_every_listed_digest_and_raises_its_revision(self):
        self.merge(
            {**self.data, "publishers": [self.ACME], "modules": [self.entry()]},
            self.RECORD,
        )
        self.merge({**self.data, "modules": [self.entry(self.TWO, "0.2.0")]})
        self.check(withdrawals=[self.withdrawal(replacement="0.2.0")])
        for reason, fields in [
            ("every listed digest", {"digests": [self.TWO]}),
            ("every listed digest", {"digests": [self.ONE, self.TWO]}),
            ("every listed digest", {"version": "9.0.0"}),
            ("first revision", {"revision": 2}),
            ("not another listing", {"replacement": "9.0.0"}),
            ("not another listing", {"replacement": "0.1.0"}),
        ]:
            with self.subTest(fields=fields):
                self.check(reason, withdrawals=[self.withdrawal(**fields)])

        extra = self.entry(module="other", publisher="agent-ix")
        self.check(
            "another list: modules",
            withdrawals=[self.withdrawal()],
            modules=[*self.data["modules"], extra],
        )
        (self.candidate / "evil.py").write_text("pass")
        self.check("another file.*evil.py", withdrawals=[self.withdrawal()])

        self.merge({**self.data, "withdrawals": [self.withdrawal()]})
        self.check("Withdrawal removed", withdrawals=[])
        self.check("Raise the revision", withdrawals=[self.withdrawal(status="lifted")])
        self.check(withdrawals=[self.withdrawal(status="lifted", revision=2)])
