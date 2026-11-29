import { fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../api";
import App from "../App";

vi.mock("../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../api")>()),
  listAccounts: vi.fn(),
  accountBalances: vi.fn(),
  listCategories: vi.fn(),
  listMovements: vi.fn(),
  createMovement: vi.fn(),
  monthlySummary: vi.fn(),
  backupStatus: vi.fn(),
}));

const accounts: api.Account[] = [
  { id: 1, name: "Cuenta corriente", openingBalance: 0, archived: false },
  { id: 2, name: "Ahorro", openingBalance: 0, archived: false },
  { id: 3, name: "Efectivo", openingBalance: 0, archived: false },
  { id: 4, name: "Cuenta antigua", openingBalance: 0, archived: true },
];
const categories: api.Category[] = [
  { id: 1, name: "Alimentación", kind: "expense", archived: false },
  { id: 3, name: "Nómina", kind: "income", archived: false },
];

let movements: api.Movement[];
let balance: number;

const gasto = (id: number, accountId: number): api.Movement => ({
  id,
  date: "2026-11-01",
  amount: 100,
  note: `gasto ${id}`,
  kind: { type: "gasto", accountId, categoryId: 1 },
});

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 10, 28, 12));
  movements = [gasto(1, 1)];
  balance = 1000;

  vi.mocked(api.backupStatus).mockResolvedValue({
    folder: "/Volumes/disco/contaman",
    backups: [],
    listError: null,
    lastAutomatic: null,
  });
  vi.mocked(api.listAccounts).mockImplementation((listing) =>
    Promise.resolve(accounts.filter((a) => listing === "all" || !a.archived)),
  );
  vi.mocked(api.listCategories).mockImplementation((listing) =>
    Promise.resolve(categories.filter((c) => listing === "all" || !c.archived)),
  );
  vi.mocked(api.listMovements).mockImplementation(() =>
    Promise.resolve([...movements]),
  );
  vi.mocked(api.accountBalances).mockImplementation(() =>
    Promise.resolve(accounts.map((a) => ({ accountId: a.id, balance }))),
  );
  vi.mocked(api.monthlySummary).mockImplementation(() =>
    Promise.resolve({
      income: 0,
      expenses: balance,
      net: -balance,
      adjustments: 0,
      categories: [
        {
          categoryId: 1,
          name: "Alimentación",
          kind: "expense",
          total: balance,
        },
      ],
    }),
  );
  vi.mocked(api.createMovement).mockImplementation((data) => {
    const created = { id: 99, ...data };
    movements = [created, ...movements];
    balance = 55500;
    return Promise.resolve(created);
  });
});

afterEach(() => {
  vi.resetAllMocks();
  vi.useRealTimers();
});

async function openView(name: string, ready: string | RegExp) {
  render(<App />);
  // The app opens on Inicio, so every case goes to its section from the sidebar (R49).
  fireEvent.click(screen.getByRole("button", { name }));
  await screen.findByText(ready);
}

async function pressN(init: KeyboardEventInit = {}) {
  fireEvent.keyDown(document.body, { key: "n", ...init });
  return screen.findByRole("dialog", { name: "Nuevo movimiento" });
}

const field = (form: HTMLElement, label: string) =>
  within(form).getByLabelText(label) as HTMLInputElement | HTMLSelectElement;

describe("N opens the gasto form from any view (R35)", () => {
  it("shows the Concepto field right after Importe", async () => {
    await openView("Cuentas", "Cuenta corriente");
    const dialog = await pressN();

    const concepto = field(dialog, "Concepto (opcional)");
    expect(
      field(dialog, "Importe (€)").compareDocumentPosition(concepto) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });

  it.each([
    ["Cuentas", "Cuenta corriente"],
    ["Movimientos", "gasto 1"],
    ["Resumen mensual", "Gastos por categoría"],
    ["Categorías", "Alimentación"],
  ])("on %s, with today's date and the gasto type", async (name, ready) => {
    await openView(name, ready);

    const dialog = await pressN();

    expect(field(dialog, "Fecha").value).toBe("2026-11-28");
    expect(
      (within(dialog).getByRole("radio", { name: "Gasto" }) as HTMLInputElement)
        .checked,
    ).toBe(true);
    expect(screen.getByRole("heading", { name, level: 1 })).toBeTruthy();
  });

  it("also accepts a capital N", async () => {
    await openView("Movimientos", "gasto 1");

    expect(await pressN({ key: "N", shiftKey: true })).toBeTruthy();
  });
});

describe("the last account used is preselected (R37)", () => {
  async function preselected() {
    const dialog = await pressN();
    return field(dialog, "Cuenta").value;
  }

  it("is the account of the highest-id gasto or ingreso", async () => {
    movements = [
      {
        id: 7,
        date: "2026-11-02",
        amount: 100,
        note: null,
        kind: { type: "ingreso", accountId: 3, categoryId: 3 },
      },
      gasto(9, 2),
      gasto(5, 1),
    ];
    await openView("Movimientos", "gasto 9");

    expect(await preselected()).toBe("2");
  });

  it("is the origin of the latest transfer when it is the newest", async () => {
    movements = [
      {
        id: 8,
        date: "2026-10-02",
        amount: 100,
        note: "traspaso",
        kind: {
          type: "transferencia",
          originAccountId: 3,
          destinationAccountId: 2,
        },
      },
      gasto(5, 1),
    ];
    await openView("Movimientos", "traspaso");

    expect(await preselected()).toBe("3");
  });

  it("ignores ajustes", async () => {
    movements = [
      {
        id: 10,
        date: "2026-11-03",
        amount: -50,
        note: "cuadre",
        kind: { type: "ajuste", accountId: 3 },
      },
      gasto(5, 2),
    ];
    await openView("Movimientos", "cuadre");

    expect(await preselected()).toBe("2");
  });

  it("preselects nothing when the last account is archived", async () => {
    movements = [gasto(9, 4), gasto(5, 1)];
    await openView("Movimientos", "gasto 9");

    expect(await preselected()).toBe("");
  });

  it("preselects nothing when there are no movements", async () => {
    movements = [];
    await openView("Movimientos", "No hay movimientos todavía.");

    expect(await preselected()).toBe("");
  });
});

describe("N is ignored when it would be typing or a shortcut", () => {
  it("while a text field has the focus", async () => {
    await openView("Movimientos", "gasto 1");
    const search = screen.getByRole("searchbox");
    search.focus();

    fireEvent.keyDown(search, { key: "n" });

    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("while a select has the focus", async () => {
    await openView("Movimientos", "gasto 1");
    const select = screen.getAllByRole("combobox")[0];
    if (!select) throw new Error("no select in the view");
    select.focus();

    fireEvent.keyDown(select, { key: "n" });

    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("while a dialog is open", async () => {
    await openView("Movimientos", "gasto 1");
    fireEvent.click(screen.getByRole("button", { name: "Nuevo movimiento" }));
    const dialog = screen.getByRole("dialog", { name: "Nuevo movimiento" });

    fireEvent.keyDown(dialog, { key: "n" });

    expect(screen.getAllByRole("dialog")).toHaveLength(1);
  });

  it.each([{ metaKey: true }, { ctrlKey: true }, { altKey: true }])(
    "with a modifier key (%o)",
    async (modifier) => {
      await openView("Movimientos", "gasto 1");

      fireEvent.keyDown(document.body, { key: "n", ...modifier });

      expect(screen.queryByRole("dialog")).toBeNull();
    },
  );
});

describe("saving the quick entry", () => {
  async function fillAmount(dialog: HTMLElement, value: string) {
    fireEvent.change(field(dialog, "Importe (€)"), { target: { value } });
  }

  it("saves with Enter, creating one gasto with the defaults", async () => {
    movements = [gasto(5, 2)];
    await openView("Movimientos", "gasto 5");
    const dialog = await pressN();
    await fillAmount(dialog, "12,50");

    fireEvent.submit(within(dialog).getByRole("button", { name: /Guardar/ }));
    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    expect(api.createMovement).toHaveBeenCalledTimes(1);
    expect(api.createMovement).toHaveBeenCalledWith({
      date: "2026-11-28",
      amount: 1250,
      note: null,
      kind: { type: "gasto", accountId: 2, categoryId: 1 },
    });
  });

  it("saves when Enter is pressed in a select", async () => {
    await openView("Movimientos", "gasto 1");
    const dialog = await pressN();
    await fillAmount(dialog, "3");

    fireEvent.keyDown(field(dialog, "Cuenta"), { key: "Enter" });
    await vi.waitFor(() => expect(api.createMovement).toHaveBeenCalledTimes(1));
  });

  it("keeps the form open with the message when the amount is invalid", async () => {
    await openView("Movimientos", "gasto 1");
    const dialog = await pressN();
    await fillAmount(dialog, "0");

    fireEvent.submit(within(dialog).getByRole("button", { name: /Guardar/ }));

    expect(await within(dialog).findByRole("alert")).toBeTruthy();
    expect(api.createMovement).not.toHaveBeenCalled();
    expect(
      screen.getByRole("dialog", { name: "Nuevo movimiento" }),
    ).toBeTruthy();
  });

  it("keeps the form open when no account is chosen", async () => {
    movements = [];
    await openView("Movimientos", "No hay movimientos todavía.");
    const dialog = await pressN();
    await fillAmount(dialog, "5");

    fireEvent.submit(within(dialog).getByRole("button", { name: /Guardar/ }));

    expect(await within(dialog).findByRole("alert")).toBeTruthy();
    expect(api.createMovement).not.toHaveBeenCalled();
  });

  it.each([
    ["Movimientos", "gasto 1", /cafe rapido/],
    ["Cuentas", "Cuenta corriente", /555,00/],
    ["Resumen mensual", "Gastos por categoría", /555,00/],
  ])("refreshes %s after saving", async (name, ready, expected) => {
    await openView(name, ready);
    const dialog = await pressN();
    fireEvent.change(field(dialog, "Importe (€)"), { target: { value: "12" } });
    fireEvent.change(field(dialog, "Concepto (opcional)"), {
      target: { value: "cafe rapido" },
    });

    fireEvent.submit(within(dialog).getByRole("button", { name: /Guardar/ }));

    expect((await screen.findAllByText(expected)).length).toBeGreaterThan(0);
  });
});

it("shows the shortcut hint in the sidebar", () => {
  render(<App />);

  expect(screen.getByText("N: nuevo gasto")).toBeTruthy();
});
