import { useState } from "react";
import {
  listAccounts,
  listCategories,
  listMovements,
  type Movement,
} from "../api";
import { errorMessage } from "../shared/errors";
import { formatCents } from "../shared/money";
import { useLoad } from "../shared/useLoad";
import { LoadState } from "../shared/ViewParts";
import DeleteMovementDialog from "./DeleteMovementDialog";
import { type Filters, matchesFilters, NO_FILTERS } from "./filters";
import MovementFilters from "./MovementFilters";
import MovementFormDialog, {
  type EditableMovement,
} from "./MovementFormDialog";

type DialogState =
  | { type: "create" }
  | { type: "edit"; movement: EditableMovement }
  | { type: "delete"; movement: Movement };

// The list shows archived accounts and categories too: their history is kept (R4, R6).
async function fetchData() {
  const [movements, accounts, categories] = await Promise.all([
    listMovements(),
    listAccounts("all"),
    listCategories("all"),
  ]);
  return { movements, accounts, categories };
}

function isEditable(movement: Movement): movement is EditableMovement {
  return movement.kind.type !== "ajuste";
}

/** `2026-11-27` as `27/11/2026`. */
function formatDate(iso: string): string {
  const [year, month, day] = iso.split("-");
  return `${day}/${month}/${year}`;
}

/** The sign comes from the type (R17); only an ajuste carries its own. */
function amountText(movement: Movement): { text: string; tone: string } {
  switch (movement.kind.type) {
    case "gasto":
      return { text: formatCents(-movement.amount), tone: "neg" };
    case "ingreso":
      return { text: `+${formatCents(movement.amount)}`, tone: "pos" };
    case "transferencia":
      return { text: formatCents(movement.amount), tone: "" };
    case "ajuste":
      return movement.amount < 0
        ? { text: formatCents(movement.amount), tone: "neg" }
        : { text: `+${formatCents(movement.amount)}`, tone: "pos" };
  }
}

/** Movimientos: every movement, newest first, with create, edit and delete. */
export default function MovementsView() {
  const [dialog, setDialog] = useState<DialogState>();
  // Component state on purpose: leaving the view forgets the filters.
  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const { state, reload, retry } = useLoad(fetchData);

  function done() {
    setDialog(undefined);
    reload();
  }

  const data = state.status === "ready" ? state.data : undefined;
  const accounts = data?.accounts ?? [];
  const categories = data?.categories ?? [];
  const visible = data?.movements.filter((m) => matchesFilters(m, filters));
  const accountName = (id: number) =>
    accounts.find((a) => a.id === id)?.name ?? "—";
  const categoryName = (id: number) =>
    categories.find((c) => c.id === id)?.name ?? "—";

  function accountText(movement: Movement): string {
    const kind = movement.kind;
    return kind.type === "transferencia"
      ? `${accountName(kind.originAccountId)} → ${accountName(kind.destinationAccountId)}`
      : accountName(kind.accountId);
  }

  function categoryText(movement: Movement): string {
    const kind = movement.kind;
    return kind.type === "gasto" || kind.type === "ingreso"
      ? categoryName(kind.categoryId)
      : "—";
  }

  return (
    <section>
      <div className="head">
        <h1>Movimientos</h1>
        <div className="tools">
          <button
            type="button"
            className="btn primary"
            onClick={() => setDialog({ type: "create" })}
          >
            Nuevo movimiento
          </button>
        </div>
      </div>
      <LoadState
        status={state.status}
        error={state.status === "error" ? errorMessage(state.error) : undefined}
        onRetry={retry}
      >
        {data && data.movements.length > 0 && (
          <MovementFilters
            filters={filters}
            onChange={setFilters}
            movements={data.movements}
            accounts={accounts}
            categories={categories}
          />
        )}
        <div className="card">
          {data?.movements.length === 0 ? (
            <p className="empty">No hay movimientos todavía.</p>
          ) : visible?.length === 0 ? (
            <p className="empty">Ningún movimiento coincide con los filtros.</p>
          ) : (
            <table>
              <thead>
                <tr>
                  <th scope="col">Fecha</th>
                  <th scope="col">Tipo</th>
                  <th scope="col">Concepto</th>
                  <th scope="col">Cuenta</th>
                  <th scope="col">Categoría</th>
                  <th scope="col" className="r">
                    Importe
                  </th>
                  <th scope="col">
                    <span className="sr">Acciones</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {visible?.map((movement) => {
                  const date = formatDate(movement.date);
                  const label = `${movement.note ?? movement.kind.type} ${date}`;
                  const amount = amountText(movement);
                  return (
                    <tr key={movement.id}>
                      <td className="num">{date}</td>
                      <td>
                        <span className={`t-${movement.kind.type}`}>
                          {movement.kind.type}
                        </span>
                      </td>
                      <td>{movement.note ?? "—"}</td>
                      <td>{accountText(movement)}</td>
                      <td>{categoryText(movement)}</td>
                      <td className={`r num ${amount.tone}`}>{amount.text}</td>
                      <td>
                        <div className="row-actions">
                          {isEditable(movement) && (
                            <button
                              type="button"
                              className="btn sm"
                              aria-label={`Editar ${label}`}
                              onClick={() =>
                                setDialog({ type: "edit", movement })
                              }
                            >
                              Editar
                            </button>
                          )}
                          <button
                            type="button"
                            className="btn sm"
                            aria-label={`Eliminar ${label}`}
                            onClick={() =>
                              setDialog({ type: "delete", movement })
                            }
                          >
                            Eliminar
                          </button>
                        </div>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </div>
      </LoadState>

      {dialog?.type === "create" && (
        <MovementFormDialog
          accounts={accounts}
          categories={categories}
          onClose={() => setDialog(undefined)}
          onSaved={done}
        />
      )}
      {dialog?.type === "edit" && (
        <MovementFormDialog
          movement={dialog.movement}
          accounts={accounts}
          categories={categories}
          onClose={() => setDialog(undefined)}
          onSaved={done}
        />
      )}
      {dialog?.type === "delete" && (
        <DeleteMovementDialog
          id={dialog.movement.id}
          summary={`«${dialog.movement.note ?? dialog.movement.kind.type}» · ${formatDate(dialog.movement.date)} · ${amountText(dialog.movement).text}`}
          onClose={() => setDialog(undefined)}
          onDeleted={done}
        />
      )}
    </section>
  );
}
