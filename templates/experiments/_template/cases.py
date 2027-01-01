# @dependency-start
# contract template
# responsibility Owns topic case definitions, typed case records, worker execution, and failure classification.
# upstream design ../../../documents/design/experiment-topic-template.md defines the single case owner.
# downstream implementation run.py owns run-level aggregation and atomic artifact publication.
# @dependency-end

"""Topic-owned case model, registry, execution seam, and failure semantics."""

from __future__ import annotations

import json
import math
import subprocess
import time
from dataclasses import dataclass
from datetime import UTC, datetime
from typing import Literal

CaseState = Literal["success", "failed", "blocked"]


@dataclass(frozen=True)
class CaseSpec:
    """One stable case ID and its JSON-serializable domain inputs."""

    case_id: str
    parameters: dict[str, object]

    def __post_init__(self) -> None:
        if not isinstance(self.case_id, str) or not self.case_id.strip():
            raise ValueError("case_id must not be blank")
        if not isinstance(self.parameters, dict):
            raise ValueError("parameters must be a dict")
        try:
            json.dumps(self.parameters, ensure_ascii=False, sort_keys=True)
        except (TypeError, ValueError) as error:
            raise ValueError("parameters must be JSON-serializable") from error


@dataclass(frozen=True)
class CaseResult:
    """Terminal observation or typed failure record for one case."""

    case_id: str
    state: CaseState
    result: dict[str, object]
    failure_class: str
    failure_message: str
    failure_evidence: str
    started_at: str
    finished_at: str
    duration_seconds: float

    def __post_init__(self) -> None:
        required_text = (
            self.case_id,
            self.failure_class,
            self.failure_evidence,
            self.started_at,
            self.finished_at,
        )
        if not all(isinstance(value, str) and value.strip() for value in required_text):
            raise ValueError(
                "case result identity and provenance fields must be non-empty"
            )
        if self.state not in {"success", "failed", "blocked"}:
            raise ValueError("case state must be terminal success, failed, or blocked")
        if not isinstance(self.result, dict):
            raise ValueError("case result must contain a dict result payload")
        if not math.isfinite(self.duration_seconds) or self.duration_seconds < 0:
            raise ValueError("case duration must be finite and non-negative")
        if self.state == "success":
            if not self.result:
                raise ValueError("successful case must publish an observation")
            if (
                self.failure_class != "not_applicable"
                or self.failure_message
                or self.failure_evidence != "not_applicable"
            ):
                raise ValueError("successful case cannot carry failure fields")
        elif (
            self.failure_class == "not_applicable"
            or not self.failure_message.strip()
            or self.failure_evidence == "not_applicable"
        ):
            raise ValueError("failed or blocked case requires failure fields")

    def to_dict(self) -> dict[str, object]:
        """Return the complete caller-visible case record."""
        return {
            "case_id": self.case_id,
            "state": self.state,
            "result": self.result,
            "failure_class": self.failure_class,
            "failure_message": self.failure_message,
            "failure_evidence": self.failure_evidence,
            "started_at": self.started_at,
            "finished_at": self.finished_at,
            "duration_seconds": self.duration_seconds,
        }


FAILURE_EVIDENCE_NAME = "failure-evidence.json"


def utc_now() -> str:
    return datetime.now(UTC).isoformat().replace("+00:00", "Z")


def failure_class(error: BaseException) -> str:
    """Map observed exceptions to stable failure classes."""
    if isinstance(error, (OSError, TimeoutError, subprocess.SubprocessError)):
        return "infrastructure_environment"
    if isinstance(error, ValueError):
        return "expected_contract"
    return "implementation_algorithm"


def registry_failure(error: BaseException, started_at: str) -> CaseResult:
    """Represent a registry import or shape error as a failed case record."""
    return CaseResult(
        case_id="case_registry",
        state="failed",
        result={"registry": "unavailable"},
        failure_class=failure_class(error),
        failure_message=f"{type(error).__name__}: {error}",
        failure_evidence=FAILURE_EVIDENCE_NAME,
        started_at=started_at,
        finished_at=utc_now(),
        duration_seconds=0.0,
    )


def run_case_worker(case: CaseSpec, run_dir_text: str) -> CaseResult:
    """Example worker returning count, sum, mean, unit, and shape observations."""
    json.dumps(case.parameters, ensure_ascii=False, sort_keys=True)
    raw_values = case.parameters.get("values", [])
    if not isinstance(raw_values, list) or not raw_values:
        raise ValueError("case parameters require a non-empty values list")
    if not all(
        isinstance(value, (int, float)) and not isinstance(value, bool)
        for value in raw_values
    ):
        raise ValueError("case values must be numeric")
    numeric_values = tuple(float(value) for value in raw_values)
    unit = str(case.parameters.get("unit", "unitless"))
    total = sum(numeric_values)
    started_at = utc_now()
    return CaseResult(
        case_id=case.case_id,
        state="success",
        result={
            "case_id": case.case_id,
            "status": "success",
            "run_dir": run_dir_text,
            "case_parameters": dict(case.parameters),
            "observation": {
                "count": len(numeric_values),
                "sum": total,
                "mean": total / len(numeric_values),
                "unit": unit,
                "shape": [len(numeric_values)],
            },
        },
        failure_class="not_applicable",
        failure_message="",
        failure_evidence="not_applicable",
        started_at=started_at,
        finished_at=utc_now(),
        duration_seconds=0.0,
    )


def execute_case(case: CaseSpec, run_dir_text: str) -> CaseResult:
    """Execute one case and convert worker exceptions into failure records."""
    started_at = utc_now()
    start_clock = time.perf_counter()
    try:
        record = run_case_worker(case, run_dir_text)
        return CaseResult(
            case_id=record.case_id,
            state=record.state,
            result=record.result,
            failure_class=record.failure_class,
            failure_message=record.failure_message,
            failure_evidence=record.failure_evidence,
            started_at=started_at,
            finished_at=record.finished_at,
            duration_seconds=round(time.perf_counter() - start_clock, 6),
        )
    except Exception as error:
        return CaseResult(
            case_id=case.case_id,
            state="failed",
            result={"case_parameters": dict(case.parameters)},
            failure_class=failure_class(error),
            failure_message=f"{type(error).__name__}: {error}",
            failure_evidence=FAILURE_EVIDENCE_NAME,
            started_at=started_at,
            finished_at=utc_now(),
            duration_seconds=round(time.perf_counter() - start_clock, 6),
        )


# The default registry is intentionally small; topics replace it with their domain cases.
CASES: tuple[CaseSpec, ...] = (
    CaseSpec(
        case_id="example",
        parameters={
            "values": [1.0, 2.0, 3.0],
            "unit": "unitless",
            "shape": [3],
        },
    ),
)
