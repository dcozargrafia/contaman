import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import * as api from "./api";
import { version } from "../package.json";
import App from "./App";

vi.mock("./api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./api")>()),
  listAccounts: vi.fn(),
  accountBalances: vi.fn(),
  listCategories: vi.fn(),
  listMovements: vi.fn(),
  monthlySummary: vi.fn(),
  chooseBackupFolder: vi.fn(),
  backupStatus: vi.fn(),
  checkUpdate: vi.fn(),
}));

const WARNING =
  "No hay carpeta para las copias de seguridad: contaman no hace copias hasta que elijas una.";

const noFolder: api.BackupStatus = {
  folder: null,
  backups: [],
  listError: null,
  lastAutomatic: null,
};

beforeEach(() => {
  vi.mocked(api.checkUpdate).mockResolvedValue(null);
  vi.mocked(api.backupStatus).mockResolvedValue({
    ...noFolder,
    folder: "/Volumes/disco/contaman",
  });
  vi.mocked(api.monthlySummary).mockResolvedValue({
    income: 120000,
    expenses: 4250,
    net: 115750,
    adjustments: 0,
    categories: [
      { categoryId: 1, name: "Ocio", kind: "expense", total: 4250 },
      { categoryId: 2, name: "Nómina", kind: "income", total: 120000 },
    ],
  });
  vi.mocked(api.listAccounts).mockResolvedValue([
    { id: 1, name: "Ahorro", openingBalance: 0, archived: false },
  ]);
  vi.mocked(api.accountBalances).mockResolvedValue([
    { accountId: 1, balance: 0 },
  ]);
  vi.mocked(api.listCategories).mockResolvedValue([
    { id: 1, name: "Ocio", kind: "expense", archived: false },
  ]);
  vi.mocked(api.listMovements).mockResolvedValue([
    {
      id: 1,
      date: "2026-11-27",
      amount: 4250,
      note: "Cena con amigos",
      kind: { type: "gasto", accountId: 1, categoryId: 1 },
    },
  ]);
});

it("opens on Inicio and marks it as the current section", async () => {
  render(<App />);

  expect(
    screen.getByRole("heading", { name: "Inicio", level: 1 }),
  ).toBeTruthy();
  expect(
    screen.getByRole("button", { name: "Inicio" }).getAttribute("aria-current"),
  ).toBe("page");
  // Inicio shows no balances: the accounts load only when their view opens (R50).
  expect(screen.queryByText("Ahorro")).toBeNull();
});

it("navigates between the six sections from the sidebar", async () => {
  render(<App />);
  const nav = screen.getByRole("navigation", { name: "Secciones" });
  expect(nav.querySelectorAll("button")).toHaveLength(6);

  fireEvent.click(screen.getByRole("button", { name: "Categorías" }));
  expect(
    screen.getByRole("heading", { name: "Categorías", level: 1 }),
  ).toBeTruthy();
  expect(await screen.findByText("Ocio")).toBeTruthy();

  fireEvent.click(screen.getByRole("button", { name: "Movimientos" }));
  expect(
    screen.getByRole("heading", { name: "Movimientos", level: 1 }),
  ).toBeTruthy();
  expect(await screen.findByText("Cena con amigos")).toBeTruthy();

  fireEvent.click(screen.getByRole("button", { name: "Resumen mensual" }));
  expect(
    screen.getByRole("heading", { name: "Resumen mensual", level: 1 }),
  ).toBeTruthy();
  expect(
    screen
      .getByRole("button", { name: "Resumen mensual" })
      .getAttribute("aria-current"),
  ).toBe("page");
  expect(await screen.findByText("Gastos por categoría")).toBeTruthy();
});

it("shows a fixed warning on every view while no backup folder is chosen", async () => {
  vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
  render(<App />);

  expect(await screen.findByText(WARNING)).toBeTruthy();
  for (const name of ["Categorías", "Movimientos", "Resumen mensual"]) {
    fireEvent.click(screen.getByRole("button", { name }));
    expect(screen.getByText(WARNING)).toBeTruthy();
  }
});

it("takes the user to Copias from the warning", async () => {
  vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
  render(<App />);
  // The banner is in the views other than Inicio, which carries the same warning in its
  // status panel instead.
  fireEvent.click(screen.getByRole("button", { name: "Cuentas" }));

  fireEvent.click(await screen.findByRole("button", { name: "Ir a Copias" }));

  expect(
    screen.getByRole("heading", { name: "Copias", level: 1 }),
  ).toBeTruthy();
  expect(
    screen.getByRole("button", { name: "Copias" }).getAttribute("aria-current"),
  ).toBe("page");
});

it("shows no warning when a backup folder is chosen", async () => {
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: "Cuentas" }));
  await screen.findByText("Ahorro");

  expect(screen.queryByText(WARNING)).toBeNull();
});

it("shows the warning even when the database failed to open", async () => {
  vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
  vi.mocked(api.listAccounts).mockRejectedValue(
    new api.ApiError("startup_failed", "boom"),
  );
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: "Cuentas" }));

  expect(await screen.findByText(WARNING)).toBeTruthy();
  expect((await screen.findByRole("alert")).textContent).toContain(
    "La base de datos no se pudo abrir",
  );
});

it("hides the warning as soon as a folder is chosen", async () => {
  vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
  const chosen = { ...noFolder, folder: "/Volumes/disco/contaman" };
  vi.mocked(api.chooseBackupFolder).mockImplementation(() => {
    vi.mocked(api.backupStatus).mockResolvedValue(chosen);
    return Promise.resolve(chosen);
  });
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: "Cuentas" }));
  fireEvent.click(await screen.findByRole("button", { name: "Ir a Copias" }));

  fireEvent.click(
    await screen.findByRole("button", { name: "Elegir carpeta" }),
  );

  await vi.waitFor(() => expect(screen.queryByText(WARNING)).toBeNull());
});

it("forgets the Movimientos filters after leaving the view", async () => {
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: "Movimientos" }));
  await screen.findByText("Cena con amigos");

  const type = screen.getByLabelText("Tipo");
  fireEvent.change(type, { target: { value: "ingreso" } });
  expect(
    screen.getByText("Ningún movimiento coincide con los filtros."),
  ).toBeTruthy();

  fireEvent.click(screen.getByRole("button", { name: "Resumen mensual" }));
  fireEvent.click(screen.getByRole("button", { name: "Movimientos" }));

  expect(await screen.findByText("Cena con amigos")).toBeTruthy();
  expect((screen.getByLabelText("Tipo") as HTMLSelectElement).value).toBe("");
});

it("shows the app version in the sidebar", () => {
  render(<App />);

  expect(screen.getByText(`contaman ${version}`)).toBeTruthy();
});
