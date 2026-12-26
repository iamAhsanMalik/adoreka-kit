#!/usr/bin/env bash
set -euo pipefail

python3 - <<'PY'
import glob
import os
import re
import sys
import tomllib

MAX_LINES = 350


def strip_strings_and_comments(src: str) -> str:
    src = re.sub(r'r#".*?"#|r".*?"', '""', src, flags=re.S)
    src = re.sub(r'"(?:\\.|[^"\\])*"', '""', src)
    src = re.sub(r'//.*', '', src)
    src = re.sub(r'/\*.*?\*/', '', src, flags=re.S)
    return src


errors: list[str] = []

# 1. Required governance, config, and AI-agent files.
required_files = [
    "README.md",
    "AGENTS.md",
    "CLAUDE.md",
    "GEMINI.md",
    ".github/copilot-instructions.md",
    ".cursor/rules/00-core.mdc",
    ".cursor/rules/10-components.mdc",
    ".windsurf/rules/adoreka.md",
    "ROADMAP.md",
    "SECURITY.md",
    "CONTRIBUTING.md",
    "CODE_OF_CONDUCT.md",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "rustfmt.toml",
    "clippy.toml",
    "deny.toml",
    "llms.txt",
    "scripts/check_architecture.sh",
    "scripts/pre-pr.sh",
    ".githooks/pre-push",
]
for path in required_files:
    if not os.path.isfile(path):
        errors.append(f"Missing required governance/config file: {path}")

# 2. Canonical pillar directory structure in root umbrella crate.
required_pillars = [
    "src/lib.rs",
    "src/prelude.rs",
    "src/charts/mod.rs",
    "src/ui/mod.rs",
    "src/data_grid/mod.rs",
    "src/styled/mod.rs",
]
for path in required_pillars:
    if not os.path.isfile(path):
        errors.append(f"Missing canonical pillar module: {path}")

# Reject stray component files dumped directly in src/ root.
allowed_root_rs = {"src/lib.rs", "src/prelude.rs"}
for path in sorted(glob.glob("src/*.rs")):
    norm = path.replace("\\", "/")
    if norm not in allowed_root_rs:
        errors.append(
            f"Stray file in src/ root ({norm}): place pillars/slices in dedicated directories."
        )

# 3. Root publishable crate must have zero git dependencies.
with open("Cargo.toml", "rb") as f:
    cargo_data = tomllib.load(f)
deps = cargo_data.get("dependencies", {})
ws_deps = cargo_data.get("workspace", {}).get("dependencies", {})
for name, spec in deps.items():
    if isinstance(spec, dict):
        if "git" in spec:
            errors.append(f"Root adoreka-kit dependency '{name}' uses git (forbidden for crates.io).")
        if (
            spec.get("workspace")
            and isinstance(ws_deps.get(name), dict)
            and "git" in ws_deps[name]
        ):
            errors.append(
                f"Root adoreka-kit workspace dependency '{name}' resolves to git (forbidden for crates.io)."
            )

# 4. Scan all Rust files for forbidden patterns, file length cap, and clippy allow rationales.
rs_files = sorted(
    glob.glob("src/**/*.rs", recursive=True) + glob.glob("preview/src/**/*.rs", recursive=True)
)
for path in rs_files:
    with open(path, encoding="utf-8") as f:
        raw = f.read()
    lines = raw.splitlines()
    code = strip_strings_and_comments(raw)

    if "document::eval" in code:
        errors.append(f"Forbidden document::eval found in {path}")
    if re.search(r"\.leak\s*\(|Box::leak|Vec::leak", code):
        errors.append(f"Forbidden .leak()/Box::leak/Vec::leak found in {path}")

    # 350-line file cap unless explicitly justified in top 10 lines.
    if len(lines) > MAX_LINES:
        header = "\n".join(lines[:10])
        if not re.search(r"//\s*ALLOW_LARGE_FILE:\s*\S+", header):
            errors.append(
                f"{path} has {len(lines)} lines (limit {MAX_LINES}). "
                "Split into composite submodules or add `// ALLOW_LARGE_FILE: <reason>` in the top 10 lines."
            )

    # Every #[allow(clippy::...)] must have a rationale comment directly above it.
    for idx, line in enumerate(lines):
        if re.search(r"#!?\[allow\(clippy::", line):
            prev = lines[idx - 1].strip() if idx > 0 else ""
            if not prev.startswith("//"):
                errors.append(
                    f"{path}:{idx + 1} has #[allow(clippy::...)] without a `//` rationale comment directly above it."
                )

# 5. Docs hub page cap: max 3 live charts/maps per page.
for path in sorted(glob.glob("preview/src/pages/*.rs")):
    with open(path, encoding="utf-8") as f:
        code = strip_strings_and_comments(f.read())
    count = len(re.findall(r"(?:chart::Root|world_map::Root)\s*\{", code))
    if count > 3:
        errors.append(f"{path} mounts {count} live charts/maps (max 3 per AGENTS.md).")

if errors:
    print("Architecture & AI-Agent Guardrails FAILED:", file=sys.stderr)
    for err in errors:
        print(f"  - {err}", file=sys.stderr)
    sys.exit(1)

print(f"OK: {len(rs_files)} Rust files and all architecture/AI-agent guardrails passed.")
PY
