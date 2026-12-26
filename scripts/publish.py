#!/usr/bin/env python3
"""Validate a workspace release; upload only when --publish is explicitly supplied."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
USER_AGENT = "oldwin-publish (https://github.com/honsunrise/oldwin)"


def base_version(version):
    return version.split("+", 1)[0]


def release_request(event_name, ref, version, dry_run):
    """Bind a release request to its tag, or to main for a manual dry run."""
    if event_name == "push":
        if not ref.startswith("refs/tags/v"):
            raise ValueError("Automatic publishing requires a v-prefixed version tag")
        version = ref.removeprefix("refs/tags/v")
        source, upload = ref, True
    elif event_name == "workflow_dispatch":
        if ref != "refs/heads/main":
            raise ValueError("Run the manual release workflow from main")
        version = version.removeprefix("v")
        source = "HEAD" if dry_run else f"refs/tags/v{version}"
        upload = not dry_run
    else:
        raise ValueError(f"Unsupported release event: {event_name}")
    if not re.fullmatch(
        r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)"
        r"(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?",
        version,
    ):
        raise ValueError(f"Invalid release version: {version!r}")
    return source, version, upload


def workspace_packages(metadata, version):
    version = version.removeprefix("v")
    members = set(metadata["workspace_members"])
    packages = {
        p["name"]: p
        for p in metadata["packages"]
        if p["id"] in members and p.get("publish") != []
    }
    if not packages:
        raise ValueError("No publishable workspace packages")
    mismatched = [
        f"{name}={p['version']}"
        for name, p in packages.items()
        if base_version(p["version"]) != version
    ]
    if mismatched:
        raise ValueError(f"Requested version {version} does not match: {', '.join(mismatched)}")
    return packages


def internal_dependencies(package, packages):
    return {d["name"] for d in package["dependencies"] if d["name"] in packages}


def publish_order(packages):
    ordered, visiting, visited = [], set(), set()

    def visit(name):
        if name in visited:
            return
        if name in visiting:
            raise ValueError(f"Dependency cycle involving {name}")
        visiting.add(name)
        for dependency in sorted(internal_dependencies(packages[name], packages)):
            visit(dependency)
        visiting.remove(name)
        visited.add(name)
        ordered.append(name)

    # The build helper has no dependencies, but should be released after its native packages.
    for name in sorted(packages, key=lambda name: (name == "oldwin", name)):
        visit(name)
    return ordered


def find_published_version(entries, version):
    """Find an existing published entry occupying the same SemVer precedence (ignoring +build)."""
    target_base = base_version(version)
    matched = None
    for entry in entries:
        num = entry.get("num") if "num" in entry else entry.get("vers")
        if num is None or base_version(num) != target_base:
            continue
        candidate = {"num": num, "yanked": bool(entry.get("yanked", False))}
        if candidate["num"] != version or candidate["yanked"]:
            return candidate
        matched = candidate
    return matched


def pending_packages(packages, published):
    pending = []
    for name in publish_order(packages):
        existing = published[name]
        if existing is None:
            pending.append(name)
        elif existing["num"] != packages[name]["version"] or existing["yanked"]:
            raise ValueError(f"Cannot reuse published version of {name}: mismatched or yanked")
    return pending


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read().decode("utf-8")


def crate_index_path(name):
    lower = name.lower()
    if len(lower) < 3:
        return f"{len(lower)}/{lower}"
    if len(lower) == 3:
        return f"3/{lower[0]}/{lower}"
    return f"{lower[:2]}/{lower[2:4]}/{lower}"


def fetch_index(name):
    try:
        return fetch(f"https://index.crates.io/{crate_index_path(name)}")
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return ""
        raise


def published_version(name, version, check_api=True):
    index_entries = [json.loads(line) for line in fetch_index(name).splitlines() if line.strip()]
    indexed = find_published_version(index_entries, version)
    if not check_api:
        return indexed

    url = f"https://crates.io/api/v1/crates/{urllib.parse.quote(name, safe='')}"
    try:
        api_entries = json.loads(fetch(url)).get("versions", [])
    except urllib.error.HTTPError as error:
        if error.code == 404:
            api_entries = []
        else:
            raise
    from_api = find_published_version(api_entries, version)
    if from_api is not None and (from_api["num"] != version or from_api["yanked"]):
        return from_api
    if indexed is not None and (indexed["num"] != version or indexed["yanked"]):
        return indexed
    return from_api or indexed


def require_indexed(name, version, index_text):
    for line in index_text.splitlines():
        entry = json.loads(line)
        if entry["vers"] == version and not entry["yanked"]:
            return
    raise ValueError(
        f"crates.io has not indexed {name} {version}; retry after registry indexing recovers"
    )


def check_dependency_index(name, version):
    require_indexed(name, version, fetch_index(name))


def run(version, upload):
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--locked", "--format-version=1"], cwd=ROOT
    ))
    packages = workspace_packages(metadata, version)
    published = {
        name: published_version(name, p["version"], check_api=upload)
        for name, p in packages.items()
    }
    pending = pending_packages(packages, published)
    if not upload:
        subprocess.run(
            ["cargo", "publish", "--workspace", "--dry-run", "--locked"], cwd=ROOT, check=True
        )
        print(
            f"Dry run completed (already published: {len(packages) - len(pending)}, "
            f"pending: {len(pending)}); no crates were uploaded.",
            flush=True,
        )
        return

    print(f"Already published: {len(packages) - len(pending)}; remaining: {len(pending)}", flush=True)
    for name in pending:
        for dependency in sorted(internal_dependencies(packages[name], packages)):
            check_dependency_index(dependency, packages[dependency]["version"])
        print(f"Publishing {name} {packages[name]['version']}", flush=True)
        subprocess.run(["cargo", "publish", "-p", name, "--locked"], cwd=ROOT, check=True)
    print("All requested package versions have been uploaded to crates.io.", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True, help="Expected release version, e.g. 0.2.2")
    parser.add_argument("--publish", action="store_true", help="Upload missing versions (default: dry run)")
    args = parser.parse_args()
    try:
        run(args.version, args.publish)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Publish failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
