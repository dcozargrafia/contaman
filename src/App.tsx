import { useState, type ComponentProps, type ReactNode } from "react";
import AccountsView from "./accounts/AccountsView";
import { backupStatus } from "./api";
import BackupsView from "./backups/BackupsView";
import BackupWarning from "./backups/BackupWarning";
import CategoriesView from "./categories/CategoriesView";
import MovementsView from "./movements/MovementsView";
import { useLoad } from "./shared/useLoad";
import SummaryView from "./summary/SummaryView";

type ViewId = "accounts" | "movements" | "summary" | "categories" | "backups";
type BackupsProps = ComponentProps<typeof BackupsView>;

const VIEWS: {
  id: ViewId;
  label: string;
  render: (backups: BackupsProps) => ReactNode;
}[] = [
  { id: "accounts", label: "Cuentas", render: () => <AccountsView /> },
  { id: "movements", label: "Movimientos", render: () => <MovementsView /> },
  {
    id: "summary",
    label: "Resumen mensual",
    render: () => <SummaryView />,
  },
  { id: "categories", label: "Categorías", render: () => <CategoriesView /> },
  {
    id: "backups",
    label: "Copias",
    render: (backups) => <BackupsView {...backups} />,
  },
];

/**
 * App shell: sidebar navigation, the fixed backup warning (R25) and the current view.
 * The backup status lives here because the warning and the Copias view share it. Only the
 * current view is mounted, so after a restore every other view loads fresh data when opened.
 */
export default function App() {
  const [current, setCurrent] = useState<ViewId>("accounts");
  const view = VIEWS.find((v) => v.id === current);
  const { state: status, reload, retry } = useLoad(backupStatus);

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
      <main>
        {status.status === "ready" && status.data.folder === null && (
          <BackupWarning onGoToBackups={() => setCurrent("backups")} />
        )}
        {view?.render({ status, onChanged: reload, onRetry: retry })}
      </main>
    </div>
  );
}
