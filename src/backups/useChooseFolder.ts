import { useState } from "react";
import { chooseBackupFolder } from "../api";
import { errorMessage } from "../shared/errors";

/**
 * Choosing the backup folder (R23) from anywhere it is offered: Copias and the Inicio
 * status panel. A cancelled picker (`null`) changes nothing, and the caller refreshes
 * the status through `onChanged`.
 */
export function useChooseFolder(onChanged: () => void) {
  const [error, setError] = useState<string>();
  const [choosing, setChoosing] = useState(false);

  async function choose() {
    setError(undefined);
    setChoosing(true);
    try {
      if (await chooseBackupFolder()) onChanged();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setChoosing(false);
    }
  }

  return { choose: () => void choose(), error, choosing };
}
