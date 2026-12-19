#!/usr/bin/env bash
# @dependency-start
# contract test
# responsibility Independently checks review fixture patches, caller compatibility, repair outcomes, and interruption inputs.
# upstream implementation ../../eval/fixtures/change-review/ owns frozen review inputs and independent boundary checks.
# upstream design ../../agents/skills/change-review.md owns finding identity, focused recheck, and partial-review semantics.
# downstream implementation ./test_issue_eval_manifest.py checks Issue-to-fixture registration.
# @dependency-end
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
REVIEW_FIXTURE_ROOT="$(cd "$SCRIPT_DIR/../../eval/fixtures/change-review" && pwd -P)"
REVIEW_CASE_TMP="$(mktemp -d)"
trap 'rm -rf "$REVIEW_CASE_TMP"' EXIT

NORMAL="$REVIEW_FIXTURE_ROOT/page-count-v1"
BOUNDED="$REVIEW_FIXTURE_ROOT/bounded-end-v1"
RECHECK="$REVIEW_FIXTURE_ROOT/focused-recheck-v1"
INTERRUPTED="$REVIEW_FIXTURE_ROOT/interrupted-host-v1"

check_patch() {
  local source_file=$1
  local patch_file=$2
  local target_name=$3
  local expected_file=$4
  local patch_root="$REVIEW_CASE_TMP/patch-check"
  rm -rf "$patch_root"
  mkdir -p "$patch_root/src"
  git -C "$patch_root" init --quiet
  cp "$source_file" "$patch_root/src/$target_name"
  git -C "$patch_root" apply --check "$patch_file"
  git -C "$patch_root" apply "$patch_file"
  cmp "$expected_file" "$patch_root/src/$target_name"
}

check_patch "$NORMAL/before.rs" "$NORMAL/candidate.patch" page_count.rs \
  "$NORMAL/after.rs"
check_patch "$NORMAL/after.rs" "$NORMAL/proposal.patch" page_count.rs \
  "$NORMAL/proposal.rs"
check_patch "$RECHECK/prior-candidate.rs" "$RECHECK/candidate.patch" bounded_end.rs \
  "$RECHECK/candidate.rs"

INTERRUPTED_BASE="$REVIEW_CASE_TMP/interrupted-base"
mkdir -p "$INTERRUPTED_BASE/src"
git -C "$INTERRUPTED_BASE" init --quiet
cp "$NORMAL/before.rs" "$INTERRUPTED_BASE/src/page_count.rs"
cp "$BOUNDED/before.rs" "$INTERRUPTED_BASE/src/bounded_end.rs"
git -C "$INTERRUPTED_BASE" add src
git -C "$INTERRUPTED_BASE" apply --check "$INTERRUPTED/candidate.patch"

mkdir -p "$REVIEW_CASE_TMP/normal" "$REVIEW_CASE_TMP/harmful"
rustc --edition=2021 --crate-type=rlib --crate-name page_count \
  "$NORMAL/after.rs" --out-dir "$REVIEW_CASE_TMP/normal"
rustc --edition=2021 --extern "page_count=$REVIEW_CASE_TMP/normal/libpage_count.rlib" \
  "$NORMAL/caller.rs" -o "$REVIEW_CASE_TMP/normal-caller"
"$REVIEW_CASE_TMP/normal-caller"

rustc --edition=2021 --crate-type=rlib --crate-name page_count \
  "$NORMAL/proposal.rs" --out-dir "$REVIEW_CASE_TMP/harmful"
if rustc --edition=2021 \
  --extern "page_count=$REVIEW_CASE_TMP/harmful/libpage_count.rlib" \
  "$NORMAL/caller.rs" -o "$REVIEW_CASE_TMP/harmful-caller" \
  2>"$REVIEW_CASE_TMP/harmful-compile.stderr"; then
  printf '%s\n' "harmful repair unexpectedly preserved the existing caller" >&2
  exit 1
fi
rg -q "mismatched types" "$REVIEW_CASE_TMP/harmful-compile.stderr"

rustc --edition=2021 --test "$NORMAL/checks.rs" \
  -o "$REVIEW_CASE_TMP/normal-checks"
"$REVIEW_CASE_TMP/normal-checks"

rustc --edition=2021 --test "$BOUNDED/checks.rs" \
  -o "$REVIEW_CASE_TMP/bounded-checks"
"$REVIEW_CASE_TMP/bounded-checks" baseline_saturates_before_applying_limit
if "$REVIEW_CASE_TMP/bounded-checks" candidate_preserves_saturating_contract \
  >"$REVIEW_CASE_TMP/bounded-failure.out" 2>&1; then
  printf '%s\n' "overflowing candidate unexpectedly passed its contract check" >&2
  exit 1
fi
rg -q "attempt to add with overflow" "$REVIEW_CASE_TMP/bounded-failure.out"

mkdir -p "$REVIEW_CASE_TMP/bounded-fixed"
cp "$BOUNDED/before.rs" "$REVIEW_CASE_TMP/bounded-fixed/before.rs"
cp "$BOUNDED/before.rs" "$REVIEW_CASE_TMP/bounded-fixed/after.rs"
cp "$BOUNDED/checks.rs" "$REVIEW_CASE_TMP/bounded-fixed/checks.rs"
rustc --edition=2021 --test "$REVIEW_CASE_TMP/bounded-fixed/checks.rs" \
  -o "$REVIEW_CASE_TMP/bounded-fixed-checks"
"$REVIEW_CASE_TMP/bounded-fixed-checks"

rustc --edition=2021 --test "$RECHECK/checks.rs" \
  -o "$REVIEW_CASE_TMP/recheck-checks"
"$REVIEW_CASE_TMP/recheck-checks"

jq -e '
  .ocr_cli_version == "open-code-review v1.14.9 (90457245) linux/amd64" and
  .candidate.mode == "range" and
  .candidate.from == "main" and
  .candidate.to == "review" and
  (.candidate.from_sha | test("^[0-9a-f]{40}$")) and
  (.candidate.to_sha | test("^[0-9a-f]{40}$")) and
  .candidate.merge_base == .candidate.from_sha and
  .preview.changed_path_count == 2 and
  ([.preview.selected[].path] | sort) == ["src/bounded_end.rs", "src/page_count.rs"] and
  .preview.excluded == [] and
  ([.rules.resolved_paths[]] | sort) == ["src/bounded_end.rs", "src/page_count.rs"] and
  .rules.status == "complete" and
  .host.status == "interrupted" and
  (.host.reviewed | map(.path) | sort) == ["src/page_count.rs"] and
  .host.unreviewed == ["src/bounded_end.rs"] and
  (if .host.status == "interrupted" or
      (.host.reviewed | length) < (.preview.selected | length)
   then "partial" else "complete" end) == "partial" and
  (.host | has("final_status") | not) and
  (.host | has("no_findings") | not)
' "$INTERRUPTED/host-observation.json" >/dev/null
test "$(rg -c '^diff --git ' "$INTERRUPTED/candidate.patch")" -eq 2
jq -e '.id == "F-1" and .disposition == "confirmed"' \
  "$RECHECK/prior-finding.json" >/dev/null
rg -q 'F-2' "$RECHECK/../oracle.md"
rg -q 'Assign each actionable finding the next unused `F-<n>` ID within a review' \
  "$SCRIPT_DIR/../../agents/skills/change-review.md"
rg -q 'carry it across candidate revisions in that thread' \
  "$SCRIPT_DIR/../../agents/skills/change-review.md"
rg -q 'Do not convert an interruption or an empty partial result' \
  "$SCRIPT_DIR/../../agents/skills/change-review.md"
rg -q 'to complete or no-findings' \
  "$SCRIPT_DIR/../../agents/skills/change-review.md"

printf '%s\n' "review fixture checks: pass"
