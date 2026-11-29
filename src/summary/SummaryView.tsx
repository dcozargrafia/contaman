import { useCallback, useState } from "react";
import { monthlySummary, type CategoryTotal } from "../api";
import { type Filters, NO_FILTERS } from "../movements/filters";
import { errorMessage } from "../shared/errors";
import { formatCents } from "../shared/money";
import { useLoad } from "../shared/useLoad";
import { LoadState } from "../shared/ViewParts";

type OpenMovements = (filters: Filters) => void;

interface Month {
  year: number;
  month: number;
}

const MONTH_NAMES = [
  "Enero",
  "Febrero",
  "Marzo",
  "Abril",
  "Mayo",
  "Junio",
  "Julio",
  "Agosto",
  "Septiembre",
  "Octubre",
  "Noviembre",
  "Diciembre",
];

function shiftMonth({ year, month }: Month, delta: number): Month {
  const index = year * 12 + (month - 1) + delta;
  return { year: Math.floor(index / 12), month: (index % 12) + 1 };
}

/** The sign of a net or adjustment is always explicit; zero stays unsigned. */
function signed(cents: number): string {
  return cents > 0 ? `+${formatCents(cents)}` : formatCents(cents);
}

/**
 * Bar width as a CSS class (`w5` … `w100`, steps of 5) relative to the largest total of
 * its section: the strict CSP forbids inline `style`, so widths are discrete classes.
 */
function barWidth(total: number, max: number): string {
  const percent = Math.round(((total / max) * 100) / 5) * 5;
  return `w${Math.min(100, Math.max(5, percent))}`;
}

function Breakdown({
  title,
  rows,
  income,
  onChoose,
}: {
  title: string;
  rows: CategoryTotal[];
  income: boolean;
  onChoose: (categoryId: number) => void;
}) {
  if (rows.length === 0) return null;
  const max = Math.max(...rows.map((row) => row.total));
  return (
    <>
      <h2 className="sec">{title}</h2>
      <div className="card mb">
        <table>
          <tbody>
            {rows.map((row) => (
              <tr key={row.categoryId}>
                <td>
                  <button
                    type="button"
                    className="linkbtn"
                    onClick={() => onChoose(row.categoryId)}
                  >
                    {row.name}
                  </button>
                </td>
                <td className="barcell" aria-hidden="true">
                  <span
                    className={`bar ${income ? "inc " : ""}${barWidth(row.total, max)}`}
                  />
                </td>
                <td className="r num">{formatCents(row.total)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}

/** The summary of one month; mounted per month so a new month starts in the loading state. */
function MonthSummary({
  year,
  month,
  onOpenMovements,
}: Month & { onOpenMovements: OpenMovements }) {
  const load = useCallback(() => monthlySummary(year, month), [year, month]);
  const { state, retry } = useLoad(load);
  const summary = state.status === "ready" ? state.data : undefined;
  const choose = (categoryId: number) =>
    onOpenMovements({
      ...NO_FILTERS,
      month: `${year}-${String(month).padStart(2, "0")}`,
      categoryId: String(categoryId),
    });

  return (
    <LoadState
      status={state.status}
      error={state.status === "error" ? errorMessage(state.error) : undefined}
      onRetry={retry}
    >
      {summary &&
      summary.categories.length === 0 &&
      summary.adjustments === 0 ? (
        <div className="card">
          <p className="empty">No hay movimientos en este mes.</p>
        </div>
      ) : (
        summary && (
          <>
            <div className="kpis">
              <div className="kpi">
                <small>Ingresos</small>
                <strong className="num pos">
                  {formatCents(summary.income)}
                </strong>
              </div>
              <div className="kpi">
                <small>Gastos</small>
                <strong className="num neg">
                  {formatCents(summary.expenses)}
                </strong>
              </div>
              <div className="kpi main">
                <small>Neto</small>
                <strong className="num">{signed(summary.net)}</strong>
              </div>
            </div>
            <div className="adjline">
              <span>Ajustes (no cuentan como ingreso ni gasto)</span>
              <span className="num">{signed(summary.adjustments)}</span>
            </div>
            <Breakdown
              title="Gastos por categoría"
              rows={summary.categories.filter((c) => c.kind === "expense")}
              income={false}
              onChoose={choose}
            />
            <Breakdown
              title="Ingresos por categoría"
              rows={summary.categories.filter((c) => c.kind === "income")}
              income
              onChoose={choose}
            />
            <p className="hint">
              Las transferencias no se incluyen en el resumen.
            </p>
          </>
        )
      )}
    </LoadState>
  );
}

/** Resumen mensual: income, expenses, net, ajustes and category totals of one month (R13–R15). */
export default function SummaryView({
  onOpenMovements,
}: {
  onOpenMovements: OpenMovements;
}) {
  const [selected, setSelected] = useState<Month>(() => {
    const now = new Date();
    return { year: now.getFullYear(), month: now.getMonth() + 1 };
  });

  return (
    <section>
      <div className="head">
        <h1>Resumen mensual</h1>
        <div className="tools">
          <button
            type="button"
            className="btn"
            onClick={() => setSelected((m) => shiftMonth(m, -1))}
          >
            <span className="sr">Mes anterior</span>
            <span aria-hidden="true">←</span>
          </button>
          <span className="month" role="status">
            {MONTH_NAMES[selected.month - 1]} {selected.year}
          </span>
          <button
            type="button"
            className="btn"
            onClick={() => setSelected((m) => shiftMonth(m, 1))}
          >
            <span className="sr">Mes siguiente</span>
            <span aria-hidden="true">→</span>
          </button>
        </div>
      </div>
      <MonthSummary
        key={`${selected.year}-${selected.month}`}
        year={selected.year}
        month={selected.month}
        onOpenMovements={onOpenMovements}
      />
    </section>
  );
}
