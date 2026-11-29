import { fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../api";
import SummaryView from "./SummaryView";

vi.mock("../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../api")>()),
  monthlySummary: vi.fn(),
}));

const nbsp = "\u00a0";

const november: api.MonthlySummary = {
  income: 260000,
  expenses: 108126,
  net: 151874,
  adjustments: -360,
  categories: [
    { categoryId: 1, name: "Vivienda", kind: "expense", total: 84140 },
    { categoryId: 2, name: "Gimnasio", kind: "expense", total: 1999 },
    { categoryId: 3, name: "Alimentación", kind: "expense", total: 1500 },
    { categoryId: 4, name: "Nómina", kind: "income", total: 215000 },
    { categoryId: 5, name: "Freelance", kind: "income", total: 45000 },
  ],
};

const empty: api.MonthlySummary = {
  income: 0,
  expenses: 0,
  net: 0,
  adjustments: 0,
  categories: [],
};

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 10, 27, 12));
  vi.mocked(api.monthlySummary).mockResolvedValue(november);
});

afterEach(() => {
  vi.useRealTimers();
  vi.resetAllMocks();
});

function kpi(label: string) {
  return within(screen.getByText(label).closest("div") as HTMLElement);
}

describe("SummaryView", () => {
  it("opens on the current month and shows income, expenses and net", async () => {
    render(<SummaryView onOpenMovements={vi.fn()} />);

    expect(await screen.findByText("2.600,00 €")).toBeTruthy();
    expect(api.monthlySummary).toHaveBeenCalledWith(2026, 11);
    expect(screen.getByText("Noviembre 2026")).toBeTruthy();
    expect(kpi("Ingresos").getByText("2.600,00 €")).toBeTruthy();
    expect(kpi("Gastos").getByText("1.081,26 €")).toBeTruthy();
    expect(kpi("Neto").getByText("+1.518,74 €")).toBeTruthy();
  });

  it("shows a negative net with its minus sign", async () => {
    vi.mocked(api.monthlySummary).mockResolvedValue({
      ...november,
      income: 10000,
      expenses: 12550,
      net: -2550,
    });
    render(<SummaryView onOpenMovements={vi.fn()} />);
    await screen.findByText("Neto");

    expect(kpi("Neto").getByText("−25,50 €")).toBeTruthy();
  });

  it("shows the ajustes line apart, stating it is not income or expense", async () => {
    render(<SummaryView onOpenMovements={vi.fn()} />);

    const line = (
      await screen.findByText("Ajustes (no cuentan como ingreso ni gasto)")
    ).closest("div") as HTMLElement;
    expect(within(line).getByText("−3,60 €")).toBeTruthy();
    // Net is income − expenses only: the ajuste is not part of it.
    expect(kpi("Neto").queryByText("−3,60 €")).toBeNull();
    expect(kpi("Neto").getByText("+1.518,74 €")).toBeTruthy();
  });

  it("lists expense and income categories in the order returned, archived ones included", async () => {
    render(<SummaryView onOpenMovements={vi.fn()} />);

    const expenses = within(
      (await screen.findByRole("heading", { name: "Gastos por categoría" }))
        .nextElementSibling as HTMLElement,
    );
    const names = expenses.getAllByRole("row").map((r) => r.textContent);
    expect(names).toEqual([
      "Vivienda841,40" + nbsp + "€",
      "Gimnasio19,99" + nbsp + "€",
      "Alimentación15,00" + nbsp + "€",
    ]);

    const income = within(
      screen.getByRole("heading", { name: "Ingresos por categoría" })
        .nextElementSibling as HTMLElement,
    );
    expect(income.getAllByRole("row").map((r) => r.textContent)).toEqual([
      "Nómina2.150,00" + nbsp + "€",
      "Freelance450,00" + nbsp + "€",
    ]);
  });

  it("moves to the previous and next month, across year boundaries", async () => {
    vi.setSystemTime(new Date(2026, 0, 15, 12));
    render(<SummaryView onOpenMovements={vi.fn()} />);
    await screen.findByText("Enero 2026");
    expect(api.monthlySummary).toHaveBeenLastCalledWith(2026, 1);

    fireEvent.click(screen.getByRole("button", { name: "Mes anterior" }));
    expect(await screen.findByText("Diciembre 2025")).toBeTruthy();
    expect(api.monthlySummary).toHaveBeenLastCalledWith(2025, 12);

    fireEvent.click(screen.getByRole("button", { name: "Mes siguiente" }));
    expect(await screen.findByText("Enero 2026")).toBeTruthy();
    expect(api.monthlySummary).toHaveBeenLastCalledWith(2026, 1);
  });

  it("shows the summary of the month it moved to", async () => {
    vi.mocked(api.monthlySummary).mockImplementation((year, month) =>
      Promise.resolve(year === 2026 && month === 10 ? empty : november),
    );
    render(<SummaryView onOpenMovements={vi.fn()} />);
    await screen.findByText("2.600,00 €");

    fireEvent.click(screen.getByRole("button", { name: "Mes anterior" }));

    expect(await screen.findByText("Octubre 2026")).toBeTruthy();
    expect(
      await screen.findByText("No hay movimientos en este mes."),
    ).toBeTruthy();
    expect(screen.queryByText("2.600,00 €")).toBeNull();
  });

  it("says so when the month has no movements", async () => {
    vi.mocked(api.monthlySummary).mockResolvedValue(empty);
    render(<SummaryView onOpenMovements={vi.fn()} />);

    expect(
      await screen.findByText("No hay movimientos en este mes."),
    ).toBeTruthy();
    expect(screen.queryByText("Ingresos")).toBeNull();
  });

  it("shows the error and loads again on Reintentar", async () => {
    vi.mocked(api.monthlySummary).mockRejectedValueOnce(
      new api.ApiError("invalid_month", "invalid month"),
    );
    render(<SummaryView onOpenMovements={vi.fn()} />);

    expect((await screen.findByRole("alert")).textContent).toBe(
      "El mes no es válido",
    );

    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));

    expect(await screen.findByText("2.600,00 €")).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
