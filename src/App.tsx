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
import HomeView from "./home/HomeView";
import { type Filters, NO_FILTERS } from "./movements/filters";
import MovementsView from "./movements/MovementsView";
import QuickEntryDialog from "./movements/QuickEntryDialog";
import { useLoad } from "./shared/useLoad";
import SummaryView from "./summary/SummaryView";
import {
  useUpdateNotice,
  type UpdateNoticeState,
} from "./updates/UpdateNotice";

type ViewId =
  "home" | "accounts" | "movements" | "summary" | "categories" | "backups";
type BackupsProps = ComponentProps<typeof BackupsView>;
interface AppProps {
  movementFilters: Filters;
  movementsRefresh: number;
  onOpenMovements: (filters: Filters) => void;
  update: UpdateNoticeState;
}

const VIEWS: {
  id: ViewId;
  label: string;
  render: (backups: BackupsProps, app: AppProps) => ReactNode;
}[] = [
  {
    id: "home",
    label: "Inicio",
    render: (backups, app) => (
      <HomeView
        update={app.update}
        backupStatus={backups.status}
        onBackupChanged={backups.onChanged}
        onOpenMovements={app.onOpenMovements}
      />
    ),
  },
  { id: "accounts", label: "Cuentas", render: () => <AccountsView /> },
  {
    id: "movements",
    label: "Movimientos",
    render: (_backups, app) => (
      <MovementsView
        initialFilters={app.movementFilters}
        refresh={app.movementsRefresh}
      />
    ),
  },
  {
    id: "summary",
    label: "Resumen mensual",
    render: (_backups, app) => (
      <SummaryView onOpenMovements={app.onOpenMovements} />
    ),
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
 * The backup status lives here because the warning, Inicio's status panel and the Copias
 * view share it. Only the current view is mounted, so after a restore every other view
 * loads fresh data when opened.
 */
export default function App() {
  const [current, setCurrent] = useState<ViewId>("home");
  const view = VIEWS.find((v) => v.id === current);
  const { state: status, reload, retry } = useLoad(backupStatus);
  // The update notice is shown in Inicio's status panel (R52), but the check and the
  // "Más tarde" choice belong to the session, so App owns them.
  const update = useUpdateNotice();
  const [quickEntry, setQuickEntry] = useState(false);
  // After a quick entry, every view except Movimientos is remounted to load fresh data.
  // Movimientos is not remounted (that would reset its filters, R44): it reloads in place
  // when this counter changes.
  const [refresh, setRefresh] = useState(0);
  // Filters Movimientos starts with: set only when Resumen opens it (R43), forgotten as
  // soon as the user goes anywhere else (R34).
  const [movementFilters, setMovementFilters] = useState<Filters>(NO_FILTERS);

  function goTo(id: ViewId) {
    if (id === current) return;
    setMovementFilters(NO_FILTERS);
    setCurrent(id);
  }

  function openMovements(filters: Filters) {
    setMovementFilters(filters);
    setCurrent("movements");
  }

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
            onClick={() => goTo(id)}
          >
            {label}
          </button>
        ))}
        <div className="foot">
          <div>Datos locales · EUR</div>
          <div>N: nuevo gasto</div>
          <div>contaman {__APP_VERSION__}</div>
        </div>
      </nav>
      <main>
        {current !== "home" &&
          status.status === "ready" &&
          status.data.folder === null && (
            <BackupWarning onGoToBackups={() => goTo("backups")} />
          )}
        <Fragment key={current === "movements" ? 0 : refresh}>
          {view?.render(
            { status, onChanged: reload, onRetry: retry },
            {
              movementFilters,
              movementsRefresh: refresh,
              onOpenMovements: openMovements,
              update,
            },
          )}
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
