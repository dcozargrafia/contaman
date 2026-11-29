// The one place that turns a failed command into text for the user.

import { ApiError, type ApiErrorCode } from "../api";

export const INVALID_AMOUNT_MESSAGE =
  "Introduce un importe válido, por ejemplo 12,50 (máximo dos decimales)";

const MESSAGES: Record<ApiErrorCode, string> = {
  database: "Error en la base de datos. Inténtalo de nuevo",
  unsupported_schema_version:
    "La base de datos pertenece a una versión más reciente de contaman",
  empty_name: "El nombre no puede estar vacío",
  duplicate_name: "Ya existe una cuenta o categoría con ese nombre",
  not_found: "No se encontró el elemento: puede que ya no exista",
  invalid_amount: "El importe no es válido",
  invalid_date: "La fecha no es válida",
  wrong_category_kind: "La categoría no es del tipo del movimiento",
  same_account: "La cuenta de origen y la de destino deben ser distintas",
  archived: "La cuenta o categoría está archivada",
  adjustment_not_editable:
    "Un ajuste no se puede editar: elimínalo y crea uno nuevo",
  adjustment_not_allowed: "Un ajuste solo se crea indicando el saldo real",
  invalid_month: "El mes no es válido",
  amount_out_of_range: "El importe es demasiado grande",
  invalid_backup: "El archivo no es una copia de seguridad válida de contaman",
  backup_io:
    "No se pudo leer ni escribir en la carpeta de copias. Comprueba que existe y que tienes acceso",
  no_backup_folder: "Elige primero una carpeta para las copias de seguridad",
  settings_io: "No se pudo guardar la configuración",
  export_io:
    "No se pudo guardar el archivo CSV. Comprueba que tienes acceso a esa carpeta",
  // A failed check is never shown (R47); the message exists because every code needs one.
  update_check: "No se pudo comprobar si hay una versión nueva",
  update_install:
    "No se pudo instalar la actualización. Inténtalo de nuevo más tarde",
  premigration_backup:
    "No se pudo hacer la copia de seguridad antes de actualizar la base de datos, así que no se ha cambiado nada. Comprueba que queda espacio en el disco y vuelve a abrir contaman",
  migration_failed:
    "No se pudo actualizar la base de datos. Antes se guardó una copia de tus datos junto a la base de datos, así que no se ha perdido nada: cierra contaman y vuelve a abrirlo",
  startup_failed:
    "La base de datos no se pudo abrir. Cierra contaman y vuelve a abrirlo",
  internal: "Error interno. Inténtalo de nuevo",
  unknown: "Ha ocurrido un error inesperado",
};

/** Spanish message for a stable error code, e.g. one carried inside a backup status. */
export function codeMessage(code: ApiErrorCode): string {
  return MESSAGES[code];
}

/** Spanish message for any thrown value. */
export function errorMessage(error: unknown): string {
  return codeMessage(error instanceof ApiError ? error.code : "unknown");
}
