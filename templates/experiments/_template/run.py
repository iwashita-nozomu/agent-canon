"""Print the mean of each input series in config.yaml."""

import json
from pathlib import Path
from statistics import mean


def main() -> None:
    with Path(__file__).with_name("config.yaml").open(encoding="utf-8") as stream:
        config = json.load(stream)
    for case in config.get("cases", [config]):
        result = {"case": case["id"]} if "id" in case else {}
        result["mean"] = mean(case["values"])
        print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()
