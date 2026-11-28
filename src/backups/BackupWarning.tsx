/** The fixed warning of R25: shown on every view until a backup folder is chosen. */
export default function BackupWarning({
  onGoToBackups,
}: {
  onGoToBackups: () => void;
}) {
  return (
    <div className="warning" role="status">
      <p>
        No hay carpeta para las copias de seguridad: contaman no hace copias
        hasta que elijas una.
      </p>
      <button type="button" className="btn sm" onClick={onGoToBackups}>
        Ir a Copias
      </button>
    </div>
  );
}
