import { useState, type FormEvent } from "react";
import {
  createCategory,
  editCategory,
  type Category,
  type CategoryKind,
} from "../api";
import Dialog from "../shared/Dialog";
import { DialogActions, FormError, Hint } from "../shared/FormParts";
import { useSubmit } from "../shared/useSubmit";

/** Creates a category (name and kind) or renames `category`: the kind is fixed (R18). */
export default function CategoryFormDialog({
  category,
  onClose,
  onSaved,
}: {
  category?: Category;
  onClose: () => void;
  onSaved: () => void;
}) {
  const [name, setName] = useState(category?.name ?? "");
  const [kind, setKind] = useState<CategoryKind>("expense");
  const { error, pending, run } = useSubmit();

  function onSubmit(event: FormEvent) {
    event.preventDefault();
    void run(async () => {
      if (category) await editCategory(category.id, name.trim());
      else await createCategory(name.trim(), kind);
      onSaved();
    });
  }

  return (
    <Dialog
      title={category ? "Editar categoría" : "Nueva categoría"}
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
        {!category && (
          <fieldset className="seg">
            <legend className="sr">Tipo</legend>
            <label>
              <input
                type="radio"
                name="kind"
                checked={kind === "expense"}
                onChange={() => setKind("expense")}
              />
              <span>Gasto</span>
            </label>
            <label>
              <input
                type="radio"
                name="kind"
                checked={kind === "income"}
                onChange={() => setKind("income")}
              />
              <span>Ingreso</span>
            </label>
          </fieldset>
        )}
        <Hint>
          El tipo no se puede cambiar después. Los nombres no se pueden repetir,
          ni con categorías o cuentas archivadas.
        </Hint>
        <FormError message={error} />
        <DialogActions
          onCancel={onClose}
          submitLabel={category ? "Guardar" : "Crear categoría"}
          pending={pending}
        />
      </form>
    </Dialog>
  );
}
