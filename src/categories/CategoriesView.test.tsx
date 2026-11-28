import { fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../api";
import CategoriesView from "./CategoriesView";

vi.mock("../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../api")>()),
  listCategories: vi.fn(),
  createCategory: vi.fn(),
  editCategory: vi.fn(),
  archiveCategory: vi.fn(),
  unarchiveCategory: vi.fn(),
}));

let categories: api.Category[];

// An in-memory stand-in for the Rust core, so the refresh after each change is observable.
beforeEach(() => {
  categories = [
    { id: 1, name: "Alimentación", kind: "expense", archived: false },
    { id: 2, name: "Ocio", kind: "expense", archived: false },
    { id: 3, name: "Nómina", kind: "income", archived: false },
    { id: 4, name: "Gimnasio", kind: "expense", archived: true },
  ];
  vi.mocked(api.listCategories).mockImplementation((listing) =>
    Promise.resolve(categories.filter((c) => listing === "all" || !c.archived)),
  );
  vi.mocked(api.archiveCategory).mockImplementation((id) => {
    categories = categories.map((c) =>
      c.id === id ? { ...c, archived: true } : c,
    );
    return Promise.resolve();
  });
  vi.mocked(api.unarchiveCategory).mockImplementation((id) => {
    categories = categories.map((c) =>
      c.id === id ? { ...c, archived: false } : c,
    );
    return Promise.resolve();
  });
  vi.mocked(api.createCategory).mockImplementation((name, kind) => {
    const created = { id: 5, name, kind, archived: false };
    categories = [...categories, created];
    return Promise.resolve(created);
  });
  vi.mocked(api.editCategory).mockImplementation((id, name) => {
    categories = categories.map((c) => (c.id === id ? { ...c, name } : c));
    return Promise.resolve({
      id,
      name,
      kind: "income",
      archived: false,
    });
  });
});

afterEach(() => {
  vi.resetAllMocks();
});

function column(name: string) {
  return within(screen.getByRole("region", { name }));
}

describe("CategoriesView", () => {
  it("lists active categories in a column per kind", async () => {
    render(<CategoriesView />);

    await screen.findByText("Alimentación");

    expect(column("Gastos").getByText("Alimentación")).toBeTruthy();
    expect(column("Gastos").getByText("Ocio")).toBeTruthy();
    expect(column("Ingresos").getByText("Nómina")).toBeTruthy();
    expect(column("Gastos").queryByText("Nómina")).toBeNull();
    expect(screen.queryByText("Gimnasio")).toBeNull();
  });

  it("shows archived categories, marked, only when asked", async () => {
    render(<CategoriesView />);
    await screen.findByText("Ocio");

    fireEvent.click(screen.getByLabelText("Mostrar archivadas"));

    expect(await screen.findByText("Gimnasio")).toBeTruthy();
    expect(column("Gastos").getByText("Archivada")).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "Desarchivar Gimnasio" }),
    ).toBeTruthy();
  });

  it("creates a category of the chosen kind and lists it in that column", async () => {
    render(<CategoriesView />);
    await screen.findByText("Ocio");

    fireEvent.click(screen.getByRole("button", { name: "Nueva categoría" }));
    const dialog = screen.getByRole("dialog", { name: "Nueva categoría" });
    fireEvent.change(within(dialog).getByLabelText("Nombre"), {
      target: { value: "Freelance" },
    });
    fireEvent.click(within(dialog).getByLabelText("Ingreso"));
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Crear categoría" }),
    );

    expect(await column("Ingresos").findByText("Freelance")).toBeTruthy();
    expect(api.createCategory).toHaveBeenCalledWith("Freelance", "income");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("creates expense categories by default", async () => {
    render(<CategoriesView />);
    await screen.findByText("Ocio");

    fireEvent.click(screen.getByRole("button", { name: "Nueva categoría" }));
    const dialog = screen.getByRole("dialog", { name: "Nueva categoría" });
    fireEvent.change(within(dialog).getByLabelText("Nombre"), {
      target: { value: "Mascotas" },
    });
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Crear categoría" }),
    );

    expect(await column("Gastos").findByText("Mascotas")).toBeTruthy();
    expect(api.createCategory).toHaveBeenCalledWith("Mascotas", "expense");
  });

  it("keeps the dialog open with a Spanish message when the name is empty", async () => {
    vi.mocked(api.createCategory).mockRejectedValueOnce(
      new api.ApiError("empty_name", "empty"),
    );
    render(<CategoriesView />);
    await screen.findByText("Ocio");

    fireEvent.click(screen.getByRole("button", { name: "Nueva categoría" }));
    const dialog = screen.getByRole("dialog", { name: "Nueva categoría" });
    fireEvent.click(
      within(dialog).getByRole("button", { name: "Crear categoría" }),
    );

    expect((await within(dialog).findByRole("alert")).textContent).toBe(
      "El nombre no puede estar vacío",
    );
    expect(
      screen.getByRole("dialog", { name: "Nueva categoría" }),
    ).toBeTruthy();
  });

  it("edits only the name: the kind cannot be changed", async () => {
    render(<CategoriesView />);
    await screen.findByText("Nómina");

    fireEvent.click(screen.getByRole("button", { name: "Editar Nómina" }));
    const dialog = screen.getByRole("dialog", { name: "Editar categoría" });
    expect(within(dialog).queryByLabelText("Gasto")).toBeNull();
    expect(within(dialog).queryByLabelText("Ingreso")).toBeNull();
    expect(
      (within(dialog).getByLabelText("Nombre") as HTMLInputElement).value,
    ).toBe("Nómina");
    fireEvent.change(within(dialog).getByLabelText("Nombre"), {
      target: { value: "Salario" },
    });
    fireEvent.click(within(dialog).getByRole("button", { name: "Guardar" }));

    expect(await column("Ingresos").findByText("Salario")).toBeTruthy();
    expect(api.editCategory).toHaveBeenCalledWith(3, "Salario");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("archives a category and unarchives it from the archived list", async () => {
    render(<CategoriesView />);
    await screen.findByText("Ocio");

    fireEvent.click(screen.getByRole("button", { name: "Archivar Ocio" }));
    await vi.waitFor(() => expect(screen.queryByText("Ocio")).toBeNull());
    expect(api.archiveCategory).toHaveBeenCalledWith(2);

    fireEvent.click(screen.getByLabelText("Mostrar archivadas"));
    fireEvent.click(
      await screen.findByRole("button", { name: "Desarchivar Ocio" }),
    );

    await vi.waitFor(() =>
      expect(
        screen.queryByRole("button", { name: "Desarchivar Ocio" }),
      ).toBeNull(),
    );
    expect(api.unarchiveCategory).toHaveBeenCalledWith(2);
    expect(screen.getByText("Ocio")).toBeTruthy();
  });
});
