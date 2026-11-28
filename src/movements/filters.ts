import type { Movement } from "../api";
import { normalizeText } from "../shared/text";

export type MovementType = Movement["kind"]["type"];

/** Empty string means "all" for the select filters. Filters combine with AND. */
export interface Filters {
  month: string;
  accountId: string;
  categoryId: string;
  type: "" | MovementType;
  text: string;
}

export const NO_FILTERS: Filters = {
  month: "",
  accountId: "",
  categoryId: "",
  type: "",
  text: "",
};

export function hasFilters(filters: Filters): boolean {
  return (Object.keys(NO_FILTERS) as (keyof Filters)[]).some(
    (key) => filters[key] !== NO_FILTERS[key],
  );
}

/** A transfer belongs to both of its accounts. */
function involvesAccount(movement: Movement, accountId: number): boolean {
  const kind = movement.kind;
  return kind.type === "transferencia"
    ? kind.originAccountId === accountId ||
        kind.destinationAccountId === accountId
    : kind.accountId === accountId;
}

/** Only gastos and ingresos have a category. */
function hasCategory(movement: Movement, categoryId: number): boolean {
  const kind = movement.kind;
  return (
    (kind.type === "gasto" || kind.type === "ingreso") &&
    kind.categoryId === categoryId
  );
}

export function matchesFilters(movement: Movement, filters: Filters): boolean {
  if (filters.month && !movement.date.startsWith(`${filters.month}-`)) {
    return false;
  }
  if (
    filters.accountId &&
    !involvesAccount(movement, Number(filters.accountId))
  ) {
    return false;
  }
  if (
    filters.categoryId &&
    !hasCategory(movement, Number(filters.categoryId))
  ) {
    return false;
  }
  if (filters.type && movement.kind.type !== filters.type) return false;
  const text = normalizeText(filters.text.trim());
  if (text && !normalizeText(movement.note ?? "").includes(text)) return false;
  return true;
}

const MONTH_NAMES = [
  "enero",
  "febrero",
  "marzo",
  "abril",
  "mayo",
  "junio",
  "julio",
  "agosto",
  "septiembre",
  "octubre",
  "noviembre",
  "diciembre",
];

/** The months that have movements, newest first, as `YYYY-MM` plus a label like `noviembre 2026`. */
export function monthOptions(
  movements: Movement[],
): { value: string; label: string }[] {
  const months = [...new Set(movements.map((m) => m.date.slice(0, 7)))].sort();
  return months.reverse().map((value) => {
    const [year, month] = value.split("-");
    return { value, label: `${MONTH_NAMES[Number(month) - 1]} ${year}` };
  });
}
