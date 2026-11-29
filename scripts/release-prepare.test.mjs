import { describe, expect, it } from "vitest";
import {
  formatLocalDate,
  formatNextSteps,
  rewriteChangelog,
} from "./release-prepare.mjs";

const CHANGELOG = `# Changelog

All notable changes to contaman are documented here.

## [Unreleased]

### Added

- Inicio is the start view.

### Fixed

- A copy of the database is made before migrating it.

## [1.3.0] - 2026-11-29

### Added

- CSV export.
`;

describe("formatLocalDate", () => {
  it("writes the local date as YYYY-MM-DD with padded parts", () => {
    expect(formatLocalDate(new Date(2026, 0, 5))).toBe("2026-01-05");
    expect(formatLocalDate(new Date(2026, 10, 30))).toBe("2026-11-30");
  });
});

describe("rewriteChangelog", () => {
  it("turns Unreleased into the version section and opens an empty one", () => {
    expect(rewriteChangelog(CHANGELOG, "1.4.0", "2026-11-30")).toBe(`# Changelog

All notable changes to contaman are documented here.

## [Unreleased]

## [1.4.0] - 2026-11-30

### Added

- Inicio is the start view.

### Fixed

- A copy of the database is made before migrating it.

## [1.3.0] - 2026-11-29

### Added

- CSV export.
`);
  });

  it("refuses an empty Unreleased section", () => {
    const empty = CHANGELOG.replace(
      "### Added\n\n- Inicio is the start view.\n\n### Fixed\n\n- A copy of the database is made before migrating it.\n\n",
      "",
    );
    expect(() => rewriteChangelog(empty, "1.4.0", "2026-11-30")).toThrow(
      /Unreleased.*empty/,
    );
  });

  it("refuses a section with headings but no entry", () => {
    const headingsOnly = CHANGELOG.replace(
      "- Inicio is the start view.\n\n### Fixed\n\n- A copy of the database is made before migrating it.\n",
      "",
    );
    expect(() => rewriteChangelog(headingsOnly, "1.4.0", "2026-11-30")).toThrow(
      /Unreleased.*empty/,
    );
  });

  it("refuses a changelog without an Unreleased heading", () => {
    expect(() =>
      rewriteChangelog(
        "## [1.3.0] - 2026-11-29\n\n- x\n",
        "1.4.0",
        "2026-11-30",
      ),
    ).toThrow(/Unreleased/);
  });
});

describe("formatNextSteps", () => {
  it("names the pull request, the merge and the tag", () => {
    const nextSteps = formatNextSteps("1.3.0", "1.4.0");

    expect(nextSteps).toContain("1.3.0");
    expect(nextSteps).toContain("1.4.0");
    expect(nextSteps).toContain("pull request");
    expect(nextSteps).toContain("git tag v1.4.0");
    expect(nextSteps).toContain("git push origin v1.4.0");
  });
});
