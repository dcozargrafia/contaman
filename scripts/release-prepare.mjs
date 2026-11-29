// `pnpm release:prepare X.Y.Z`: everything a release needs before the tag, in one command.
// It sets the version in package.json, both Cargo.toml files and Cargo.lock, moves the
// CHANGELOG `Unreleased` entries into the new version's section, and prints the next steps.
// It runs no git command and touches nothing else; the pull request, the merge and the tag
// stay manual (AGENTS.md, "Versions and releases").

import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import {
  compareVersions,
  disagreeingVersions,
  parseVersion,
  repoRoot,
  VERSION_FILES,
  writeLockVersions,
} from "./versions.mjs";

const ROOT = repoRoot(import.meta.url);

// The local date as YYYY-MM-DD, the form the CHANGELOG uses.
export function formatLocalDate(date) {
  const pad = (value) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

// Renames `## [Unreleased]` to `## [version] - date` and opens a new empty Unreleased
// section above it. An empty Unreleased section is refused: it would publish a version with
// no notes.
export function rewriteChangelog(text, version, date) {
  const lines = text.split("\n");
  const headingIndex = lines.findIndex((line) =>
    /^## \[Unreleased\]\s*$/.test(line),
  );
  if (headingIndex === -1) {
    throw new Error("CHANGELOG.md has no `## [Unreleased]` heading.");
  }

  let sectionEnd = lines.length;
  for (let index = headingIndex + 1; index < lines.length; index += 1) {
    if (/^## /.test(lines[index])) {
      sectionEnd = index;
      break;
    }
  }

  const body = lines.slice(headingIndex + 1, sectionEnd);
  const hasEntry = body.some(
    (line) => line.trim() !== "" && !line.startsWith("###"),
  );
  if (!hasEntry) {
    throw new Error(
      "The `## [Unreleased]` section in CHANGELOG.md is empty: add at least one line before releasing.",
    );
  }

  return [
    ...lines.slice(0, headingIndex),
    "## [Unreleased]",
    "",
    `## [${version}] - ${date}`,
    ...body,
    ...lines.slice(sectionEnd),
  ].join("\n");
}

// The manual steps left after the command, printed at the end.
export function formatNextSteps(current, version) {
  return `contaman ${version} prepared (was ${current}).

Next steps:
  1. Read the CHANGELOG.md section of ${version} and open the pull request.
  2. Merge it to main.
  3. git tag v${version} && git push origin v${version}`;
}

function fail(message) {
  console.error(message);
  process.exitCode = 1;
}

function main(argv) {
  if (argv.length !== 1) {
    return fail("Usage: pnpm release:prepare X.Y.Z (for example 1.4.0)");
  }
  const [requested] = argv;
  if (!parseVersion(requested)) {
    return fail(
      `"${requested}" is not a version: expected X.Y.Z, like 1.4.0 (no "v", no pre-release).`,
    );
  }

  const files = new Map(
    VERSION_FILES.map(({ file }) => [
      file,
      readFileSync(join(ROOT, file), "utf8"),
    ]),
  );
  files.set("CHANGELOG.md", readFileSync(join(ROOT, "CHANGELOG.md"), "utf8"));
  files.set("Cargo.lock", readFileSync(join(ROOT, "Cargo.lock"), "utf8"));

  const versions = VERSION_FILES.map(({ file, read }) => ({
    file,
    version: read(files.get(file)),
  }));
  const disagreeing = disagreeingVersions(versions);
  if (disagreeing.length > 0) {
    return fail(
      [
        "The three files that hold the app version disagree:",
        ...versions.map(({ file, version }) => `  ${file}: ${version}`),
        "Run `pnpm release:check`, fix them, and run the command again.",
      ].join("\n"),
    );
  }

  const current = versions[0].version;
  if (compareVersions(requested, current) <= 0) {
    return fail(
      `${requested} must be greater than the current version ${current}.`,
    );
  }

  // Everything is computed before the first write, so a refusal leaves every file untouched.
  let updates;
  try {
    updates = VERSION_FILES.map(({ file, write }) => [
      file,
      write(files.get(file), requested),
    ]);
    updates.push([
      "CHANGELOG.md",
      rewriteChangelog(
        files.get("CHANGELOG.md"),
        requested,
        formatLocalDate(new Date()),
      ),
    ]);
    updates.push([
      "Cargo.lock",
      writeLockVersions(files.get("Cargo.lock"), requested),
    ]);
  } catch (error) {
    return fail(error instanceof Error ? error.message : String(error));
  }

  for (const [file, text] of updates) {
    writeFileSync(join(ROOT, file), text);
  }
  console.log(formatNextSteps(current, requested));
}

if (
  process.argv[1] &&
  resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
  main(process.argv.slice(2));
}
