import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import * as api from "./api";
import App from "./App";

vi.mock("./api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./api")>()),
  listAccounts: vi.fn(),
  accountBalances: vi.fn(),
  listCategories: vi.fn(),
  listMovements: vi.fn(),
  monthlySummary: vi.fn(),
}));

beforeEach(() => {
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

it("opens on the accounts view and marks it as the current section", async () => {
  render(<App />);

  expect(
    screen.getByRole("heading", { name: "Cuentas", level: 1 }),
  ).toBeTruthy();
  expect(
    screen
      .getByRole("button", { name: "Cuentas" })
      .getAttribute("aria-current"),
  ).toBe("page");
  expect(await screen.findByText("Ahorro")).toBeTruthy();
});

it("navigates between the four sections from the sidebar", async () => {
  render(<App />);
  const nav = screen.getByRole("navigation", { name: "Secciones" });
  expect(nav.querySelectorAll("button")).toHaveLength(4);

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
