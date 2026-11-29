import { useState, type FormEvent } from "react";
import {
  createMovement,
  editMovement,
  type Account,
  type Category,
  type CategoryKind,
  type Movement,
  type MovementInput,
} from "../api";
import Dialog from "../shared/Dialog";
import { INVALID_AMOUNT_MESSAGE } from "../shared/errors";
import { DialogActions, FormError, Hint } from "../shared/FormParts";
import { centsToInput, parseEuros } from "../shared/money";
import { useSubmit } from "../shared/useSubmit";

/** A stored movement Dani can edit: every kind but `ajuste` (R19). */
export type EditableMovement = Movement & { kind: MovementInput["kind"] };

export type MovementType = MovementInput["kind"]["type"];

const TYPES: { value: MovementType; label: string }[] = [
  { value: "gasto", label: "Gasto" },
  { value: "ingreso", label: "Ingreso" },
  { value: "transferencia", label: "Transferencia" },
];

const INCOMPLETE_MESSAGE = "Elige las cuentas y la categoría del movimiento";

// Gasto draws on expense categories, ingreso on income ones; a transfer has none (R7).
function categoryKind(type: MovementType): CategoryKind | undefined {
  if (type === "gasto") return "expense";
  if (type === "ingreso") return "income";
  return undefined;
}

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

/** The accounts and category a stored movement points at, as select values. */
function references(movement: EditableMovement | undefined) {
  const kind = movement?.kind;
  if (!kind) return { account: "", destination: "", category: "" };
  if (kind.type === "transferencia") {
    return {
      account: String(kind.originAccountId),
      destination: String(kind.destinationAccountId),
      category: "",
    };
  }
  return {
    account: String(kind.accountId),
    destination: "",
    category: String(kind.categoryId),
  };
}

function Select({
  label,
  value,
  onChange,
  options,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: { id: number; name: string }[];
}) {
  return (
    <label className="field">
      {label}
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {value === "" && (
          <option value="" disabled>
            Elige…
          </option>
        )}
        {options.map((o) => (
          <option key={o.id} value={String(o.id)}>
            {o.name}
          </option>
        ))}
      </select>
    </label>
  );
}

/**
 * Creates a movement, or edits `movement` (its type may change among gasto, ingreso and
 * transferencia). New choices are limited to active accounts and categories (R4, R6); an
 * edit also keeps the archived ones the movement already points at.
 */
export default function MovementFormDialog({
  movement,
  accounts,
  categories,
  initialType = "gasto",
  quickEntry,
  onClose,
  onSaved,
}: {
  movement?: EditableMovement;
  /** The type a new movement starts as (Inicio's quick actions, R49); an edit keeps its own. */
  initialType?: MovementType;
  /** Opened by the `N` shortcut: preselects the last account used, or none (R37). */
  quickEntry?: { lastAccountId: number | undefined };
  accounts: Account[];
  categories: Category[];
  onClose: () => void;
  onSaved: () => void;
}) {
  const original = references(movement);
  const accountOptions = accounts.filter(
    (a) =>
      !a.archived ||
      String(a.id) === original.account ||
      String(a.id) === original.destination,
  );
  const activeAccounts = accounts.filter((a) => !a.archived);

  function categoryOptionsFor(type: MovementType) {
    const kind = categoryKind(type);
    return categories.filter(
      (c) =>
        c.kind === kind && (!c.archived || String(c.id) === original.category),
    );
  }

  function defaultCategory(type: MovementType): string {
    const options = categoryOptionsFor(type);
    const kept = options.find((c) => String(c.id) === original.category);
    return String((kept ?? options.find((c) => !c.archived))?.id ?? "");
  }

  const firstType = movement?.kind.type ?? initialType;
  const initialAccount = quickEntry
    ? String(quickEntry.lastAccountId ?? "")
    : original.account || String(activeAccounts[0]?.id ?? "");
  const [type, setType] = useState<MovementType>(firstType);
  const [date, setDate] = useState(movement?.date ?? todayIso());
  const [amount, setAmount] = useState(
    movement ? centsToInput(movement.amount) : "",
  );
  const [note, setNote] = useState(movement?.note ?? "");
  const [account, setAccount] = useState(initialAccount);
  const [destination, setDestination] = useState(
    original.destination ||
      String(
        activeAccounts.find((a) => String(a.id) !== initialAccount)?.id ?? "",
      ),
  );
  const [category, setCategory] = useState(defaultCategory(firstType));
  const { error, setError, pending, run } = useSubmit();

  function changeType(next: MovementType) {
    setType(next);
    setCategory(defaultCategory(next));
  }

  function buildKind(): MovementInput["kind"] | undefined {
    if (type === "transferencia") {
      if (!account || !destination) return undefined;
      return {
        type,
        originAccountId: Number(account),
        destinationAccountId: Number(destination),
      };
    }
    if (!account || !category) return undefined;
    return {
      type,
      accountId: Number(account),
      categoryId: Number(category),
    };
  }

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    const cents = parseEuros(amount);
    if (cents === undefined || cents <= 0) {
      setError(INVALID_AMOUNT_MESSAGE);
      return;
    }
    const kind = buildKind();
    if (!kind) {
      setError(INCOMPLETE_MESSAGE);
      return;
    }
    const trimmed = note.trim();
    const input: MovementInput = {
      date,
      amount: cents,
      note: trimmed === "" ? null : trimmed,
      kind,
    };
    await run(async () => {
      if (movement) await editMovement(movement.id, input);
      else await createMovement(input);
      onSaved();
    });
  }

  const categoryOptions = categoryOptionsFor(type);

  return (
    <Dialog
      title={movement ? "Editar movimiento" : "Nuevo movimiento"}
      onClose={onClose}
    >
      <form
        onSubmit={(e) => void onSubmit(e)}
        onKeyDown={(event) => {
          // A select ignores Enter natively; the form should still save (R35).
          if (
            event.key === "Enter" &&
            event.target instanceof HTMLSelectElement
          ) {
            event.preventDefault();
            event.currentTarget.requestSubmit();
          }
        }}
      >
        <fieldset className="seg">
          <legend className="sr">Tipo de movimiento</legend>
          {TYPES.map((t) => (
            <label key={t.value}>
              <input
                type="radio"
                name="tipo"
                value={t.value}
                checked={type === t.value}
                onChange={() => changeType(t.value)}
              />
              <span>{t.label}</span>
            </label>
          ))}
        </fieldset>
        <div className="grid2">
          <label className="field">
            Fecha
            <input
              type="date"
              value={date}
              onChange={(e) => setDate(e.target.value)}
            />
          </label>
          <label className="field">
            Importe (€)
            <input
              type="text"
              inputMode="decimal"
              value={amount}
              onChange={(e) => setAmount(e.target.value)}
              autoFocus
            />
          </label>
        </div>
        <label className="field">
          Concepto (opcional)
          <input
            type="text"
            value={note}
            onChange={(e) => setNote(e.target.value)}
          />
        </label>
        {type === "transferencia" ? (
          <div className="grid2">
            <Select
              label="Cuenta de origen"
              value={account}
              onChange={setAccount}
              options={accountOptions}
            />
            <Select
              label="Cuenta de destino"
              value={destination}
              onChange={setDestination}
              options={accountOptions}
            />
          </div>
        ) : (
          <>
            <Select
              label="Cuenta"
              value={account}
              onChange={setAccount}
              options={accountOptions}
            />
            <Select
              label="Categoría"
              value={category}
              onChange={setCategory}
              options={categoryOptions}
            />
          </>
        )}
        <Hint>Las cuentas y categorías archivadas no aparecen aquí.</Hint>
        <FormError message={error} />
        <DialogActions
          onCancel={onClose}
          submitLabel="Guardar movimiento"
          pending={pending}
        />
      </form>
    </Dialog>
  );
}
