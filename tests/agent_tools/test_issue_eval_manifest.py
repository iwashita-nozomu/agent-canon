"""Tests for issue-derived eval manifest coverage."""

# @dependency-start
# contract test
# responsibility Tests issue-derived eval manifest coverage for AgentCanon closeout issues.
# upstream implementation ../../eval/definitions/issue_eval_manifest.toml registers issue-derived eval rows.
# upstream design ../../documents/codex/prompt-skill-evaluation-checklist.md defines eval closeout expectations.
# downstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation_check.rs validates eval accumulation surfaces.
# @dependency-end

from __future__ import annotations

import unittest
from pathlib import Path
from typing import cast

try:
    import tomllib
except ModuleNotFoundError:  # pragma: no cover
    import tomli as tomllib  # type: ignore[no-redef]

PROJECT_ROOT = Path(__file__).resolve().parents[2]
MANIFEST = PROJECT_ROOT / "eval" / "definitions" / "issue_eval_manifest.toml"
REQUIRED_CLOSEOUT_ISSUES = {
    83,
    97,
    98,
    99,
    100,
    101,
    102,
    103,
    104,
    106,
    114,
    115,
    117,
    118,
    119,
    120,
}
REQUIRED_REVIEW_EVALS = {
    1594: {
        "review-normal-control-and-applied-finding",
        "review-recheck-carries-id-and-admits-new-regression",
    },
    1608: {
        "ocr-delegation-candidate-coverage-and-location",
        "interrupted-host-review-stays-partial",
    },
}
REQUIRED_REVIEW_EVALS = {
    1594: {
        "review-normal-control-and-applied-finding",
        "review-recheck-carries-id-and-admits-new-regression",
    },
    1608: {
        "ocr-delegation-candidate-coverage-and-location",
        "interrupted-host-review-stays-partial",
    },
}


class IssueEvalManifestTest(unittest.TestCase):
    """Validate the issue eval manifest used for closeout evidence."""

    def load_manifest(self) -> dict[str, object]:
        """Load the manifest TOML."""
        return tomllib.loads(MANIFEST.read_text(encoding="utf-8"))

    def test_closeout_issue_set_has_eval_coverage(self) -> None:
        """Every issue in the bulk closeout set has at least one eval row."""
        manifest = self.load_manifest()
        rows = manifest.get("eval")
        self.assertIsInstance(rows, list)
        eval_rows = cast(list[object], rows)
        covered = {
            row.get("source_issue")
            for row in eval_rows
            if isinstance(row, dict) and isinstance(row.get("source_issue"), int)
        }

        self.assertFalse(REQUIRED_CLOSEOUT_ISSUES - covered)

    def test_eval_ids_are_unique(self) -> None:
        """Eval IDs should remain stable unique lookup keys."""
        manifest = self.load_manifest()
        rows = manifest.get("eval")
        self.assertIsInstance(rows, list)
        eval_rows = cast(list[object], rows)
        ids = [row.get("id") for row in eval_rows if isinstance(row, dict)]

        self.assertEqual(len(ids), len(set(ids)))

    def test_review_issue_rows_link_their_fixtures(self) -> None:
        """Review issue rows should retain the false-positive, recheck, and partial cases."""
        manifest = self.load_manifest()
        rows = manifest.get("eval")
        self.assertIsInstance(rows, list)
        eval_rows = cast(list[object], rows)
        for issue_number, required_ids in REQUIRED_REVIEW_EVALS.items():
            issue_rows = [
                row
                for row in eval_rows
                if isinstance(row, dict) and row.get("source_issue") == issue_number
            ]
            self.assertTrue(issue_rows, f"issue {issue_number} has no eval rows")
            observed_ids = {row.get("id") for row in issue_rows if isinstance(row, dict)}
            self.assertTrue(required_ids <= observed_ids)

        required_files = (
            "eval/fixtures/change-review/page-count-v1/proposal.patch",
            "eval/fixtures/change-review/page-count-v1/proposal.rs",
            "eval/fixtures/change-review/page-count-v1/caller.rs",
            "eval/fixtures/change-review/bounded-end-v1/README.md",
            "eval/fixtures/change-review/focused-recheck-v1/prior-finding.json",
            "eval/fixtures/change-review/focused-recheck-v1/candidate.patch",
            "eval/fixtures/change-review/focused-recheck-v1/checks.rs",
            "eval/fixtures/change-review/interrupted-host-v1/host-observation.json",
            "eval/fixtures/change-review/interrupted-host-v1/candidate.patch",
            "tests/agent_tools/test_review_case_fixtures.sh",
        )
        for relative_path in required_files:
            self.assertTrue((PROJECT_ROOT / relative_path).is_file(), relative_path)


if __name__ == "__main__":
    unittest.main()
