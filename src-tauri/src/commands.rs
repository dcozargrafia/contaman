//! One thin Tauri command per core operation. They hold no business rules: they translate
//! the arguments, call the core and map its error (see `error.rs`). JavaScript passes
//! camelCase argument keys; Tauri converts them to the snake_case parameters below.

use contaman_core::Error as CoreError;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Runtime, State, ipc::Invoke};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_updater::UpdaterExt;

use crate::dto::{
    Account, AccountBalance, AccountStatement, BackupInfo, BackupStatus, Category, CategoryKind,
    Listing, MonthlySummary, Movement, MovementData, UpdateInfo,
};
use crate::error::ApiError;
use crate::state::{AppState, PendingUpdate};

type ApiResult<T> = Result<T, ApiError>;

#[tauri::command]
async fn list_accounts(state: State<'_, AppState>, listing: Listing) -> ApiResult<Vec<Account>> {
    state.with_database(|db| {
        Ok(db
            .list_accounts(listing.into())?
            .into_iter()
            .map(Into::into)
            .collect())
    })
}

#[tauri::command]
async fn create_account(
    state: State<'_, AppState>,
    name: String,
    opening_balance: i64,
) -> ApiResult<Account> {
    state.with_database(|db| Ok(db.create_account(&name, opening_balance)?.into()))
}

#[tauri::command]
async fn edit_account(
    state: State<'_, AppState>,
    id: i64,
    name: String,
    opening_balance: i64,
) -> ApiResult<Account> {
    state.with_database(|db| Ok(db.edit_account(id, &name, opening_balance)?.into()))
}

#[tauri::command]
async fn archive_account(state: State<'_, AppState>, id: i64) -> ApiResult<()> {
    state.with_database(|db| db.archive_account(id))
}

#[tauri::command]
async fn unarchive_account(state: State<'_, AppState>, id: i64) -> ApiResult<()> {
    state.with_database(|db| db.unarchive_account(id))
}

#[tauri::command]
async fn list_categories(
    state: State<'_, AppState>,
    listing: Listing,
    kind: Option<CategoryKind>,
) -> ApiResult<Vec<Category>> {
    state.with_database(|db| {
        Ok(db
            .list_categories(listing.into(), kind.map(Into::into))?
            .into_iter()
            .map(Into::into)
            .collect())
    })
}

#[tauri::command]
async fn create_category(
    state: State<'_, AppState>,
    name: String,
    kind: CategoryKind,
) -> ApiResult<Category> {
    state.with_database(|db| Ok(db.create_category(&name, kind.into())?.into()))
}

#[tauri::command]
async fn edit_category(state: State<'_, AppState>, id: i64, name: String) -> ApiResult<Category> {
    state.with_database(|db| Ok(db.edit_category(id, &name)?.into()))
}

#[tauri::command]
async fn archive_category(state: State<'_, AppState>, id: i64) -> ApiResult<()> {
    state.with_database(|db| db.archive_category(id))
}

#[tauri::command]
async fn unarchive_category(state: State<'_, AppState>, id: i64) -> ApiResult<()> {
    state.with_database(|db| db.unarchive_category(id))
}

#[tauri::command]
async fn list_movements(state: State<'_, AppState>) -> ApiResult<Vec<Movement>> {
    state.with_database(|db| Ok(db.list_movements()?.into_iter().map(Into::into).collect()))
}

#[tauri::command]
async fn create_movement(state: State<'_, AppState>, data: MovementData) -> ApiResult<Movement> {
    state.with_database(|db| Ok(db.create_movement(&data.into())?.into()))
}

#[tauri::command]
async fn edit_movement(
    state: State<'_, AppState>,
    id: i64,
    data: MovementData,
) -> ApiResult<Movement> {
    state.with_database(|db| Ok(db.edit_movement(id, &data.into())?.into()))
}

#[tauri::command]
async fn delete_movement(state: State<'_, AppState>, id: i64) -> ApiResult<()> {
    state.with_database(|db| db.delete_movement(id))
}

#[tauri::command]
async fn account_balances(state: State<'_, AppState>) -> ApiResult<Vec<AccountBalance>> {
    state.with_database(|db| Ok(db.account_balances()?.into_iter().map(Into::into).collect()))
}

/// `null` when the real balance already matches: nothing to adjust.
#[tauri::command]
async fn adjust_balance(
    state: State<'_, AppState>,
    account_id: i64,
    real_balance: i64,
    date: String,
    note: Option<String>,
) -> ApiResult<Option<Movement>> {
    state.with_database(|db| {
        Ok(db
            .adjust_balance(account_id, real_balance, &date, note)?
            .map(Into::into))
    })
}

#[tauri::command]
async fn account_statement(
    state: State<'_, AppState>,
    account_id: i64,
) -> ApiResult<AccountStatement> {
    state.with_database(|db| Ok(db.account_statement(account_id)?.into()))
}

/// Year and month arrive as plain numbers so any value outside the core's `u16`/`u8` range
/// is reported as `invalid_month`, like an out-of-range one, instead of a Tauri argument error.
#[tauri::command]
async fn monthly_summary(
    state: State<'_, AppState>,
    year: i64,
    month: i64,
) -> ApiResult<MonthlySummary> {
    let year = u16::try_from(year).map_err(|_| CoreError::InvalidMonth)?;
    let month = u8::try_from(month).map_err(|_| CoreError::InvalidMonth)?;
    state.with_database(|db| Ok(db.monthly_summary(year, month)?.into()))
}

/// Today's date in the local time zone as `YYYY-MM-DD`: the day R22 counts backups by.
pub fn local_today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Opens the native folder picker and waits for the answer; `None` when the user cancels.
/// The one part of the backup commands no test can drive: it needs a real window.
fn pick_folder<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|path| path.into_path().ok())
}

/// Opens the native "Guardar como" dialog proposing `file_name`; `None` when the user cancels.
/// Like `pick_folder`, it needs a real window, so no test drives it.
fn pick_save_file<R: Runtime>(app: &AppHandle<R>, file_name: &str) -> Option<PathBuf> {
    app.dialog()
        .file()
        .set_file_name(file_name)
        .blocking_save_file()
        .and_then(|path| path.into_path().ok())
}

/// Writes the exported text byte for byte; the UI already built the whole file (R41–R42).
pub fn write_export(path: &Path, text: &str) -> ApiResult<()> {
    std::fs::write(path, text).map_err(|err| ApiError::export_io(&err))
}

/// Asks where to save the CSV and writes it; resolves to the saved path, or `null` when the
/// user cancels (nothing is written).
#[tauri::command]
async fn export_csv<R: Runtime>(app: AppHandle<R>, text: String) -> ApiResult<Option<String>> {
    let file_name = format!("contaman-movimientos-{}.csv", local_today());
    match pick_save_file(&app, &file_name) {
        Some(path) => {
            write_export(&path, &text)?;
            Ok(Some(path.to_string_lossy().into_owned()))
        }
        None => Ok(None),
    }
}

#[tauri::command]
async fn backup_status(state: State<'_, AppState>) -> ApiResult<BackupStatus> {
    state.backup_status()
}

/// Asks for a folder and makes it the backup folder; `null` when the user cancels.
#[tauri::command]
async fn choose_backup_folder<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> ApiResult<Option<BackupStatus>> {
    match pick_folder(&app) {
        Some(folder) => state.set_backup_folder(folder, &local_today()).map(Some),
        None => Ok(None),
    }
}

#[tauri::command]
async fn list_backups(state: State<'_, AppState>) -> ApiResult<Vec<BackupInfo>> {
    state.list_backups()
}

/// Resolves to the copy of the current data saved before the restore.
#[tauri::command]
async fn restore_backup(state: State<'_, AppState>, file_name: String) -> ApiResult<BackupInfo> {
    state.restore_backup(&file_name, &local_today())
}

/// Looks for a version newer than the running one and remembers it for `install_update`;
/// resolves to `null` when there is none. Nothing is downloaded or installed here (R48).
#[tauri::command]
async fn check_update<R: Runtime>(
    app: AppHandle<R>,
    pending: State<'_, PendingUpdate>,
) -> ApiResult<Option<UpdateInfo>> {
    let update = app
        .updater()
        .map_err(|err| ApiError::update_check(&err))?
        .check()
        .await
        .map_err(|err| ApiError::update_check(&err))?;
    let info = update.as_ref().map(|update| UpdateInfo {
        version: update.version.clone(),
        notes: update.body.clone(),
    });
    pending.set(update)?;
    Ok(info)
}

/// Downloads the update the last check found, installs it only if its signature verifies
/// against the public key in `tauri.conf.json`, and restarts the app. Called only from the
/// "Actualizar ahora" button (R48).
#[tauri::command]
async fn install_update<R: Runtime>(
    app: AppHandle<R>,
    pending: State<'_, PendingUpdate>,
) -> ApiResult<()> {
    let update = pending
        .get()?
        .ok_or_else(|| ApiError::update_install(&"no update was found by a check"))?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|err| ApiError::update_install(&err))?;
    app.request_restart();
    Ok(())
}

/// The handler that dispatches every command of the app (also used with the mock runtime
/// in tests).
pub fn handler<R: tauri::Runtime>() -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        list_accounts,
        create_account,
        edit_account,
        archive_account,
        unarchive_account,
        list_categories,
        create_category,
        edit_category,
        archive_category,
        unarchive_category,
        list_movements,
        create_movement,
        edit_movement,
        delete_movement,
        account_balances,
        adjust_balance,
        monthly_summary,
        account_statement,
        backup_status,
        choose_backup_folder,
        list_backups,
        restore_backup,
        export_csv,
        check_update,
        install_update,
    ]
}
