import { useState } from "react";
import type { AutomaticBackup, BackupStatus } from "../api";
import { NO_FOLDER_WARNING } from "../backups/BackupWarning";
import { useChooseFolder } from "../backups/useChooseFolder";
import { type Filters, NO_FILTERS } from "../movements/filters";
import type { MovementType } from "../movements/MovementFormDialog";
import QuickEntryDialog from "../movements/QuickEntryDialog";
import { formatDate, formatLongDate, monthKey } from "../shared/dates";
import { codeMessage, errorMessage } from "../shared/errors";
import type { Loaded } from "../shared/useLoad";
import UpdateNotice, { type UpdateNoticeState } from "../updates/UpdateNotice";

const SAVED: Record<MovementType, string> = {
  gasto: "Gasto guardado.",
  ingreso: "Ingreso guardado.",
  transferencia: "Transferencia guardada.",
};

const NO_BACKUP_YET = "Se hace una copia automática cada día que abres la app.";

/** What the status panel says about the last automatic backup (R22). */
function lastBackupText(last: AutomaticBackup): string {
  switch (last.type) {
    case "created":
      return `Última copia: ${formatDate(last.backup.date)}.`;
    case "alreadyMade":
      return "La copia de hoy ya está hecha.";
    case "failed":
      return `La última copia automática falló. ${codeMessage(last.error.code)}`;
  }
}

/** The "Copias de seguridad" block: the state of the backups, or the R25 warning (R23, R52). */
function BackupsBlock({
  status,
  onChanged,
}: {
  status: Loaded<BackupStatus>;
  onChanged: () => void;
}) {
  const { choose, error, choosing } = useChooseFolder(onChanged);
  const data = status.status === "ready" ? status.data : undefined;
  const last = data?.lastAutomatic;

  return (
    <div className="block">
      <h3>Copias de seguridad</h3>
      {status.status === "loading" && (
        <p className="hint">Comprobando las copias…</p>
      )}
      {status.status === "error" && (
        <p className="hint">{errorMessage(status.error)}</p>
      )}
      {data?.folder === null && (
        <div className="warnbox">
          <p>{NO_FOLDER_WARNING}</p>
          <button
            type="button"
            className="btn sm"
            disabled={choosing}
            onClick={choose}
          >
            Elegir carpeta
          </button>
        </div>
      )}
      {data && data.folder !== null && (
        <>
          <p className={last?.type === "failed" ? "warnbox" : "okline"}>
            {last ? lastBackupText(last) : NO_BACKUP_YET}
          </p>
          {data.listError && (
            <p className="hint">{codeMessage(data.listError.code)}</p>
          )}
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </div>
  );
}

/**
 * Inicio: the view the app opens on (R49). Quick actions and the status of the app, never
 * balances, amounts or movement details (R50): nothing is loaded until a quick action asks
 * for the form's accounts and categories.
 */
export default function HomeView({
  update,
  backupStatus,
  onBackupChanged,
  onOpenMovements,
}: {
  update: UpdateNoticeState;
  backupStatus: Loaded<BackupStatus>;
  /** Reads the backup status again after the folder changed. */
  onBackupChanged: () => void;
  onOpenMovements: (filters: Filters) => void;
}) {
  const [dialog, setDialog] = useState<MovementType>();
  const [saved, setSaved] = useState<string>();

  function open(type: MovementType) {
    setSaved(undefined);
    setDialog(type);
  }

  return (
    <section>
      <header className="home-head">
        <p className="eyebrow">contaman</p>
        <h1>Inicio</h1>
        <p className="date">{formatLongDate(new Date())}</p>
      </header>
      {saved && (
        <p className="saved" role="status">
          {saved}
        </p>
      )}
      <div className="cols2">
        <section aria-labelledby="home-actions">
          <h2 id="home-actions">Acciones rápidas</h2>
          <div className="tiles">
            <button
              type="button"
              className="tile primary"
              onClick={() => open("gasto")}
            >
              <span className="t-label">Nuevo gasto</span>
              <span className="t-desc">
                O pulsa <kbd>N</kbd> desde cualquier vista
              </span>
            </button>
            <button
              type="button"
              className="tile"
              onClick={() => open("ingreso")}
            >
              <span className="t-label">Nuevo ingreso</span>
              <span className="t-desc">Nómina, freelance u otros ingresos</span>
            </button>
            <button
              type="button"
              className="tile"
              onClick={() => open("transferencia")}
            >
              <span className="t-label">Nueva transferencia</span>
              <span className="t-desc">Mueve dinero entre dos cuentas</span>
            </button>
            <button
              type="button"
              className="tile"
              onClick={() =>
                onOpenMovements({ ...NO_FILTERS, month: monthKey(new Date()) })
              }
            >
              <span className="t-label">Ver movimientos del mes</span>
              <span className="t-desc">
                La lista filtrada por el mes en curso
              </span>
            </button>
          </div>
        </section>
        <aside className="panel" aria-labelledby="home-status">
          <h2 id="home-status">Estado</h2>
          <UpdateNotice notice={update} />
          <BackupsBlock status={backupStatus} onChanged={onBackupChanged} />
        </aside>
      </div>
      {dialog && (
        <QuickEntryDialog
          type={dialog}
          onClose={() => setDialog(undefined)}
          onSaved={() => {
            setSaved(SAVED[dialog]);
            setDialog(undefined);
          }}
        />
      )}
    </section>
  );
}
