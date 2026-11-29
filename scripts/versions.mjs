// Pure helpers for the release commands (`release:prepare` and `release:check`): reading and
// writing the app version in the three files that carry it, and comparing versions. No I/O,
// so both commands and their tests use the same rules.

import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// package.json is the source of the version; the two crates repeat it (AGENTS.md, "Versions
// and releases"). tauri.conf.json reads package.json, so it is not in this list.
export const VERSION_FILES = [
  {
    file: "package.json",
    read: readPackageJsonVersion,
    write: writePackageJsonVersion,
  },
  {
    file: "src-tauri/Cargo.toml",
    read: readTomlPackageVersion,
    write: writeTomlPackageVersion,
  },
  {
    file: "crates/core/Cargo.toml",
    read: readTomlPackageVersion,
    write: writeTomlPackageVersion,
  },
];

// A release version is plain X.Y.Z: no leading `v`, no pre-release, no leading zeros.
const VERSION_PATTERN = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;

// The repository root of a script in `scripts/`, so the commands work from any directory.
export function repoRoot(scriptUrl) {
  return resolve(dirname(fileURLToPath(scriptUrl)), "..");
}

// Parses X.Y.Z into numbers, or returns null when the text is not a release version.
export function parseVersion(text) {
  const match = VERSION_PATTERN.exec(text);
  if (!match) return null;
  const [major, minor, patch] = match.slice(1).map(Number);
  return { major, minor, patch };
}

// Compares two version strings: negative when `a` is older, positive when newer, 0 when equal.
export function compareVersions(a, b) {
  const left = parseVersion(a);
  const right = parseVersion(b);
  if (!left || !right) {
    throw new Error(`Cannot compare "${a}" and "${b}": both must be X.Y.Z.`);
  }
  for (const part of ["major", "minor", "patch"]) {
    if (left[part] !== right[part]) return left[part] < right[part] ? -1 : 1;
  }
  return 0;
}

// The entries whose version differs from the first one, so an empty list means they all agree.
export function disagreeingVersions(versions) {
  const [first, ...rest] = versions;
  return rest.filter(({ version }) => version !== first.version);
}

export function readPackageJsonVersion(text) {
  const parsed = JSON.parse(text);
  if (typeof parsed.version !== "string") {
    throw new Error('package.json has no top-level "version".');
  }
  return parsed.version;
}

// Replaces the top-level version line only, so the rest of the file keeps its formatting.
export function writePackageJsonVersion(text, version) {
  const lines = text.match(/^ {2}"version": "[^"]*",?$/gm) ?? [];
  if (lines.length !== 1) {
    throw new Error(
      `Expected exactly one top-level "version" line in package.json, found ${lines.length}.`,
    );
  }
  return text.replace(/(^ {2}"version": ")[^"]*(",?$)/m, `$1${version}$2`);
}

export function readTomlPackageVersion(text) {
  const lines = text.split("\n");
  const index = packageVersionLine(lines);
  if (index === -1) {
    throw new Error("No [package] version line found in the TOML file.");
  }
  return /^version\s*=\s*"([^"]*)"/.exec(lines[index])[1];
}

// Replaces the [package] version only: a dependency version (`tauri = { version = "2" }`) or
// a `[package.metadata]` version is a different key and must not move.
export function writeTomlPackageVersion(text, version) {
  const lines = text.split("\n");
  const index = packageVersionLine(lines);
  if (index === -1) {
    throw new Error("No [package] version line found in the TOML file.");
  }
  lines[index] = `version = "${version}"`;
  return lines.join("\n");
}

// Cargo.lock repeats the version of each workspace member. The release command rewrites the
// two lines itself (no cargo run, no network); cargo would otherwise do the same on the next
// build, leaving the lockfile out of step with the manifests in the release pull request.
export function writeLockVersions(text, version) {
  const members = new Set(["contaman", "contaman-core"]);
  const seen = new Set();
  const blocks = text.split("[[package]]").map((block) => {
    const name = /^name = "([^"]*)"$/m.exec(block)?.[1];
    if (!members.has(name) || seen.has(name)) return block;
    seen.add(name);
    const bumped = block.replace(
      /^version = "[^"]*"$/m,
      `version = "${version}"`,
    );
    if (bumped === block) {
      throw new Error(`Cargo.lock has a ${name} block with no version line.`);
    }
    return bumped;
  });
  if (seen.size !== members.size) {
    throw new Error(
      `Expected contaman and contaman-core in Cargo.lock, found ${[...seen].join(", ") || "neither"}.`,
    );
  }
  return blocks.join("[[package]]");
}

// The index of the version line inside the [package] table, or -1 when there is none.
function packageVersionLine(lines) {
  let inPackage = false;
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    if (/^\s*\[/.test(line)) {
      inPackage = line.trim() === "[package]";
      continue;
    }
    if (inPackage && /^version\s*=\s*"/.test(line)) return index;
  }
  return -1;
}
