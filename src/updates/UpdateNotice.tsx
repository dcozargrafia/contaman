import { useState } from "react";
import { checkUpdate, installUpdate } from "../api";
import { errorMessage } from "../shared/errors";
import { useLoad } from "../shared/useLoad";

type Install =
  | { status: "idle" }
  | { status: "installing" }
  | { status: "failed"; message: string };

/**
 * Checks once for a newer version when the app starts (R47) and offers it. It installs only
 * after "Actualizar ahora" (R48). A failed or empty check renders nothing: Rust already
 * logged the cause and the app works as usual.
 */
export default function UpdateNotice() {
  const { state } = useLoad(checkUpdate);
  const [later, setLater] = useState(false);
  const [install, setInstall] = useState<Install>({ status: "idle" });

  if (later || state.status !== "ready" || state.data === null) return null;
  const installing = install.status === "installing";

  async function updateNow() {
    setInstall({ status: "installing" });
    try {
      // On success the app restarts, so there is no state to come back to.
      await installUpdate();
    } catch (error) {
      setInstall({ status: "failed", message: errorMessage(error) });
    }
  }

  return (
    <div className="warning" role="status">
      <p>Hay una nueva versión {state.data.version}</p>
      {installing && <p>Actualizando…</p>}
      {install.status === "failed" && <p role="alert">{install.message}</p>}
      <div className="actions">
        <button
          type="button"
          className="btn sm"
          disabled={installing}
          onClick={() => void updateNow()}
        >
          Actualizar ahora
        </button>
        <button
          type="button"
          className="btn sm"
          disabled={installing}
          onClick={() => setLater(true)}
        >
          Más tarde
        </button>
      </div>
    </div>
  );
}
