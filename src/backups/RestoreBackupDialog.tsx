import { restoreBackup, type BackupInfo } from "../api";
import { formatDate } from "../shared/dates";
import Dialog from "../shared/Dialog";
import { FormError } from "../shared/FormParts";
import { useSubmit } from "../shared/useSubmit";

/** Confirms the restore of `backup` (R26): the current data is replaced, but saved first. */
export default function RestoreBackupDialog({
  backup,
  onClose,
  onRestored,
}: {
  backup: BackupInfo;
  onClose: () => void;
  onRestored: (savedCopy: BackupInfo) => void;
}) {
  const { error, pending, run } = useSubmit();

  async function confirm() {
    await run(async () => {
      onRestored(await restoreBackup(backup.fileName));
    });
  }

  return (
    <Dialog title="¿Restaurar esta copia?" onClose={onClose}>
      <p>
        Se reemplazan los datos actuales por los de la copia del{" "}
        {formatDate(backup.date)} ({backup.fileName}). Antes se guarda una copia
        de los datos actuales en la carpeta de copias.
      </p>
      <FormError message={error} />
      <div className="actions">
        <button type="button" className="btn" onClick={onClose} autoFocus>
          Cancelar
        </button>
        <button
          type="button"
          className="btn danger"
          disabled={pending}
          onClick={() => void confirm()}
        >
          Restaurar
        </button>
      </div>
    </Dialog>
  );
}
