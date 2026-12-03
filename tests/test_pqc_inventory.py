import importlib.util
import json
import os
import tempfile
import unittest
from pathlib import Path

MODULE_PATH = Path(__file__).parents[1] / "tools" / "pqc_inventory.py"
SPEC = importlib.util.spec_from_file_location("pqc_inventory", MODULE_PATH)
scanner = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(scanner)


class InventoryTests(unittest.TestCase):
    def test_classification(self):
        self.assertEqual(scanner.classify("ml-kem")[0], "post-quantum")
        self.assertEqual(scanner.classify("pqcrypto-ml-kem")[0], "post-quantum")
        self.assertEqual(scanner.classify("rsa")[0], "classical-public-key")
        self.assertIsNone(scanner.classify("serde"))

    def test_lockfile_inventory_deduplicates_exact_entries(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "Cargo.lock").write_text(
                'version = 3\n\n[[package]]\nname = "ml-kem"\nversion = "0.3.4"\n'
                '\n[[package]]\nname = "rsa"\nversion = "0.9.8"\n'
                '\n[[package]]\nname = "ml-kem"\nversion = "0.3.4"\n',
                encoding="utf-8",
            )
            findings, source = scanner.load_packages(root)
            self.assertEqual(source, "Cargo.lock")
            self.assertEqual(len(findings), 2)
            self.assertEqual({item["package"] for item in findings}, {"ml-kem", "rsa"})

    def test_manifest_fallback_is_labeled_unresolved(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "Cargo.toml").write_text(
                '[dependencies]\nml-kem = "0.3"\nrsa = { version = "0.9" }\n',
                encoding="utf-8",
            )
            findings, source = scanner.load_packages(root)
            self.assertIn("unresolved", source)
            self.assertEqual(len(findings), 2)

    def test_workspace_member_manifest_is_scanned(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "Cargo.toml").write_text(
                '[workspace]\\nmembers = ["crates/*"]\\n',
                encoding="utf-8",
            )
            member = root / "crates" / "core"
            member.mkdir(parents=True)
            (member / "Cargo.toml").write_text(
                '[dependencies]\\nml-kem = { version = "0.3", optional = true }\\n',
                encoding="utf-8",
            )
            findings, source = scanner.load_packages(root)
            self.assertIn("workspace manifests", source)
            self.assertEqual([item["package"] for item in findings], ["ml-kem"])

    def test_malformed_lockfile_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "Cargo.lock").write_text("[[package]\n", encoding="utf-8")
            with self.assertRaises(Exception):
                scanner.load_packages(root)

    def test_markdown_contains_limitations(self):
        summary = scanner.render_markdown(
            [{"category": "post-quantum", "package": "ml-kem", "version": "0.3.4", "algorithm_family": "ML-KEM"}],
            "Cargo.lock",
            ".",
        )
        self.assertIn("not a cryptographic audit", summary)
        self.assertIn("ml-kem", summary)


if __name__ == "__main__":
    unittest.main()
