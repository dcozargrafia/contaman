// Small presentational pieces shared by the Cuentas and Categorías views.

import type { ReactNode } from "react";

export function ViewHeader({
  title,
  showArchived,
  onShowArchivedChange,
  action,
}: {
  title: string;
  showArchived: boolean;
  onShowArchivedChange: (value: boolean) => void;
  action: ReactNode;
}) {
  return (
    <div className="head">
      <h1>{title}</h1>
      <div className="tools">
        <label className="switch">
          <input
            type="checkbox"
            checked={showArchived}
            onChange={(e) => onShowArchivedChange(e.target.checked)}
          />{" "}
          Mostrar archivadas
        </label>
        {action}
      </div>
    </div>
  );
}

/** Loading and failure states of a view; `children` renders once the data is ready. */
export function LoadState({
  status,
  error,
  onRetry,
  children,
}: {
  status: "loading" | "error" | "ready";
  error: string | undefined;
  onRetry: () => void;
  children: ReactNode;
}) {
  if (status === "loading") return <p role="status">Cargando…</p>;
  if (status === "error") {
    return (
      <div className="card notice">
        <p role="alert">{error}</p>
        <button type="button" className="btn" onClick={onRetry}>
          Reintentar
        </button>
      </div>
    );
  }
  return children;
}

export function ArchivedTag() {
  return <span className="tag arch">Archivada</span>;
}
