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

fn temp_state() -> (tempfile::TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temp dir");
    let state = AppState::open(&dir.path().join("data"));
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
    ];
    for (error, code) in cases {
        let message = error.to_string();
        let sent = to_json(&ApiError::from(error));
        assert_eq!(sent, json!({ "code": code, "message": message }));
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

    let _state = AppState::open(&data_dir);

    assert!(data_dir.join("contaman.db").is_file());
}

#[test]
fn a_startup_failure_is_reported_by_every_command_instead_of_panicking() {
    let dir = tempfile::tempdir().expect("temp dir");
    let blocker = dir.path().join("not-a-directory");
    std::fs::write(&blocker, "x").expect("file");

    let state = AppState::open(&blocker);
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
