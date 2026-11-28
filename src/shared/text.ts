// Text comparison keys. Same rule as the core's names (R21): case and accents are ignored,
// except ñ, which is its own letter.

const ENYE = "ñ";
// A private-use character that survives accent stripping, to protect ñ from the NFD split.
const ENYE_PLACEHOLDER = "\ue000";

/** Lowercases and strips accents so two texts can be compared; ñ stays distinct from n. */
export function normalizeText(text: string): string {
  return text
    .toLowerCase()
    .normalize("NFC")
    .replaceAll(ENYE, ENYE_PLACEHOLDER)
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .replaceAll(ENYE_PLACEHOLDER, ENYE);
}
