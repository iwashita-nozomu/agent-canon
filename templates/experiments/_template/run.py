# @dependency-start
# contract template
# responsibility Owns the project-owned experiment entrypoint, run/raw/summary layout, schemas, atomic publication, and aggregation.
# upstream design ../../../documents/design/experiment-topic-template.md defines the single run owner and artifact layout.
# upstream implementation cases.py owns case models and execution.
# downstream implementation visualization.py owns visualization status and renderer extension.
# @dependency-end

"""Project-owned experiment entrypoint and the complete topic-local artifact boundary."""

from __future__ import annotations

import hashlib
import json
import os
import re
import stat
import sys
import tempfile
from collections.abc import Mapping
from dataclasses import dataclass
from enum import Enum
from pathlib import Path
from typing import Literal

import yaml

if sys.version_info >= (3, 11):
    import tomllib
else:
    import tomli as tomllib

from cases import CaseResult, CaseSpec, execute_case, registry_failure, utc_now
from visualization import execute_visualization


def resolve_run_dir() -> Path:
    """Resolve the run directory selected by the project caller."""
    raw_run_dir = os.environ.get("EXPERIMENT_RUN_DIR", "")
    if not raw_run_dir:
        raise RuntimeError("EXPERIMENT_RUN_DIR is required")
    return Path(raw_run_dir).resolve()


def load_cases() -> tuple[CaseSpec, ...]:
    """Load and validate the topic-owned case registry."""
    from cases import CASES

    if not isinstance(CASES, tuple):
        raise ValueError("cases.py must expose CASES as a tuple")
    if not all(isinstance(case, CaseSpec) for case in CASES):
        raise ValueError("cases.py CASES must contain CaseSpec records")
    return CASES


def _case_state_counts(records: tuple[CaseResult, ...]) -> tuple[int, int, int]:
    """Count success, failed, and blocked case records."""
    return (
        sum(record.state == "success" for record in records),
        sum(record.state == "failed" for record in records),
        sum(record.state == "blocked" for record in records),
    )


def _derive_run_state(
    records: tuple[CaseResult, ...],
    completion: CompletionProvenance,
) -> tuple[RunState, str, str]:
    """Derive the run state and closure evidence from completion and case results."""
    if not completion.is_complete:
        return (
            RunState.INCOMPLETE,
            "expected_contract",
            "実行前に config.yaml と provenance.toml の completion が必要です",
        )
    if not records:
        return (
            RunState.BLOCKED,
            "expected_contract",
            "cases.py に少なくとも一つの case を宣言してください",
        )
    failed_records = [record for record in records if record.state == "failed"]
    if failed_records:
        return (
            RunState.FAILED,
            failed_records[0].failure_class,
            "failed case を修復して project command を再実行してください",
        )
    blocked_records = [record for record in records if record.state == "blocked"]
    if blocked_records:
        return (
            RunState.BLOCKED,
            blocked_records[0].failure_class,
            "blocked case の owner を解決して project command を再実行してください",
        )
    return (
        RunState.SUCCESS,
        "not_applicable",
        "summary、cases、manifest、artifact readback が完了しました",
    )


def run_experiment(run_dir: Path) -> RunSummary:
    """Run cases and atomically publish summary, provenance, and artifact records.

    Empty or non-success cases preserve failure evidence. A run succeeds only
    when completion, cases, and any requested visualization succeed.
    """
    run_dir.mkdir(parents=True, exist_ok=True)
    raw_dir = run_dir / "raw"
    summary_dir = run_dir / "summary"
    raw_dir.mkdir(exist_ok=True)
    summary_dir.mkdir(exist_ok=True)
    os.environ["EXPERIMENT_RAW_DIR"] = str(raw_dir.resolve())
    os.environ["EXPERIMENT_SUMMARY_DIR"] = str(summary_dir.resolve())
    started_at = utc_now()
    template_dir = Path(__file__).resolve().parent
    completion = load_completion_provenance(template_dir)
    write_provenance_snapshots(summary_dir, template_dir, completion)
    records_list: list[CaseResult] = []
    if completion.is_complete:
        try:
            cases = load_cases()
        except Exception as error:
            cases = ()
            records_list.append(registry_failure(error, started_at))
        for case in cases:
            records_list.append(execute_case(case, str(raw_dir.resolve())))
    records = tuple(records_list)
    write_case_records(summary_dir, records)
    success_count, failed_count, blocked_count = _case_state_counts(records)
    status, failure_class, close_condition = _derive_run_state(records, completion)
    failure_records = tuple(record for record in records if record.state != "success")
    failure_evidence = "not_applicable"
    if failure_records or not records:
        failure_evidence = f"{SUMMARY_ARTIFACT_PREFIX}{FAILURE_EVIDENCE_NAME}"
        write_failure_evidence(
            summary_dir,
            status=status,
            failure_class=failure_class,
            records=failure_records,
            close_condition=close_condition,
        )
    visualization_status = "not_requested"
    if completion.is_complete:
        try:
            visualization_status = execute_visualization(
                summary_dir, template_dir, atomic_write_json
            )
        except Exception as error:
            visualization_status = "blocked"
            if status is RunState.SUCCESS:
                status = RunState.FAILED
                failure_class = "infrastructure_environment"
                close_condition = "visualization runtime を用意して project command を再実行してください"
            failure_evidence = f"{SUMMARY_ARTIFACT_PREFIX}{FAILURE_EVIDENCE_NAME}"
            write_failure_evidence(
                summary_dir,
                status=status,
                failure_class=failure_class,
                records=failure_records,
                close_condition=close_condition,
                visualization_error=f"{type(error).__name__}: {error}",
            )
    else:
        visualization_status = "not_requested"
    finished_at = utc_now()
    preserved = [
        f"summary/{RESULT_SUMMARY_NAME}",
        f"summary/{RESULT_CASES_NAME}",
        f"summary/{RESULT_MANIFEST_NAME}",
        f"summary/{CONFIG_SNAPSHOT_NAME}",
        f"summary/{ENVIRONMENT_SNAPSHOT_NAME}",
        f"summary/{PROVENANCE_SNAPSHOT_NAME}",
    ]
    visualization_status_path = summary_dir / VISUALIZATION_STATUS_NAME
    if visualization_status_path.is_file():
        preserved.append(f"summary/{VISUALIZATION_STATUS_NAME}")
    if failure_evidence != "not_applicable":
        preserved.append(f"summary/{FAILURE_EVIDENCE_NAME}")
    summary = RunSummary(
        run_id=run_dir.name,
        status=status,
        started_at=started_at,
        finished_at=finished_at,
        exit_status=0 if status is RunState.SUCCESS else 1,
        case_count=len(records),
        success_count=success_count,
        failed_count=failed_count,
        blocked_count=blocked_count,
        failure_class=failure_class,
        failure_evidence=failure_evidence,
        preserved_artifacts=tuple(preserved),
        close_condition=close_condition,
        execution_evidence=(
            "complete provenance、non-empty cases、terminal state invariant、"
            "全 artifact digest の readback"
            if status is RunState.SUCCESS
            else "completion provenance または case execution の operational evidence が未完了"
        ),
        visualization_status=visualization_status,
        template_complete=completion.is_complete,
        completion_provenance=completion.to_dict(),
    )
    write_summary(summary_dir, summary)
    write_artifact_manifest(run_dir, summary)
    return summary


def main() -> int:
    """Run the caller-selected topic and return its operational exit status."""
    run_dir = resolve_run_dir()
    summary = run_experiment(run_dir)
    print(f"run_dir={run_dir}")
    print(f"status={summary.status.value}")
    print(f"summary={run_dir / 'summary' / RESULT_SUMMARY_NAME}")
    return summary.exit_status


class RunState(str, Enum):
    """実験 run が公開できる終端状態を定義します."""

    INCOMPLETE = "incomplete"
    SUCCESS = "success"
    FAILED = "failed"
    BLOCKED = "blocked"


CaseState = Literal["success", "failed", "blocked"]

RESULT_SUMMARY_NAME = "summary.json"
RESULT_CASES_NAME = "cases.jsonl"
RESULT_MANIFEST_NAME = "artifact-manifest.json"
SUMMARY_ARTIFACT_PREFIX = "summary/"
CONFIG_SNAPSHOT_NAME = "config_snapshot.json"
ENVIRONMENT_SNAPSHOT_NAME = "environment.json"
PROVENANCE_SNAPSHOT_NAME = "provenance_snapshot.toml"
FAILURE_EVIDENCE_NAME = "failure-evidence.json"
VISUALIZATION_STATUS_NAME = "visualization-status.json"

REQUIRED_CONFIG_FIELDS = (
    "cases",
    "metric",
    "runtime",
    "algorithm_contract",
    "observables",
    "provenance",
    "failure",
    "lifecycle",
)
REQUIRED_COMPLETION_FIELDS = (
    "experiment.topic",
    "experiment.owner",
    "experiment.question",
    "experiment.hypothesis",
    "experiment.plan_digest",
    "plan.baseline",
    "plan.candidate",
    "plan.variables",
    "plan.cases",
    "plan.observables",
    "plan.evidence_targets",
    "plan.metrics",
    "plan.comparison",
    "plan.calculation",
    "plan.expected_mechanism",
    "plan.protocol",
    "plan.stopping_rule",
    "plan.impossibility_conditions",
    "plan.input_conditions",
    "plan.environment_conditions",
    "plan.algorithm_contract.public_entrypoint",
    "plan.algorithm_contract.input_schema",
    "plan.algorithm_contract.state_transition",
    "plan.algorithm_contract.invariants",
    "plan.algorithm_contract.stopping_rule",
    "plan.algorithm_contract.failure_semantics",
    "source.repository",
    "source.branch",
    "source.commit",
    "source.dirty_state",
    "resource.admission_owner",
    "resource.request",
    "resource.selection_reason",
    "resource.gpu_visibility",
    "resource.parallelism_policy",
    "resource.environment_limit",
    "resource.allocation_evidence",
    "reproducibility.readback_command",
    "reproducibility.required_artifacts",
    "reproducibility.required_case_artifact",
    "reproducibility.environment_snapshot",
    "reproducibility.retention_owner",
    "reproducibility.cleanup_policy",
    "reproducibility.cleanup_command",
    "reproducibility.reconstructibility_readback",
)
PLACEHOLDER_RE = re.compile(r"<[^>\n]+>")
UNRESOLVED_MARKER_RE = re.compile(
    r"\b(?:IMPLEMENT HERE|TODO|TBD|FIXME|REPLACE ME)\b",
    re.IGNORECASE,
)


def unresolved_field_paths(value: object, prefix: str = "") -> tuple[str, ...]:
    """設定値を再帰走査し、未解決 marker の path を返します."""
    findings: list[str] = []
    if isinstance(value, Mapping):
        for key, child in value.items():
            child_prefix = f"{prefix}.{key}" if prefix else str(key)
            if isinstance(key, str) and (
                PLACEHOLDER_RE.search(key) or UNRESOLVED_MARKER_RE.search(key)
            ):
                findings.append(child_prefix)
            findings.extend(unresolved_field_paths(child, child_prefix))
    elif isinstance(value, (list, tuple)):
        for index, child in enumerate(value):
            findings.extend(unresolved_field_paths(child, f"{prefix}[{index}]"))
    elif isinstance(value, str) and (
        PLACEHOLDER_RE.search(value) or UNRESOLVED_MARKER_RE.search(value)
    ):
        findings.append(prefix or "$")
    return tuple(findings)


@dataclass(frozen=True)
class CompletionProvenance:
    """Completion declaration and missing fields read from the topic source."""

    template_complete: bool
    completion_status: str
    provenance_path: str
    missing_fields: tuple[str, ...]

    def __post_init__(self) -> None:
        if not isinstance(self.template_complete, bool):
            raise ValueError("template_complete must be boolean")
        if not self.completion_status.strip() or not self.provenance_path.strip():
            raise ValueError("completion provenance identity must be non-empty")

    @property
    def is_complete(self) -> bool:
        """Whether the topic has enough declared input to start execution."""
        return (
            self.template_complete
            and self.completion_status == "complete"
            and not self.missing_fields
        )

    def to_dict(self) -> dict[str, object]:
        """Return a JSON-compatible completion record."""
        return {
            "template_complete": self.template_complete,
            "completion_status": self.completion_status,
            "provenance_path": self.provenance_path,
            "missing_fields": list(self.missing_fields),
            "state": "complete" if self.is_complete else "incomplete",
        }


@dataclass(frozen=True)
class ArtifactEntry:
    """Digest and file-identity snapshot for one run-relative artifact."""

    path: str
    sha256: str
    size_bytes: int
    line_count: int
    snapshot: dict[str, int]

    def __post_init__(self) -> None:
        normalized_parts = self.path.split("/")
        if (
            not self.path.strip()
            or not self.sha256.strip()
            or self.path.startswith("/")
            or "." in normalized_parts
            or ".." in normalized_parts
            or "\\" in self.path
        ):
            raise ValueError("artifact entry identity must be non-empty")
        if self.path != "/".join(part for part in normalized_parts if part):
            raise ValueError("artifact entry path must be normalized and relative")
        if (
            not isinstance(self.size_bytes, int)
            or isinstance(self.size_bytes, bool)
            or not isinstance(self.line_count, int)
            or isinstance(self.line_count, bool)
            or self.size_bytes < 0
            or self.line_count < 0
        ):
            raise ValueError("artifact entry size must not be negative")
        if (
            not isinstance(self.snapshot, dict)
            or set(self.snapshot) != {"device", "inode", "modified_ns", "changed_ns"}
            or not all(
                isinstance(value, int) and not isinstance(value, bool)
                for value in self.snapshot.values()
            )
        ):
            raise ValueError("artifact entry snapshot must identify one file")

    def to_dict(self) -> dict[str, object]:
        """Return the caller-visible manifest entry."""
        return {
            "path": self.path,
            "sha256": self.sha256,
            "size_bytes": self.size_bytes,
            "line_count": self.line_count,
            "snapshot": self.snapshot,
        }


@dataclass(frozen=True)
class ArtifactManifest:
    """Run-relative digest records, excluding this manifest itself."""

    run_id: str
    state: RunState
    artifacts: tuple[ArtifactEntry, ...]

    def __post_init__(self) -> None:
        if not self.run_id.strip():
            raise ValueError("manifest run_id must not be blank")
        if not isinstance(self.state, RunState):
            raise ValueError("manifest state must be a RunState enum value")
        paths = [entry.path for entry in self.artifacts]
        if len(paths) != len(set(paths)):
            raise ValueError("manifest artifact paths must be unique")

    def to_dict(self) -> dict[str, object]:
        """Return the versioned JSON manifest."""
        return {
            "schema_version": 2,
            "run_id": self.run_id,
            "state": self.state.value,
            "artifact_count": len(self.artifacts),
            "artifacts": [entry.to_dict() for entry in self.artifacts],
            "readback": "hash every materialized file except this manifest",
        }


@dataclass(frozen=True)
class RunSummary:
    """Operational summary for one run, not a scientific verdict."""

    run_id: str
    status: RunState
    started_at: str
    finished_at: str
    exit_status: int
    case_count: int
    success_count: int
    failed_count: int
    blocked_count: int
    failure_class: str
    failure_evidence: str
    preserved_artifacts: tuple[str, ...]
    close_condition: str
    execution_evidence: str
    visualization_status: str
    template_complete: bool
    completion_provenance: dict[str, object]

    def __post_init__(self) -> None:
        if (
            not self.run_id.strip()
            or not self.started_at.strip()
            or not self.finished_at.strip()
        ):
            raise ValueError("summary identity and timestamps must be non-empty")
        if not isinstance(self.status, RunState):
            raise ValueError("summary status must be a RunState enum value")
        if not isinstance(self.exit_status, int) or isinstance(self.exit_status, bool):
            raise ValueError("summary exit status must be an integer")
        count_values = (
            self.case_count,
            self.success_count,
            self.failed_count,
            self.blocked_count,
        )
        if any(
            not isinstance(value, int) or isinstance(value, bool)
            for value in count_values
        ):
            raise ValueError("summary counts must be integers")
        if (
            min(
                self.exit_status,
                self.case_count,
                self.success_count,
                self.failed_count,
                self.blocked_count,
            )
            < 0
        ):
            raise ValueError("summary counts and exit status must not be negative")
        if (
            self.success_count + self.failed_count + self.blocked_count
            != self.case_count
        ):
            raise ValueError("summary state counts must equal case_count")
        if not self.failure_class.strip() or not self.failure_evidence.strip():
            raise ValueError("summary failure fields must be explicit")
        if not self.execution_evidence.strip():
            raise ValueError("summary execution evidence must be explicit")
        if not isinstance(self.template_complete, bool):
            raise ValueError("summary template_complete must be boolean")
        if not isinstance(self.completion_provenance, dict):
            raise ValueError("summary completion provenance must be a mapping")
        provenance_template_complete = self.completion_provenance.get(
            "template_complete"
        )
        provenance_path = self.completion_provenance.get("provenance_path")
        provenance_state = self.completion_provenance.get("state")
        provenance_status = self.completion_provenance.get("completion_status")
        missing_fields = self.completion_provenance.get("missing_fields")
        if provenance_template_complete != self.template_complete:
            raise ValueError("summary template completion readback disagrees")
        if not isinstance(provenance_path, str) or not provenance_path.strip():
            raise ValueError("summary completion readback must include provenance_path")
        if not isinstance(missing_fields, list):
            raise ValueError("summary completion readback must include missing_fields")
        if not all(
            isinstance(field, str) and field.strip() for field in missing_fields
        ):
            raise ValueError(
                "summary completion readback missing_fields must be strings"
            )
        expected_provenance_state = (
            "complete" if self.template_complete else "incomplete"
        )
        if provenance_state != expected_provenance_state:
            raise ValueError("summary completion readback state disagrees")
        if self.template_complete:
            if provenance_status != "complete" or missing_fields:
                raise ValueError(
                    "complete summary requires complete provenance readback"
                )
        elif provenance_status == "complete" and not missing_fields:
            raise ValueError(
                "incomplete summary cannot have complete provenance readback"
            )
        required_readback = {
            f"{SUMMARY_ARTIFACT_PREFIX}{RESULT_SUMMARY_NAME}",
            f"{SUMMARY_ARTIFACT_PREFIX}{RESULT_CASES_NAME}",
            f"{SUMMARY_ARTIFACT_PREFIX}{RESULT_MANIFEST_NAME}",
            f"{SUMMARY_ARTIFACT_PREFIX}{CONFIG_SNAPSHOT_NAME}",
            f"{SUMMARY_ARTIFACT_PREFIX}{ENVIRONMENT_SNAPSHOT_NAME}",
            f"{SUMMARY_ARTIFACT_PREFIX}{PROVENANCE_SNAPSHOT_NAME}",
        }
        visualization_artifact = f"{SUMMARY_ARTIFACT_PREFIX}{VISUALIZATION_STATUS_NAME}"
        if not isinstance(
            self.visualization_status, str
        ) or self.visualization_status not in {
            "not_requested",
            "success",
            "blocked",
        }:
            raise ValueError("summary visualization status must be terminal")
        if self.visualization_status == "success":
            required_readback.add(visualization_artifact)
        if not all(
            isinstance(path, str) and path.strip() for path in self.preserved_artifacts
        ):
            raise ValueError("summary preserved artifacts must be non-empty paths")
        if (
            self.visualization_status == "not_requested"
            and visualization_artifact in self.preserved_artifacts
        ):
            raise ValueError(
                "unrequested visualization must not preserve a status file"
            )
        if not required_readback.issubset(self.preserved_artifacts):
            raise ValueError("summary preserved artifacts must cover required readback")
        if self.status is RunState.SUCCESS:
            if (
                not self.template_complete
                or self.exit_status != 0
                or self.case_count == 0
            ):
                raise ValueError(
                    "success requires complete provenance and successful cases"
                )
            if self.failed_count or self.blocked_count:
                raise ValueError("success cannot contain failed or blocked cases")
        elif self.exit_status == 0:
            raise ValueError("non-success run states require non-zero exit status")
        if self.status is RunState.INCOMPLETE and self.template_complete:
            raise ValueError("incomplete state requires incomplete template provenance")

    def to_dict(self) -> dict[str, object]:
        """Return the caller-visible JSON summary."""
        return {
            "schema_version": 1,
            "run_id": self.run_id,
            "state": self.status.value,
            "status": self.status.value,
            "started_at": self.started_at,
            "finished_at": self.finished_at,
            "exit_status": self.exit_status,
            "case_count": self.case_count,
            "success_count": self.success_count,
            "failed_count": self.failed_count,
            "blocked_count": self.blocked_count,
            "failure_class": self.failure_class,
            "failure_evidence": self.failure_evidence,
            "preserved_artifacts": list(self.preserved_artifacts),
            "close_condition": self.close_condition,
            "execution_evidence": self.execution_evidence,
            "visualization_status": self.visualization_status,
            "template_complete": self.template_complete,
            "completion_provenance": self.completion_provenance,
            "result_files": [
                f"{SUMMARY_ARTIFACT_PREFIX}{RESULT_SUMMARY_NAME}",
                f"{SUMMARY_ARTIFACT_PREFIX}{RESULT_CASES_NAME}",
                f"{SUMMARY_ARTIFACT_PREFIX}{RESULT_MANIFEST_NAME}",
            ],
            "provenance_files": [
                f"{SUMMARY_ARTIFACT_PREFIX}{CONFIG_SNAPSHOT_NAME}",
                f"{SUMMARY_ARTIFACT_PREFIX}{ENVIRONMENT_SNAPSHOT_NAME}",
                f"{SUMMARY_ARTIFACT_PREFIX}{PROVENANCE_SNAPSHOT_NAME}",
            ],
        }


def _completion_value(data: object, path: str) -> object:
    """Read one dotted path from parsed configuration data."""
    current = data
    for part in path.split("."):
        if not isinstance(current, dict) or part not in current:
            return None
        current = current[part]
    return current


def _is_completed_value(value: object) -> bool:
    """Check that a required declaration is populated."""
    if value is None or value is False:
        return False
    if isinstance(value, str):
        return bool(value.strip()) and not PLACEHOLDER_RE.search(value)
    if isinstance(value, (list, tuple)):
        return bool(value) and all(_is_completed_value(item) for item in value)
    if isinstance(value, dict):
        return bool(value)
    return True


def load_completion_provenance(template_dir: Path) -> CompletionProvenance:
    """Read config and provenance completion state without writing to the topic."""
    config_path = template_dir / "config.yaml"
    provenance_path = template_dir / "provenance.toml"
    config_text = (
        config_path.read_text(encoding="utf-8") if config_path.is_file() else ""
    )
    missing: list[str] = []
    config: object = None
    if not config_path.is_file():
        missing.append("config.yaml")
    else:
        try:
            config = yaml.safe_load(config_text)
        except yaml.YAMLError:
            missing.append("config.yaml.parseable")
    config_mapping = config if isinstance(config, dict) else {}
    config_complete = config_mapping.get("template_complete") is True
    if not config_mapping:
        missing.append("config.yaml.mapping")
    if not config_complete:
        missing.append("config.template_complete=true")
    if PLACEHOLDER_RE.search(config_text) or UNRESOLVED_MARKER_RE.search(config_text):
        missing.append("config.raw unresolved")
    missing.extend(
        f"{path} unresolved"
        for path in unresolved_field_paths(config_mapping, "config")
    )
    for field in REQUIRED_CONFIG_FIELDS:
        if not _is_completed_value(_completion_value(config_mapping, field)):
            missing.append(f"config.{field}")
    if not provenance_path.is_file():
        missing.append("provenance.toml")
        return CompletionProvenance(
            template_complete=False,
            completion_status="incomplete",
            provenance_path="provenance.toml",
            missing_fields=tuple(missing),
        )
    provenance_text = provenance_path.read_text(encoding="utf-8")
    try:
        provenance = tomllib.loads(provenance_text)
    except (OSError, tomllib.TOMLDecodeError):
        missing.append("provenance.toml.parseable")
        return CompletionProvenance(
            template_complete=False,
            completion_status="incomplete",
            provenance_path="provenance.toml",
            missing_fields=tuple(missing),
        )
    template_complete = provenance.get("template_complete") is True
    completion_status = str(provenance.get("completion_status", "incomplete"))
    if not template_complete:
        missing.append("provenance.template_complete=true")
    if completion_status != "complete":
        missing.append("provenance.completion_status=complete")
    if PLACEHOLDER_RE.search(provenance_text) or UNRESOLVED_MARKER_RE.search(
        provenance_text
    ):
        missing.append("provenance.raw unresolved")
    missing.extend(
        f"{path} unresolved"
        for path in unresolved_field_paths(provenance, "provenance")
    )
    for field in REQUIRED_COMPLETION_FIELDS:
        if not _is_completed_value(_completion_value(provenance, field)):
            missing.append(field)
    return CompletionProvenance(
        template_complete=config_complete and template_complete,
        completion_status=completion_status,
        provenance_path="provenance.toml",
        missing_fields=tuple(dict.fromkeys(missing)),
    )


def atomic_write_text(path: Path, content: str) -> None:
    """Flush a sibling temporary file and atomically replace the destination."""
    path.parent.mkdir(parents=True, exist_ok=True)
    file_descriptor, temporary_name = tempfile.mkstemp(
        prefix=f".{path.name}.",
        suffix=".tmp",
        dir=path.parent,
        text=True,
    )
    temporary_path = Path(temporary_name)
    try:
        with os.fdopen(file_descriptor, "w", encoding="utf-8") as handle:
            handle.write(content)
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(temporary_path, path)
    except Exception:
        temporary_path.unlink(missing_ok=True)
        raise


def atomic_write_json(path: Path, payload: dict[str, object]) -> None:
    """Serialize one JSON artifact and publish it atomically."""
    atomic_write_text(
        path,
        json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
    )


def snapshot_file(path: Path) -> tuple[str, int, int, dict[str, int]]:
    """Read a regular file's digest, size, line count, and stable identity."""
    digest = hashlib.sha256()
    lines = 0
    last_byte: int | None = None
    with path.open("rb") as handle:
        before = os.fstat(handle.fileno())
        if not stat.S_ISREG(before.st_mode):
            raise OSError(f"artifact must be a regular file: {path}")
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
            lines += chunk.count(b"\n")
            last_byte = chunk[-1]
        after = os.fstat(handle.fileno())
    if before.st_size != after.st_size or (before.st_mtime_ns, before.st_ctime_ns) != (
        after.st_mtime_ns,
        after.st_ctime_ns,
    ):
        raise OSError(f"artifact changed while hashing: {path}")
    snapshot = {
        "device": after.st_dev,
        "inode": after.st_ino,
        "modified_ns": after.st_mtime_ns,
        "changed_ns": after.st_ctime_ns,
    }
    if last_byte is not None and last_byte != ord("\n"):
        lines += 1
    return digest.hexdigest(), after.st_size, lines, snapshot


def write_provenance_snapshots(
    run_dir: Path,
    template_dir: Path,
    completion: CompletionProvenance,
) -> tuple[str, str, str]:
    """Write the config, provenance, and runtime identity snapshots before cases run."""
    config_path = template_dir / "config.yaml"
    provenance_path = template_dir / "provenance.toml"
    config_content = (
        config_path.read_text(encoding="utf-8") if config_path.is_file() else ""
    )
    atomic_write_json(
        run_dir / CONFIG_SNAPSHOT_NAME,
        {
            "path": "config.yaml",
            "state": "present" if config_content else "missing",
            "sha256": hashlib.sha256(config_content.encode("utf-8")).hexdigest(),
            "content": config_content,
            "completion": completion.to_dict(),
        },
    )
    provenance_content = (
        provenance_path.read_text(encoding="utf-8") if provenance_path.is_file() else ""
    )
    atomic_write_text(run_dir / PROVENANCE_SNAPSHOT_NAME, provenance_content)
    atomic_write_json(
        run_dir / ENVIRONMENT_SNAPSHOT_NAME,
        {
            "python": sys.version,
            "python_executable": sys.executable,
            "cwd": str(Path.cwd()),
            "run_dir": str(run_dir.resolve()),
            "variant": os.environ.get("EXPERIMENT_VARIANT", ""),
            "argv": sys.argv,
            "resource_visibility": os.environ.get(
                "CUDA_VISIBLE_DEVICES", "caller-managed"
            ),
        },
    )
    return CONFIG_SNAPSHOT_NAME, PROVENANCE_SNAPSHOT_NAME, ENVIRONMENT_SNAPSHOT_NAME


def write_case_records(run_dir: Path, records: tuple[CaseResult, ...]) -> None:
    """Atomically publish the ordered terminal case records as JSONL."""
    content = "".join(
        json.dumps(record.to_dict(), ensure_ascii=False, sort_keys=True) + "\n"
        for record in records
    )
    atomic_write_text(run_dir / RESULT_CASES_NAME, content)


def write_failure_evidence(
    run_dir: Path,
    *,
    status: RunState,
    failure_class: str,
    records: tuple[CaseResult, ...],
    close_condition: str,
    visualization_error: str = "not_applicable",
) -> None:
    """Atomically publish failure classification, records, and close condition."""
    atomic_write_json(
        run_dir / FAILURE_EVIDENCE_NAME,
        {
            "state": status.value,
            "failure_class": failure_class,
            "records": [record.to_dict() for record in records],
            "visualization_error": visualization_error,
            "close_condition": close_condition,
        },
    )


def write_summary(run_dir: Path, summary: RunSummary) -> None:
    """Atomically publish the run summary."""
    atomic_write_json(run_dir / RESULT_SUMMARY_NAME, summary.to_dict())


def write_artifact_manifest(run_dir: Path, summary: RunSummary) -> None:
    """Hash every materialized regular file and publish the manifest last."""
    entries_list = []
    for path in sorted(run_dir.rglob("*")):
        if (
            not path.is_file()
            or path.is_symlink()
            or path == run_dir / "summary" / RESULT_MANIFEST_NAME
        ):
            continue
        sha256, size_bytes, line_count, snapshot = snapshot_file(path)
        entries_list.append(
            ArtifactEntry(
                path=path.relative_to(run_dir).as_posix(),
                sha256=sha256,
                size_bytes=size_bytes,
                line_count=line_count,
                snapshot=snapshot,
            )
        )
    entries = tuple(entries_list)
    manifest = ArtifactManifest(
        run_id=summary.run_id,
        state=summary.status,
        artifacts=entries,
    )
    atomic_write_json(run_dir / "summary" / RESULT_MANIFEST_NAME, manifest.to_dict())


if __name__ == "__main__":
    raise SystemExit(main())
