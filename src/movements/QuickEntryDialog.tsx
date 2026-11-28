import Dialog from "../shared/Dialog";
import { errorMessage } from "../shared/errors";
import { FormError } from "../shared/FormParts";
import { useLoad } from "../shared/useLoad";
import { fetchMovementData } from "./data";
import { lastAccountUsed } from "./lastAccount";
import MovementFormDialog from "./MovementFormDialog";

/**
 * The `N` shortcut (R35): loads what the form needs, then opens the gasto form with today's
 * date and the last account used. It loads on its own because it opens from any view.
 */
export default function QuickEntryDialog({
  onClose,
  onSaved,
}: {
  onClose: () => void;
  onSaved: () => void;
}) {
  const { state } = useLoad(fetchMovementData);

  if (state.status === "loading") return null;
  if (state.status === "error") {
    return (
      <Dialog title="Nuevo movimiento" onClose={onClose}>
        <FormError message={errorMessage(state.error)} />
        <div className="actions">
          <button type="button" className="btn" onClick={onClose}>
            Cerrar
          </button>
        </div>
      </Dialog>
    );
  }

  const { movements, accounts, categories } = state.data;
  return (
    <MovementFormDialog
      accounts={accounts}
      categories={categories}
      quickEntry={{ lastAccountId: lastAccountUsed(movements, accounts) }}
      onClose={onClose}
      onSaved={onSaved}
    />
  );
}
