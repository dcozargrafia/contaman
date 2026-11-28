import type { Account, Category, Movement } from "../api";
import { type Filters, hasFilters, monthOptions, NO_FILTERS } from "./filters";

const TYPES = ["gasto", "ingreso", "transferencia", "ajuste"] as const;

const archivedMark = (archived: boolean) => (archived ? " (archivada)" : "");

/** The filter bar of Movimientos: month, account, category, type and note text. */
export default function MovementFilters({
  filters,
  onChange,
  movements,
  accounts,
  categories,
}: {
  filters: Filters;
  onChange: (filters: Filters) => void;
  movements: Movement[];
  accounts: Account[];
  categories: Category[];
}) {
  const set = (patch: Partial<Filters>) => onChange({ ...filters, ...patch });

  return (
    <div className="filters" role="group" aria-label="Filtros">
      <label className="field">
        Mes
        <select
          value={filters.month}
          onChange={(e) => set({ month: e.target.value })}
        >
          <option value="">Todos los meses</option>
          {monthOptions(movements).map((m) => (
            <option key={m.value} value={m.value}>
              {m.label}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        Cuenta
        <select
          value={filters.accountId}
          onChange={(e) => set({ accountId: e.target.value })}
        >
          <option value="">Todas las cuentas</option>
          {accounts.map((a) => (
            <option key={a.id} value={a.id}>
              {a.name}
              {archivedMark(a.archived)}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        Categoría
        <select
          value={filters.categoryId}
          onChange={(e) => set({ categoryId: e.target.value })}
        >
          <option value="">Todas las categorías</option>
          {categories.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
              {archivedMark(c.archived)}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        Tipo
        <select
          value={filters.type}
          onChange={(e) =>
            set({ type: TYPES.find((t) => t === e.target.value) ?? "" })
          }
        >
          <option value="">Todos los tipos</option>
          {TYPES.map((t) => (
            <option key={t} value={t}>
              {t}
            </option>
          ))}
        </select>
      </label>
      <label className="field grow">
        Buscar en el concepto
        <input
          type="search"
          value={filters.text}
          onChange={(e) => set({ text: e.target.value })}
        />
      </label>
      {hasFilters(filters) && (
        <button
          type="button"
          className="btn"
          onClick={() => onChange(NO_FILTERS)}
        >
          Limpiar filtros
        </button>
      )}
    </div>
  );
}
