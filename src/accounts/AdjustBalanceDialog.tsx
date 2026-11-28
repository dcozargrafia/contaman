import { useState, type FormEvent } from "react";
import { adjustBalance, type Account } from "../api";
import Dialog from "../shared/Dialog";
import { INVALID_AMOUNT_MESSAGE } from "../shared/errors";
import { DialogActions, FormError } from "../shared/FormParts";
import { centsToInput, parseEuros } from "../shared/money";
import { useSubmit } from "../shared/useSubmit";

/** Today as a local `YYYY-MM-DD` (not UTC: the adjustment belongs to Dani's calendar day). */
function today(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

/** R8: Dani enters the real balance and the core creates the `ajuste` for the difference. */
export default function AdjustBalanceDialog({
  account,
  balance,
  onClose,
  onSaved,
}: {
  account: Account;
  balance: number;
  onClose: () => void;
  onSaved: () => void;
}) {
  const [real, setReal] = useState(centsToInput(balance));
  const [alreadyMatches, setAlreadyMatches] = useState(false);
  const { error, setError, pending, run } = useSubmit();

  function onSubmit(event: FormEvent) {
    event.preventDefault();
    const cents = parseEuros(real);
    if (cents === undefined) {
      setError(INVALID_AMOUNT_MESSAGE);
      return;
    }
    void run(async () => {
      // `null`: nothing to correct, which is a normal outcome and not an error.
      const adjustment = await adjustBalance(account.id, cents, today());
      if (adjustment === null) {
        setAlreadyMatches(true);
        return;
      }
      onSaved();
    });
  }

  return (
    <Dialog title={`Ajustar saldo · ${account.name}`} onClose={onClose}>
      {alreadyMatches ? (
        <div>
          <p role="status">
            El saldo real coincide con el calculado: no se creó ningún ajuste.
          </p>
          <div className="actions">
            <button
              type="button"
              className="btn primary"
              onClick={onClose}
              autoFocus
            >
              Cerrar
            </button>
          </div>
        </div>
      ) : (
        <form onSubmit={onSubmit}>
          <p>
            Indica cuánto dinero hay realmente. Contaman creará un ajuste con la
            diferencia.
          </p>
          <label className="field">
            Saldo real (€)
            <input
              type="text"
              inputMode="decimal"
              value={real}
              onChange={(e) => setReal(e.target.value)}
              autoFocus
            />
          </label>
          <FormError message={error} />
          <DialogActions
            onCancel={onClose}
            submitLabel="Crear ajuste"
            pending={pending}
          />
        </form>
      )}
    </Dialog>
  );
}
