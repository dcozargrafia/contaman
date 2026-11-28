import { useCallback, useState } from "react";
import {
  accountBalances,
  archiveAccount,
  listAccounts,
  unarchiveAccount,
  type Account,
} from "../api";
import { errorMessage } from "../shared/errors";
import { formatCents } from "../shared/money";
import { useLoad } from "../shared/useLoad";
import { ArchivedTag, LoadState, ViewHeader } from "../shared/ViewParts";
import AccountFormDialog from "./AccountFormDialog";
import AccountStatementView from "./AccountStatementView";
import AdjustBalanceDialog from "./AdjustBalanceDialog";

interface AccountRow extends Account {
  balance: number;
}

type DialogState =
  | { type: "create" }
  | { type: "edit"; account: AccountRow }
  | { type: "adjust"; account: AccountRow };

// Balances come from their own command (R12); archived accounts are included in both.
async function fetchRows(showArchived: boolean): Promise<AccountRow[]> {
  const [accounts, balances] = await Promise.all([
    listAccounts(showArchived ? "all" : "activeOnly"),
    accountBalances(),
  ]);
  const byId = new Map(balances.map((b) => [b.accountId, b.balance]));
  return accounts.map((a) => ({ ...a, balance: byId.get(a.id) ?? 0 }));
}

/** Cuentas: accounts with their current balance (R16) and the actions on them. */
export default function AccountsView() {
  const [showArchived, setShowArchived] = useState(false);
  const [dialog, setDialog] = useState<DialogState>();
  const [actionError, setActionError] = useState<string>();
  const [statementOf, setStatementOf] = useState<AccountRow>();
  const load = useCallback(() => fetchRows(showArchived), [showArchived]);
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

  function closeStatement() {
    setStatementOf(undefined);
    reload();
  }

  if (statementOf) {
    return (
      <AccountStatementView account={statementOf} onBack={closeStatement} />
    );
  }

  const rows = state.status === "ready" ? state.data : [];
  // Archived accounts still hold money but are out of daily use, so the total is the
  // money Dani has available now.
  const total = rows
    .filter((a) => !a.archived)
    .reduce((sum, a) => sum + a.balance, 0);

  return (
    <section>
      <ViewHeader
        title="Cuentas"
        showArchived={showArchived}
        onShowArchivedChange={setShowArchived}
        action={
          <button
            type="button"
            className="btn primary"
            onClick={() => setDialog({ type: "create" })}
          >
            Nueva cuenta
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
        <div className="card">
          {rows.length === 0 ? (
            <p className="empty">No hay cuentas todavía.</p>
          ) : (
            <table>
              <thead>
                <tr>
                  <th scope="col">Cuenta</th>
                  <th scope="col" className="r">
                    Saldo actual
                  </th>
                  <th scope="col">
                    <span className="sr">Acciones</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {rows.map((account) => (
                  <tr key={account.id}>
                    <td>
                      {account.name} {account.archived && <ArchivedTag />}
                    </td>
                    <td className="r num">{formatCents(account.balance)}</td>
                    <td>
                      <div className="row-actions">
                        <button
                          type="button"
                          className="btn sm"
                          aria-label={`Ajustar saldo ${account.name}`}
                          disabled={account.archived}
                          onClick={() => setDialog({ type: "adjust", account })}
                        >
                          Ajustar saldo
                        </button>
                        <button
                          type="button"
                          className="btn sm"
                          aria-label={`Ver extracto ${account.name}`}
                          onClick={() => setStatementOf(account)}
                        >
                          Extracto
                        </button>
                        <button
                          type="button"
                          className="btn sm"
                          aria-label={`Editar ${account.name}`}
                          onClick={() => setDialog({ type: "edit", account })}
                        >
                          Editar
                        </button>
                        {account.archived ? (
                          <button
                            type="button"
                            className="btn sm"
                            aria-label={`Desarchivar ${account.name}`}
                            onClick={() =>
                              void change(() => unarchiveAccount(account.id))
                            }
                          >
                            Desarchivar
                          </button>
                        ) : (
                          <button
                            type="button"
                            className="btn sm"
                            aria-label={`Archivar ${account.name}`}
                            onClick={() =>
                              void change(() => archiveAccount(account.id))
                            }
                          >
                            Archivar
                          </button>
                        )}
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <div className="total">
            <span>Total en cuentas activas</span>
            <span className="num">{formatCents(total)}</span>
          </div>
        </div>
      </LoadState>

      {dialog?.type === "create" && (
        <AccountFormDialog
          onClose={() => setDialog(undefined)}
          onSaved={onSaved}
        />
      )}
      {dialog?.type === "edit" && (
        <AccountFormDialog
          account={dialog.account}
          onClose={() => setDialog(undefined)}
          onSaved={onSaved}
        />
      )}
      {dialog?.type === "adjust" && (
        <AdjustBalanceDialog
          account={dialog.account}
          balance={dialog.account.balance}
          onClose={() => setDialog(undefined)}
          onSaved={onSaved}
        />
      )}
    </section>
  );
}
