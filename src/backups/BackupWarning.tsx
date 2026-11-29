/** The fixed warning of R25: shown in Inicio's status panel and as a banner in the other views. */
export const NO_FOLDER_WARNING =
  "No hay carpeta para las copias de seguridad: contaman no hace copias hasta que elijas una.";

/** The banner form of the R25 warning; Inicio shows the same sentence inside its status panel. */
export default function BackupWarning({
  onGoToBackups,
}: {
  onGoToBackups: () => void;
}) {
  return (
    <div className="warning" role="status">
      <p>{NO_FOLDER_WARNING}</p>
      <button type="button" className="btn sm" onClick={onGoToBackups}>
        Ir a Copias
      </button>
    </div>
  );
}
