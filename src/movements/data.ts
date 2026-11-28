import { listAccounts, listCategories, listMovements } from "../api";

// Movements show archived accounts and categories too: their history is kept (R4, R6).
export async function fetchMovementData() {
  const [movements, accounts, categories] = await Promise.all([
    listMovements(),
    listAccounts("all"),
    listCategories("all"),
  ]);
  return { movements, accounts, categories };
}
