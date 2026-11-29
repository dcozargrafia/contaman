//! Tests of the command layer: the stable error codes, the JSON contract shared with the
//! TypeScript API module, and the commands driven through Tauri's real IPC dispatch.

use std::path::Path;

use contaman_core::Error as CoreError;
use serde_json::{Value, json};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{
    WebviewWindow, WebviewWindowBuilder,
    ipc::{CallbackFn, InvokeBody},
};

use crate::error::ApiError;
use crate::settings::{SETTINGS_FILE, Settings};
use crate::state::AppState;

const CONTRACT: &str = include_str!("../../src/api/contract.json");

fn contract() -> Value {
    serde_json::from_str(CONTRACT).expect("contract.json is valid JSON")
}

fn to_json<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).expect("serializes")
}

fn app_with(state: AppState) -> (tauri::App<MockRuntime>, WebviewWindow<MockRuntime>) {
    let app = mock_builder()
        .manage(state)
        .invoke_handler(crate::commands::handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    let window = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("mock window builds");
    (app, window)
}

fn invoke(window: &WebviewWindow<MockRuntime>, cmd: &str, body: Value) -> Result<Value, Value> {
    let request = InvokeRequest {
        cmd: cmd.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "tauri://localhost".parse().expect("valid url"),
        body: InvokeBody::Json(body),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    get_ipc_response(window, request)
        .map(|body| body.deserialize::<Value>().expect("response is JSON"))
}

const TODAY: &str = "2026-03-14";

fn temp_state() -> (tempfile::TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temp dir");
    let state = AppState::open(&dir.path().join("data"), &dir.path().join("config"), TODAY);
    (dir, state)
}

/// A state whose settings file already names a backup folder, as after an earlier run.
fn state_with_folder(folder: &Path) -> (tempfile::TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temp dir");
    let config = dir.path().join("config");
    Settings {
        backup_folder: Some(folder.to_path_buf()),
    }
    .save(&config.join(SETTINGS_FILE))
    .expect("settings saved");
    let state = AppState::open(&dir.path().join("data"), &config, TODAY);
    (dir, state)
}

#[test]
fn every_core_error_has_its_own_stable_code() {
    let cases = [
        (
            CoreError::UnsupportedSchemaVersion {
                found: 9,
                supported: 2,
            },
            "unsupported_schema_version",
        ),
        (CoreError::EmptyName, "empty_name"),
        (CoreError::DuplicateName, "duplicate_name"),
        (CoreError::NotFound, "not_found"),
        (CoreError::InvalidAmount, "invalid_amount"),
        (CoreError::InvalidDate, "invalid_date"),
        (CoreError::WrongCategoryKind, "wrong_category_kind"),
        (CoreError::SameAccount, "same_account"),
        (CoreError::Archived, "archived"),
        (CoreError::AdjustmentNotEditable, "adjustment_not_editable"),
        (CoreError::AdjustmentNotAllowed, "adjustment_not_allowed"),
        (CoreError::InvalidMonth, "invalid_month"),
        (CoreError::AmountOutOfRange, "amount_out_of_range"),
        (CoreError::InvalidBackup, "invalid_backup"),
        (
            CoreError::BackupIo(std::io::Error::other("secret path")),
            "backup_io",
        ),
        (
            CoreError::PreMigrationBackup(Box::new(CoreError::BackupIo(std::io::Error::other(
                "secret path",
            )))),
            "premigration_backup",
        ),
        (
            CoreError::MigrationFailed(Box::new(CoreError::BackupIo(std::io::Error::other(
                "secret path",
            )))),
            "migration_failed",
        ),
    ];
    for (error, code) in cases {
        let message = error.to_string();
        let sent = to_json(&ApiError::from(error));
        assert_eq!(sent["code"], code);
        // Codes that hide a detail (paths, SQL) send a fixed message instead.
        let hides_detail = matches!(
            code,
            "backup_io" | "premigration_backup" | "migration_failed"
        );
        if hides_detail {
            assert!(!sent["message"].as_str().unwrap().contains("secret path"));
        } else {
            assert_eq!(sent["message"], message);
        }
    }
}

#[test]
fn a_sqlite_failure_is_reported_without_its_internal_details() {
    // Opening a directory as a database file is a real SQLite failure.
    let dir = tempfile::tempdir().expect("temp dir");
    let error = contaman_core::Database::open(dir.path())
        .err()
        .expect("opening a directory fails");
    assert!(matches!(error, CoreError::Sqlite(_)));

    let sent = to_json(&ApiError::from(error));

    assert_eq!(
        sent,
        json!({ "code": "database", "message": "the database could not complete the operation" })
    );
}

#[test]
fn the_error_sample_of_the_contract_is_what_a_duplicate_name_sends() {
    let sent = to_json(&ApiError::from(CoreError::DuplicateName));

    assert_eq!(sent, contract()["error"]);
}

#[test]
fn outputs_serialize_to_the_shapes_of_the_contract() {
    use crate::dto;
    let c = contract();

    let account = dto::Account {
        id: 1,
        name: "Checking".into(),
        opening_balance: 150000,
        archived: false,
    };
    let category = dto::Category {
        id: 2,
        name: "Groceries".into(),
        kind: dto::CategoryKind::Expense,
        archived: true,
    };
    let movement = |id, date: &str, amount, note: Option<&str>, kind| dto::Movement {
        id,
        data: dto::MovementData {
            date: date.into(),
            amount,
            note: note.map(String::from),
            kind,
        },
    };
    let summary = dto::MonthlySummary {
        income: 200000,
        expenses: 2350,
        net: 197650,
        adjustments: -125,
        categories: vec![
            dto::CategoryTotal {
                category_id: 2,
                name: "Groceries".into(),
                kind: dto::CategoryKind::Expense,
                total: 2350,
            },
            dto::CategoryTotal {
                category_id: 3,
                name: "Salary".into(),
                kind: dto::CategoryKind::Income,
                total: 200000,
            },
        ],
    };

    let statement_line = dto::StatementLine {
        movement: movement(
            12,
            "2026-03-02",
            5000,
            None,
            dto::MovementKind::Transferencia {
                origin_account_id: 1,
                destination_account_id: 4,
            },
        ),
        other_account_id: Some(4),
        effect: -5000,
        balance: 145000,
    };
    let statement = dto::AccountStatement {
        account_id: 1,
        opening_balance: 150000,
        lines: vec![statement_line],
    };

    assert_eq!(to_json(&statement), c["accountStatement"]);
    assert_eq!(to_json(&account), c["account"]);
    assert_eq!(to_json(&category), c["category"]);
    assert_eq!(
        to_json(&movement(
            10,
            "2026-03-14",
            2350,
            Some("weekly shop"),
            dto::MovementKind::Gasto {
                account_id: 1,
                category_id: 2
            }
        )),
        c["movements"]["gasto"]
    );
    assert_eq!(
        to_json(&movement(
            11,
            "2026-03-01",
            200000,
            None,
            dto::MovementKind::Ingreso {
                account_id: 1,
                category_id: 3
            }
        )),
        c["movements"]["ingreso"]
    );
    assert_eq!(
        to_json(&movement(
            12,
            "2026-03-02",
            5000,
            None,
            dto::MovementKind::Transferencia {
                origin_account_id: 1,
                destination_account_id: 4
            }
        )),
        c["movements"]["transferencia"]
    );
    assert_eq!(
        to_json(&movement(
            13,
            "2026-03-31",
            -125,
            Some("found a coin"),
            dto::MovementKind::Ajuste { account_id: 1 }
        )),
        c["movements"]["ajuste"]
    );
    assert_eq!(
        to_json(&dto::AccountBalance {
            account_id: 1,
            balance: 147650
        }),
        c["accountBalance"]
    );
    assert_eq!(to_json(&summary), c["summary"]);
}

#[test]
fn backup_outputs_serialize_to_the_shapes_of_the_contract() {
    use crate::dto;
    let c = contract();
    let info = |day: u8| dto::BackupInfo {
        file_name: format!("contaman-2026-03-{day}.db"),
        date: format!("2026-03-{day}"),
    };

    let status = dto::BackupStatus {
        folder: Some("/Users/me/Backups".into()),
        backups: vec![info(14), info(13)],
        list_error: None,
        last_automatic: Some(dto::AutomaticBackup::Created { backup: info(14) }),
    };

    assert_eq!(to_json(&status), c["backupStatus"]);
    assert_eq!(to_json(&info(14)), c["backupInfo"]);
    assert_eq!(
        to_json(&dto::AutomaticBackup::AlreadyMade),
        c["automaticBackup"]["alreadyMade"]
    );
    assert_eq!(
        to_json(&dto::AutomaticBackup::Failed {
            error: ApiError::from(CoreError::BackupIo(std::io::Error::other("x")))
        }),
        c["automaticBackup"]["failed"]
    );
}

#[test]
fn movement_inputs_of_the_contract_deserialize_into_core_values() {
    use crate::dto;
    let c = contract();

    let gasto: dto::MovementData =
        serde_json::from_value(c["movements"]["gasto"].clone()).expect("gasto input");
    let transferencia: dto::MovementData =
        serde_json::from_value(c["movements"]["transferencia"].clone()).expect("transfer input");

    assert_eq!(
        contaman_core::MovementData::from(gasto),
        contaman_core::MovementData {
            date: "2026-03-14".into(),
            amount: 2350,
            note: Some("weekly shop".into()),
            kind: contaman_core::MovementKind::Gasto {
                account_id: 1,
                category_id: 2
            },
        }
    );
    assert_eq!(
        contaman_core::MovementData::from(transferencia).kind,
        contaman_core::MovementKind::Transferencia {
            origin_account_id: 1,
            destination_account_id: 4
        }
    );
}

#[test]
fn commands_take_camel_case_argument_keys_and_return_the_contract_shape() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);

    let created = invoke(
        &window,
        "create_account",
        json!({ "name": "Checking", "openingBalance": 150000 }),
    );
    let listed = invoke(&window, "list_accounts", json!({ "listing": "all" }));

    assert_eq!(
        created,
        Ok(json!({ "id": 1, "name": "Checking", "openingBalance": 150000, "archived": false }))
    );
    assert_eq!(
        listed.expect("list succeeds").as_array().map(Vec::len),
        Some(1)
    );
}

#[test]
fn snake_case_argument_keys_are_rejected() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);

    let result = invoke(
        &window,
        "create_account",
        json!({ "name": "Checking", "opening_balance": 1 }),
    );

    assert!(result.is_err());
}

#[test]
fn a_domain_failure_reaches_the_ui_as_code_and_message() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);
    invoke(
        &window,
        "create_category",
        json!({ "name": "Food", "kind": "expense" }),
    )
    .expect("first");

    let duplicate = invoke(
        &window,
        "create_category",
        json!({ "name": "food", "kind": "income" }),
    );

    assert_eq!(
        duplicate,
        Err(json!({ "code": "duplicate_name", "message": "that name is already in use" }))
    );
}

#[test]
fn a_movement_round_trips_through_create_edit_list_and_delete() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);
    invoke(
        &window,
        "create_account",
        json!({ "name": "Checking", "openingBalance": 0 }),
    )
    .expect("account");
    invoke(
        &window,
        "create_category",
        json!({ "name": "Food", "kind": "expense" }),
    )
    .expect("category");
    let data = json!({
        "date": "2026-03-14",
        "amount": 2350,
        "note": null,
        "kind": { "type": "gasto", "accountId": 1, "categoryId": 1 }
    });

    let created = invoke(&window, "create_movement", json!({ "data": data }));
    let edited = invoke(
        &window,
        "edit_movement",
        json!({ "id": 1, "data": { "date": "2026-03-15", "amount": 100, "note": "x",
                 "kind": { "type": "gasto", "accountId": 1, "categoryId": 1 } } }),
    );
    let listed = invoke(&window, "list_movements", json!({}));
    let deleted = invoke(&window, "delete_movement", json!({ "id": 1 }));
    let after = invoke(&window, "list_movements", json!({}));

    assert_eq!(created.expect("create")["id"], 1);
    assert_eq!(edited.expect("edit")["amount"], 100);
    assert_eq!(listed.expect("list")[0]["date"], "2026-03-15");
    assert_eq!(deleted, Ok(Value::Null));
    assert_eq!(after, Ok(json!([])));
}

#[test]
fn creating_an_ajuste_through_a_movement_is_rejected_by_the_core() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);
    invoke(
        &window,
        "create_account",
        json!({ "name": "Checking", "openingBalance": 0 }),
    )
    .expect("account");
    let data = json!({ "date": "2026-03-14", "amount": 5, "note": null,
                       "kind": { "type": "ajuste", "accountId": 1 } });

    let result = invoke(&window, "create_movement", json!({ "data": data }));

    assert_eq!(
        result.expect_err("rejected")["code"],
        "adjustment_not_allowed"
    );
}

#[test]
fn adjust_balance_returns_the_movement_or_null_when_nothing_changes() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);
    invoke(
        &window,
        "create_account",
        json!({ "name": "Checking", "openingBalance": 1000 }),
    )
    .expect("account");

    let adjusted = invoke(
        &window,
        "adjust_balance",
        json!({ "accountId": 1, "realBalance": 900, "date": "2026-03-31", "note": null }),
    );
    let unchanged = invoke(
        &window,
        "adjust_balance",
        json!({ "accountId": 1, "realBalance": 900, "date": "2026-03-31", "note": null }),
    );
    let balances = invoke(&window, "account_balances", json!({}));

    assert_eq!(adjusted.expect("adjusted")["amount"], -100);
    assert_eq!(unchanged, Ok(Value::Null));
    assert_eq!(balances, Ok(json!([{ "accountId": 1, "balance": 900 }])));
}

#[test]
fn account_statement_lists_the_lines_with_effect_and_running_balance() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);
    for name in ["Bank", "Cash"] {
        invoke(
            &window,
            "create_account",
            json!({ "name": name, "openingBalance": 1000 }),
        )
        .expect("account");
    }
    let data = json!({
        "date": "2026-03-02",
        "amount": 300,
        "note": "to cash",
        "kind": { "type": "transferencia", "originAccountId": 1, "destinationAccountId": 2 }
    });
    invoke(&window, "create_movement", json!({ "data": data })).expect("transfer");

    let origin = invoke(&window, "account_statement", json!({ "accountId": 1 })).expect("origin");
    let destination =
        invoke(&window, "account_statement", json!({ "accountId": 2 })).expect("destination");

    assert_eq!(origin["accountId"], 1);
    assert_eq!(origin["openingBalance"], 1000);
    assert_eq!(origin["lines"][0]["otherAccountId"], 2);
    assert_eq!(origin["lines"][0]["effect"], -300);
    assert_eq!(origin["lines"][0]["balance"], 700);
    assert_eq!(origin["lines"][0]["movement"]["note"], "to cash");
    assert_eq!(destination["lines"][0]["otherAccountId"], 1);
    assert_eq!(destination["lines"][0]["effect"], 300);
    assert_eq!(destination["lines"][0]["balance"], 1300);
}

#[test]
fn account_statement_of_an_unknown_account_is_not_found() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);

    let result = invoke(&window, "account_statement", json!({ "accountId": 99 }));

    assert_eq!(result.expect_err("rejected")["code"], "not_found");
}

#[test]
fn monthly_summary_reports_an_invalid_month_for_any_out_of_range_number() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);

    for (year, month) in [
        (2026, 13),
        (2026, 0),
        (2026, 300),
        (2026, -1),
        (-1, 3),
        (70000, 3),
    ] {
        let result = invoke(
            &window,
            "monthly_summary",
            json!({ "year": year, "month": month }),
        );

        assert_eq!(
            result.expect_err("rejected")["code"],
            "invalid_month",
            "year {year}, month {month}"
        );
    }
}

#[test]
fn monthly_summary_of_an_empty_month_is_all_zeros() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);

    let result = invoke(
        &window,
        "monthly_summary",
        json!({ "year": 2026, "month": 3 }),
    );

    assert_eq!(
        result,
        Ok(json!({ "income": 0, "expenses": 0, "net": 0, "adjustments": 0, "categories": [] }))
    );
}

#[test]
fn startup_creates_the_data_directory_and_the_database_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    let data_dir = dir.path().join("nested").join("data");

    let _state = AppState::open(&data_dir, &dir.path().join("config"), TODAY);

    assert!(data_dir.join("contaman.db").is_file());
}

#[test]
fn startup_copies_an_older_database_before_migrating_it() {
    let dir = tempfile::tempdir().expect("temp dir");
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).expect("data dir");
    downgrade_to_v1(&data.join("contaman.db"));

    let state = AppState::open(&data, &dir.path().join("config"), TODAY);
    let (_app, window) = app_with(state);
    let accounts = invoke(&window, "list_accounts", json!({ "listing": "all" }));

    assert_eq!(accounts, Ok(json!([])));
    assert!(
        data.join("contaman-premigration-v1-to-v3-2026-03-14.db")
            .is_file()
    );
}

#[test]
fn a_failed_pre_migration_copy_is_reported_and_no_migration_runs() {
    let dir = tempfile::tempdir().expect("temp dir");
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).expect("data dir");
    let database = data.join("contaman.db");
    downgrade_to_v1(&database);
    // A directory where the copy is built makes SQLite refuse to write it.
    std::fs::create_dir(data.join("contaman-premigration-v1-to-v3-2026-03-14.db.tmp"))
        .expect("blocker");
    let before = std::fs::read(&database).expect("read the database");

    let state = AppState::open(&data, &dir.path().join("config"), TODAY);
    let (_app, window) = app_with(state);
    let error = invoke(&window, "list_accounts", json!({ "listing": "all" })).expect_err("fails");

    assert_eq!(error["code"], "premigration_backup");
    assert!(
        !error["message"]
            .as_str()
            .unwrap()
            .contains(path_text(&data))
    );
    assert_eq!(
        std::fs::read(&database).expect("read the database"),
        before,
        "no migration ran, so the file is not rewritten (this fixture has no -wal frames \
         left, so closing the connection checkpoints nothing)"
    );
}

/// Turns the database at `path` into a v1 file (before the unique-name keys), as an older
/// contaman left it.
fn downgrade_to_v1(path: &Path) {
    let db = contaman_core::Database::open(path).expect("database opens");
    db.connection()
        .execute_batch(
            "DROP INDEX accounts_name_key; DROP INDEX categories_name_key;
             ALTER TABLE accounts DROP COLUMN name_key;
             ALTER TABLE categories DROP COLUMN name_key;",
        )
        .expect("schema downgraded");
    db.connection()
        .pragma_update(None, "user_version", 1)
        .expect("version set");
}

#[test]
fn a_startup_failure_is_reported_by_every_command_instead_of_panicking() {
    let dir = tempfile::tempdir().expect("temp dir");
    let blocker = dir.path().join("not-a-directory");
    std::fs::write(&blocker, "x").expect("file");

    let state = AppState::open(&blocker, &dir.path().join("config"), TODAY);
    let (_app, window) = app_with(state);
    let result = invoke(&window, "list_movements", json!({}));

    let error = result.expect_err("fails");
    assert_eq!(error["code"], "startup_failed");
    assert!(
        error["message"]
            .as_str()
            .is_some_and(|m| !m.is_empty() && !m.contains(path_text(&blocker))),
        "message is readable and does not leak the path: {error}"
    );
}

fn path_text(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

fn folder_text(folder: &tempfile::TempDir) -> String {
    path_text(folder.path()).to_string()
}

#[test]
fn without_a_folder_the_status_has_no_folder_and_makes_no_backup() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);

    let status = invoke(&window, "backup_status", json!({}));

    assert_eq!(
        status,
        Ok(json!({ "folder": null, "backups": [], "listError": null, "lastAutomatic": null }))
    );
}

#[test]
fn listing_backups_without_a_folder_fails_with_no_backup_folder() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);

    let result = invoke(&window, "list_backups", json!({}));

    assert_eq!(result.expect_err("fails")["code"], "no_backup_folder");
}

#[test]
fn startup_with_a_folder_makes_todays_backup_and_reports_it() {
    let folder = tempfile::tempdir().expect("backup folder");
    let (_dir, state) = state_with_folder(folder.path());
    let (_app, window) = app_with(state);

    let status = invoke(&window, "backup_status", json!({})).expect("status");

    let backup = json!({ "fileName": "contaman-2026-03-14.db", "date": "2026-03-14" });
    assert_eq!(status["folder"], folder_text(&folder));
    assert_eq!(status["backups"], json!([backup]));
    assert_eq!(
        status["lastAutomatic"],
        json!({ "type": "created", "backup": backup })
    );
    assert_eq!(
        invoke(&window, "list_backups", json!({})),
        Ok(json!([backup]))
    );
}

#[test]
fn a_second_startup_on_the_same_day_reports_the_backup_as_already_made() {
    let folder = tempfile::tempdir().expect("backup folder");
    let (dir, _first) = state_with_folder(folder.path());
    let second = AppState::open(&dir.path().join("data"), &dir.path().join("config"), TODAY);
    let (_app, window) = app_with(second);

    let status = invoke(&window, "backup_status", json!({})).expect("status");

    assert_eq!(status["lastAutomatic"], json!({ "type": "alreadyMade" }));
    assert_eq!(status["backups"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_failed_startup_backup_does_not_block_the_app_and_is_recorded() {
    let folder = tempfile::tempdir().expect("backup folder");
    let missing = folder.path().join("unplugged");
    let (_dir, state) = state_with_folder(&missing);
    let (_app, window) = app_with(state);

    let status = invoke(&window, "backup_status", json!({})).expect("status");
    let accounts = invoke(&window, "list_accounts", json!({ "listing": "all" }));

    assert_eq!(status["lastAutomatic"]["type"], "failed");
    assert_eq!(status["lastAutomatic"]["error"]["code"], "backup_io");
    assert_eq!(status["listError"]["code"], "backup_io");
    assert_eq!(status["backups"], json!([]));
    assert_eq!(accounts, Ok(json!([])));
}

#[test]
fn restoring_a_backup_by_name_brings_back_its_data_and_returns_the_saved_copy() {
    let folder = tempfile::tempdir().expect("backup folder");
    let (_dir, state) = state_with_folder(folder.path());
    let (_app, window) = app_with(state);
    // The startup backup of the empty database is the one to restore.
    invoke(
        &window,
        "create_account",
        json!({ "name": "Checking", "openingBalance": 1 }),
    )
    .expect("account");

    let saved = invoke(
        &window,
        "restore_backup",
        json!({ "fileName": "contaman-2026-03-14.db" }),
    )
    .expect("restore");
    let accounts = invoke(&window, "list_accounts", json!({ "listing": "all" }));

    // The copy is dated with the real local day, which a test cannot fix.
    let listed = invoke(&window, "list_backups", json!({})).expect("list");
    let names: Vec<_> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|b| &b["fileName"])
        .collect();
    assert_eq!(names.len(), 2);
    assert!(names.contains(&&saved["fileName"]));
    assert_eq!(accounts, Ok(json!([])));
}

#[test]
fn restore_errors_reach_the_ui_as_stable_codes() {
    let folder = tempfile::tempdir().expect("backup folder");
    let (_dir, state) = state_with_folder(folder.path());
    let (_app, window) = app_with(state);

    for (name, code) in [
        ("../contaman-2026-03-14.db", "invalid_backup"),
        ("notes.txt", "invalid_backup"),
        ("contaman-2026-01-01.db", "not_found"),
    ] {
        let result = invoke(&window, "restore_backup", json!({ "fileName": name }));

        assert_eq!(result.expect_err("rejected")["code"], code, "{name}");
    }
}

#[test]
fn restoring_without_a_folder_fails_with_no_backup_folder() {
    let (_dir, state) = temp_state();
    let (_app, window) = app_with(state);

    let result = invoke(
        &window,
        "restore_backup",
        json!({ "fileName": "contaman-2026-03-14.db" }),
    );

    assert_eq!(result.expect_err("fails")["code"], "no_backup_folder");
}

#[test]
fn choosing_a_folder_stores_it_outside_the_database_and_backs_up_at_once() {
    let folder = tempfile::tempdir().expect("backup folder");
    let (dir, state) = temp_state();

    let status = state
        .set_backup_folder(folder.path().to_path_buf(), TODAY)
        .expect("folder accepted");

    assert_eq!(status.folder, Some(folder_text(&folder)));
    assert_eq!(status.backups.len(), 1);
    assert_eq!(
        Settings::load(&dir.path().join("config").join(SETTINGS_FILE)).backup_folder,
        Some(folder.path().to_path_buf())
    );
    // A new run finds the folder again.
    let again = AppState::open(&dir.path().join("data"), &dir.path().join("config"), TODAY);
    assert_eq!(
        again.backup_status().expect("status").folder,
        Some(folder_text(&folder))
    );
}

#[test]
fn an_unusable_folder_is_rejected_and_the_previous_setting_stays() {
    let good = tempfile::tempdir().expect("backup folder");
    let (_dir, state) = state_with_folder(good.path());
    let missing = good.path().join("unplugged");

    let error = state
        .set_backup_folder(missing, TODAY)
        .expect_err("rejected");

    assert_eq!(to_json(&error)["code"], "backup_io");
    assert_eq!(
        state.backup_status().expect("status").folder,
        Some(folder_text(&good))
    );
}

#[test]
fn restoring_an_older_backup_keeps_the_chosen_folder() {
    let folder = tempfile::tempdir().expect("backup folder");
    let (dir, state) = state_with_folder(folder.path());
    let (_app, window) = app_with(state);

    invoke(
        &window,
        "restore_backup",
        json!({ "fileName": "contaman-2026-03-14.db" }),
    )
    .expect("restore");

    let settings = Settings::load(&dir.path().join("config").join(SETTINGS_FILE));
    assert_eq!(settings.backup_folder, Some(folder.path().to_path_buf()));
}

#[test]
fn an_export_is_written_to_the_chosen_file_exactly_as_received() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("movimientos.csv");
    let text = "\u{feff}Fecha;Concepto\r\n27/11/2026;Año\r\n";

    crate::commands::write_export(&path, text).expect("writes");

    assert_eq!(std::fs::read(&path).expect("reads"), text.as_bytes());
}

#[test]
fn a_failed_export_write_is_reported_without_the_path() {
    let dir = tempfile::tempdir().expect("temp dir");
    // The file's parent folder does not exist, so the write fails.
    let path = dir.path().join("secret-folder").join("movimientos.csv");

    let error = crate::commands::write_export(&path, "x").expect_err("write fails");

    let sent = to_json(&error);
    assert_eq!(sent["code"], "export_io");
    assert!(!sent["message"].as_str().unwrap().contains("secret-folder"));
}

#[test]
fn an_update_found_serializes_to_the_shape_of_the_contract() {
    let info = crate::dto::UpdateInfo {
        version: "1.4.0".into(),
        notes: Some("- Novedad de ejemplo".into()),
    };

    assert_eq!(to_json(&info), contract()["updateInfo"]);
}

#[test]
fn update_failures_have_their_own_codes_and_hide_the_detail() {
    let check = to_json(&ApiError::update_check(
        &"https://secret.example/latest.json",
    ));
    let install = to_json(&ApiError::update_install(
        &"signature mismatch at /secret/path",
    ));

    assert_eq!(check["code"], "update_check");
    assert_eq!(install["code"], "update_install");
    for sent in [check, install] {
        let message = sent["message"].as_str().unwrap();
        assert!(!message.contains("secret"));
    }
}
