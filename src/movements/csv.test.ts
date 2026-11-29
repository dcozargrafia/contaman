import { describe, expect, it } from "vitest";
import type { Account, Category, Movement } from "../api";
import { buildCsv } from "./csv";

const accounts: Account[] = [
  { id: 1, name: "Cuenta corriente", openingBalance: 0, archived: false },
  { id: 2, name: "Ahorro", openingBalance: 0, archived: false },
  { id: 3, name: "Cuenta antigua", openingBalance: 0, archived: true },
];
const categories: Category[] = [
  { id: 1, name: "Alimentación", kind: "expense", archived: false },
  { id: 2, name: "Nómina", kind: "income", archived: false },
  { id: 3, name: "Gimnasio", kind: "expense", archived: true },
];

const BOM = "\uFEFF";
const HEADER = "Fecha;Tipo;Cuenta;Cuenta destino;Categoría;Concepto;Importe";

function csvOf(...movements: Movement[]): string[] {
  const text = buildCsv(movements, accounts, categories);
  expect(text.startsWith(BOM)).toBe(true);
  expect(text.endsWith("\r\n")).toBe(true);
  return text.slice(BOM.length, -2).split("\r\n");
}

describe("buildCsv", () => {
  it("is only the header, after a UTF-8 BOM, for an empty list", () => {
    expect(buildCsv([], accounts, categories)).toBe(`${BOM}${HEADER}\r\n`);
  });

  it("writes a gasto with a negative amount, decimal comma and dd/mm/yyyy date", () => {
    const lines = csvOf({
      id: 1,
      date: "2026-11-27",
      amount: 6432,
      note: "Compra semanal",
      kind: { type: "gasto", accountId: 1, categoryId: 1 },
    });
    expect(lines).toEqual([
      HEADER,
      "27/11/2026;gasto;Cuenta corriente;;Alimentación;Compra semanal;-64,32",
    ]);
  });

  it("writes an ingreso with a positive amount and no thousands separator", () => {
    const [, line] = csvOf({
      id: 1,
      date: "2026-11-20",
      amount: 123456,
      note: "Proyecto",
      kind: { type: "ingreso", accountId: 1, categoryId: 2 },
    });
    expect(line).toBe(
      "20/11/2026;ingreso;Cuenta corriente;;Nómina;Proyecto;1234,56",
    );
  });

  it("writes a transferencia with origin, destination, no category and a positive amount", () => {
    const [, line] = csvOf({
      id: 1,
      date: "2026-11-25",
      amount: 30000,
      note: null,
      kind: {
        type: "transferencia",
        originAccountId: 1,
        destinationAccountId: 2,
      },
    });
    expect(line).toBe(
      "25/11/2026;transferencia;Cuenta corriente;Ahorro;;;300,00",
    );
  });

  it("writes an ajuste with its own sign", () => {
    const lines = csvOf(
      {
        id: 1,
        date: "2026-11-24",
        amount: -360,
        note: "Cuadre",
        kind: { type: "ajuste", accountId: 2 },
      },
      {
        id: 2,
        date: "2026-11-24",
        amount: 5,
        note: null,
        kind: { type: "ajuste", accountId: 2 },
      },
    );
    expect(lines.slice(1)).toEqual([
      "24/11/2026;ajuste;Ahorro;;;Cuadre;-3,60",
      "24/11/2026;ajuste;Ahorro;;;;0,05",
    ]);
  });

  it("keeps the names of archived accounts and categories", () => {
    const [, line] = csvOf({
      id: 1,
      date: "2026-11-10",
      amount: 5000,
      note: "Cuota",
      kind: { type: "gasto", accountId: 3, categoryId: 3 },
    });
    expect(line).toBe("10/11/2026;gasto;Cuenta antigua;;Gimnasio;Cuota;-50,00");
  });

  it("quotes fields with a separator, a quote or a line break, doubling the quotes", () => {
    const text = buildCsv(
      [
        {
          id: 1,
          date: "2026-11-27",
          amount: 100,
          note: 'Cena; "La Esquina"\nsegunda línea',
          kind: { type: "gasto", accountId: 1, categoryId: 1 },
        },
      ],
      accounts,
      categories,
    );
    expect(text).toContain(';"Cena; ""La Esquina""\nsegunda línea";-1,00\r\n');
  });

  it("keeps the order of the movements it receives", () => {
    const lines = csvOf(
      {
        id: 2,
        date: "2026-11-02",
        amount: 100,
        note: "B",
        kind: { type: "gasto", accountId: 1, categoryId: 1 },
      },
      {
        id: 1,
        date: "2026-11-01",
        amount: 100,
        note: "A",
        kind: { type: "gasto", accountId: 1, categoryId: 1 },
      },
    );
    expect(lines[1]).toContain(";B;");
    expect(lines[2]).toContain(";A;");
  });
});
