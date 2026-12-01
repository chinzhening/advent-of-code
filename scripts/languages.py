"""Centralized API for creating, building and running a solution."""

import json
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

from common import ROOT, config, day_dir, die

TEMPLATES = ROOT / "scripts" / "templates"


@dataclass(frozen=True)
class Language:
    source: str  # file name inside a day folder
    compiled: bool


# To add a language, add an entry here, a template and, if compiled, settings
LANGUAGES = {
    "rust": Language("main.rs", compiled=True),
    "python": Language("main.py", compiled=False),
    "cpp": Language("main.cpp", compiled=True),
}


def source_path(language: str, year: int, day: int) -> Path:
    return day_dir(year, day) / LANGUAGES[language].source


def pick(language: str | None, year: int, day: int) -> str:
    """Use --lang, else the day's only solution, else the configured default."""
    if language:
        return language
    found = [name for name in LANGUAGES if source_path(name, year, day).exists()]
    return found[0] if len(found) == 1 else config()["language"]


def run_tool(command: list[str], **kwargs) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(command, text=True, **kwargs)
    except FileNotFoundError:
        die(f"{command[0]} not found")


def build(language: str, year: int, day: int) -> list[str]:
    """Compile if needed and return the command that runs the solution."""
    source = source_path(language, year, day)
    if not source.exists():
        die(f"no solution at {source}")
    if not LANGUAGES[language].compiled:
        return [sys.executable, str(source)]
    settings = config()[language]
    binary = ROOT / ".build" / language / f"{year}-day{day:02}"
    binary.parent.mkdir(parents=True, exist_ok=True)
    command = [settings["compiler"], *settings["flags"], str(source), "-o", str(binary)]
    if run_tool(command).returncode != 0:
        die("build failed")
    return [str(binary)]


def execute(command: list[str], data: Path) -> str:
    """Run a built solution with a data file on stdin and return its output."""
    if not data.exists():
        die(f"missing {data}")
    with open(data, "rb") as stdin:
        result = run_tool(command, stdin=stdin, stdout=subprocess.PIPE)
    if result.returncode != 0:
        print(result.stdout, end="")
        die(f"solution exited with code {result.returncode}")
    return result.stdout


def answers(output: str) -> dict[int, str]:
    """Read the 'Part N: answer' lines from a solution's output."""
    found = re.findall(r"^Part ([12]): (.*)$", output, re.M)
    return {int(part): value.strip() for part, value in found}


def write_rust_project() -> None:
    """Tell rust-analyzer about each Rust day, since there is no Cargo.toml."""
    sysroot = run_tool(["rustc", "--print", "sysroot"], capture_output=True)
    crates = [
        {"root_module": str(path.relative_to(ROOT)), "edition": "2021", "deps": []}
        for path in sorted(ROOT.glob("solutions/*/day*/main.rs"))
    ]
    project = {
        "sysroot_src": f"{sysroot.stdout.strip()}/lib/rustlib/src/rust/library",
        "crates": crates,
    }
    (ROOT / "rust-project.json").write_text(json.dumps(project, indent=2))


def scaffold(language: str, year: int, day: int) -> Path:
    """Create the solution from its template, never overwriting one."""
    path = source_path(language, year, day)
    if not path.exists():
        template = TEMPLATES / LANGUAGES[language].source
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(template.read_text())
    if language == "rust":
        write_rust_project()
    return path