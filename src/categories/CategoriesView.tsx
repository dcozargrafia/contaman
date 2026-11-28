import { useCallback, useState } from "react";
import {
  archiveCategory,
  listCategories,
  unarchiveCategory,
  type Category,
  type CategoryKind,
} from "../api";
import { errorMessage } from "../shared/errors";
import { useLoad } from "../shared/useLoad";
import { ArchivedTag, LoadState, ViewHeader } from "../shared/ViewParts";
import CategoryFormDialog from "./CategoryFormDialog";

type DialogState = { type: "create" } | { type: "edit"; category: Category };

const COLUMNS: { kind: CategoryKind; title: string; empty: string }[] = [
  { kind: "expense", title: "Gastos", empty: "Sin categorías de gasto." },
  { kind: "income", title: "Ingresos", empty: "Sin categorías de ingreso." },
];

/** Categorías: expense and income categories side by side, with their actions. */
export default function CategoriesView() {
  const [showArchived, setShowArchived] = useState(false);
  const [dialog, setDialog] = useState<DialogState>();
  const [actionError, setActionError] = useState<string>();
  const load = useCallback(
    () => listCategories(showArchived ? "all" : "activeOnly"),
    [showArchived],
  );
  const { state, reload, retry } = useLoad(load);

  async function change(action: () => Promise<void>) {
    setActionError(undefined);
    try {
      await action();
    } catch (error) {
      setActionError(errorMessage(error));
    }
    reload();
  }

  function onSaved() {
    setDialog(undefined);
    reload();
  }

  const categories = state.status === "ready" ? state.data : [];

  return (
    <section>
      <ViewHeader
        title="Categorías"
        showArchived={showArchived}
        onShowArchivedChange={setShowArchived}
        action={
          <button
            type="button"
            className="btn primary"
            onClick={() => setDialog({ type: "create" })}
          >
            Nueva categoría
          </button>
        }
      />
      {actionError && (
        <p role="alert" className="form-error">
          {actionError}
        </p>
      )}
      <LoadState
        status={state.status}
        error={state.status === "error" ? errorMessage(state.error) : undefined}
        onRetry={retry}
      >
        <div className="cols">
          {COLUMNS.map(({ kind, title, empty }) => {
            const items = categories.filter((c) => c.kind === kind);
            return (
              <section key={kind} aria-label={title}>
                <h2>{title}</h2>
                <div className="card">
                  {items.length === 0 ? (
                    <p className="empty">{empty}</p>
                  ) : (
                    <ul className="list">
                      {items.map((category) => (
                        <li key={category.id}>
                          <span>
                            {category.name}{" "}
                            {category.archived && <ArchivedTag />}
                          </span>
                          <span className="row-actions">
                            <button
                              type="button"
                              className="btn sm"
                              aria-label={`Editar ${category.name}`}
                              onClick={() =>
                                setDialog({ type: "edit", category })
                              }
                            >
                              Editar
                            </button>
                            {category.archived ? (
                              <button
                                type="button"
                                className="btn sm"
                                aria-label={`Desarchivar ${category.name}`}
                                onClick={() =>
                                  void change(() =>
                                    unarchiveCategory(category.id),
                                  )
                                }
                              >
                                Desarchivar
                              </button>
                            ) : (
                              <button
                                type="button"
                                className="btn sm"
                                aria-label={`Archivar ${category.name}`}
                                onClick={() =>
                                  void change(() =>
                                    archiveCategory(category.id),
                                  )
                                }
                              >
                                Archivar
                              </button>
                            )}
                          </span>
                        </li>
                      ))}
                    </ul>
                  )}
                </div>
              </section>
            );
          })}
        </div>
      </LoadState>

      {dialog?.type === "create" && (
        <CategoryFormDialog
          onClose={() => setDialog(undefined)}
          onSaved={onSaved}
        />
      )}
      {dialog?.type === "edit" && (
        <CategoryFormDialog
          category={dialog.category}
          onClose={() => setDialog(undefined)}
          onSaved={onSaved}
        />
      )}
    </section>
  );
}
