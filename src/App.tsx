import { useState, type ReactNode } from "react";
import AccountsView from "./accounts/AccountsView";
import CategoriesView from "./categories/CategoriesView";
import MovementsView from "./movements/MovementsView";

type ViewId = "accounts" | "movements" | "summary" | "categories";

// Resumen mensual is a placeholder until its own task (T10).
function Placeholder({ title }: { title: string }) {
  return (
    <section>
      <div className="head">
        <h1>{title}</h1>
      </div>
      <p className="hint">Esta sección estará disponible próximamente.</p>
    </section>
  );
}

const VIEWS: { id: ViewId; label: string; render: () => ReactNode }[] = [
  { id: "accounts", label: "Cuentas", render: () => <AccountsView /> },
  { id: "movements", label: "Movimientos", render: () => <MovementsView /> },
  {
    id: "summary",
    label: "Resumen mensual",
    render: () => <Placeholder title="Resumen mensual" />,
  },
  { id: "categories", label: "Categorías", render: () => <CategoriesView /> },
];

/** App shell: sidebar navigation and the current view. */
export default function App() {
  const [current, setCurrent] = useState<ViewId>("accounts");
  const view = VIEWS.find((v) => v.id === current);

  return (
    <div className="app">
      <nav className="side" aria-label="Secciones">
        <div className="brand">contaman</div>
        {VIEWS.map(({ id, label }) => (
          <button
            key={id}
            type="button"
            aria-current={id === current ? "page" : undefined}
            onClick={() => setCurrent(id)}
          >
            {label}
          </button>
        ))}
        <div className="foot">Datos locales · EUR</div>
      </nav>
      <main>{view?.render()}</main>
    </div>
  );
}
