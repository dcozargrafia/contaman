import { fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { version } from "../../package.json";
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
  chooseBackupFolder: vi.fn(),
  checkUpdate: vi.fn(),
  installUpdate: vi.fn(),
}));

const accounts: api.Account[] = [
  { id: 1, name: "Cuenta corriente", openingBalance: 0, archived: false },
  { id: 2, name: "Ahorro", openingBalance: 0, archived: false },
];
const categories: api.Category[] = [
  { id: 1, name: "Alimentación", kind: "expense", archived: false },
  { id: 2, name: "Ocio", kind: "expense", archived: false },
  { id: 3, name: "Nómina", kind: "income", archived: false },
];
const movements: api.Movement[] = [
  {
    id: 9,
    date: "2026-11-20",
    amount: 1200,
    note: "gasto 9",
    kind: { type: "gasto", accountId: 2, categoryId: 2 },
  },
];

const backup: api.BackupInfo = {
  fileName: "contaman-2026-11-28.db",
  date: "2026-11-28",
};
const withFolder: api.BackupStatus = {
  folder: "/Volumes/disco/contaman",
  backups: [backup],
  listError: null,
  lastAutomatic: { type: "created", backup },
};
const noFolder: api.BackupStatus = {
  folder: null,
  backups: [],
  listError: null,
  lastAutomatic: null,
};

const WARNING =
  "No hay carpeta para las copias de seguridad: contaman no hace copias hasta que elijas una.";

const found: api.UpdateInfo = { version: "1.4.0", notes: "- Novedades" };

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 10, 28, 12));
  vi.mocked(api.checkUpdate).mockResolvedValue(null);
  vi.mocked(api.backupStatus).mockResolvedValue(withFolder);
  vi.mocked(api.listAccounts).mockResolvedValue(accounts);
  vi.mocked(api.listCategories).mockResolvedValue(categories);
  vi.mocked(api.listMovements).mockResolvedValue(movements);
  vi.mocked(api.accountBalances).mockResolvedValue([
    { accountId: 1, balance: 987654 },
  ]);
  vi.mocked(api.monthlySummary).mockResolvedValue({
    income: 120000,
    expenses: 4250,
    net: 115750,
    adjustments: 0,
    categories: [
      { categoryId: 1, name: "Alimentación", kind: "expense", total: 4250 },
    ],
  });
  vi.mocked(api.createMovement).mockImplementation((data) =>
    Promise.resolve({ id: 99, ...data }),
  );
});

afterEach(() => {
  vi.resetAllMocks();
  vi.useRealTimers();
});

const field = (form: HTMLElement, label: string) =>
  within(form).getByLabelText(label) as HTMLInputElement | HTMLSelectElement;

const tile = (label: string) =>
  screen.getByRole("button", { name: new RegExp(`^${label}`) });

async function openInicio() {
  render(<App />);
  // Inicio asks for the backup status and the update check; wait until both have answered
  // so the assertions below see the settled view.
  await vi.waitFor(() =>
    expect(screen.queryByText("Comprobando las copias…")).toBeNull(),
  );
  expect(api.backupStatus).toHaveBeenCalledTimes(1);
  expect(api.checkUpdate).toHaveBeenCalledTimes(1);
  return screen.getByRole("heading", { name: "Inicio", level: 1 });
}

async function openForm(label: string) {
  await openInicio();
  fireEvent.click(tile(label));
  return screen.findByRole("dialog", { name: "Nuevo movimiento" });
}

describe("Inicio is the view the app opens on", () => {
  it("is the first sidebar item and the current section", async () => {
    expect(await openInicio()).toBeTruthy();

    const nav = screen.getByRole("navigation", { name: "Secciones" });
    const sections = nav.querySelectorAll("button");
    expect(sections).toHaveLength(6);
    expect(sections[0]?.textContent).toBe("Inicio");
    expect(
      screen
        .getByRole("button", { name: "Inicio" })
        .getAttribute("aria-current"),
    ).toBe("page");
  });

  it("shows the app name, today's date in Spanish and the quick actions", async () => {
    await openInicio();

    expect(screen.getByText("contaman", { selector: ".eyebrow" })).toBeTruthy();
    expect(screen.getByText("sábado, 28 de noviembre")).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: "Acciones rápidas" }),
    ).toBeTruthy();

    expect(tile("Nuevo gasto").textContent).toBe(
      "Nuevo gastoO pulsa N desde cualquier vista",
    );
    expect(within(tile("Nuevo gasto")).getByText("N").tagName).toBe("KBD");
    expect(
      within(tile("Nuevo ingreso")).getByText(
        "Nómina, freelance u otros ingresos",
      ),
    ).toBeTruthy();
    expect(
      within(tile("Nueva transferencia")).getByText(
        "Mueve dinero entre dos cuentas",
      ),
    ).toBeTruthy();
    expect(
      within(tile("Ver movimientos del mes")).getByText(
        "La lista filtrada por el mes en curso",
      ),
    ).toBeTruthy();
  });

  it("shows the Estado panel with its two blocks", async () => {
    await openInicio();

    const estado = screen.getByRole("complementary", { name: "Estado" });
    expect(within(estado).getByText("Copias de seguridad")).toBeTruthy();
  });
});

describe("Inicio never shows amounts (R50)", () => {
  it("loads no accounts, balances or movements and shows no figure", async () => {
    await openInicio();

    const text = document.body.textContent ?? "";
    expect(text).not.toContain("9.876,54");
    expect(text).not.toContain("1.200,00");
    expect(text).not.toContain("Cuenta corriente");
    expect(text).not.toContain("gasto 9");
    expect(api.listAccounts).not.toHaveBeenCalled();
    expect(api.listCategories).not.toHaveBeenCalled();
    expect(api.listMovements).not.toHaveBeenCalled();
    expect(api.accountBalances).not.toHaveBeenCalled();
    expect(api.monthlySummary).not.toHaveBeenCalled();
  });

  it("shows no amounts again after coming back from a view with figures", async () => {
    await openInicio();
    fireEvent.click(screen.getByRole("button", { name: "Cuentas" }));
    expect((await screen.findAllByText(/9\.876,54/)).length).toBeGreaterThan(0);
    expect(screen.getByText("Cuenta corriente")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Inicio" }));

    expect(screen.queryByText(/9\.876,54/)).toBeNull();
    expect(screen.queryByText("Cuenta corriente")).toBeNull();
  });
});

describe("quick actions open the form of their type (R49)", () => {
  it("Nuevo gasto opens the gasto form with today's date and the last account used", async () => {
    const dialog = await openForm("Nuevo gasto");

    expect(
      (within(dialog).getByRole("radio", { name: "Gasto" }) as HTMLInputElement)
        .checked,
    ).toBe(true);
    expect(field(dialog, "Fecha").value).toBe("2026-11-28");
    expect(field(dialog, "Cuenta").value).toBe("2");
    expect(field(dialog, "Categoría").value).toBe("1");
  });

  it("Nuevo ingreso opens the ingreso form with an income category", async () => {
    const dialog = await openForm("Nuevo ingreso");

    expect(
      (
        within(dialog).getByRole("radio", {
          name: "Ingreso",
        }) as HTMLInputElement
      ).checked,
    ).toBe(true);
    expect(field(dialog, "Fecha").value).toBe("2026-11-28");
    expect(field(dialog, "Cuenta").value).toBe("1");
    expect(field(dialog, "Categoría").value).toBe("3");
  });

  it("Nueva transferencia opens the transfer form with two accounts", async () => {
    const dialog = await openForm("Nueva transferencia");

    expect(
      (
        within(dialog).getByRole("radio", {
          name: "Transferencia",
        }) as HTMLInputElement
      ).checked,
    ).toBe(true);
    expect(field(dialog, "Cuenta de origen").value).toBe("1");
    expect(field(dialog, "Cuenta de destino").value).toBe("2");
  });
});

describe("saving from a quick action (R51)", () => {
  it("stays on Inicio and confirms without the amount", async () => {
    const dialog = await openForm("Nuevo gasto");
    fireEvent.change(field(dialog, "Importe (€)"), {
      target: { value: "12,50" },
    });

    fireEvent.submit(within(dialog).getByRole("button", { name: /Guardar/ }));

    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(api.createMovement).toHaveBeenCalledWith({
      date: "2026-11-28",
      amount: 1250,
      note: null,
      kind: { type: "gasto", accountId: 2, categoryId: 1 },
    });
    expect(
      screen.getByRole("heading", { name: "Inicio", level: 1 }),
    ).toBeTruthy();
    expect(screen.getByRole("status").textContent).toBe("Gasto guardado.");
    expect(document.body.textContent).not.toContain("12,50");
  });

  it("confirms the ingreso and stays on Inicio", async () => {
    const dialog = await openForm("Nuevo ingreso");
    fireEvent.change(field(dialog, "Importe (€)"), {
      target: { value: "3" },
    });

    fireEvent.submit(within(dialog).getByRole("button", { name: /Guardar/ }));

    await vi.waitFor(() => expect(api.createMovement).toHaveBeenCalledTimes(1));
    expect((await screen.findByRole("status")).textContent).toBe(
      "Ingreso guardado.",
    );
    expect(screen.queryByRole("heading", { name: "Movimientos" })).toBeNull();
  });
});

describe("Ver movimientos del mes (R49)", () => {
  it("opens Movimientos with only the current month set", async () => {
    await openInicio();
    fireEvent.click(tile("Ver movimientos del mes"));

    expect(await screen.findByText("gasto 9")).toBeTruthy();
    expect(field(document.body, "Mes").value).toBe("2026-11");
    expect(field(document.body, "Cuenta").value).toBe("");
    expect(field(document.body, "Categoría").value).toBe("");
    expect(field(document.body, "Tipo").value).toBe("");
    expect(
      (screen.getByLabelText("Buscar en el concepto") as HTMLInputElement)
        .value,
    ).toBe("");
    expect(
      screen
        .getByRole("button", { name: "Movimientos" })
        .getAttribute("aria-current"),
    ).toBe("page");
  });
});

describe("Estado: update notice (R47–R48)", () => {
  it("shows the new version in the Estado panel with both choices", async () => {
    vi.mocked(api.checkUpdate).mockResolvedValue(found);
    await openInicio();

    const estado = screen.getByRole("complementary", { name: "Estado" });
    expect(
      await within(estado).findByText("Hay una nueva versión 1.4.0"),
    ).toBeTruthy();
    expect(
      within(estado).getByText(
        "La app se reinicia sola al terminar de instalarla.",
      ),
    ).toBeTruthy();
    expect(within(estado).getByText("Actualización")).toBeTruthy();
    expect(
      within(estado).getByRole("button", { name: "Actualizar ahora" }),
    ).toBeTruthy();
    expect(
      within(estado).getByRole("button", { name: "Más tarde" }),
    ).toBeTruthy();
    expect(api.installUpdate).not.toHaveBeenCalled();
  });

  it("hides the notice for the session after Más tarde", async () => {
    vi.mocked(api.checkUpdate).mockResolvedValue(found);
    await openInicio();
    fireEvent.click(await screen.findByRole("button", { name: "Más tarde" }));

    expect(screen.queryByText("Hay una nueva versión 1.4.0")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Categorías" }));
    await screen.findByRole("heading", { name: "Categorías", level: 1 });
    expect(screen.queryByText("Hay una nueva versión 1.4.0")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Inicio" }));
    expect(screen.queryByText("Hay una nueva versión 1.4.0")).toBeNull();
    expect(api.installUpdate).not.toHaveBeenCalled();
  });

  it("shows no Actualización block without a newer version", async () => {
    await openInicio();

    expect(screen.queryByText("Actualización")).toBeNull();
    expect(screen.queryByText(/Hay una nueva versión/)).toBeNull();
  });

  it("shows nothing when the check fails", async () => {
    vi.mocked(api.checkUpdate).mockRejectedValue(
      new api.ApiError("update_check", "offline"),
    );
    await openInicio();

    expect(screen.queryByText("Actualización")).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

describe("Estado: backup status (R52)", () => {
  it("shows when the last automatic backup was made", async () => {
    await openInicio();

    const estado = screen.getByRole("complementary", { name: "Estado" });
    expect(within(estado).getByText("Última copia: 28/11/2026.")).toBeTruthy();
    expect(within(estado).queryByText(WARNING)).toBeNull();
  });

  it("shows the no-folder warning and chooses a folder from there", async () => {
    vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
    vi.mocked(api.chooseBackupFolder).mockImplementation(() => {
      vi.mocked(api.backupStatus).mockResolvedValue(withFolder);
      return Promise.resolve(withFolder);
    });
    await openInicio();

    expect(screen.getAllByText(WARNING)).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: "Elegir carpeta" }));

    expect(await screen.findByText("Última copia: 28/11/2026.")).toBeTruthy();
    expect(screen.queryByText(WARNING)).toBeNull();
    expect(api.chooseBackupFolder).toHaveBeenCalledTimes(1);
  });

  it("keeps the fixed warning of R25 in the other views", async () => {
    vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
    await openInicio();
    expect(screen.getAllByText(WARNING)).toHaveLength(1);

    fireEvent.click(screen.getByRole("button", { name: "Categorías" }));

    expect(await screen.findByText(WARNING)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Ir a Copias" })).toBeTruthy();
  });
});

describe("the N shortcut keeps working (R35–R36, R53)", () => {
  it("from Inicio", async () => {
    await openInicio();

    fireEvent.keyDown(document.body, { key: "n" });

    const dialog = await screen.findByRole("dialog", {
      name: "Nuevo movimiento",
    });
    expect(field(dialog, "Cuenta").value).toBe("2");
  });

  it("from another view", async () => {
    await openInicio();
    fireEvent.click(screen.getByRole("button", { name: "Categorías" }));
    await screen.findByRole("heading", { name: "Categorías", level: 1 });

    fireEvent.keyDown(document.body, { key: "n" });

    expect(
      await screen.findByRole("dialog", { name: "Nuevo movimiento" }),
    ).toBeTruthy();
  });
});

it("shows the version in the sidebar foot (R52)", async () => {
  await openInicio();

  expect(screen.getByText(`contaman ${version}`)).toBeTruthy();
});
