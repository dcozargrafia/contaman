import { useState, type FormEvent } from "react";
import { createAccount, editAccount, type Account } from "../api";
import Dialog from "../shared/Dialog";
import { INVALID_AMOUNT_MESSAGE } from "../shared/errors";
import { DialogActions, FormError, Hint } from "../shared/FormParts";
import { centsToInput, parseEuros } from "../shared/money";
import { useSubmit } from "../shared/useSubmit";

/**
 * Creates an account, or edits the name and opening balance of `account`. An edit is
 * confirmed in a second step because it moves the current balance.
 */
export default function AccountFormDialog({
  account,
  onClose,
  onSaved,
}: {
  account?: Account;
  onClose: () => void;
  onSaved: () => void;
}) {
  const [name, setName] = useState(account?.name ?? "");
  const [opening, setOpening] = useState(
    centsToInput(account?.openingBalance ?? 0),
  );
  const [confirming, setConfirming] = useState(false);
  const { error, setError, pending, run } = useSubmit();

  async function save() {
    const cents = parseEuros(opening);
    if (cents === undefined) {
      setConfirming(false);
      setError(INVALID_AMOUNT_MESSAGE);
      return;
    }
    await run(async () => {
      const trimmed = name.trim();
      if (account) await editAccount(account.id, trimmed, cents);
      else await createAccount(trimmed, cents);
      onSaved();
    });
  }

  function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (account && !confirming) {
      if (parseEuros(opening) === undefined) {
        setError(INVALID_AMOUNT_MESSAGE);
      } else {
        setError(undefined);
        setConfirming(true);
      }
      return;
    }
    void save();
  }

  if (account && confirming) {
    return (
      <Dialog
        title={`¿Guardar los cambios de «${account.name}»?`}
        onClose={onClose}
      >
        <form onSubmit={onSubmit}>
          <p>
            Cambiar el saldo inicial modifica el saldo actual de la cuenta: el
            nuevo saldo será el saldo inicial más los movimientos.
          </p>
          <FormError message={error} />
          <div className="actions">
            <button
              type="button"
              className="btn"
              onClick={() => setConfirming(false)}
            >
              Volver
            </button>
            <button
              type="submit"
              className="btn primary"
              disabled={pending}
              autoFocus
            >
              Confirmar y guardar
            </button>
          </div>
        </form>
      </Dialog>
    );
  }

  return (
    <Dialog
      title={account ? "Editar cuenta" : "Nueva cuenta"}
      onClose={onClose}
    >
      <form onSubmit={onSubmit}>
        <label className="field">
          Nombre
          <input
            type="text"
            value={name}
            onChange={(e) => setName(e.target.value)}
            autoFocus
          />
        </label>
        <label className="field">
          Saldo inicial (€)
          <input
            type="text"
            inputMode="decimal"
            value={opening}
            onChange={(e) => setOpening(e.target.value)}
          />
        </label>
        <Hint>
          El saldo actual se calcula a partir del saldo inicial y los
          movimientos. Los nombres no se pueden repetir, ni con cuentas o
          categorías archivadas.
        </Hint>
        <FormError message={error} />
        {account ? (
          <div className="actions">
            <button type="button" className="btn" onClick={onClose}>
              Cancelar
            </button>
            <button type="submit" className="btn primary">
              Guardar cambios…
            </button>
          </div>
        ) : (
          <DialogActions
            onCancel={onClose}
            submitLabel="Crear cuenta"
            pending={pending}
          />
        )}
      </form>
    </Dialog>
  );
}
