import { useCallback } from "react";
import {
  accountStatement,
  listAccounts,
  listCategories,
  type Account,
  type Movement,
  type StatementLine,
} from "../api";
import { errorMessage } from "../shared/errors";
import { formatCents } from "../shared/money";
import { useLoad } from "../shared/useLoad";
import { LoadState } from "../shared/ViewParts";
import "./statement.css";

// Names come from the full lists: statements of archived accounts show archived categories
// and other accounts too (R4, R6, R31).
async function fetchStatement(accountId: number) {
  const [statement, accounts, categories] = await Promise.all([
    accountStatement(accountId),
    listAccounts("all"),
    listCategories("all"),
  ]);
  return {
    statement,
    accountNames: new Map(accounts.map((a) => [a.id, a.name])),
    categoryNames: new Map(categories.map((c) => [c.id, c.name])),
  };
}

/** `2026-11-27` as `27/11/2026`. */
function formatDate(iso: string): string {
  const [year, month, day] = iso.split("-");
  return `${day}/${month}/${year}`;
}

/** The effect already carries its sign (R30); a positive one gets an explicit `+`. */
function effectText(effect: number): string {
  return effect > 0 ? `+${formatCents(effect)}` : formatCents(effect);
}

function categoryId(movement: Movement): number | undefined {
  const { kind } = movement;
  return kind.type === "gasto" || kind.type === "ingreso"
    ? kind.categoryId
    : undefined;
}

function StatementRow({
  line,
  accountNames,
  categoryNames,
}: {
  line: StatementLine;
  accountNames: Map<number, string>;
  categoryNames: Map<number, string>;
}) {
  const { movement } = line;
  const category = categoryId(movement);
  const tone = line.effect < 0 ? "neg" : line.effect > 0 ? "pos" : "";
  return (
    <tr>
      <td className="num">{formatDate(movement.date)}</td>
      <td>
        <span className={`t-${movement.kind.type}`}>{movement.kind.type}</span>
      </td>
      <td>
        {line.otherAccountId === null
          ? "—"
          : (accountNames.get(line.otherAccountId) ?? "—")}
      </td>
      <td>
        {category === undefined ? "—" : (categoryNames.get(category) ?? "—")}
      </td>
      <td>{movement.note ?? "—"}</td>
      <td className={`r num ${tone}`}>{effectText(line.effect)}</td>
      <td className="r num">{formatCents(line.balance)}</td>
    </tr>
  );
}

/** Extracto: one account's movements, oldest first, with the balance after each (R28–R31). */
export default function AccountStatementView({
  account,
  onBack,
}: {
  account: Account;
  onBack: () => void;
}) {
  const load = useCallback(() => fetchStatement(account.id), [account.id]);
  const { state, retry } = useLoad(load);
  const data = state.status === "ready" ? state.data : undefined;

  return (
    <section>
      <div className="head">
        <h1>Extracto · {account.name}</h1>
        <div className="tools">
          <button type="button" className="btn" onClick={onBack}>
            Volver a Cuentas
          </button>
        </div>
      </div>
      <LoadState
        status={state.status}
        error={state.status === "error" ? errorMessage(state.error) : undefined}
        onRetry={retry}
      >
        {data && (
          <div className="card">
            <p className="statement-opening">
              <span>Saldo inicial</span>
              <span className="num">
                {formatCents(data.statement.openingBalance)}
              </span>
            </p>
            {data.statement.lines.length === 0 ? (
              <p className="empty">Esta cuenta no tiene movimientos.</p>
            ) : (
              <table>
                <thead>
                  <tr>
                    <th scope="col">Fecha</th>
                    <th scope="col">Tipo</th>
                    <th scope="col">Otra cuenta</th>
                    <th scope="col">Categoría</th>
                    <th scope="col">Nota</th>
                    <th scope="col" className="r">
                      Importe
                    </th>
                    <th scope="col" className="r">
                      Saldo
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {data.statement.lines.map((line) => (
                    <StatementRow
                      key={line.movement.id}
                      line={line}
                      accountNames={data.accountNames}
                      categoryNames={data.categoryNames}
                    />
                  ))}
                </tbody>
              </table>
            )}
          </div>
        )}
      </LoadState>
    </section>
  );
}
