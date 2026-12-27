import copy
import importlib.util
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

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
        data["plugins"].append(
            {**data["plugins"][0], "name": "panel-mod", "skills": [], "codex": False}
        )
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
    """FR-001-AC-1, FR-001-AC-7: the publisher list and its records agree."""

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

    def test_complete_record_is_accepted(self):
        records = self.records(self.LISTED, {"acme": self.RECORD})
        self.assertEqual(records["acme"]["Account ID"], "1234567")
        self.assertEqual(self.records([], {}), {})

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

    def test_incomplete_or_foreign_record_is_refused(self):
        for old, new, reason in [
            ("| Account ID | 1234567 |\n", "", "template"),
            ("# acme", "# other", "template"),
            ("1234567", "acme", "Account ID"),
            ("github.com/acme/ix-modules |", "github.com/other/x |", "Repository"),
            ("pull/7", "issues/7", "Claim"),
            (self.COMMIT, "main", "Proof"),
            ("active", "gone", "State"),
        ]:
            with (
                self.subTest(reason=reason, new=new),
                self.assertRaisesRegex(ValueError, reason),
            ):
                self.records(self.LISTED, {"acme": self.RECORD.replace(old, new)})

    def test_claim_needs_the_account_and_the_exact_proof(self):
        """FR-001-AC-2, FR-001-AC-8: another account ID, publisher or pull request is refused."""
        record = self.records(self.LISTED, {"acme": self.RECORD})["acme"]
        proof = f"publisher: acme\nclaim: {record['Claim']}\n"
        for owner, content, reason in [
            (1234567, proof, None),
            (7654321, proof, "another account"),
            (1234567, proof.replace("acme", "other"), "does not name"),
            (1234567, proof.replace("pull/7", "pull/8"), "does not name"),
        ]:
            with (
                self.subTest(owner=owner, content=content),
                mock.patch.object(
                    catalog,
                    "public_repository",
                    return_value={"owner": {"id": owner}},
                ),
                mock.patch.object(
                    catalog.urllib.request,
                    "urlopen",
                    side_effect=lambda *_, **__: io.BytesIO(content.encode()),
                ),
            ):
                if reason is None:
                    catalog.verify_claim("acme", record)
                    continue
                with self.assertRaisesRegex(ValueError, reason):
                    catalog.verify_claim("acme", record)


if __name__ == "__main__":
    unittest.main()
