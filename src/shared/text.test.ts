import { expect, it } from "vitest";
import { normalizeText } from "./text";

it("treats texts that differ only in case or accents as equal", () => {
  expect(normalizeText("CAFÉ Ñandú")).toBe(normalizeText("cafe ñandu"));
});

it("keeps ñ distinct from n, also when it is written decomposed", () => {
  expect(normalizeText("caña")).not.toBe(normalizeText("cana"));
  expect(normalizeText("can\u0303a")).toBe(normalizeText("caña"));
});
