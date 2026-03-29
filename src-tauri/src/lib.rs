use rusqlite::types::ValueRef;
use rusqlite::Connection; // need to swap values with std::result::Result with type String so Tauri does not complain
use serde_json::{Map, Value};
use std::result::Result;

fn row_to_json(
    row: &rusqlite::Row,
    column_names: &[String],
) -> rusqlite::Result<Map<String, Value>> {
    let mut map = Map::new();
    for (i, name) in column_names.iter().enumerate() {
        let val = match row.get_ref(i)? {
            ValueRef::Null => Value::Null,
            ValueRef::Integer(n) => Value::from(n),
            ValueRef::Real(f) => Value::from(f),
            ValueRef::Text(s) => Value::from(std::str::from_utf8(s).unwrap()),
            ValueRef::Blob(b) => Value::from(b),
        };
        map.insert(name.clone(), val);
    }
    Ok(map)
}

#[tauri::command]
fn execute_sqlite_query(query: &str, db_file: &str) -> Result<Vec<(String, Vec<Value>)>, String> {
    if !query.to_lowercase().starts_with("select") {
        return Err("Cannot execute a non-readonly query".to_string());
    }
    let conn = Connection::open(db_file).map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare(query).map_err(|e| e.to_string())?;
    let column_names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let results: Vec<Map<String, Value>> = stmt
        .query_map([], |row| row_to_json(row, &column_names))
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    let mut table: Vec<(String, Vec<Value>)> = vec![];
    for column in column_names {
        let mut col_contents: Vec<Value> = vec![];
        for result in &results {
            if let Some(r) = result.get(&column) {
                col_contents.push(r.clone());
            }
        }
        table.push((column, col_contents));
    }

    Ok(table)
}

#[tauri::command]
fn execute_sqlite_statement(query: &str, db_file: &str) -> Result<usize, String> {
    if query.to_lowercase().starts_with("select") {
        return Err("Cannot execute a readonly query".to_string());
    }
    let conn = Connection::open(db_file).map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare(query).map_err(|e| e.to_string())?;
    let result = stmt.execute([]).map_err(|e| e.to_string())?;
    Ok(result)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            execute_sqlite_query,
            execute_sqlite_statement
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn test_execute_sqlite_query_one_column() {
        let result = execute_sqlite_query("SELECT DISTINCT user FROM test;", "testfiles/test.db")
            .expect("Should be able to execute query");
        let mut results_map: HashMap<String, Vec<Value>> = HashMap::new();
        for r in result {
            results_map.insert(r.0, r.1);
        }
        assert!(results_map.contains_key("user"));
        let users = results_map
            .get("user")
            .expect("User should be available within the result");
        assert_eq!(users.len(), 3);
    }

    #[test]
    fn test_execute_sqlite_query_many_columns() {
        let result = execute_sqlite_query("SELECT * FROM test;", "testfiles/test.db")
            .expect("Should be able to execute query");
        let mut results_map: HashMap<String, Vec<Value>> = HashMap::new();
        for r in result {
            results_map.insert(r.0, r.1);
        }
        assert!(results_map.contains_key("user"));
        assert!(results_map.contains_key("message"));
        assert!(results_map.contains_key("id"));
        let users = results_map
            .get("user")
            .expect("'user' should be available within the result");
        assert_eq!(users.len(), 9);
        let messages = results_map
            .get("message")
            .expect("'message' should be available within the result");
        assert_eq!(messages.len(), 9);
        let idxs = results_map
            .get("id")
            .expect("'message' should be available within the result");
        assert_eq!(idxs.len(), 9);
    }

    #[test]
    fn test_execute_sqlite_query_db_not_exists() {
        let result = execute_sqlite_query("SELECT * FROM test;", "testfiles/no_test.db"); // this creates no_test.db, but the test table does not exist
        assert!(result.is_err_and(|e| e.to_string() == "no such table: test".to_string()));
    }

    #[test]
    fn test_execute_sqlite_query_non_readonly_query() {
        let result = execute_sqlite_query(
            "INSERT INTO test (user, message) VALUES ('alice', 'Another question?');",
            "testfiles/test.db",
        ); // this fails as an invalid query
        assert!(result.is_err_and(|e| e == "Cannot execute a non-readonly query".to_string()));
    }

    #[test]
    fn test_execute_sqlite_statement_success() {
        let result_update = execute_sqlite_statement(
            "UPDATE updates SET message = 'test message'  WHERE user = 'alice';",
            "testfiles/modifications/modify.db",
        );
        assert_eq!(result_update.is_ok_and(|u| u == 1), true); // one row affected
        let result_delete =
            execute_sqlite_statement("DELETE FROM updates;", "testfiles/modifications/modify.db");
        assert_eq!(result_delete.is_ok_and(|u| u == 3), true); // three rows affected
        let insert_statement = r#"INSERT INTO updates (user, message) VALUES
            ('alice', 'Updated to v0.1.0 on 03/14/2026'),
            ('bob', 'Updated to v0.1.0 on 02/28/2026'),
            ('carol', 'Updated to v0.1.0 on 02/26/2026');
        "#;
        let result_insert =
            execute_sqlite_statement(insert_statement, "testfiles/modifications/modify.db");
        assert_eq!(result_insert.is_ok_and(|u| u == 3), true);
    }

    #[test]
    fn test_execute_sqlite_statement_no_rows_affected() {
        let result_update = execute_sqlite_statement(
            "UPDATE updates SET message = 'test message'  WHERE user = 'notauser';",
            "testfiles/modifications/modify.db",
        );
        assert_eq!(result_update.is_ok_and(|u| u == 0), true);
    }

    #[test]
    fn test_execute_sqlite_statement_error_on_select() {
        let result = execute_sqlite_statement(
            "SELECT * FROM updates;",
            "testfiles/modifications/modify.db",
        );
        assert_eq!(
            result.is_err_and(|e| e == "Cannot execute a readonly query".to_string()),
            true
        );
    }

    #[test]
    fn test_execute_sqlite_statement_table_not_exist() {
        let result = execute_sqlite_statement(
            "UPDATE test SET message = 'hello' WHERE user = 'bye';",
            "testfiles/modifications/modify.db",
        );
        assert_eq!(
            result.is_err_and(|e| e.to_string() == "no such table: test".to_string()),
            true
        );
    }
}
