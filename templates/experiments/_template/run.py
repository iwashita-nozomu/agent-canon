# @dependency-start
# contract template
# responsibility Provides a direct, topic-owned example computation and writes its observations to stdout.
# upstream design ../../../documents/design/experiment-topic-template.md defines topic and result placement.
# @dependency-end

"""Run a small example calculation; replace it with the topic's experiment."""

import json
from pathlib import Path
from statistics import mean


def main() -> None:
    config = json.loads(Path(__file__).with_name("config.yaml").read_text(encoding="utf-8"))
    for case in config["cases"]:
        values = case["values"]
        print(json.dumps({"case": case["id"], "mean": mean(values)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
