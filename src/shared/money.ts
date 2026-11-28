// Money helpers: amounts are integer cents (R2); text is formatted and parsed as strings,
// never through floating-point arithmetic on user input.

const MINUS = "−";

/** Formats cents as es-ES euros, e.g. `1.234,56 €` (non-breaking space), `−3,60 €`. */
export function formatCents(cents: number): string {
  const sign = cents < 0 ? MINUS : "";
  const abs = Math.abs(cents);
  const euros = String(Math.floor(abs / 100)).replace(
    /\B(?=(\d{3})+(?!\d))/g,
    ".",
  );
  return `${sign}${euros},${twoDigits(abs % 100)}\u00a0€`;
}

/** Formats cents as the text of an input field: `1234,56`, no grouping, `-` for negatives. */
export function centsToInput(cents: number): string {
  const sign = cents < 0 ? "-" : "";
  const abs = Math.abs(cents);
  return `${sign}${Math.floor(abs / 100)},${twoDigits(abs % 100)}`;
}

function twoDigits(n: number): string {
  return String(n).padStart(2, "0");
}

// Dots group thousands in groups of exactly three digits; the comma starts the decimals.
const GROUPED = /^(\d{1,3}(?:\.\d{3})+)(?:,(\d{1,2}))?$/;
// No grouping; a dot is also accepted as the decimal mark when no comma is used.
const PLAIN = /^(\d+)(?:[,.](\d{1,2}))?$/;

/**
 * Reads an amount typed by the user (`12,50`, `1.234,56`, `-3,60`) as integer cents.
 * Returns `undefined` for anything else: more than two decimals, stray separators,
 * symbols, or a value beyond the safe integer range.
 */
export function parseEuros(input: string): number | undefined {
  const text = input.trim().replace(MINUS, "-");
  const negative = text.startsWith("-");
  const body = negative ? text.slice(1) : text;

  const match = GROUPED.exec(body) ?? PLAIN.exec(body);
  if (!match) return undefined;

  const [, whole = "", fraction = ""] = match;
  const euros = Number(whole.replaceAll(".", ""));
  const cents = euros * 100 + Number(fraction.padEnd(2, "0"));
  if (!Number.isSafeInteger(cents)) return undefined;

  return negative && cents !== 0 ? -cents : cents;
}
