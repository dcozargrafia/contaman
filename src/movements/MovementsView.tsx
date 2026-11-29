import { useState } from "react";
import { exportCsv, type Movement } from "../api";
import { formatDate } from "../shared/dates";
import { errorMessage } from "../shared/errors";
import { formatCents } from "../shared/money";
import { useLoad } from "../shared/useLoad";
import { LoadState } from "../shared/ViewParts";
import { buildCsv } from "./csv";
import { fetchMovementData } from "./data";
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

function isEditable(movement: Movement): movement is EditableMovement {
  return movement.kind.type !== "ajuste";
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

/**
 * Movimientos: every movement, newest first, with create, edit and delete.
 * It owns the filters (component state: leaving the view forgets them, R34) and
 * `initialFilters` only seeds them (R43). The list below is remounted when `refresh`
 * changes, so it reloads while the filters survive a quick entry (R44).
 */
export default function MovementsView({
  initialFilters = NO_FILTERS,
  refresh = 0,
}: {
  initialFilters?: Filters;
  refresh?: number;
}) {
  const [filters, setFilters] = useState<Filters>(initialFilters);
  return (
    <MovementsList
      key={refresh}
      filters={filters}
      onFiltersChange={setFilters}
    />
  );
}

function MovementsList({
  filters,
  onFiltersChange,
}: {
  filters: Filters;
  onFiltersChange: (filters: Filters) => void;
}) {
  const [dialog, setDialog] = useState<DialogState>();
  const [exportResult, setExportResult] = useState<
    { type: "saved"; path: string } | { type: "error"; text: string }
  >();
  const { state, reload, retry } = useLoad(fetchMovementData);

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

  // Exports exactly the rows on screen (R41); a cancelled dialog (null) leaves no message.
  async function exportVisible() {
    if (!visible) return;
    setExportResult(undefined);
    try {
      const path = await exportCsv(buildCsv(visible, accounts, categories));
      if (path !== null) setExportResult({ type: "saved", path });
    } catch (cause) {
      setExportResult({ type: "error", text: errorMessage(cause) });
    }
  }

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
            className="btn"
            disabled={!visible || visible.length === 0}
            onClick={() => void exportVisible()}
          >
            Exportar CSV
          </button>
          <button
            type="button"
            className="btn primary"
            onClick={() => setDialog({ type: "create" })}
          >
            Nuevo movimiento
          </button>
        </div>
      </div>
      {exportResult?.type === "saved" && (
        <p role="status" className="export-result">
          CSV guardado en {exportResult.path}
        </p>
      )}
      {exportResult?.type === "error" && (
        <p role="alert" className="export-result">
          {exportResult.text}
        </p>
      )}
      <LoadState
        status={state.status}
        error={state.status === "error" ? errorMessage(state.error) : undefined}
        onRetry={retry}
      >
        {data && data.movements.length > 0 && (
          <MovementFilters
            filters={filters}
            onChange={onFiltersChange}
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
