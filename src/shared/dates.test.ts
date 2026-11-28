import { describe, expect, it } from "vitest";
import { formatDate } from "./dates";

describe("formatDate", () => {
  it("shows an ISO date as dd/mm/yyyy", () => {
    expect(formatDate("2026-11-27")).toBe("27/11/2026");
  });

  it("keeps the leading zeros of a single-digit day and month", () => {
    expect(formatDate("2026-03-05")).toBe("05/03/2026");
  });

  it("formats both ends of a year boundary", () => {
    expect(formatDate("2025-12-31")).toBe("31/12/2025");
    expect(formatDate("2026-01-01")).toBe("01/01/2026");
  });
});
