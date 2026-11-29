import type { Account, Category, Movement } from "../api";
import { formatDate } from "../shared/dates";

// UTF-8 byte order mark: without it Excel reads accents and "ñ" as Windows-1252 (R42).
const BOM = "\uFEFF";
const HEADER = [
  "Fecha",
  "Tipo",
  "Cuenta",
  "Cuenta destino",
  "Categoría",
  "Concepto",
  "Importe",
];

/** Signed amount with decimal comma, no grouping, no symbol: `-64,32`. */
function signedAmount(cents: number): string {
  const abs = Math.abs(cents);
  const text = `${Math.floor(abs / 100)},${String(abs % 100).padStart(2, "0")}`;
  return cents < 0 ? `-${text}` : text;
}

/** The sign comes from the type (R17); only an ajuste carries its own. */
function csvAmount(movement: Movement): string {
  return signedAmount(
    movement.kind.type === "gasto" ? -movement.amount : movement.amount,
  );
}

/** Quotes a field that holds the separator, a quote or a line break (R42). */
function field(value: string): string {
  return /[;"\r\n]/.test(value) ? `"${value.replaceAll('"', '""')}"` : value;
}

/**
 * The CSV text of the movements, in the order received (R41–R42): UTF-8 BOM, header,
 * one `;`-separated CRLF row per movement. Names come from the full lists, so archived
 * accounts and categories keep theirs.
 */
export function buildCsv(
  movements: Movement[],
  accounts: Account[],
  categories: Category[],
): string {
  const accountName = (id: number) =>
    accounts.find((a) => a.id === id)?.name ?? "";
  const categoryName = (id: number) =>
    categories.find((c) => c.id === id)?.name ?? "";

  const rows = movements.map((movement) => {
    const kind = movement.kind;
    const cells = [
      formatDate(movement.date),
      kind.type,
      accountName(
        kind.type === "transferencia" ? kind.originAccountId : kind.accountId,
      ),
      kind.type === "transferencia"
        ? accountName(kind.destinationAccountId)
        : "",
      kind.type === "gasto" || kind.type === "ingreso"
        ? categoryName(kind.categoryId)
        : "",
      movement.note ?? "",
      csvAmount(movement),
    ];
    return cells.map(field).join(";");
  });

  return `${BOM}${[HEADER.join(";"), ...rows].join("\r\n")}\r\n`;
}
