// `pnpm release:check`, also run by CI: package.json, src-tauri/Cargo.toml and
// crates/core/Cargo.toml must carry the same version, or a release would ship a build whose
// tag, changelog and crates disagree.

import { readFileSync } from "node:fs";
import { join } from "node:path";
import process from "node:process";
import { disagreeingVersions, repoRoot, VERSION_FILES } from "./versions.mjs";

const ROOT = repoRoot(import.meta.url);

const versions = VERSION_FILES.map(({ file, read }) => ({
  file,
  version: read(readFileSync(join(ROOT, file), "utf8")),
}));
const disagreeing = disagreeingVersions(versions);

if (disagreeing.length === 0) {
  console.log(
    `Version ${versions[0].version}: ${versions.map(({ file }) => file).join(", ")}.`,
  );
} else {
  console.error(
    [
      "The files that hold the app version disagree:",
      ...versions.map(({ file, version }) => `  ${file}: ${version}`),
      "Set all three with `pnpm release:prepare X.Y.Z`.",
    ].join("\n"),
  );
  process.exitCode = 1;
}
