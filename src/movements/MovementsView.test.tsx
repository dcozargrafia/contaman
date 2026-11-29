import { fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../api";
import MovementsView from "./MovementsView";

vi.mock("../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../api")>()),
  listMovements: vi.fn(),
  createMovement: vi.fn(),
  editMovement: vi.fn(),
  deleteMovement: vi.fn(),
  listAccounts: vi.fn(),
  listCategories: vi.fn(),
  exportCsv: vi.fn(),
}));

const accounts: api.Account[] = [
  { id: 1, name: "Cuenta corriente", openingBalance: 0, archived: false },
  { id: 2, name: "Ahorro", openingBalance: 0, archived: false },
  { id: 3, name: "Efectivo", openingBalance: 0, archived: false },
  { id: 4, name: "Cuenta antigua", openingBalance: 0, archived: true },
];
const categories: api.Category[] = [
  { id: 1, name: "Alimentación", kind: "expense", archived: false },
  { id: 2, name: "Ocio", kind: "expense", archived: false },
  { id: 3, name: "Nómina", kind: "income", archived: false },
  { id: 4, name: "Gimnasio", kind: "expense", archived: true },
];

let movements: api.Movement[];

// An in-memory stand-in for the Rust core, so the view's refresh after each mutation
// is observable through what it renders.
beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 10, 27, 12));

  movements = [
    {
      id: 1,
      date: "2026-11-27",
      amount: 6432,
      note: "Compra semanal",
      kind: { type: "gasto", accountId: 1, categoryId: 1 },
    },
    {
      id: 2,
      date: "2026-11-25",
      amount: 30000,
      note: "Ahorro mensual",
      kind: {
        type: "transferencia",
        originAccountId: 1,
        destinationAccountId: 2,
      },
    },
    {
      id: 3,
      date: "2026-11-24",
      amount: -360,
      note: "Cuadre de caja",
      kind: { type: "ajuste", accountId: 3 },
    },
    {
      id: 4,
      date: "2026-11-20",
      amount: 45000,
      note: "Proyecto web",
      kind: { type: "ingreso", accountId: 1, categoryId: 3 },
    },
    {
      id: 5,
      date: "2026-11-10",
      amount: 5000,
      note: "Cuota",
      kind: { type: "gasto", accountId: 1, categoryId: 4 },
    },
  ];

  vi.mocked(api.listMovements).mockImplementation(() =>
    Promise.resolve([...movements]),
  );
  vi.mocked(api.listAccounts).mockImplementation((listing) =>
    Promise.resolve(accounts.filter((a) => listing === "all" || !a.archived)),
  );
  vi.mocked(api.listCategories).mockImplementation((listing) =>
    Promise.resolve(categories.filter((c) => listing === "all" || !c.archived)),
  );
  vi.mocked(api.createMovement).mockImplementation((data) => {
    const created = { id: 6, ...data };
    movements = [created, ...movements];
    return Promise.resolve(created);
  });
  vi.mocked(api.editMovement).mockImplementation((id, data) => {
    const edited = { id, ...data };
    movements = movements.map((m) => (m.id === id ? edited : m));
    return Promise.resolve(edited);
  });
  vi.mocked(api.deleteMovement).mockImplementation((id) => {
    movements = movements.filter((m) => m.id !== id);
    return Promise.resolve();
  });
});

afterEach(() => {
  vi.resetAllMocks();
  vi.useRealTimers();
});

function row(text: string) {
  return screen.getByRole("row", { name: new RegExp(text) });
}

/** Picks the option of a select by its visible text. */
function choose(select: HTMLElement, optionText: string) {
  const option = within(select).getByRole("option", { name: optionText });
  fireEvent.change(select, {
    target: { value: (option as HTMLOptionElement).value },
  });
}

function optionNames(select: HTMLElement) {
  return within(select)
    .getAllByRole("option")
    .map((o) => o.textContent);
}

async function openNewForm() {
  render(<MovementsView />);
  await screen.findByText("Compra semanal");
  fireEvent.click(screen.getByRole("button", { name: "Nuevo movimiento" }));
  return screen.getByRole("dialog", { name: "Nuevo movimiento" });
}

async function openEditForm(note: string) {
  render(<MovementsView />);
  await screen.findByText("Compra semanal");
  fireEvent.click(within(row(note)).getByRole("button", { name: /Editar/ }));
  return screen.getByRole("dialog", { name: "Editar movimiento" });
}

function fill(dialog: HTMLElement, label: string, value: string) {
  fireEvent.change(within(dialog).getByLabelText(label), {
    target: { value },
  });
}

function followsInDom(a: HTMLElement, b: HTMLElement) {
  return Boolean(
    a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING,
  );
}

describe("MovementsView", () => {
  it("names the note field Concepto, right after Importe, when creating", async () => {
    const dialog = await openNewForm();

    const concepto = within(dialog).getByLabelText("Concepto (opcional)");
    expect(
      followsInDom(within(dialog).getByLabelText("Importe (€)"), concepto),
    ).toBe(true);
    expect(
      followsInDom(concepto, within(dialog).getByLabelText("Cuenta")),
    ).toBe(true);
    expect(within(dialog).queryByLabelText(/Nota/)).toBeNull();
  });

  it("names the note field Concepto, right after Importe, when editing", async () => {
    const dialog = await openEditForm("Compra semanal");

    const concepto = within(dialog).getByLabelText(
      "Concepto (opcional)",
    ) as HTMLInputElement;
    expect(concepto.value).toBe("Compra semanal");
    expect(
      followsInDom(within(dialog).getByLabelText("Importe (€)"), concepto),
    ).toBe(true);
    expect(
      followsInDom(concepto, within(dialog).getByLabelText("Cuenta")),
    ).toBe(true);
  });

  it("lists movements with date, type, account, category and signed amount", async () => {
    render(<MovementsView />);
    await screen.findByText("Compra semanal");

    const expense = within(row("Compra semanal"));
    expect(expense.getByText("27/11/2026")).toBeTruthy();
    expect(expense.getByText("gasto")).toBeTruthy();
    expect(expense.getByText("Cuenta corriente")).toBeTruthy();
    expect(expense.getByText("Alimentación")).toBeTruthy();
    expect(expense.getByText("−64,32 €")).toBeTruthy();

    const income = within(row("Proyecto web"));
    expect(income.getByText("+450,00 €")).toBeTruthy();
    expect(income.getByText("Nómina")).toBeTruthy();

    const transfer = within(row("Ahorro mensual"));
    expect(transfer.getByText("Cuenta corriente → Ahorro")).toBeTruthy();
    expect(transfer.getByText("300,00 €")).toBeTruthy();

    const order = screen
      .getAllByRole("row")
      .slice(1)
      .map((r) => within(r).getAllByRole("cell")[0]?.textContent);
    expect(order[0]).toBe("27/11/2026");
    expect(order[order.length - 1]).toBe("10/11/2026");
  });

  it("offers only delete on an ajuste row", async () => {
    render(<MovementsView />);
    await screen.findByText("Cuadre de caja");

    const adjustment = within(row("Cuadre de caja"));
    expect(adjustment.getByText("ajuste")).toBeTruthy();
    expect(adjustment.getByText("−3,60 €")).toBeTruthy();
    expect(adjustment.getByRole("button", { name: /Eliminar/ })).toBeTruthy();
    expect(adjustment.queryByRole("button", { name: /Editar/ })).toBeNull();
  });

  it("shows an empty message when there are no movements", async () => {
    movements = [];
    render(<MovementsView />);

    expect(await screen.findByText("No hay movimientos todavía.")).toBeTruthy();
  });

  it("shows an error with a retry when the movements cannot be loaded", async () => {
    vi.mocked(api.listMovements).mockRejectedValueOnce(
      new api.ApiError("startup_failed", "boom"),
    );
    render(<MovementsView />);

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("no se pudo abrir");

    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));

    expect(await screen.findByText("Compra semanal")).toBeTruthy();
  });

  it("creates an expense in cents, offering only active accounts and expense categories", async () => {
    const dialog = await openNewForm();

    expect(optionNames(within(dialog).getByLabelText("Cuenta"))).not.toContain(
      "Cuenta antigua",
    );
    expect(optionNames(within(dialog).getByLabelText("Categoría"))).toEqual([
      "Alimentación",
      "Ocio",
    ]);
    expect(
      (within(dialog).getByLabelText("Fecha") as HTMLInputElement).value,
    ).toBe("2026-11-27");

    fill(dialog, "Fecha", "2026-11-28");
    fill(dialog, "Importe (€)", "1.250,50");
    choose(within(dialog).getByLabelText("Cuenta"), "Efectivo");
    choose(within(dialog).getByLabelText("Categoría"), "Ocio");
    fill(dialog, "Concepto (opcional)", "  Cine  ");
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Guardar movimiento" }),
    );

    expect(await screen.findByText("Cine")).toBeTruthy();
    expect(api.createMovement).toHaveBeenCalledWith({
      date: "2026-11-28",
      amount: 125050,
      note: "Cine",
      kind: { type: "gasto", accountId: 3, categoryId: 2 },
    });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("opens a new movement as a gasto with the first account and expense category", async () => {
    const dialog = await openNewForm();

    expect(
      (within(dialog).getByLabelText("Gasto") as HTMLInputElement).checked,
    ).toBe(true);
    expect(
      (within(dialog).getByLabelText("Cuenta") as HTMLSelectElement)
        .selectedOptions[0]?.textContent,
    ).toBe("Cuenta corriente");
    expect(
      (within(dialog).getByLabelText("Categoría") as HTMLSelectElement)
        .selectedOptions[0]?.textContent,
    ).toBe("Alimentación");
  });

  it("creates an income with an income category and no note", async () => {
    const dialog = await openNewForm();

    fireEvent.click(within(dialog).getByLabelText("Ingreso"));
    expect(optionNames(within(dialog).getByLabelText("Categoría"))).toEqual([
      "Nómina",
    ]);
    fill(dialog, "Importe (€)", "20");
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Guardar movimiento" }),
    );

    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(api.createMovement).toHaveBeenCalledWith({
      date: "2026-11-27",
      amount: 2000,
      note: null,
      kind: { type: "ingreso", accountId: 1, categoryId: 3 },
    });
  });

  it("creates a transfer between two accounts without a category", async () => {
    const dialog = await openNewForm();

    fireEvent.click(within(dialog).getByLabelText("Transferencia"));
    expect(within(dialog).queryByLabelText("Categoría")).toBeNull();
    expect(
      optionNames(within(dialog).getByLabelText("Cuenta de destino")),
    ).not.toContain("Cuenta antigua");
    choose(within(dialog).getByLabelText("Cuenta de origen"), "Efectivo");
    choose(within(dialog).getByLabelText("Cuenta de destino"), "Ahorro");
    fill(dialog, "Importe (€)", "75,5");
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Guardar movimiento" }),
    );

    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(api.createMovement).toHaveBeenCalledWith({
      date: "2026-11-27",
      amount: 7550,
      note: null,
      kind: {
        type: "transferencia",
        originAccountId: 3,
        destinationAccountId: 2,
      },
    });
  });

  it.each(["12,345", "abc", "0", "-5"])(
    "keeps the form open and does not call the API for the amount «%s»",
    async (amount) => {
      const dialog = await openNewForm();

      fill(dialog, "Importe (€)", amount);
      fireEvent.click(
        within(dialog).getByRole("button", { name: "Guardar movimiento" }),
      );

      expect((await within(dialog).findByRole("alert")).textContent).toContain(
        "importe válido",
      );
      expect(api.createMovement).not.toHaveBeenCalled();
      expect(screen.getByRole("dialog")).toBeTruthy();
    },
  );

  it("keeps the form open with the core's message when it rejects the movement", async () => {
    vi.mocked(api.createMovement).mockRejectedValueOnce(
      new api.ApiError("same_account", "same"),
    );
    const dialog = await openNewForm();

    fireEvent.click(within(dialog).getByLabelText("Transferencia"));
    choose(
      within(dialog).getByLabelText("Cuenta de destino"),
      "Cuenta corriente",
    );
    fill(dialog, "Importe (€)", "10");
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Guardar movimiento" }),
    );

    expect((await within(dialog).findByRole("alert")).textContent).toContain(
      "origen y la de destino deben ser distintas",
    );
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(screen.queryByText("Cine")).toBeNull();
    expect(movements).toHaveLength(5);
  });

  it("closes the form without saving on cancel", async () => {
    const dialog = await openNewForm();

    fireEvent.click(within(dialog).getByRole("button", { name: "Cancelar" }));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(api.createMovement).not.toHaveBeenCalled();
  });

  it("edits a movement, changing its type, and lists the result", async () => {
    const dialog = await openEditForm("Compra semanal");

    expect(
      (within(dialog).getByLabelText("Gasto") as HTMLInputElement).checked,
    ).toBe(true);
    expect(
      (within(dialog).getByLabelText("Importe (€)") as HTMLInputElement).value,
    ).toBe("64,32");

    fireEvent.click(within(dialog).getByLabelText("Ingreso"));
    fill(dialog, "Concepto (opcional)", "Reembolso");
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Guardar movimiento" }),
    );

    expect(await screen.findByText("Reembolso")).toBeTruthy();
    expect(api.editMovement).toHaveBeenCalledWith(1, {
      date: "2026-11-27",
      amount: 6432,
      note: "Reembolso",
      kind: { type: "ingreso", accountId: 1, categoryId: 3 },
    });
    expect(screen.queryByText("Compra semanal")).toBeNull();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("keeps an archived category visible and valid when editing other fields", async () => {
    const dialog = await openEditForm("Cuota");

    const category = within(dialog).getByLabelText(
      "Categoría",
    ) as HTMLSelectElement;
    expect(optionNames(category)).toContain("Gimnasio");
    expect(category.selectedOptions[0]?.textContent).toBe("Gimnasio");

    fill(dialog, "Importe (€)", "55");
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Guardar movimiento" }),
    );

    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(api.editMovement).toHaveBeenCalledWith(5, {
      date: "2026-11-10",
      amount: 5500,
      note: "Cuota",
      kind: { type: "gasto", accountId: 1, categoryId: 4 },
    });
  });

  it("edits a transfer's accounts", async () => {
    const dialog = await openEditForm("Ahorro mensual");

    expect(
      (within(dialog).getByLabelText("Cuenta de origen") as HTMLSelectElement)
        .selectedOptions[0]?.textContent,
    ).toBe("Cuenta corriente");
    choose(within(dialog).getByLabelText("Cuenta de destino"), "Efectivo");
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Guardar movimiento" }),
    );

    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(api.editMovement).toHaveBeenCalledWith(2, {
      date: "2026-11-25",
      amount: 30000,
      note: "Ahorro mensual",
      kind: {
        type: "transferencia",
        originAccountId: 1,
        destinationAccountId: 3,
      },
    });
  });

  it("deletes a movement only after a confirmation", async () => {
    render(<MovementsView />);
    await screen.findByText("Compra semanal");

    fireEvent.click(
      within(row("Compra semanal")).getByRole("button", { name: /Eliminar/ }),
    );
    const dialog = screen.getByRole("dialog", {
      name: "¿Eliminar este movimiento?",
    });
    expect(dialog.textContent).toContain("Compra semanal");
    expect(dialog.textContent).toContain("27/11/2026");
    expect(api.deleteMovement).not.toHaveBeenCalled();

    fireEvent.click(within(dialog).getByRole("button", { name: "Cancelar" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(api.deleteMovement).not.toHaveBeenCalled();
    expect(screen.getByText("Compra semanal")).toBeTruthy();

    fireEvent.click(
      within(row("Compra semanal")).getByRole("button", { name: /Eliminar/ }),
    );
    fireEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", {
        name: "Eliminar",
      }),
    );

    await vi.waitFor(() =>
      expect(screen.queryByText("Compra semanal")).toBeNull(),
    );
    expect(api.deleteMovement).toHaveBeenCalledWith(1);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("deletes an ajuste", async () => {
    render(<MovementsView />);
    await screen.findByText("Cuadre de caja");

    fireEvent.click(
      within(row("Cuadre de caja")).getByRole("button", { name: /Eliminar/ }),
    );
    fireEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", {
        name: "Eliminar",
      }),
    );

    await vi.waitFor(() =>
      expect(screen.queryByText("Cuadre de caja")).toBeNull(),
    );
    expect(api.deleteMovement).toHaveBeenCalledWith(3);
  });

  it("keeps the confirmation open with a message when the delete fails", async () => {
    vi.mocked(api.deleteMovement).mockRejectedValueOnce(
      new api.ApiError("not_found", "gone"),
    );
    render(<MovementsView />);
    await screen.findByText("Compra semanal");

    fireEvent.click(
      within(row("Compra semanal")).getByRole("button", { name: /Eliminar/ }),
    );
    const dialog = screen.getByRole("dialog");
    fireEvent.click(within(dialog).getByRole("button", { name: "Eliminar" }));

    expect((await within(dialog).findByRole("alert")).textContent).toContain(
      "No se encontró",
    );
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(screen.getByText("Compra semanal")).toBeTruthy();
  });
});

describe("MovementsView filters", () => {
  async function openList() {
    render(<MovementsView />);
    await screen.findByText("Compra semanal");
  }

  function notes() {
    return screen
      .queryAllByRole("row")
      .slice(1)
      .map((r) => within(r).getAllByRole("cell")[2]?.textContent);
  }

  function filter(label: string, optionText: string) {
    choose(screen.getByLabelText(label), optionText);
  }

  function search(text: string) {
    fireEvent.change(screen.getByLabelText("Buscar en el concepto"), {
      target: { value: text },
    });
  }

  it("shows every movement while no filter is set", async () => {
    await openList();

    expect(notes()).toHaveLength(5);
  });

  it("filters by month using the movement date", async () => {
    movements.push(
      {
        id: 6,
        date: "2026-10-31",
        amount: 100,
        note: "Fin de octubre",
        kind: { type: "gasto", accountId: 1, categoryId: 1 },
      },
      {
        id: 7,
        date: "2026-12-01",
        amount: 100,
        note: "Inicio de diciembre",
        kind: { type: "gasto", accountId: 1, categoryId: 1 },
      },
    );
    await openList();

    filter("Mes", "octubre 2026");
    expect(notes()).toEqual(["Fin de octubre"]);

    filter("Mes", "diciembre 2026");
    expect(notes()).toEqual(["Inicio de diciembre"]);

    filter("Mes", "noviembre 2026");
    expect(notes()).toHaveLength(5);
  });

  it("filters by account, matching a transfer by origin or destination", async () => {
    await openList();

    filter("Cuenta", "Ahorro");
    expect(notes()).toEqual(["Ahorro mensual"]);

    filter("Cuenta", "Cuenta corriente");
    expect(notes()).toEqual([
      "Compra semanal",
      "Ahorro mensual",
      "Proyecto web",
      "Cuota",
    ]);
  });

  it("offers archived accounts and categories, marked as archived", async () => {
    await openList();

    expect(optionNames(screen.getByLabelText("Cuenta"))).toContain(
      "Cuenta antigua (archivada)",
    );
    expect(optionNames(screen.getByLabelText("Categoría"))).toContain(
      "Gimnasio (archivada)",
    );

    filter("Categoría", "Gimnasio (archivada)");
    expect(notes()).toEqual(["Cuota"]);
  });

  it("filters by category and leaves out movements without one", async () => {
    await openList();

    filter("Categoría", "Alimentación");

    expect(notes()).toEqual(["Compra semanal"]);
  });

  it("filters by type", async () => {
    await openList();

    filter("Tipo", "transferencia");
    expect(notes()).toEqual(["Ahorro mensual"]);

    filter("Tipo", "ajuste");
    expect(notes()).toEqual(["Cuadre de caja"]);
  });

  it("searches the note ignoring case and accents", async () => {
    movements.push({
      id: 6,
      date: "2026-11-05",
      amount: 100,
      note: "Café con leche",
      kind: { type: "gasto", accountId: 1, categoryId: 1 },
    });
    await openList();

    search("CAFE");
    expect(notes()).toEqual(["Café con leche"]);

    search("cafÉ");
    expect(notes()).toEqual(["Café con leche"]);
  });

  it("keeps ñ distinct from n when searching", async () => {
    movements.push(
      {
        id: 6,
        date: "2026-11-05",
        amount: 100,
        note: "Cañas",
        kind: { type: "gasto", accountId: 1, categoryId: 1 },
      },
      {
        id: 7,
        date: "2026-11-04",
        amount: 100,
        note: "Canas",
        kind: { type: "gasto", accountId: 1, categoryId: 1 },
      },
    );
    await openList();

    search("caña");
    expect(notes()).toEqual(["Cañas"]);

    search("cana");
    expect(notes()).toEqual(["Canas"]);
  });

  it("does not match a movement without a note against a text", async () => {
    movements.push({
      id: 6,
      date: "2026-11-05",
      amount: 100,
      note: null,
      kind: { type: "gasto", accountId: 1, categoryId: 1 },
    });
    await openList();

    search("a");

    expect(notes()).not.toContain("—");
  });

  it("combines every filter with AND", async () => {
    await openList();

    filter("Cuenta", "Cuenta corriente");
    filter("Tipo", "gasto");
    expect(notes()).toEqual(["Compra semanal", "Cuota"]);

    filter("Categoría", "Gimnasio (archivada)");
    expect(notes()).toEqual(["Cuota"]);

    filter("Mes", "noviembre 2026");
    search("cuo");
    expect(notes()).toEqual(["Cuota"]);

    search("semanal");
    expect(notes()).toEqual([]);
  });

  it("shows a message with 'Limpiar filtros' when nothing matches, and the button clears every filter", async () => {
    await openList();
    filter("Tipo", "ingreso");
    search("zzz");

    expect(
      screen.getByText("Ningún movimiento coincide con los filtros."),
    ).toBeTruthy();
    expect(screen.queryByText("No hay movimientos todavía.")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Limpiar filtros" }));

    expect(notes()).toHaveLength(5);
    expect(
      (screen.getByLabelText("Buscar en el concepto") as HTMLInputElement)
        .value,
    ).toBe("");
    expect((screen.getByLabelText("Tipo") as HTMLSelectElement).value).toBe("");
  });

  it("keeps the filters after a movement is deleted", async () => {
    await openList();
    filter("Tipo", "gasto");

    fireEvent.click(
      within(row("Cuota")).getByRole("button", { name: /Eliminar/ }),
    );
    fireEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", {
        name: "Eliminar",
      }),
    );
    await vi.waitFor(() => expect(screen.queryByText("Cuota")).toBeNull());

    expect(notes()).toEqual(["Compra semanal"]);
  });
});

describe("MovementsView CSV export", () => {
  async function openList() {
    render(<MovementsView />);
    await screen.findByText("Compra semanal");
  }

  function exportButton() {
    return screen.getByRole("button", { name: "Exportar CSV" });
  }

  it("exports exactly the movements the filters show, as the CSV of the list", async () => {
    vi.mocked(api.exportCsv).mockResolvedValue("/tmp/movimientos.csv");
    await openList();
    choose(screen.getByLabelText("Tipo"), "gasto");

    fireEvent.click(exportButton());

    expect(await screen.findByRole("status")).toHaveProperty(
      "textContent",
      "CSV guardado en /tmp/movimientos.csv",
    );
    const text = vi.mocked(api.exportCsv).mock.calls[0]?.[0] ?? "";
    expect(text.split("\r\n")).toEqual([
      "\uFEFFFecha;Tipo;Cuenta;Cuenta destino;Categoría;Concepto;Importe",
      "27/11/2026;gasto;Cuenta corriente;;Alimentación;Compra semanal;-64,32",
      "10/11/2026;gasto;Cuenta corriente;;Gimnasio;Cuota;-50,00",
      "",
    ]);
  });

  it("shows no message when the user cancels the save dialog", async () => {
    vi.mocked(api.exportCsv).mockResolvedValue(null);
    await openList();

    fireEvent.click(exportButton());

    await vi.waitFor(() => expect(api.exportCsv).toHaveBeenCalled());
    expect(screen.queryByRole("status")).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("shows the Spanish message when the file cannot be written", async () => {
    vi.mocked(api.exportCsv).mockRejectedValue(
      new api.ApiError("export_io", "io"),
    );
    await openList();

    fireEvent.click(exportButton());

    expect((await screen.findByRole("alert")).textContent).toBe(
      "No se pudo guardar el archivo CSV. Comprueba que tienes acceso a esa carpeta",
    );
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("disables the export while no movement is shown", async () => {
    await openList();
    choose(screen.getByLabelText("Tipo"), "ajuste");
    fireEvent.change(screen.getByLabelText("Buscar en el concepto"), {
      target: { value: "no existe" },
    });

    expect(exportButton().hasAttribute("disabled")).toBe(true);
  });
});
