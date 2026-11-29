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
];
const categories: api.Category[] = [
  { id: 1, name: "Alimentación", kind: "expense", archived: false },
  { id: 2, name: "Ocio", kind: "expense", archived: false },
  { id: 3, name: "Nómina", kind: "income", archived: false },
  { id: 4, name: "Antigua", kind: "expense", archived: true },
];

const gasto = (
  id: number,
  date: string,
  categoryId: number,
  note: string,
): api.Movement => ({
  id,
  date,
  amount: 100,
  note,
  kind: { type: "gasto", accountId: 1, categoryId },
});

let movements: api.Movement[];

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 10, 28, 12));
  movements = [
    gasto(1, "2026-11-03", 1, "compra noviembre"),
    gasto(2, "2026-10-03", 1, "compra octubre"),
    gasto(3, "2026-11-04", 2, "cine noviembre"),
    gasto(4, "2026-11-05", 4, "gasto antiguo"),
  ];
  vi.mocked(api.backupStatus).mockResolvedValue({
    folder: "/Volumes/disco/contaman",
    backups: [],
    listError: null,
    lastAutomatic: null,
  });
  vi.mocked(api.listAccounts).mockResolvedValue(accounts);
  vi.mocked(api.listCategories).mockResolvedValue(categories);
  vi.mocked(api.listMovements).mockImplementation(() =>
    Promise.resolve([...movements]),
  );
  vi.mocked(api.accountBalances).mockResolvedValue([
    { accountId: 1, balance: 0 },
  ]);
  vi.mocked(api.monthlySummary).mockResolvedValue({
    income: 0,
    expenses: 300,
    net: -300,
    adjustments: 0,
    categories: [
      { categoryId: 1, name: "Alimentación", kind: "expense", total: 100 },
      { categoryId: 2, name: "Ocio", kind: "expense", total: 100 },
      { categoryId: 4, name: "Antigua", kind: "expense", total: 100 },
    ],
  });
  vi.mocked(api.createMovement).mockImplementation((data) => {
    const created = { id: 99, ...data };
    movements = [created, ...movements];
    return Promise.resolve(created);
  });
});

afterEach(() => {
  vi.resetAllMocks();
  vi.useRealTimers();
});

const select = (label: string) =>
  screen.getByLabelText(label) as HTMLSelectElement;

async function openMovements() {
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: "Movimientos" }));
  await screen.findByText("compra noviembre");
}

async function openFromSummary(category: string) {
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: "Resumen mensual" }));
  fireEvent.click(await screen.findByRole("button", { name: category }));
  await screen.findByRole("heading", { name: "Movimientos", level: 1 });
}

async function quickEntrySave(note: string) {
  fireEvent.keyDown(document.body, { key: "n" });
  const dialog = await screen.findByRole("dialog", {
    name: "Nuevo movimiento",
  });
  fireEvent.change(within(dialog).getByLabelText("Importe (€)"), {
    target: { value: "12" },
  });
  fireEvent.change(within(dialog).getByLabelText("Concepto (opcional)"), {
    target: { value: note },
  });
  fireEvent.submit(within(dialog).getByRole("button", { name: /Guardar/ }));
  await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
}

describe("from Resumen to Movimientos (R43)", () => {
  it("opens Movimientos filtered by the month shown and the chosen category only", async () => {
    await openFromSummary("Alimentación");

    expect(
      screen
        .getByRole("button", { name: "Movimientos" })
        .getAttribute("aria-current"),
    ).toBe("page");
    expect(await screen.findByText("compra noviembre")).toBeTruthy();
    expect(select("Mes").value).toBe("2026-11");
    expect(select("Categoría").value).toBe("1");
    expect(select("Cuenta").value).toBe("");
    expect(select("Tipo").value).toBe("");
    expect(
      (screen.getByLabelText("Buscar en el concepto") as HTMLInputElement)
        .value,
    ).toBe("");
    expect(screen.queryByText("compra octubre")).toBeNull();
    expect(screen.queryByText("cine noviembre")).toBeNull();
  });

  it("works for an archived category", async () => {
    await openFromSummary("Antigua");

    expect(await screen.findByText("gasto antiguo")).toBeTruthy();
    expect(select("Categoría").value).toBe("4");
    expect(screen.queryByText("compra noviembre")).toBeNull();
  });
});

describe("quick entry keeps the Movimientos filters (R44)", () => {
  it("keeps filters set by hand and shows the new matching movement", async () => {
    await openMovements();
    fireEvent.change(select("Categoría"), { target: { value: "1" } });
    expect(screen.queryByText("cine noviembre")).toBeNull();

    await quickEntrySave("nuevo gasto");

    expect(await screen.findByText("nuevo gasto")).toBeTruthy();
    expect(select("Categoría").value).toBe("1");
    expect(screen.queryByText("cine noviembre")).toBeNull();
  });

  it("keeps the filters that came from Resumen", async () => {
    await openFromSummary("Alimentación");
    await screen.findByText("compra noviembre");

    await quickEntrySave("nuevo gasto");

    expect(await screen.findByText("nuevo gasto")).toBeTruthy();
    expect(select("Mes").value).toBe("2026-11");
    expect(select("Categoría").value).toBe("1");
  });
});

describe("leaving Movimientos forgets the filters (R34)", () => {
  it("starts with no filter after visiting another view", async () => {
    await openFromSummary("Alimentación");
    await screen.findByText("compra noviembre");

    fireEvent.click(screen.getByRole("button", { name: "Categorías" }));
    fireEvent.click(screen.getByRole("button", { name: "Movimientos" }));

    expect(await screen.findByText("cine noviembre")).toBeTruthy();
    expect(select("Mes").value).toBe("");
    expect(select("Categoría").value).toBe("");
  });

  it("opens from the sidebar with no filter after coming from Resumen", async () => {
    await openFromSummary("Alimentación");
    await screen.findByText("compra noviembre");
    fireEvent.click(screen.getByRole("button", { name: "Resumen mensual" }));
    await screen.findByRole("button", { name: "Ocio" });

    fireEvent.click(screen.getByRole("button", { name: "Movimientos" }));

    expect(await screen.findByText("compra octubre")).toBeTruthy();
    expect(select("Categoría").value).toBe("");
  });
});
