import re
import tomllib
from pathlib import Path

toolchain_file = Path(__file__).resolve().parents[1] / "rust-toolchain.toml"
with toolchain_file.open("rb") as file:
    channel = tomllib.load(file)["toolchain"]["channel"]

if not isinstance(channel, str) or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", channel):
    raise SystemExit("Expected a pinned major.minor.patch version in rust-toolchain.toml")

print(channel)
