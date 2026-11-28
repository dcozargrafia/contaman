import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../api";
import AccountsView from "./AccountsView";

vi.mock("../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../api")>()),
  listAccounts: vi.fn(),
  listCategories: vi.fn(),
  accountBalances: vi.fn(),
  accountStatement: vi.fn(),
}));

const accounts: api.Account[] = [
  { id: 1, name: "Cuenta corriente", openingBalance: 100000, archived: false },
  { id: 2, name: "Ahorro", openingBalance: 0, archived: true },
];

const categories: api.Category[] = [
  { id: 10, name: "Nómina", kind: "income", archived: false },
  { id: 11, name: "Comida", kind: "expense", archived: true },
];

function line(
  id: number,
  date: string,
  amount: number,
  note: string | null,
  kind: api.MovementKind,
  other: number | null,
  effect: number,
  balance: number,
): api.StatementLine {
  return {
    movement: { id, date, amount, note, kind },
    otherAccountId: other,
    effect,
    balance,
  };
}

const statement: api.AccountStatement = {
  accountId: 1,
  openingBalance: 100000,
  lines: [
    line(
      1,
      "2026-03-01",
      200000,
      "Nómina de marzo",
      { type: "ingreso", accountId: 1, categoryId: 10 },
      null,
      200000,
      300000,
    ),
    line(
      2,
      "2026-03-02",
      2350,
      "Compra semanal",
      { type: "gasto", accountId: 1, categoryId: 11 },
      null,
      -2350,
      297650,
    ),
    line(
      3,
      "2026-03-03",
      5000,
      null,
      { type: "transferencia", originAccountId: 1, destinationAccountId: 2 },
      2,
      -5000,
      292650,
    ),
    line(
      4,
      "2026-03-31",
      -125,
      "Recuento",
      { type: "ajuste", accountId: 1 },
      null,
      -125,
      292525,
    ),
  ],
};

beforeEach(() => {
  vi.mocked(api.listAccounts).mockImplementation((listing) =>
    Promise.resolve(accounts.filter((a) => listing === "all" || !a.archived)),
  );
  vi.mocked(api.listCategories).mockResolvedValue(categories);
  vi.mocked(api.accountBalances).mockResolvedValue([
    { accountId: 1, balance: 292525 },
    { accountId: 2, balance: 5000 },
  ]);
  vi.mocked(api.accountStatement).mockImplementation((id) =>
    Promise.resolve(
      id === 1 ? statement : { accountId: id, openingBalance: 0, lines: [] },
    ),
  );
});

async function openStatement(name: string) {
  render(<AccountsView />);
  fireEvent.click(await screen.findByRole("button", { name }));
  return screen.findByRole("heading", { name: /Extracto/ });
}

describe("account statement", () => {
  it("shows the account name and the opening balance", async () => {
    await openStatement("Ver extracto Cuenta corriente");

    expect(
      screen.getByRole("heading", { name: "Extracto · Cuenta corriente" }),
    ).toBeTruthy();
    expect(screen.getByText("Saldo inicial")).toBeTruthy();
    expect(screen.getByText(`1.000,00 €`)).toBeTruthy();
    expect(api.accountStatement).toHaveBeenCalledWith(1);
  });

  it("names the note column Concepto", async () => {
    await openStatement("Ver extracto Cuenta corriente");

    expect(screen.getByRole("columnheader", { name: "Concepto" })).toBeTruthy();
    expect(screen.queryByRole("columnheader", { name: "Nota" })).toBeNull();
  });

  it("lists the lines oldest first with date, signed amount and balance after", async () => {
    await openStatement("Ver extracto Cuenta corriente");

    const rows = screen.getAllByRole("row").slice(1);
    expect(rows).toHaveLength(4);
    const first = within(rows[0]);
    expect(first.getByText("01/03/2026")).toBeTruthy();
    expect(first.getByText("ingreso")).toBeTruthy();
    expect(first.getByText("Nómina")).toBeTruthy();
    expect(first.getByText("Nómina de marzo")).toBeTruthy();
    expect(first.getByText(`+2.000,00 €`)).toBeTruthy();
    expect(first.getByText(`3.000,00 €`)).toBeTruthy();

    const second = within(rows[1]);
    expect(second.getByText("02/03/2026")).toBeTruthy();
    expect(second.getByText("Comida")).toBeTruthy();
    expect(second.getByText(`−23,50 €`)).toBeTruthy();
    expect(second.getByText(`2.976,50 €`)).toBeTruthy();

    const ajuste = within(rows[3]);
    expect(ajuste.getByText(`−1,25 €`)).toBeTruthy();
    expect(ajuste.getByText(`2.925,25 €`)).toBeTruthy();
  });

  it("shows the other account, archived or not, on a transfer line", async () => {
    await openStatement("Ver extracto Cuenta corriente");

    const transfer = within(screen.getAllByRole("row")[3]);
    expect(transfer.getByText("transferencia")).toBeTruthy();
    expect(transfer.getByText("Ahorro")).toBeTruthy();
    expect(transfer.getByText(`−50,00 €`)).toBeTruthy();
  });

  it("opens the statement of an archived account", async () => {
    render(<AccountsView />);
    fireEvent.click(await screen.findByLabelText("Mostrar archivadas"));

    fireEvent.click(
      await screen.findByRole("button", { name: "Ver extracto Ahorro" }),
    );

    expect(
      await screen.findByRole("heading", { name: "Extracto · Ahorro" }),
    ).toBeTruthy();
    expect(api.accountStatement).toHaveBeenCalledWith(2);
  });

  it("shows the opening balance and a message when there are no movements", async () => {
    render(<AccountsView />);
    fireEvent.click(await screen.findByLabelText("Mostrar archivadas"));
    fireEvent.click(
      await screen.findByRole("button", { name: "Ver extracto Ahorro" }),
    );

    expect(
      await screen.findByText("Esta cuenta no tiene movimientos."),
    ).toBeTruthy();
    expect(screen.getByText("Saldo inicial")).toBeTruthy();
    expect(screen.queryByRole("table")).toBeNull();
  });

  it("shows the failure and loads again on retry", async () => {
    vi.mocked(api.accountStatement).mockRejectedValueOnce(
      new api.ApiError("database", "boom"),
    );
    render(<AccountsView />);
    fireEvent.click(
      await screen.findByRole("button", {
        name: "Ver extracto Cuenta corriente",
      }),
    );

    expect(await screen.findByRole("alert")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));

    expect(await screen.findByText("Nómina de marzo")).toBeTruthy();
  });

  it("goes back to Cuentas", async () => {
    await openStatement("Ver extracto Cuenta corriente");

    fireEvent.click(screen.getByRole("button", { name: "Volver a Cuentas" }));

    expect(
      await screen.findByRole("heading", { name: "Cuentas" }),
    ).toBeTruthy();
    expect(screen.queryByText("Saldo inicial")).toBeNull();
  });
});
