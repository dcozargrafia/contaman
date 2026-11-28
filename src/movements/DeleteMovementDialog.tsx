import { deleteMovement } from "../api";
import Dialog from "../shared/Dialog";
import { FormError } from "../shared/FormParts";
import { useSubmit } from "../shared/useSubmit";

/** Confirms the permanent delete (R10) of the movement described by `summary`. */
export default function DeleteMovementDialog({
  id,
  summary,
  onClose,
  onDeleted,
}: {
  id: number;
  summary: string;
  onClose: () => void;
  onDeleted: () => void;
}) {
  const { error, pending, run } = useSubmit();

  async function confirm() {
    await run(async () => {
      await deleteMovement(id);
      onDeleted();
    });
  }

  return (
    <Dialog title="¿Eliminar este movimiento?" onClose={onClose}>
      <p>{summary}. Se borra de forma permanente y los saldos se recalculan.</p>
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
          Eliminar
        </button>
      </div>
    </Dialog>
  );
}
