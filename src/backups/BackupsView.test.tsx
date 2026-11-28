import { fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../api";
import App from "../App";

vi.mock("../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../api")>()),
  listAccounts: vi.fn(),
  accountBalances: vi.fn(),
  backupStatus: vi.fn(),
  chooseBackupFolder: vi.fn(),
  restoreBackup: vi.fn(),
}));

const backups: api.BackupInfo[] = [
  { fileName: "contaman-2026-11-28.db", date: "2026-11-28" },
  { fileName: "contaman-2026-11-27.db", date: "2026-11-27" },
];

const withFolder: api.BackupStatus = {
  folder: "/Volumes/disco/contaman",
  backups,
  listError: null,
  lastAutomatic: null,
};

const noFolder: api.BackupStatus = {
  folder: null,
  backups: [],
  listError: null,
  lastAutomatic: null,
};

beforeEach(() => {
  vi.mocked(api.listAccounts).mockResolvedValue([]);
  vi.mocked(api.accountBalances).mockResolvedValue([]);
  vi.mocked(api.backupStatus).mockResolvedValue(withFolder);
});

afterEach(() => {
  vi.resetAllMocks();
});

async function openCopias() {
  render(<App />);
  fireEvent.click(screen.getByRole("button", { name: "Copias" }));
  await screen.findByRole("heading", { name: "Copias", level: 1 });
}

describe("BackupsView", () => {
  it("shows the chosen folder and offers to change it", async () => {
    await openCopias();

    expect(await screen.findByText("/Volumes/disco/contaman")).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "Cambiar carpeta" }),
    ).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Elegir carpeta" })).toBeNull();
  });

  it("says no folder is chosen and offers to choose one", async () => {
    vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
    await openCopias();

    expect(await screen.findByText("No hay carpeta elegida.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Elegir carpeta" })).toBeTruthy();
    expect(screen.queryByText("Copias disponibles")).toBeNull();
  });

  it("lists the backups newest first with dd/mm/yyyy dates and file names", async () => {
    await openCopias();

    await screen.findByText("Copias disponibles");
    const rows = screen.getAllByRole("row").slice(1);
    expect(rows).toHaveLength(2);
    expect(within(rows[0]).getByText("28/11/2026")).toBeTruthy();
    expect(
      within(rows[0]).getByRole("cell", { name: "contaman-2026-11-28.db" }),
    ).toBeTruthy();
    expect(within(rows[1]).getByText("27/11/2026")).toBeTruthy();
    expect(
      within(rows[1]).getByRole("cell", { name: "contaman-2026-11-27.db" }),
    ).toBeTruthy();
  });

  it("says so when the folder has no backups yet", async () => {
    vi.mocked(api.backupStatus).mockResolvedValue({
      ...withFolder,
      backups: [],
    });
    await openCopias();

    expect(await screen.findByText("No hay copias todavía.")).toBeTruthy();
  });

  it("shows the list error without hiding the chosen folder", async () => {
    vi.mocked(api.backupStatus).mockResolvedValue({
      ...withFolder,
      backups: [],
      listError: { code: "backup_io", message: "io" },
    });
    await openCopias();

    expect((await screen.findByRole("alert")).textContent).toContain(
      "No se pudo leer ni escribir en la carpeta de copias",
    );
    expect(screen.getByText("/Volumes/disco/contaman")).toBeTruthy();
    expect(screen.queryByText("No hay copias todavía.")).toBeNull();
  });

  describe("last automatic backup", () => {
    it("reports a backup created", async () => {
      vi.mocked(api.backupStatus).mockResolvedValue({
        ...withFolder,
        lastAutomatic: { type: "created", backup: backups[0] },
      });
      await openCopias();

      expect(
        await screen.findByText(
          "Copia automática creada: contaman-2026-11-28.db (28/11/2026).",
        ),
      ).toBeTruthy();
    });

    it("reports that today's backup was already made", async () => {
      vi.mocked(api.backupStatus).mockResolvedValue({
        ...withFolder,
        lastAutomatic: { type: "alreadyMade" },
      });
      await openCopias();

      expect(
        await screen.findByText(
          "La copia de hoy ya estaba hecha: no se crea otra.",
        ),
      ).toBeTruthy();
    });

    it("reports a failure with its message", async () => {
      vi.mocked(api.backupStatus).mockResolvedValue({
        ...withFolder,
        lastAutomatic: {
          type: "failed",
          error: { code: "backup_io", message: "io" },
        },
      });
      await openCopias();

      expect(
        await screen.findByText(
          /La última copia automática falló\. No se pudo leer ni escribir/,
        ),
      ).toBeTruthy();
    });

    it("shows nothing when no automatic backup was attempted", async () => {
      await openCopias();
      await screen.findByText("Copias disponibles");

      expect(screen.queryByText(/copia automática/i)).toBeNull();
    });
  });

  describe("choosing the folder", () => {
    it("shows the new folder and its backups after choosing one", async () => {
      vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
      vi.mocked(api.chooseBackupFolder).mockImplementation(() => {
        vi.mocked(api.backupStatus).mockResolvedValue(withFolder);
        return Promise.resolve(withFolder);
      });
      await openCopias();

      fireEvent.click(
        await screen.findByRole("button", { name: "Elegir carpeta" }),
      );

      expect(await screen.findByText("/Volumes/disco/contaman")).toBeTruthy();
      expect(
        screen.getByRole("cell", { name: "contaman-2026-11-28.db" }),
      ).toBeTruthy();
      expect(
        screen.getByRole("button", { name: "Cambiar carpeta" }),
      ).toBeTruthy();
    });

    it("changes nothing when the picker is cancelled", async () => {
      vi.mocked(api.backupStatus).mockResolvedValue(noFolder);
      vi.mocked(api.chooseBackupFolder).mockResolvedValue(null);
      await openCopias();

      fireEvent.click(
        await screen.findByRole("button", { name: "Elegir carpeta" }),
      );

      await vi.waitFor(() =>
        expect(api.chooseBackupFolder).toHaveBeenCalledTimes(1),
      );
      expect(await screen.findByText("No hay carpeta elegida.")).toBeTruthy();
      expect(screen.queryByRole("alert")).toBeNull();
      expect(
        screen.getByRole("button", { name: "Elegir carpeta" }),
      ).toHaveProperty("disabled", false);
    });

    it("shows the message of the error and keeps the previous folder", async () => {
      vi.mocked(api.chooseBackupFolder).mockRejectedValue(
        new api.ApiError("backup_io", "io"),
      );
      await openCopias();

      fireEvent.click(
        await screen.findByRole("button", { name: "Cambiar carpeta" }),
      );

      expect((await screen.findByRole("alert")).textContent).toContain(
        "No se pudo leer ni escribir en la carpeta de copias",
      );
      expect(screen.getByText("/Volumes/disco/contaman")).toBeTruthy();
    });
  });

  describe("restoring", () => {
    async function askToRestore(index = 0) {
      await openCopias();
      await screen.findByText("Copias disponibles");
      fireEvent.click(
        screen.getAllByRole("button", { name: /^Restaurar/ })[index],
      );
      return await screen.findByRole("dialog");
    }

    it("asks for confirmation saying the data is replaced and a copy is saved first", async () => {
      const dialog = within(await askToRestore());

      expect(
        dialog.getByText(/se reemplazan los datos actuales/i),
      ).toBeTruthy();
      expect(
        dialog.getByText(/antes se guarda una copia de los datos actuales/i),
      ).toBeTruthy();
      expect(dialog.getByText(/contaman-2026-11-28\.db/)).toBeTruthy();
      expect(api.restoreBackup).not.toHaveBeenCalled();
    });

    it("does nothing when the confirmation is cancelled", async () => {
      const dialog = within(await askToRestore());

      fireEvent.click(dialog.getByRole("button", { name: "Cancelar" }));

      expect(screen.queryByRole("dialog")).toBeNull();
      expect(api.restoreBackup).not.toHaveBeenCalled();
    });

    it("restores the chosen file, reports the saved copy and refreshes the data", async () => {
      vi.mocked(api.restoreBackup).mockResolvedValue({
        fileName: "contaman-2026-11-28-2.db",
        date: "2026-11-28",
      });
      const dialog = within(await askToRestore(1));
      const accountCalls = vi.mocked(api.listAccounts).mock.calls.length;

      fireEvent.click(dialog.getByRole("button", { name: "Restaurar" }));

      expect(await screen.findByText(/contaman-2026-11-28-2\.db/)).toBeTruthy();
      expect(api.restoreBackup).toHaveBeenCalledWith("contaman-2026-11-27.db");
      expect(screen.queryByRole("dialog")).toBeNull();

      // Back on a data view, the data is loaded again (nothing stale survives).
      fireEvent.click(screen.getByRole("button", { name: "Cuentas" }));
      await screen.findByRole("heading", { name: "Cuentas", level: 1 });
      await vi.waitFor(() =>
        expect(vi.mocked(api.listAccounts).mock.calls.length).toBeGreaterThan(
          accountCalls,
        ),
      );
    });

    it("keeps the dialog open with the message when the restore fails", async () => {
      vi.mocked(api.restoreBackup).mockRejectedValue(
        new api.ApiError("invalid_backup", "bad"),
      );
      const dialog = within(await askToRestore());

      fireEvent.click(dialog.getByRole("button", { name: "Restaurar" }));

      expect(
        await dialog.findByText(
          "El archivo no es una copia de seguridad válida de contaman",
        ),
      ).toBeTruthy();
      expect(screen.getByRole("dialog")).toBeTruthy();
    });
  });
});
