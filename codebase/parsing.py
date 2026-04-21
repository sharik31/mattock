import dataclasses
import json
import sys
from enum import Enum
from pathlib import Path
from typing import List


class TestStatus(Enum):
    """The test status enum."""

    PASSED = 1
    FAILED = 2
    SKIPPED = 3
    ERROR = 4


@dataclasses.dataclass
class TestResult:
    """The test result dataclass."""

    name: str
    status: TestStatus


### DO NOT MODIFY THE CODE ABOVE ###
### Implement the parsing logic below ###


import re


# libtest's default pretty formatter emits one line per #[test] function of the
# form:  `test <name> ... ok` | `... FAILED` | `... ignored`.
# The `\b` after the status keyword tolerates optional trailing diagnostics
# (timing, capture markers) that some libtest configurations append.
_RESULT_LINE = re.compile(
    r"^\s*test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)\b"
)

_STATUS_MAP = {
    "ok":      TestStatus.PASSED,
    "FAILED":  TestStatus.FAILED,
    "ignored": TestStatus.SKIPPED,
}


def parse_test_output(stdout_content: str, stderr_content: str) -> List[TestResult]:
    """Parse `cargo test` stdout into a list of TestResult.

    Each Rust integration-test binary in this crate's ``tests/`` folder
    produces its own block of libtest result lines under a `Running
    tests/<file>.rs` banner. Every #[test] function name in the suite is
    globally unique, so the bare function name is used as the stable
    identifier — matching the ``name`` field that ``validation.sh`` compares
    between before.json and after.json.

    Compile errors from a missing or incomplete codebase surface on stderr
    and produce zero test-result lines on stdout; in that case this
    function returns an empty list (the validation harness then falls
    back to ``{"tests": []}``).

    The final summary line (``test result: FAILED. N passed; M failed;``)
    does not match the per-test pattern and is correctly ignored, as is the
    ``failures:`` list-of-names block that libtest emits after a failing
    run.
    """
    results: List[TestResult] = []
    seen = set()
    for line in stdout_content.splitlines():
        match = _RESULT_LINE.match(line)
        if match is None:
            continue
        name, raw_status = match.group(1), match.group(2)
        if name in seen:
            # Guard against the rare case where a test name appears twice
            # (e.g., doctest + integration). First occurrence wins.
            continue
        seen.add(name)
        results.append(TestResult(name=name, status=_STATUS_MAP[raw_status]))
    return results




### Implement the parsing logic above ###
### DO NOT MODIFY THE CODE BELOW ###


def export_to_json(results: List[TestResult], output_path: Path) -> None:
    json_results = {
        "tests": [
            {"name": result.name, "status": result.status.name} for result in results
        ]
    }
    with open(output_path, "w") as f:
        json.dump(json_results, f, indent=2)


def main(stdout_path: Path, stderr_path: Path, output_path: Path) -> None:
    with open(stdout_path) as f:
        stdout_content = f.read()
    with open(stderr_path) as f:
        stderr_content = f.read()

    results = parse_test_output(stdout_content, stderr_content)
    export_to_json(results, output_path)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print("Usage: python parsing.py <stdout_file> <stderr_file> <output_json>")
        sys.exit(1)

    main(Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]))