mod f1_championship_explorer;
mod f1_circuit_explorer;
mod f1_driver_career_highlights;
mod f1_driver_career_insights;
mod f1_driver_consistency;
mod f1_driver_performance;
mod f1_driver_season_performance;
mod f1_driver_teammate_battles;
mod f1_library;
mod f1_race_explorer;
mod f1_race_intelligence;
mod f1db_release;

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use f1_library::F1LibraryState;
use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::{Manager, State};

const CURRENT_SCHEMA_VERSION: i64 = 1;

struct DatabaseState {
    connection: Mutex<Connection>,
    path: PathBuf,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeStatus {
    app_version: String,
    database_ready: bool,
    schema_version: i64,
    database_size_bytes: u64,
    storage_location: String,
}

fn configure_connection(connection: &Connection) -> rusqlite::Result<()> {
    connection.busy_timeout(Duration::from_secs(5))?;

    connection.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;
        PRAGMA synchronous = NORMAL;
        ",
    )?;

    Ok(())
}

fn initialize_schema(connection: &mut Connection) -> rusqlite::Result<()> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL DEFAULT (
                strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
            )
        );
        ",
    )?;

    let current_version: i64 = connection.query_row(
        "
        SELECT COALESCE(MAX(version), 0)
        FROM schema_migrations
        ",
        [],
        |row| row.get(0),
    )?;

    if current_version > CURRENT_SCHEMA_VERSION {
        return Err(rusqlite::Error::InvalidQuery);
    }

    if current_version < 1 {
        let transaction = connection.transaction()?;

        transaction.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS app_metadata (
                metadata_key TEXT PRIMARY KEY NOT NULL,
                metadata_value TEXT NOT NULL,
                updated_at TEXT NOT NULL DEFAULT (
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                )
            );

            CREATE TABLE IF NOT EXISTS workspace_preferences (
                preference_key TEXT PRIMARY KEY NOT NULL,
                preference_value TEXT NOT NULL,
                updated_at TEXT NOT NULL DEFAULT (
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                )
            );
            ",
        )?;

        transaction.execute(
            "
            INSERT INTO schema_migrations (version, name)
            VALUES (?1, ?2)
            ",
            params![CURRENT_SCHEMA_VERSION, "initial_local_workspace"],
        )?;

        transaction.execute(
            "
            INSERT INTO app_metadata (
                metadata_key,
                metadata_value
            )
            VALUES (
                'created_at',
                strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
            )
            ",
            [],
        )?;

        transaction.commit()?;
    }

    connection.execute(
        "
        INSERT INTO app_metadata (
            metadata_key,
            metadata_value
        )
        VALUES ('app_version', ?1)
        ON CONFLICT(metadata_key)
        DO UPDATE SET
            metadata_value = excluded.metadata_value,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        ",
        params![env!("CARGO_PKG_VERSION")],
    )?;

    Ok(())
}

#[tauri::command]
fn get_runtime_status(database: State<'_, DatabaseState>) -> Result<RuntimeStatus, String> {
    let connection = database
        .connection
        .lock()
        .map_err(|error| format!("Unable to acquire database connection: {error}"))?;

    let schema_version: i64 = connection
        .query_row(
            "
            SELECT COALESCE(MAX(version), 0)
            FROM schema_migrations
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to read database schema: {error}"))?;

    let database_size_bytes = std::fs::metadata(&database.path)
        .map_err(|error| format!("Unable to inspect database file: {error}"))?
        .len();

    let storage_location = database
        .path
        .parent()
        .unwrap_or(&database.path)
        .display()
        .to_string();

    Ok(RuntimeStatus {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        database_ready: true,
        schema_version,
        database_size_bytes,
        storage_location,
    })
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_directory = app.path().app_data_dir()?;

            std::fs::create_dir_all(&app_data_directory)?;

            let database_path = app_data_directory.join("apexory.sqlite3");

            let mut connection = Connection::open(&database_path)?;

            configure_connection(&connection)?;
            initialize_schema(&mut connection)?;

            app.manage(DatabaseState {
                connection: Mutex::new(connection),
                path: database_path,
            });

            let f1_library_path = app_data_directory.join("f1-library.sqlite3");

            app.manage(F1LibraryState::open(f1_library_path));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_runtime_status,
            f1_library::get_f1_library_status,
            f1_library::import_f1db,
            f1db_release::get_latest_f1db_release,
            f1_championship_explorer::get_f1_championship_seasons,
            f1_championship_explorer::get_f1_championship_season,
            f1_race_explorer::get_f1_race_seasons,
            f1_race_explorer::get_f1_race_season,
            f1_race_explorer::get_f1_race_detail,
            f1_race_intelligence::get_f1_race_intelligence,
            f1_circuit_explorer::list_f1db_circuits,
            f1_circuit_explorer::get_f1db_circuit_filter_options,
            f1_circuit_explorer::get_f1db_circuit,
            f1_library::driver_explorer::list_f1db_drivers,
            f1_library::driver_explorer::get_f1db_driver_filter_options,
            f1_library::driver_explorer::get_f1db_driver,
            f1_driver_performance::get_f1db_driver_event_performance,
            f1_driver_season_performance::get_f1db_driver_season_performance,
            f1_driver_teammate_battles::get_f1db_driver_teammate_battles,
            f1_driver_career_insights::get_f1db_driver_career_insights,
            f1_driver_consistency::get_f1db_driver_consistency,
            f1_driver_career_highlights::get_f1db_driver_career_highlights,
            f1_library::constructor_explorer::list_f1db_constructors,
            f1_library::constructor_explorer::get_f1db_constructor_filter_options,
            f1_library::constructor_explorer::get_f1db_constructor
        ])
        .run(tauri::generate_context!())
        .expect("Failed to start Apexory desktop application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_initial_database_schema() {
        let mut connection =
            Connection::open_in_memory().expect("In-memory SQLite database should open");

        initialize_schema(&mut connection).expect("Database initialization should succeed");

        let version: i64 = connection
            .query_row(
                "
                SELECT MAX(version)
                FROM schema_migrations
                ",
                [],
                |row| row.get(0),
            )
            .expect("Schema version should be available");

        assert_eq!(version, CURRENT_SCHEMA_VERSION);
    }

    #[test]
    fn database_initialization_is_idempotent() {
        let mut connection =
            Connection::open_in_memory().expect("In-memory SQLite database should open");

        initialize_schema(&mut connection).expect("First initialization should succeed");
        initialize_schema(&mut connection).expect("Second initialization should succeed");

        let migration_count: i64 = connection
            .query_row(
                "
                SELECT COUNT(*)
                FROM schema_migrations
                ",
                [],
                |row| row.get(0),
            )
            .expect("Migration count should be available");

        assert_eq!(migration_count, 1);
    }

    #[test]
    fn workspace_preferences_table_exists() {
        let mut connection =
            Connection::open_in_memory().expect("In-memory SQLite database should open");

        initialize_schema(&mut connection).expect("Database initialization should succeed");

        let table_count: i64 = connection
            .query_row(
                "
                SELECT COUNT(*)
                FROM sqlite_master
                WHERE type = 'table'
                  AND name = 'workspace_preferences'
                ",
                [],
                |row| row.get(0),
            )
            .expect("Table count should be available");

        assert_eq!(table_count, 1);
    }

    #[test]
    fn app_metadata_table_exists() {
        let mut connection =
            Connection::open_in_memory().expect("In-memory SQLite database should open");

        initialize_schema(&mut connection).expect("Database initialization should succeed");

        let table_count: i64 = connection
            .query_row(
                "
                SELECT COUNT(*)
                FROM sqlite_master
                WHERE type = 'table'
                  AND name = 'app_metadata'
                ",
                [],
                |row| row.get(0),
            )
            .expect("Table count should be available");

        assert_eq!(table_count, 1);
    }
}
