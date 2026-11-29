import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../api";
import App from "../App";

vi.mock("../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../api")>()),
  listAccounts: vi.fn(),
  accountBalances: vi.fn(),
  backupStatus: vi.fn(),
  checkUpdate: vi.fn(),
  installUpdate: vi.fn(),
}));

const found: api.UpdateInfo = { version: "1.4.0", notes: "- Novedades" };

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(api.listAccounts).mockResolvedValue([]);
  vi.mocked(api.accountBalances).mockResolvedValue([]);
  vi.mocked(api.backupStatus).mockResolvedValue({
    folder: "/Volumes/disco/contaman",
    backups: [],
    listError: null,
    lastAutomatic: null,
  });
  vi.mocked(api.checkUpdate).mockResolvedValue(null);
});

describe("update notice", () => {
  it("offers the new version with both choices", async () => {
    vi.mocked(api.checkUpdate).mockResolvedValue(found);
    render(<App />);

    expect(await screen.findByText("Hay una nueva versión 1.4.0")).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "Actualizar ahora" }),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Más tarde" })).toBeTruthy();
    expect(api.installUpdate).not.toHaveBeenCalled();
  });

  it("hides the notice for the session after Más tarde", async () => {
    vi.mocked(api.checkUpdate).mockResolvedValue(found);
    render(<App />);
    fireEvent.click(await screen.findByRole("button", { name: "Más tarde" }));

    expect(screen.queryByText("Hay una nueva versión 1.4.0")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Categorías" }));
    expect(screen.queryByText("Hay una nueva versión 1.4.0")).toBeNull();
    expect(api.installUpdate).not.toHaveBeenCalled();
  });

  it("installs only after Actualizar ahora and shows it is working", async () => {
    vi.mocked(api.checkUpdate).mockResolvedValue(found);
    // Never settles: the app relaunches while the install is pending.
    vi.mocked(api.installUpdate).mockReturnValue(new Promise(() => {}));
    render(<App />);
    fireEvent.click(
      await screen.findByRole("button", { name: "Actualizar ahora" }),
    );

    expect(api.installUpdate).toHaveBeenCalledTimes(1);
    expect(await screen.findByText("Actualizando…")).toBeTruthy();
    const buttons = screen.getAllByRole("button", {
      name: /Actualiz|Más tarde/,
    });
    for (const button of buttons) {
      expect((button as HTMLButtonElement).disabled).toBe(true);
    }
  });

  it("shows the failure in Spanish and lets the user try again", async () => {
    vi.mocked(api.checkUpdate).mockResolvedValue(found);
    vi.mocked(api.installUpdate).mockRejectedValue(
      new api.ApiError("update_install", "boom"),
    );
    render(<App />);
    fireEvent.click(
      await screen.findByRole("button", { name: "Actualizar ahora" }),
    );

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("No se pudo instalar la actualización");
    expect(
      (
        screen.getByRole("button", {
          name: "Actualizar ahora",
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(false);
  });

  it("shows nothing when there is no newer version", async () => {
    render(<App />);
    await vi.waitFor(() => expect(api.checkUpdate).toHaveBeenCalledTimes(1));

    expect(screen.queryByText(/Hay una nueva versión/)).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("shows nothing when the check fails", async () => {
    vi.mocked(api.checkUpdate).mockRejectedValue(
      new api.ApiError("update_check", "offline"),
    );
    render(<App />);
    await vi.waitFor(() => expect(api.checkUpdate).toHaveBeenCalledTimes(1));
    await screen.findByRole("heading", { name: "Cuentas", level: 1 });

    expect(screen.queryByText(/Hay una nueva versión/)).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("renders the app before the check answers", async () => {
    vi.mocked(api.checkUpdate).mockReturnValue(new Promise(() => {}));
    render(<App />);

    expect(
      screen.getByRole("heading", { name: "Cuentas", level: 1 }),
    ).toBeTruthy();
    expect(screen.getByRole("navigation", { name: "Secciones" })).toBeTruthy();
    expect(screen.queryByText(/Hay una nueva versión/)).toBeNull();
  });
});
