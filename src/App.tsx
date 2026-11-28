import {
  Fragment,
  useEffect,
  useState,
  type ComponentProps,
  type ReactNode,
} from "react";
import AccountsView from "./accounts/AccountsView";
import { backupStatus } from "./api";
import BackupsView from "./backups/BackupsView";
import BackupWarning from "./backups/BackupWarning";
import CategoriesView from "./categories/CategoriesView";
import MovementsView from "./movements/MovementsView";
import QuickEntryDialog from "./movements/QuickEntryDialog";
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

// Typing in a field or using a select must never trigger a shortcut (R36).
function isTypingTarget(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable ||
      target.closest("input, textarea, select, [contenteditable]") !== null)
  );
}

/**
 * App shell: sidebar navigation, the fixed backup warning (R25) and the current view.
 * The backup status lives here because the warning and the Copias view share it. Only the
 * current view is mounted, so after a restore every other view loads fresh data when opened.
 */
export default function App() {
  const [current, setCurrent] = useState<ViewId>("accounts");
  const view = VIEWS.find((v) => v.id === current);
  const { state: status, reload, retry } = useLoad(backupStatus);
  const [quickEntry, setQuickEntry] = useState(false);
  // Remounts the current view after a quick entry so it loads fresh data: the form opens
  // from any view and none of them takes a refresh prop.
  const [refresh, setRefresh] = useState(0);

  useEffect(() => {
    // While the quick entry is open (or still loading) the key does nothing (R36).
    if (quickEntry) return;
    function onKeyDown(event: KeyboardEvent) {
      if (event.key.toLowerCase() !== "n" || event.repeat) return;
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      if (isTypingTarget(event.target)) return;
      if (document.querySelector('[role="dialog"]')) return;
      event.preventDefault();
      setQuickEntry(true);
    }
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [quickEntry]);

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
        <div className="foot">
          <div>Datos locales · EUR</div>
          <div>N: nuevo gasto</div>
        </div>
      </nav>
      <main>
        {status.status === "ready" && status.data.folder === null && (
          <BackupWarning onGoToBackups={() => setCurrent("backups")} />
        )}
        <Fragment key={refresh}>
          {view?.render({ status, onChanged: reload, onRetry: retry })}
        </Fragment>
        {quickEntry && (
          <QuickEntryDialog
            onClose={() => setQuickEntry(false)}
            onSaved={() => {
              setQuickEntry(false);
              setRefresh((n) => n + 1);
            }}
          />
        )}
      </main>
    </div>
  );
}
