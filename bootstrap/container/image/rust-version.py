# @dependency-start
# contract implementation
# responsibility Exposes the canonical Rust version before the native installer can run.
# upstream environment ./dependencies.toml owns the pinned Rust toolchain record
# downstream environment ./Dockerfile imports the pin for building the native installer
# @dependency-end

"""Print the Rust toolchain pin before the native installer can be built."""

import re
import sys
import tomllib


def main() -> None:
    with open(sys.argv[1], "rb") as manifest:
        records = tomllib.load(manifest)["records"]
    matches = [record for record in records if record.get("id") == "rust-toolchain"]
    if len(matches) != 1 or matches[0].get("method") != "rust-toolchain":
        raise SystemExit("expected exactly one rust-toolchain record")
    version = matches[0].get("version")
    if not isinstance(version, str) or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise SystemExit("expected a pinned stable Rust version")
    print(version)


if __name__ == "__main__":
    main()
