import type { Account, Movement } from "../api";

/**
 * The account the quick entry preselects (R37): that of the newest gasto or ingreso, or the
 * origin of the newest transferencia, "newest" being the highest id. An ajuste does not
 * count. Undefined when there is none or that account is archived.
 */
export function lastAccountUsed(
  movements: Movement[],
  accounts: Account[],
): number | undefined {
  let newest: Movement | undefined;
  for (const movement of movements) {
    if (movement.kind.type === "ajuste") continue;
    if (!newest || movement.id > newest.id) newest = movement;
  }
  const kind = newest?.kind;
  if (!kind || kind.type === "ajuste") return undefined;
  const id =
    kind.type === "transferencia" ? kind.originAccountId : kind.accountId;
  return accounts.find((a) => a.id === id && !a.archived)?.id;
}
