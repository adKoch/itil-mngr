#!/usr/bin/env python3
"""Reads a release tag and its CHANGELOG.md section for scripts/release.sh (REQ-004).

  version <tag>               prints "<version> <base version> <pre-release: yes|no>"
  notes <changelog> <version> prints the body of the section "## [<version>] - <date>"
  latest <tag> <tags...>      prints "yes" if <tag> is the highest release (no candidate)

Each command exits 1 with the reason on stderr when the tag or the section is unusable.
"""

import re
import sys
from pathlib import Path

# v<major>.<minor>.<patch>, optionally a pre-release such as -rc.1 (SemVer).
TAG = re.compile(r"v(?P<base>\d+\.\d+\.\d+)(?P<pre>-[0-9A-Za-z.-]+)?")
# Keep a Changelog: "## [0.3.1] - 2026-11-30".
HEADING = re.compile(r"## \[(?P<version>[^\]]+)\] - \d{4}-\d{2}-\d{2}")
# A link reference definition ends the last section: "[0.3.0]: https://...".
LINK_REFERENCE = re.compile(r"\[[^\]]+\]:\s")


class ReleaseError(Exception):
    """A tag or changelog that cannot make a release; the message names the reason."""


def parse_tag(tag: str) -> tuple[str, str, bool]:
    """The tag's version, its base version (without the pre-release), and if it is a pre-release."""
    match = TAG.fullmatch(tag)
    if not match:
        raise ReleaseError(f"tag {tag!r} is not a release tag such as v0.3.1 or v0.3.1-rc.1")
    return tag[1:], match["base"], match["pre"] is not None


def section(changelog: str, version: str) -> str:
    """The body of the version's section, without its heading and surrounding blank lines."""
    lines = changelog.splitlines()
    start = next((i + 1 for i, line in enumerate(lines) if _heading_version(line) == version), None)
    if start is None:
        raise ReleaseError(f"CHANGELOG.md has no section '## [{version}] - YYYY-MM-DD'")
    end = next(
        (i for i in range(start, len(lines)) if _ends_section(lines[i])),
        len(lines),
    )
    body = "\n".join(lines[start:end]).strip("\n")
    if not body.strip():
        raise ReleaseError(f"the CHANGELOG.md section [{version}] is empty")
    return body + "\n"


def is_latest(tag: str, tags: list[str]) -> bool:
    """Whether the tag is a release (no pre-release) and no other release tag is higher."""
    _, base, pre = parse_tag(tag)
    if pre:
        return False
    releases = [_key(parse_tag(t)[1]) for t in tags if TAG.fullmatch(t) and "-" not in t]
    return all(_key(base) >= other for other in releases)


def _heading_version(line: str) -> str | None:
    match = HEADING.fullmatch(line.rstrip())
    return match["version"] if match else None


def _ends_section(line: str) -> bool:
    return line.startswith("## ") or LINK_REFERENCE.match(line) is not None


def _key(version: str) -> tuple[int, ...]:
    return tuple(int(part) for part in version.split("."))


def main(args: list[str]) -> int:
    try:
        match args:
            case ["version", tag]:
                version, base, pre = parse_tag(tag)
                print(version, base, "yes" if pre else "no")
            case ["notes", changelog, version]:
                sys.stdout.write(section(Path(changelog).read_text(encoding="utf-8"), version))
            case ["latest", tag, *tags]:
                print("yes" if is_latest(tag, tags) else "no")
            case _:
                print(__doc__, file=sys.stderr)
                return 2
    except (ReleaseError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
