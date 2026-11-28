import { useState } from "react";
import { errorMessage } from "./errors";

/** Tracks a dialog's pending request and the Spanish message of its failure, if any. */
export function useSubmit() {
  const [error, setError] = useState<string>();
  const [pending, setPending] = useState(false);

  async function run(action: () => Promise<void>) {
    setError(undefined);
    setPending(true);
    try {
      await action();
    } catch (cause) {
      setError(errorMessage(cause));
      setPending(false);
    }
  }

  return { error, setError, pending, run };
}
