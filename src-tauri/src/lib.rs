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
        return Err("cannot execute a non-readonly query".to_string());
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
