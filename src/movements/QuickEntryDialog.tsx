import Dialog from "../shared/Dialog";
import { errorMessage } from "../shared/errors";
import { FormError } from "../shared/FormParts";
import { useLoad } from "../shared/useLoad";
import { fetchMovementData } from "./data";
import { lastAccountUsed } from "./lastAccount";
import MovementFormDialog, { type MovementType } from "./MovementFormDialog";

/**
 * The form for a new movement, opened without the Movements view. It loads what the form
 * needs by itself, so it works from any view.
 * The `N` shortcut always asks for a gasto with the defaults of R35–R37; Inicio's quick
 * actions choose the type and keep the form's own defaults (R49).
 */
export default function QuickEntryDialog({
  type = "gasto",
  onClose,
  onSaved,
}: {
  type?: MovementType;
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
      initialType={type}
      quickEntry={
        // The last account used only preselects the gasto form (R37).
        type === "gasto"
          ? { lastAccountId: lastAccountUsed(movements, accounts) }
          : undefined
      }
      onClose={onClose}
      onSaved={onSaved}
    />
  );
}
