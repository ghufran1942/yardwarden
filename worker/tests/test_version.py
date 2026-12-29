"""The worker has the version of the other parts (R-652)."""

import tomllib
from pathlib import Path

import yw_worker


def test_version_is_the_workspace_version() -> None:
    manifest = Path(__file__).parents[2] / "Cargo.toml"
    workspace = tomllib.loads(manifest.read_text(encoding="utf-8"))["workspace"]
    assert yw_worker.__version__ == workspace["package"]["version"]
