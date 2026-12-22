# @dependency-start
# contract template
# responsibility Owns the experiment topic visualization status and renderer extension point.
# upstream design ../../../documents/design/experiment-topic-template.md defines the single visualization owner.
# downstream implementation run.py aggregates the status into the run summary.
# @dependency-end

"""実験 topic の可視化状態と renderer 拡張点を所有します.

既定 scaffold は notebook や共通の描画実装を生成しません。topic が可視化を必要とする
場合だけ、この module の ``render`` を topic 固有の HTML/画像生成処理に置き換えます。
"""

from __future__ import annotations

import os
from collections.abc import Callable
from pathlib import Path
from typing import NoReturn


VISUALIZATION_STATUS_NAME = "visualization-status.json"


def render(run_dir: Path, template_dir: Path) -> NoReturn:
    """topic が実装する renderer の拡張点です."""
    del run_dir, template_dir
    raise NotImplementedError("implement render in this experiment topic")


def execute_visualization(
    run_dir: Path,
    template_dir: Path,
    atomic_write_json: Callable[[Path, dict[str, object]], None],
) -> str:
    """要求された可視化を実行し、未実装なら blocked として保持します."""
    requested = os.environ.get("EXPERIMENT_RUN_VISUALIZATION", "0") == "1"
    if not requested:
        return "not_requested"
    try:
        render(run_dir, template_dir)
    except Exception as error:
        failure_class = (
            "expected_contract"
            if isinstance(error, NotImplementedError)
            else "infrastructure_environment"
        )
        atomic_write_json(
            run_dir / VISUALIZATION_STATUS_NAME,
            {
                "state": "blocked",
                "requested": True,
                "consumer": "visualization.py",
                "failure_class": failure_class,
                "failure_message": str(error),
            },
        )
        if isinstance(error, NotImplementedError):
            raise RuntimeError(
                "visualization_requested_but_renderer_unimplemented"
            ) from error
        raise
    atomic_write_json(
        run_dir / VISUALIZATION_STATUS_NAME,
        {
            "state": "success",
            "requested": True,
            "consumer": "visualization.py",
            "readback": "topic renderer completed",
        },
    )
    return "success"
