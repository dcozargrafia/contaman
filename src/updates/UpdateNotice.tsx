import { useState } from "react";
import { checkUpdate, installUpdate, type UpdateInfo } from "../api";
import { errorMessage } from "../shared/errors";
import { useLoad, type Loaded } from "../shared/useLoad";

type Install =
  | { status: "idle" }
  | { status: "installing" }
  | { status: "failed"; message: string };

/** Everything the Inicio status panel needs to show the update notice (R47–R48). */
export interface UpdateNoticeState {
  check: Loaded<UpdateInfo | null>;
  /** Set once the user chose "Más tarde": the notice stays hidden for the session. */
  later: boolean;
  install: Install;
  updateNow: () => void;
  askLater: () => void;
}

/**
 * Checks once for a newer version when the app starts (R47) and holds the answer for the
 * whole session. App owns it because the notice is shown in Inicio's status panel, which is
 * unmounted when the user leaves the view: "Más tarde" must survive going away and back.
 */
export function useUpdateNotice(): UpdateNoticeState {
  const { state } = useLoad(checkUpdate);
  const [later, setLater] = useState(false);
  const [install, setInstall] = useState<Install>({ status: "idle" });

  async function updateNow() {
    setInstall({ status: "installing" });
    try {
      // On success the app restarts, so there is no state to come back to.
      await installUpdate();
    } catch (error) {
      setInstall({ status: "failed", message: errorMessage(error) });
    }
  }

  return {
    check: state,
    later,
    install,
    updateNow: () => void updateNow(),
    askLater: () => setLater(true),
  };
}

/**
 * The "Actualización" block of the Inicio status panel (R47–R48). It installs only after
 * "Actualizar ahora"; a failed or empty check renders nothing, because Rust already logged
 * the cause and the app works as usual.
 */
export default function UpdateNotice({
  notice,
}: {
  notice: UpdateNoticeState;
}) {
  const { check, later, install } = notice;
  if (later || check.status !== "ready" || check.data === null) return null;
  const installing = install.status === "installing";

  return (
    <div className="block">
      <h3>Actualización</h3>
      <p className="msg">Hay una nueva versión {check.data.version}</p>
      <p className="hint">La app se reinicia sola al terminar de instalarla.</p>
      {installing && <p>Actualizando…</p>}
      {install.status === "failed" && <p role="alert">{install.message}</p>}
      <div className="btnrow">
        <button
          type="button"
          className="btn primary"
          disabled={installing}
          onClick={notice.updateNow}
        >
          Actualizar ahora
        </button>
        <button
          type="button"
          className="btn"
          disabled={installing}
          onClick={notice.askLater}
        >
          Más tarde
        </button>
      </div>
    </div>
  );
}
