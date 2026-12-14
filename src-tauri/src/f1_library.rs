#[path = "f1_driver_explorer.rs"]
pub mod driver_explorer;

#[path = "f1_constructor_explorer.rs"]
pub mod constructor_explorer;

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::State;

const F1_SCHEMA_VERSION: i64 = 2;

const F1DB_ATTRIBUTION: &str =
    "Formula 1 data sourced from F1DB (https://github.com/f1db/f1db), licensed under CC BY 4.0.";

const F1DB_LICENSE_IDENTIFIER: &str = "CC-BY-4.0";

const F1DB_LICENSE_NAME: &str = "Creative Commons Attribution 4.0 International";

struct DataSourceSeed {
    source_id: &'static str,
    display_name: &'static str,
    source_kind: &'static str,
    homepage_url: &'static str,
    documentation_url: &'static str,
    license_identifier: Option<&'static str>,
    license_name: Option<&'static str>,
    license_url: Option<&'static str>,
    terms_url: &'static str,
    attribution_text: &'static str,
    usage_notes: &'static str,
}

const BUILT_IN_SOURCES: [DataSourceSeed; 3] = [
    DataSourceSeed {
        source_id: "f1db",
        display_name: "F1DB",
        source_kind: "historical_dataset",
        homepage_url: "https://github.com/f1db/f1db",
        documentation_url: "https://github.com/f1db/f1db#readme",
        license_identifier: Some("CC-BY-4.0"),
        license_name: Some("Creative Commons Attribution 4.0 International"),
        license_url: Some("https://creativecommons.org/licenses/by/4.0/"),
        terms_url: "https://github.com/f1db/f1db",
        attribution_text: "Formula 1 data sourced from F1DB (https://github.com/f1db/f1db), licensed under CC BY 4.0.",
        usage_notes: "Attribution is required when sharing licensed material. Preserve upstream notices, identify modifications, and review asset-specific rights and exclusions separately.",
    },
    DataSourceSeed {
        source_id: "jolpica",
        display_name: "Jolpica-F1",
        source_kind: "results_api",
        homepage_url: "https://github.com/jolpica/jolpica-f1",
        documentation_url: "https://github.com/jolpica/jolpica-f1/blob/main/docs/README.md",
        license_identifier: Some("CC-BY-NC-SA-4.0"),
        license_name: Some(
            "Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International",
        ),
        license_url: Some("https://creativecommons.org/licenses/by-nc-sa/4.0/"),
        terms_url: "https://github.com/jolpica/jolpica-f1/blob/main/TERMS.md",
        attribution_text: "Formula 1 statistics sourced from Jolpica-F1 (https://github.com/jolpica/jolpica-f1), subject to CC BY-NC-SA 4.0.",
        usage_notes: "Non-commercial use only under the published terms. Attribution and ShareAlike obligations apply. Recheck current terms and API rate limits before integration.",
    },
    DataSourceSeed {
        source_id: "openf1",
        display_name: "OpenF1",
        source_kind: "timing_telemetry_api",
        homepage_url: "https://openf1.org/",
        documentation_url: "https://openf1.org/docs/",
        license_identifier: None,
        license_name: None,
        license_url: None,
        terms_url: "https://openf1.org/docs/",
        attribution_text: "Formula 1 timing and telemetry data sourced from OpenF1 (https://openf1.org/).",
        usage_notes: "Provider describes historical access for personal use and paid access for live data. No separate dataset licence is recorded here; review provider terms before importing or redistributing data.",
    },
];

pub struct F1LibraryState {
    connection: Mutex<Option<Connection>>,
    initialization_error: Option<String>,
    path: PathBuf,
    import_in_progress: AtomicBool,
}

struct ImportGuard<'a> {
    flag: &'a AtomicBool,
}

impl Drop for ImportGuard<'_> {
    fn drop(&mut self) {
        self.flag.store(false, Ordering::Release);
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct F1LibraryStatus {
    database_ready: bool,
    schema_version: i64,
    database_size_bytes: u64,
    database_path: String,
    storage_location: String,

    registered_source_count: i64,
    enabled_source_count: i64,

    dataset_count: i64,
    import_run_count: i64,
    successful_import_count: i64,
    last_successful_import_at: Option<String>,

    f1db_installed_version: Option<String>,
    f1db_snapshot_path: Option<String>,
    f1db_record_count: Option<i64>,
    f1db_snapshot_sha256: Option<String>,
    f1db_imported_at: Option<String>,

    initialization_error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct F1DbImportResult {
    dataset_id: String,
    source_version: String,
    snapshot_path: String,
    snapshot_sha256: String,
    archive_sha256: String,
    file_size_bytes: u64,
    record_count: i64,
    import_run_id: Option<i64>,
    already_imported: bool,
}

struct F1DbDatasetStatus {
    source_version: String,
    record_count: i64,
    storage_path: Option<String>,
    checksum_sha256: Option<String>,
    imported_at: String,
}

impl F1LibraryState {
    pub fn open(path: PathBuf) -> Self {
        match Self::try_open(&path) {
            Ok(connection) => Self {
                connection: Mutex::new(Some(connection)),
                initialization_error: None,
                path,
                import_in_progress: AtomicBool::new(false),
            },
            Err(error) => Self {
                connection: Mutex::new(None),
                initialization_error: Some(format!(
                    "Unable to initialize F1 data library: {error}"
                )),
                path,
                import_in_progress: AtomicBool::new(false),
            },
        }
    }

    fn try_open(path: &Path) -> rusqlite::Result<Connection> {
        let mut connection = Connection::open(path)?;

        configure_connection(&connection)?;
        initialize_schema(&mut connection)?;

        Ok(connection)
    }

    fn begin_import(&self) -> Result<ImportGuard<'_>, String> {
        self.import_in_progress
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "An F1 data import is already running.".to_string())?;

        Ok(ImportGuard {
            flag: &self.import_in_progress,
        })
    }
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

fn seed_data_sources(transaction: &rusqlite::Transaction<'_>) -> rusqlite::Result<()> {
    for source in &BUILT_IN_SOURCES {
        transaction.execute(
            "
            INSERT INTO f1_data_sources (
                source_id,
                display_name,
                source_kind,
                homepage_url,
                documentation_url,
                license_identifier,
                license_name,
                license_url,
                terms_url,
                attribution_text,
                usage_notes,
                terms_review_status,
                is_enabled
            )
            VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7,
                ?8, ?9, ?10, ?11, 'pending', 0
            )
            ON CONFLICT(source_id) DO NOTHING
            ",
            params![
                source.source_id,
                source.display_name,
                source.source_kind,
                source.homepage_url,
                source.documentation_url,
                source.license_identifier,
                source.license_name,
                source.license_url,
                source.terms_url,
                source.attribution_text,
                source.usage_notes,
            ],
        )?;
    }

    Ok(())
}

fn initialize_schema(connection: &mut Connection) -> rusqlite::Result<()> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS f1_schema_migrations (
            version INTEGER PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL DEFAULT (
                strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
            )
        );
        ",
    )?;

    let mut current_version: i64 = connection.query_row(
        "
        SELECT COALESCE(MAX(version), 0)
        FROM f1_schema_migrations
        ",
        [],
        |row| row.get(0),
    )?;

    if current_version > F1_SCHEMA_VERSION {
        return Err(rusqlite::Error::InvalidQuery);
    }

    // Migration 1: initial source registry and import metadata.
    if current_version < 1 {
        let transaction = connection.transaction()?;

        transaction.execute_batch(
            "
            CREATE TABLE f1_data_sources (
                source_id TEXT PRIMARY KEY NOT NULL,

                display_name TEXT NOT NULL,

                source_kind TEXT NOT NULL
                    CHECK (
                        source_kind IN (
                            'historical_dataset',
                            'results_api',
                            'timing_telemetry_api'
                        )
                    ),

                homepage_url TEXT NOT NULL,
                documentation_url TEXT,

                license_identifier TEXT,
                license_name TEXT,
                license_url TEXT,

                terms_url TEXT NOT NULL,

                attribution_text TEXT NOT NULL,
                usage_notes TEXT NOT NULL,

                terms_review_status TEXT NOT NULL DEFAULT 'pending'
                    CHECK (
                        terms_review_status IN (
                            'pending',
                            'reviewed',
                            'restricted'
                        )
                    ),

                is_enabled INTEGER NOT NULL DEFAULT 0
                    CHECK (is_enabled IN (0, 1)),

                created_at TEXT NOT NULL DEFAULT (
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                ),

                updated_at TEXT NOT NULL DEFAULT (
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                )
            );

            CREATE TABLE f1_datasets (
                dataset_id TEXT PRIMARY KEY NOT NULL,

                source_id TEXT NOT NULL
                    REFERENCES f1_data_sources(source_id)
                    ON DELETE RESTRICT,

                dataset_key TEXT NOT NULL,
                source_version TEXT NOT NULL,
                source_published_at TEXT,

                imported_at TEXT NOT NULL,

                record_count INTEGER NOT NULL DEFAULT 0
                    CHECK (record_count >= 0),

                checksum_sha256 TEXT,

                source_name_snapshot TEXT NOT NULL,
                source_url_snapshot TEXT NOT NULL,
                license_identifier_snapshot TEXT,
                license_name_snapshot TEXT,
                attribution_text_snapshot TEXT NOT NULL,

                created_at TEXT NOT NULL DEFAULT (
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                ),

                updated_at TEXT NOT NULL DEFAULT (
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                ),

                UNIQUE (
                    source_id,
                    dataset_key,
                    source_version
                )
            );

            CREATE TABLE f1_import_runs (
                import_run_id INTEGER PRIMARY KEY AUTOINCREMENT,

                source_id TEXT NOT NULL
                    REFERENCES f1_data_sources(source_id)
                    ON DELETE RESTRICT,

                dataset_key TEXT NOT NULL,
                source_version TEXT,

                operation TEXT NOT NULL
                    CHECK (
                        operation IN (
                            'initial_import',
                            'incremental_sync',
                            'refresh',
                            'manual_repair'
                        )
                    ),

                status TEXT NOT NULL
                    CHECK (
                        status IN (
                            'queued',
                            'running',
                            'succeeded',
                            'failed',
                            'cancelled'
                        )
                    ),

                started_at TEXT NOT NULL DEFAULT (
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                ),

                finished_at TEXT,

                records_read INTEGER NOT NULL DEFAULT 0
                    CHECK (records_read >= 0),

                records_inserted INTEGER NOT NULL DEFAULT 0
                    CHECK (records_inserted >= 0),

                records_updated INTEGER NOT NULL DEFAULT 0
                    CHECK (records_updated >= 0),

                records_skipped INTEGER NOT NULL DEFAULT 0
                    CHECK (records_skipped >= 0),

                artifact_checksum_sha256 TEXT,
                source_published_at TEXT,

                source_name_snapshot TEXT NOT NULL,
                source_url_snapshot TEXT NOT NULL,
                license_identifier_snapshot TEXT,
                license_name_snapshot TEXT,
                attribution_text_snapshot TEXT NOT NULL,

                error_summary TEXT,

                created_at TEXT NOT NULL DEFAULT (
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                )
            );

            CREATE INDEX idx_f1_datasets_source
                ON f1_datasets(source_id, dataset_key);

            CREATE INDEX idx_f1_import_runs_source
                ON f1_import_runs(source_id, started_at DESC);

            CREATE INDEX idx_f1_import_runs_dataset
                ON f1_import_runs(dataset_key, started_at DESC);

            CREATE INDEX idx_f1_import_runs_status
                ON f1_import_runs(status, started_at DESC);
            ",
        )?;

        seed_data_sources(&transaction)?;

        transaction.execute(
            "
            INSERT INTO f1_schema_migrations (version, name)
            VALUES (1, 'initial_f1_data_library')
            ",
            [],
        )?;

        transaction.commit()?;
        current_version = 1;
    }

    // Migration 2: durable snapshot location and checksum metadata.
    if current_version < 2 {
        let transaction = connection.transaction()?;

        transaction.execute_batch(
            "
            ALTER TABLE f1_datasets
                ADD COLUMN source_artifact_sha256 TEXT;

            ALTER TABLE f1_datasets
                ADD COLUMN storage_path TEXT;

            ALTER TABLE f1_datasets
                ADD COLUMN artifact_size_bytes INTEGER NOT NULL DEFAULT 0
                    CHECK (artifact_size_bytes >= 0);
            ",
        )?;

        transaction.execute(
            "
            INSERT INTO f1_schema_migrations (version, name)
            VALUES (2, 'f1db_snapshot_storage_metadata')
            ",
            [],
        )?;

        transaction.commit()?;
    }

    Ok(())
}

#[cfg(test)]
fn sha256_bytes(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);

    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path)
        .map_err(|error| format!("Unable to open snapshot for hashing: {error}"))?;

    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];

    loop {
        let bytes_read = file
            .read(&mut buffer)
            .map_err(|error| format!("Unable to read snapshot: {error}"))?;

        if bytes_read == 0 {
            break;
        }

        hasher.update(&buffer[..bytes_read]);
    }

    let digest = hasher.finalize();

    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn mark_import_failed(connection: &mut Connection, import_run_id: i64, error_message: &str) {
    let summary: String = error_message.chars().take(1000).collect();

    let _ = connection.execute(
        "
        UPDATE f1_import_runs
        SET
            status = 'failed',
            finished_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
            error_summary = ?1
        WHERE import_run_id = ?2
          AND status = 'running'
        ",
        params![summary, import_run_id],
    );
}

#[tauri::command]
pub fn get_f1_library_status(
    library: State<'_, F1LibraryState>,
) -> Result<F1LibraryStatus, String> {
    let storage_location = library
        .path
        .parent()
        .unwrap_or(&library.path)
        .display()
        .to_string();

    let database_path = library.path.display().to_string();

    let database_size_bytes = fs::metadata(&library.path)
        .map(|metadata| metadata.len())
        .unwrap_or(0);

    let connection_guard = library
        .connection
        .lock()
        .map_err(|error| format!("Unable to acquire F1 library connection: {error}"))?;

    let Some(connection) = connection_guard.as_ref() else {
        return Ok(F1LibraryStatus {
            database_ready: false,
            schema_version: 0,
            database_size_bytes,
            database_path,
            storage_location,
            registered_source_count: 0,
            enabled_source_count: 0,
            dataset_count: 0,
            import_run_count: 0,
            successful_import_count: 0,
            last_successful_import_at: None,
            f1db_installed_version: None,
            f1db_snapshot_path: None,
            f1db_record_count: None,
            f1db_snapshot_sha256: None,
            f1db_imported_at: None,
            initialization_error: library.initialization_error.clone(),
        });
    };

    let schema_version: i64 = connection
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM f1_schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to read F1 library schema: {error}"))?;

    let registered_source_count: i64 = connection
        .query_row("SELECT COUNT(*) FROM f1_data_sources", [], |row| row.get(0))
        .map_err(|error| format!("Unable to count F1 data sources: {error}"))?;

    let enabled_source_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM f1_data_sources WHERE is_enabled = 1",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to count enabled F1 data sources: {error}"))?;

    let dataset_count: i64 = connection
        .query_row("SELECT COUNT(*) FROM f1_datasets", [], |row| row.get(0))
        .map_err(|error| format!("Unable to count F1 datasets: {error}"))?;

    let import_run_count: i64 = connection
        .query_row("SELECT COUNT(*) FROM f1_import_runs", [], |row| row.get(0))
        .map_err(|error| format!("Unable to count F1 import runs: {error}"))?;

    let successful_import_count: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM f1_import_runs
            WHERE status = 'succeeded'
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to count successful imports: {error}"))?;

    let last_successful_import_at: Option<String> = connection
        .query_row(
            "
            SELECT MAX(finished_at)
            FROM f1_import_runs
            WHERE status = 'succeeded'
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to read latest successful import: {error}"))?;

    let f1db_dataset: Option<F1DbDatasetStatus> = connection
        .query_row(
            "
                SELECT
                    source_version,
                    record_count,
                    storage_path,
                    checksum_sha256,
                    imported_at
                FROM f1_datasets
                WHERE source_id = 'f1db'
                  AND dataset_key = 'historical-sqlite-database'
                ORDER BY imported_at DESC
                LIMIT 1
                ",
            [],
            |row| {
                Ok(F1DbDatasetStatus {
                    source_version: row.get(0)?,
                    record_count: row.get(1)?,
                    storage_path: row.get(2)?,
                    checksum_sha256: row.get(3)?,
                    imported_at: row.get(4)?,
                })
            },
        )
        .optional()
        .map_err(|error| format!("Unable to read imported F1DB dataset: {error}"))?;

    let (
        f1db_installed_version,
        f1db_record_count,
        f1db_snapshot_path,
        f1db_snapshot_sha256,
        f1db_imported_at,
    ) = match f1db_dataset {
        Some(dataset) => (
            Some(dataset.source_version),
            Some(dataset.record_count),
            dataset.storage_path,
            dataset.checksum_sha256,
            Some(dataset.imported_at),
        ),
        None => (None, None, None, None, None),
    };

    Ok(F1LibraryStatus {
        database_ready: schema_version == F1_SCHEMA_VERSION,
        schema_version,
        database_size_bytes,
        database_path,
        storage_location,
        registered_source_count,
        enabled_source_count,
        dataset_count,
        import_run_count,
        successful_import_count,
        last_successful_import_at,
        f1db_installed_version,
        f1db_snapshot_path,
        f1db_record_count,
        f1db_snapshot_sha256,
        f1db_imported_at,
        initialization_error: None,
    })
}

#[path = "f1db_installer.rs"]
mod installer;

#[tauri::command]
pub async fn import_f1db(
    app: tauri::AppHandle,
    library: State<'_, F1LibraryState>,
    release_version: Option<String>,
) -> Result<F1DbImportResult, String> {
    let _import_guard = library.begin_import()?;

    installer::install_latest(&app, library.inner(), release_version).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_library_connection() -> Connection {
        let mut connection =
            Connection::open_in_memory().expect("In-memory F1 library database should open");

        configure_connection(&connection).expect("F1 library connection should be configured");

        initialize_schema(&mut connection).expect("F1 library schema should initialize");

        connection
    }

    #[test]
    fn initializes_latest_f1_library_schema() {
        let connection = create_library_connection();

        let version: i64 = connection
            .query_row("SELECT MAX(version) FROM f1_schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("F1 schema version should be available");

        assert_eq!(version, F1_SCHEMA_VERSION);
    }

    #[test]
    fn registers_the_expected_data_sources() {
        let connection = create_library_connection();

        let source_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM f1_data_sources", [], |row| row.get(0))
            .expect("Source count should be available");

        assert_eq!(source_count, 3);

        let f1db_license: String = connection
            .query_row(
                "
                SELECT license_identifier
                FROM f1_data_sources
                WHERE source_id = 'f1db'
                ",
                [],
                |row| row.get(0),
            )
            .expect("F1DB licence should be registered");

        assert_eq!(f1db_license, "CC-BY-4.0");
    }

    #[test]
    fn migration_is_idempotent() {
        let mut connection =
            Connection::open_in_memory().expect("In-memory F1 library database should open");

        configure_connection(&connection).expect("F1 library connection should be configured");

        initialize_schema(&mut connection).expect("First initialization should succeed");

        initialize_schema(&mut connection).expect("Second initialization should succeed");

        let migration_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM f1_schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("Migration count should be available");

        let source_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM f1_data_sources", [], |row| row.get(0))
            .expect("Source count should be available");

        assert_eq!(migration_count, 2);
        assert_eq!(source_count, 3);
    }

    #[test]
    fn source_registry_does_not_overwrite_configuration() {
        let mut connection =
            Connection::open_in_memory().expect("In-memory F1 library database should open");

        configure_connection(&connection).expect("F1 library connection should be configured");

        initialize_schema(&mut connection).expect("Initial schema should succeed");

        connection
            .execute(
                "
                UPDATE f1_data_sources
                SET
                    is_enabled = 1,
                    terms_review_status = 'reviewed'
                WHERE source_id = 'f1db'
                ",
                [],
            )
            .expect("Source configuration should update");

        initialize_schema(&mut connection).expect("Repeated schema initialization should succeed");

        let (is_enabled, review_status): (i64, String) = connection
            .query_row(
                "
                SELECT is_enabled, terms_review_status
                FROM f1_data_sources
                WHERE source_id = 'f1db'
                ",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("Source configuration should be readable");

        assert_eq!(is_enabled, 1);
        assert_eq!(review_status, "reviewed");
    }

    #[test]
    fn new_library_has_no_imported_data() {
        let connection = create_library_connection();

        let dataset_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM f1_datasets", [], |row| row.get(0))
            .expect("Dataset count should be available");

        let import_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM f1_import_runs", [], |row| row.get(0))
            .expect("Import count should be available");

        assert_eq!(dataset_count, 0);
        assert_eq!(import_count, 0);
    }

    #[test]
    fn source_registry_enforces_foreign_keys() {
        let connection = create_library_connection();

        let result = connection.execute(
            "
            INSERT INTO f1_import_runs (
                source_id,
                dataset_key,
                operation,
                status,
                source_name_snapshot,
                source_url_snapshot,
                attribution_text_snapshot
            )
            VALUES (
                'unknown-provider',
                'historical-results',
                'initial_import',
                'queued',
                'Unknown provider',
                'https://example.invalid',
                'No attribution'
            )
            ",
            [],
        );

        assert!(result.is_err());
    }

    #[test]
    fn rejects_a_database_with_a_newer_schema_version() {
        let mut connection =
            Connection::open_in_memory().expect("In-memory F1 library database should open");

        connection
            .execute_batch(
                "
                CREATE TABLE f1_schema_migrations (
                    version INTEGER PRIMARY KEY NOT NULL,
                    name TEXT NOT NULL,
                    applied_at TEXT NOT NULL DEFAULT (
                        strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                    )
                );

                INSERT INTO f1_schema_migrations (version, name)
                VALUES (99, 'future_schema');
                ",
            )
            .expect("Future schema fixture should be created");

        assert!(initialize_schema(&mut connection).is_err());
    }

    #[test]
    fn sha256_is_deterministic() {
        let value = sha256_bytes(b"apexory-f1db");

        assert_eq!(value, sha256_bytes(b"apexory-f1db"));

        assert_eq!(value.len(), 64);
    }
}
