#!/usr/bin/env python3
"""Fail-closed, dependency-free checks for Vaultweft's repository invariants."""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ERRORS: list[str] = []


def fail(message: str) -> None:
    ERRORS.append(message)


def dependency_version(spec: object) -> str | None:
    if isinstance(spec, str):
        return spec
    if isinstance(spec, dict):
        value = spec.get("version")
        return value if isinstance(value, str) else None
    return None


def inspect_dependency_table(manifest: Path, label: str, table: object) -> None:
    if not isinstance(table, dict):
        return
    for name, spec in table.items():
        version = dependency_version(spec)
        if version and (version.strip() == "*" or re.search(r"(^|[.=, ])\*($|[ ,])", version)):
            fail(f"{manifest.relative_to(ROOT)}: wildcard version for {label}.{name}: {version!r}")


def inspect_manifest(manifest: Path) -> None:
    try:
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as exc:
        fail(f"{manifest.relative_to(ROOT)}: cannot parse Cargo manifest: {exc}")
        return

    for section in ("dependencies", "dev-dependencies", "build-dependencies"):
        inspect_dependency_table(manifest, section, data.get(section))

    workspace = data.get("workspace")
    if isinstance(workspace, dict):
        inspect_dependency_table(manifest, "workspace.dependencies", workspace.get("dependencies"))

    targets = data.get("target")
    if isinstance(targets, dict):
        for target_name, target_data in targets.items():
            if not isinstance(target_data, dict):
                continue
            for section in ("dependencies", "dev-dependencies", "build-dependencies"):
                inspect_dependency_table(manifest, f"target.{target_name}.{section}", target_data.get(section))


def inspect_workflow(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()

    permission_index = next((i for i, line in enumerate(lines) if line == "permissions:"), None)
    if permission_index is None:
        fail(f"{path.relative_to(ROOT)}: missing explicit top-level permissions")
    else:
        block: list[str] = []
        for line in lines[permission_index + 1:]:
            if line and not line.startswith((" ", "\t")):
                break
            block.append(line)
        if not any(re.match(r"^  contents:\s*read\s*$", line) for line in block):
            fail(f"{path.relative_to(ROOT)}: permissions must explicitly set contents: read")
        if any(re.search(r"\b(write-all|contents:\s*write)\b", line) for line in block):
            fail(f"{path.relative_to(ROOT)}: write permissions are not allowed in CI")

    job_names: list[str] = []
    job_timeout: dict[str, int] = {}
    in_jobs = False
    current_job: str | None = None
    for line in lines:
        if line == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if match:
            current_job = match.group(1)
            job_names.append(current_job)
            continue
        timeout = re.match(r"^    timeout-minutes:\s*(\d+)\s*$", line)
        if current_job and timeout:
            job_timeout[current_job] = int(timeout.group(1))

    for job in job_names:
        if job not in job_timeout or job_timeout[job] <= 0:
            fail(f"{path.relative_to(ROOT)}: job {job!r} needs a positive timeout-minutes")

    for number, line in enumerate(lines, start=1):
        match = re.match(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)", line)
        if not match:
            continue
        action = match.group(1)
        if action.startswith(("./", "docker://")):
            continue
        if not re.search(r"@[0-9a-f]{40}$", action):
            fail(f"{path.relative_to(ROOT)}:{number}: action must be pinned to a full commit SHA: {action}")


def main() -> int:
    root_manifest = ROOT / "Cargo.toml"
    if not root_manifest.is_file():
        fail("missing root Cargo.toml")
    else:
        try:
            root_data = tomllib.loads(root_manifest.read_text(encoding="utf-8"))
            workspace_package = root_data.get("workspace", {}).get("package", {})
            if not workspace_package.get("rust-version"):
                fail("workspace.package.rust-version must be explicit")
            if root_data.get("workspace", {}).get("lints", {}).get("rust", {}).get("unsafe_code") != "forbid":
                fail("workspace Rust lints must forbid unsafe code")
        except (OSError, tomllib.TOMLDecodeError) as exc:
            fail(f"root Cargo.toml cannot be parsed: {exc}")

    lockfile = ROOT / "Cargo.lock"
    if not lockfile.is_file():
        fail("Cargo.lock is required for reproducible workspace builds")

    manifests = sorted(path for path in ROOT.rglob("Cargo.toml") if "target" not in path.parts and ".git" not in path.parts)
    for manifest in manifests:
        inspect_manifest(manifest)

    workflows = sorted((ROOT / ".github" / "workflows").glob("*.yml"))
    workflows += sorted((ROOT / ".github" / "workflows").glob("*.yaml"))
    for workflow in workflows:
        inspect_workflow(workflow)

    for manifest in ROOT.rglob("AndroidManifest.xml"):
        try:
            contents = manifest.read_text(encoding="utf-8")
        except OSError as exc:
            fail(f"{manifest.relative_to(ROOT)}: cannot read Android manifest: {exc}")
            continue
        for permission in ("android.permission.INTERNET", "android.permission.ACCESS_NETWORK_STATE"):
            if permission in contents:
                fail(f"{manifest.relative_to(ROOT)}: forbidden network permission declared: {permission}")

    if ERRORS:
        print("Vaultweft invariant check: FAILED")
        for error in ERRORS:
            print(f"::error::{error}")
        return 1

    print(
        "Vaultweft invariant check: PASS "
        f"({len(manifests)} Cargo manifests, {len(workflows)} workflows)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
