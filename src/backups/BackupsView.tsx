import { useState } from "react";
import {
  chooseBackupFolder,
  type AutomaticBackup,
  type BackupInfo,
  type BackupStatus,
} from "../api";
import { formatDate } from "../shared/dates";
import { codeMessage, errorMessage } from "../shared/errors";
import { FormError } from "../shared/FormParts";
import type { Loaded } from "../shared/useLoad";
import { LoadState } from "../shared/ViewParts";
import RestoreBackupDialog from "./RestoreBackupDialog";

function automaticText(last: AutomaticBackup): string {
  switch (last.type) {
    case "created":
      return `Copia automática creada: ${last.backup.fileName} (${formatDate(last.backup.date)}).`;
    case "alreadyMade":
      return "La copia de hoy ya estaba hecha: no se crea otra.";
    case "failed":
      return `La última copia automática falló. ${codeMessage(last.error.code)}`;
  }
}

/** Copias: choose the backup folder (R23), see the backups and restore one (R26). */
export default function BackupsView({
  status,
  onChanged,
  onRetry,
}: {
  status: Loaded<BackupStatus>;
  /** Called after the folder or the backups changed, so the status is read again. */
  onChanged: () => void;
  onRetry: () => void;
}) {
  const [restoring, setRestoring] = useState<BackupInfo>();
  const [saved, setSaved] = useState<BackupInfo>();
  const [chooseError, setChooseError] = useState<string>();
  const [choosing, setChoosing] = useState(false);

  async function chooseFolder() {
    setChooseError(undefined);
    setChoosing(true);
    try {
      // `null` means the picker was cancelled: nothing changed.
      if (await chooseBackupFolder()) onChanged();
    } catch (cause) {
      setChooseError(errorMessage(cause));
    } finally {
      setChoosing(false);
    }
  }

  function restored(savedCopy: BackupInfo) {
    setRestoring(undefined);
    setSaved(savedCopy);
    onChanged();
  }

  const data = status.status === "ready" ? status.data : undefined;

  return (
    <section>
      <div className="head">
        <h1>Copias</h1>
        <div className="tools">
          <button
            type="button"
            className="btn primary"
            disabled={choosing}
            onClick={() => void chooseFolder()}
          >
            {data?.folder ? "Cambiar carpeta" : "Elegir carpeta"}
          </button>
        </div>
      </div>
      <FormError message={chooseError} />
      {saved && (
        <p role="status" className="adjline">
          Copia restaurada. Los datos anteriores se guardaron en{" "}
          {saved.fileName}.
        </p>
      )}
      <LoadState
        status={status.status}
        error={
          status.status === "error" ? errorMessage(status.error) : undefined
        }
        onRetry={onRetry}
      >
        {data && (
          <>
            <div className="card mb">
              <div className="folder">
                {data.folder ? (
                  <p>
                    Carpeta de copias: <code>{data.folder}</code>
                  </p>
                ) : (
                  <p>No hay carpeta elegida.</p>
                )}
                {data.lastAutomatic && (
                  <p>{automaticText(data.lastAutomatic)}</p>
                )}
              </div>
              {data.listError && (
                <div className="notice">
                  <p role="alert">{codeMessage(data.listError.code)}</p>
                  <button type="button" className="btn" onClick={onChanged}>
                    Reintentar
                  </button>
                </div>
              )}
            </div>
            {data.folder && !data.listError && (
              <>
                <h2 className="sec">Copias disponibles</h2>
                <div className="card">
                  {data.backups.length === 0 ? (
                    <p className="empty">No hay copias todavía.</p>
                  ) : (
                    <table>
                      <thead>
                        <tr>
                          <th scope="col">Fecha</th>
                          <th scope="col">Archivo</th>
                          <th scope="col">
                            <span className="sr">Acciones</span>
                          </th>
                        </tr>
                      </thead>
                      <tbody>
                        {data.backups.map((backup) => (
                          <tr key={backup.fileName}>
                            <td className="num">{formatDate(backup.date)}</td>
                            <td>{backup.fileName}</td>
                            <td>
                              <div className="row-actions">
                                <button
                                  type="button"
                                  className="btn sm"
                                  onClick={() => setRestoring(backup)}
                                >
                                  Restaurar
                                  <span className="sr"> {backup.fileName}</span>
                                </button>
                              </div>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  )}
                </div>
              </>
            )}
          </>
        )}
      </LoadState>
      {restoring && (
        <RestoreBackupDialog
          backup={restoring}
          onClose={() => setRestoring(undefined)}
          onRestored={restored}
        />
      )}
    </section>
  );
}
