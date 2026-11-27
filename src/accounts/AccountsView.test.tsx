import { fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../api";
import AccountsView from "./AccountsView";

vi.mock("../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../api")>()),
  listAccounts: vi.fn(),
  accountBalances: vi.fn(),
  createAccount: vi.fn(),
  editAccount: vi.fn(),
  archiveAccount: vi.fn(),
  unarchiveAccount: vi.fn(),
  adjustBalance: vi.fn(),
}));

const NBSP = "\u00a0";

let accounts: api.Account[];
let balances: Record<number, number>;

// An in-memory stand-in for the Rust core, so the view's refresh after each mutation
// is observable through what it renders.
beforeEach(() => {
  accounts = [
    {
      id: 1,
      name: "Cuenta corriente",
      openingBalance: 100000,
      archived: false,
    },
    { id: 2, name: "Ahorro", openingBalance: 850000, archived: false },
    { id: 3, name: "Efectivo", openingBalance: 15000, archived: false },
    { id: 4, name: "Cuenta antigua", openingBalance: 0, archived: true },
  ];
  balances = { 1: 123456, 2: 850000, 3: 8740, 4: 0 };

  vi.mocked(api.listAccounts).mockImplementation((listing) =>
    Promise.resolve(accounts.filter((a) => listing === "all" || !a.archived)),
  );
  vi.mocked(api.accountBalances).mockImplementation(() =>
    Promise.resolve(
      accounts.map((a) => ({ accountId: a.id, balance: balances[a.id] ?? 0 })),
    ),
  );
  vi.mocked(api.archiveAccount).mockImplementation((id) => {
    accounts = accounts.map((a) =>
      a.id === id ? { ...a, archived: true } : a,
    );
    return Promise.resolve();
  });
  vi.mocked(api.unarchiveAccount).mockImplementation((id) => {
    accounts = accounts.map((a) =>
      a.id === id ? { ...a, archived: false } : a,
    );
    return Promise.resolve();
  });
  vi.mocked(api.createAccount).mockImplementation((name, openingBalance) => {
    const created = { id: 5, name, openingBalance, archived: false };
    accounts = [...accounts, created];
    balances[5] = openingBalance;
    return Promise.resolve(created);
  });
});

afterEach(() => {
  vi.resetAllMocks();
  vi.useRealTimers();
});

function row(name: string) {
  return screen.getByRole("row", { name: new RegExp(name) });
}

describe("AccountsView", () => {
  it("shows active accounts with formatted balances and their total", async () => {
    render(<AccountsView />);

    expect(await screen.findByText("Cuenta corriente")).toBeTruthy();
    expect(
      within(row("Cuenta corriente")).getByText("1.234,56 €"),
    ).toBeTruthy();
    expect(within(row("Ahorro")).getByText("8.500,00 €")).toBeTruthy();
    expect(within(row("Efectivo")).getByText("87,40 €")).toBeTruthy();
    expect(screen.getByText("Total en cuentas activas")).toBeTruthy();
    expect(screen.getByText("9.821,96 €")).toBeTruthy();
    expect(screen.queryByText("Cuenta antigua")).toBeNull();
  });

  it("shows archived accounts, marked, only when asked, without counting them in the total", async () => {
    balances[4] = 5000;
    render(<AccountsView />);
    await screen.findByText("Ahorro");

    fireEvent.click(screen.getByLabelText("Mostrar archivadas"));

    expect(await screen.findByText("Cuenta antigua")).toBeTruthy();
    expect(within(row("Cuenta antigua")).getByText("Archivada")).toBeTruthy();
    expect(within(row("Cuenta antigua")).getByText("50,00 €")).toBeTruthy();
    expect(screen.getByText("9.821,96 €")).toBeTruthy();
  });

  it("shows an error with a retry when the accounts cannot be loaded", async () => {
    vi.mocked(api.listAccounts).mockRejectedValueOnce(
      new api.ApiError("startup_failed", "boom"),
    );
    render(<AccountsView />);

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("no se pudo abrir");

    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));

    expect(await screen.findByText("Ahorro")).toBeTruthy();
  });

  it("creates an account in cents and lists it", async () => {
    render(<AccountsView />);
    await screen.findByText("Ahorro");

    fireEvent.click(screen.getByRole("button", { name: "Nueva cuenta" }));
    const dialog = screen.getByRole("dialog", { name: "Nueva cuenta" });
    fireEvent.change(within(dialog).getByLabelText("Nombre"), {
      target: { value: "Viajes" },
    });
    fireEvent.change(within(dialog).getByLabelText("Saldo inicial (€)"), {
      target: { value: "1.250,50" },
    });
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Crear cuenta" }),
    );

    expect(await screen.findByText("Viajes")).toBeTruthy();
    expect(api.createAccount).toHaveBeenCalledWith("Viajes", 125050);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("keeps the dialog open and the list unchanged when the name is duplicated", async () => {
    vi.mocked(api.createAccount).mockRejectedValueOnce(
      new api.ApiError("duplicate_name", "duplicate"),
    );
    render(<AccountsView />);
    await screen.findByText("Ahorro");

    fireEvent.click(screen.getByRole("button", { name: "Nueva cuenta" }));
    const dialog = screen.getByRole("dialog", { name: "Nueva cuenta" });
    fireEvent.change(within(dialog).getByLabelText("Nombre"), {
      target: { value: "Ahorro" },
    });
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Crear cuenta" }),
    );

    const alert = await within(dialog).findByRole("alert");
    expect(alert.textContent).toBe(
      "Ya existe una cuenta o categoría con ese nombre",
    );
    expect(screen.getByRole("dialog", { name: "Nueva cuenta" })).toBeTruthy();
    expect(screen.getAllByText("Ahorro")).toHaveLength(1);
  });

  it("rejects an invalid opening balance without calling the API", async () => {
    render(<AccountsView />);
    await screen.findByText("Ahorro");

    fireEvent.click(screen.getByRole("button", { name: "Nueva cuenta" }));
    const dialog = screen.getByRole("dialog", { name: "Nueva cuenta" });
    fireEvent.change(within(dialog).getByLabelText("Nombre"), {
      target: { value: "Viajes" },
    });
    fireEvent.change(within(dialog).getByLabelText("Saldo inicial (€)"), {
      target: { value: "12,345" },
    });
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Crear cuenta" }),
    );

    expect((await within(dialog).findByRole("alert")).textContent).toContain(
      "importe válido",
    );
    expect(api.createAccount).not.toHaveBeenCalled();
  });

  it("closes the dialog without saving when cancelled or on Escape", async () => {
    render(<AccountsView />);
    await screen.findByText("Ahorro");

    fireEvent.click(screen.getByRole("button", { name: "Nueva cuenta" }));
    fireEvent.click(screen.getByRole("button", { name: "Cancelar" }));
    expect(screen.queryByRole("dialog")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Nueva cuenta" }));
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(api.createAccount).not.toHaveBeenCalled();
  });

  it("edits name and opening balance only after a confirmation", async () => {
    vi.mocked(api.editAccount).mockImplementation(
      (id, name, openingBalance) => {
        accounts = accounts.map((a) =>
          a.id === id ? { ...a, name, openingBalance } : a,
        );
        return Promise.resolve({ id, name, openingBalance, archived: false });
      },
    );
    render(<AccountsView />);
    await screen.findByText("Efectivo");

    fireEvent.click(screen.getByRole("button", { name: "Editar Efectivo" }));
    const dialog = screen.getByRole("dialog", { name: "Editar cuenta" });
    expect(
      (within(dialog).getByLabelText("Saldo inicial (€)") as HTMLInputElement)
        .value,
    ).toBe("150,00");
    fireEvent.change(within(dialog).getByLabelText("Nombre"), {
      target: { value: "Cartera" },
    });
    fireEvent.change(within(dialog).getByLabelText("Saldo inicial (€)"), {
      target: { value: "200" },
    });
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Guardar cambios…" }),
    );

    expect(api.editAccount).not.toHaveBeenCalled();
    fireEvent.click(
      await within(dialog).findByRole("button", {
        name: "Confirmar y guardar",
      }),
    );

    expect(await screen.findByText("Cartera")).toBeTruthy();
    expect(api.editAccount).toHaveBeenCalledWith(3, "Cartera", 20000);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("archives an account and unarchives it from the archived list", async () => {
    render(<AccountsView />);
    await screen.findByText("Efectivo");

    fireEvent.click(screen.getByRole("button", { name: "Archivar Efectivo" }));

    await vi.waitFor(() => expect(screen.queryByText("Efectivo")).toBeNull());
    expect(api.archiveAccount).toHaveBeenCalledWith(3);

    fireEvent.click(screen.getByLabelText("Mostrar archivadas"));
    fireEvent.click(
      await screen.findByRole("button", { name: "Desarchivar Efectivo" }),
    );

    await vi.waitFor(() =>
      expect(
        screen.queryByRole("button", { name: "Desarchivar Efectivo" }),
      ).toBeNull(),
    );
    expect(api.unarchiveAccount).toHaveBeenCalledWith(3);
    expect(screen.getByText("Efectivo")).toBeTruthy();
  });

  it("shows a Spanish message when archiving fails", async () => {
    vi.mocked(api.archiveAccount).mockRejectedValueOnce(
      new api.ApiError("not_found", "gone"),
    );
    render(<AccountsView />);
    await screen.findByText("Efectivo");

    fireEvent.click(screen.getByRole("button", { name: "Archivar Efectivo" }));

    expect((await screen.findByRole("alert")).textContent).toContain(
      "No se encontró",
    );
  });

  it("does not allow adjusting an archived account", async () => {
    render(<AccountsView />);
    await screen.findByText("Ahorro");
    fireEvent.click(screen.getByLabelText("Mostrar archivadas"));

    const button = await screen.findByRole("button", {
      name: "Ajustar saldo Cuenta antigua",
    });

    expect((button as HTMLButtonElement).disabled).toBe(true);
  });

  it("adjusts the balance to the real one, in cents and dated today", async () => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(new Date(2026, 10, 27, 12));
    vi.mocked(api.adjustBalance).mockImplementation(() => {
      balances[3] = 9000;
      return Promise.resolve({
        id: 9,
        date: "2026-11-27",
        amount: 260,
        note: null,
        kind: { type: "ajuste", accountId: 3 },
      });
    });
    render(<AccountsView />);
    await vi.waitFor(() => expect(screen.getByText("Efectivo")).toBeTruthy());

    fireEvent.click(
      screen.getByRole("button", { name: "Ajustar saldo Efectivo" }),
    );
    const dialog = screen.getByRole("dialog", {
      name: "Ajustar saldo · Efectivo",
    });
    fireEvent.change(within(dialog).getByLabelText("Saldo real (€)"), {
      target: { value: "90" },
    });
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Crear ajuste" }),
    );

    await vi.waitFor(() =>
      expect(within(row("Efectivo")).getByText("90,00 €")).toBeTruthy(),
    );
    expect(api.adjustBalance).toHaveBeenCalledWith(3, 9000, "2026-11-27");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("tells the user when the real balance already matches", async () => {
    vi.mocked(api.adjustBalance).mockResolvedValue(null);
    render(<AccountsView />);
    await screen.findByText("Efectivo");

    fireEvent.click(
      screen.getByRole("button", { name: "Ajustar saldo Efectivo" }),
    );
    const dialog = screen.getByRole("dialog", {
      name: "Ajustar saldo · Efectivo",
    });
    expect(
      (within(dialog).getByLabelText("Saldo real (€)") as HTMLInputElement)
        .value,
    ).toBe("87,40");
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Crear ajuste" }),
    );

    expect((await within(dialog).findByRole("status")).textContent).toBe(
      "El saldo real coincide con el calculado: no se creó ningún ajuste.",
    );
    expect(within(dialog).queryByRole("alert")).toBeNull();

    fireEvent.click(within(dialog).getByRole("button", { name: "Cerrar" }));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("renders money with a non-breaking space before the euro sign", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([
      { id: 1, name: "Solo", openingBalance: 0, archived: false },
    ]);
    vi.mocked(api.accountBalances).mockResolvedValue([
      { accountId: 1, balance: 8740 },
    ]);
    render(<AccountsView />);

    const cells = await screen.findAllByText("87,40 €");
    expect(cells[0]?.textContent).toBe(`87,40${NBSP}€`);
  });
});
