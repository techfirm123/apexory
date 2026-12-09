#[path = "f1_driver_explorer.rs"]
pub mod driver_explorer;

#[path = "f1_constructor_explorer.rs"]
pub mod constructor_explorer;

use std::fs::{self, File};
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Client;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::State;
use zip::ZipArchive;

const F1_SCHEMA_VERSION: i64 = 2;

const F1DB_VERSION: &str = "v2026.23.0";

const F1DB_RELEASE_URL: &str = "https://github.com/f1db/f1db/releases/tag/v2026.23.0";

const F1DB_ARCHIVE_URL: &str =
    "https://github.com/f1db/f1db/releases/download/v2026.23.0/f1db-sqlite.zip";

const F1DB_ARCHIVE_SHA256: &str =
    "07ab1ff7725546e0dccb656f374ba4503ec27d66ed4d257d377866a240d993bc";

const F1DB_PUBLISHED_AT: &str = "2026-12-06T21:45:59Z";

const F1DB_ARCHIVE_NAME: &str = "f1db-sqlite.zip";
const F1DB_DATABASE_NAME: &str = "f1db.db";

const MAX_ARCHIVE_BYTES: usize = 32 * 1024 * 1024;
const MAX_DATABASE_BYTES: u64 = 512 * 1024 * 1024;

const REQUIRED_TABLES: [&str; 5] = ["driver", "constructor", "circuit", "season", "race"];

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

struct PreparedSnapshot {
    path: PathBuf,
    snapshot_sha256: String,
    archive_sha256: String,
    file_size_bytes: u64,
    record_count: i64,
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

fn validate_snapshot(path: &Path) -> Result<i64, String> {
    let mut header_file =
        File::open(path).map_err(|error| format!("Unable to open extracted database: {error}"))?;

    let mut header = [0_u8; 16];

    header_file
        .read_exact(&mut header)
        .map_err(|error| format!("Unable to read SQLite database header: {error}"))?;

    if &header != b"SQLite format 3\0" {
        return Err("The extracted file is not a valid SQLite database.".to_string());
    }

    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| format!("Unable to open extracted SQLite database: {error}"))?;

    let quick_check: String = connection
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|error| format!("SQLite integrity check failed: {error}"))?;

    if quick_check != "ok" {
        return Err(format!("SQLite integrity check returned: {quick_check}"));
    }

    let mut statement = connection
        .prepare(
            "
            SELECT name
            FROM sqlite_master
            WHERE type = 'table'
              AND name NOT LIKE 'sqlite_%'
            ORDER BY name
            ",
        )
        .map_err(|error| format!("Unable to inspect F1DB schema: {error}"))?;

    let table_names = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|error| format!("Unable to list F1DB tables: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read F1DB table names: {error}"))?;

    for required_table in REQUIRED_TABLES {
        if !table_names.iter().any(|name| name == required_table) {
            return Err(format!(
                "The F1DB database is missing required table '{required_table}'."
            ));
        }
    }

    let mut total_records: i64 = 0;

    for table_name in &table_names {
        let escaped_name = table_name.replace('"', "\"\"");
        let query = format!("SELECT COUNT(*) FROM \"{escaped_name}\"");

        let count: i64 = connection
            .query_row(&query, [], |row| row.get(0))
            .map_err(|error| format!("Unable to validate F1DB table '{table_name}': {error}"))?;

        total_records = total_records
            .checked_add(count)
            .ok_or_else(|| "F1DB record count overflowed.".to_string())?;
    }

    if total_records <= 0 {
        return Err("The F1DB database contains no records.".to_string());
    }

    for required_table in REQUIRED_TABLES {
        let query = format!("SELECT COUNT(*) FROM \"{}\"", required_table);

        let count: i64 = connection
            .query_row(&query, [], |row| row.get(0))
            .map_err(|error| {
                format!("Unable to inspect required table '{required_table}': {error}")
            })?;

        if count == 0 {
            return Err(format!(
                "Required F1DB table '{required_table}' contains no records."
            ));
        }
    }

    Ok(total_records)
}

fn create_import_run(connection: &mut Connection) -> Result<i64, String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Unable to begin F1DB import record: {error}"))?;

    let source: (String, String, Option<String>, Option<String>, String) = transaction
        .query_row(
            "
            SELECT
                display_name,
                homepage_url,
                license_identifier,
                license_name,
                attribution_text
            FROM f1_data_sources
            WHERE source_id = 'f1db'
            ",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .map_err(|error| format!("F1DB is not registered in the source registry: {error}"))?;

    if source.2.as_deref() != Some(F1DB_LICENSE_IDENTIFIER) {
        return Err(
            "The registered F1DB licence does not match the reviewed CC BY 4.0 licence."
                .to_string(),
        );
    }

    let changed = transaction
        .execute(
            "
            INSERT INTO f1_import_runs (
                source_id,
                dataset_key,
                source_version,
                operation,
                status,
                source_published_at,
                source_name_snapshot,
                source_url_snapshot,
                license_identifier_snapshot,
                license_name_snapshot,
                attribution_text_snapshot
            )
            VALUES (
                'f1db',
                'historical-sqlite-database',
                ?1,
                'initial_import',
                'running',
                ?2,
                ?3,
                ?4,
                ?5,
                ?6,
                ?7
            )
            ",
            params![
                F1DB_VERSION,
                F1DB_PUBLISHED_AT,
                source.0,
                F1DB_RELEASE_URL,
                source.2,
                source.3,
                source.4,
            ],
        )
        .map_err(|error| format!("Unable to create F1DB import run: {error}"))?;

    if changed != 1 {
        return Err("Unable to create the F1DB import run.".to_string());
    }

    let import_run_id = transaction.last_insert_rowid();

    transaction
        .commit()
        .map_err(|error| format!("Unable to commit F1DB import run: {error}"))?;

    Ok(import_run_id)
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

fn register_import_success(
    connection: &mut Connection,
    import_run_id: i64,
    snapshot: &PreparedSnapshot,
) -> Result<F1DbImportResult, String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Unable to begin F1DB registration: {error}"))?;

    let source: (String, String, Option<String>, Option<String>, String) = transaction
        .query_row(
            "
            SELECT
                display_name,
                homepage_url,
                license_identifier,
                license_name,
                attribution_text
            FROM f1_data_sources
            WHERE source_id = 'f1db'
            ",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .map_err(|error| format!("Unable to read F1DB source metadata: {error}"))?;

    let dataset_id = format!("f1db-{F1DB_VERSION}");

    transaction
        .execute(
            "
            INSERT INTO f1_datasets (
                dataset_id,
                source_id,
                dataset_key,
                source_version,
                source_published_at,
                imported_at,
                record_count,
                checksum_sha256,
                source_name_snapshot,
                source_url_snapshot,
                license_identifier_snapshot,
                license_name_snapshot,
                attribution_text_snapshot,
                source_artifact_sha256,
                storage_path,
                artifact_size_bytes
            )
            VALUES (
                ?1,
                'f1db',
                'historical-sqlite-database',
                ?2,
                ?3,
                strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                ?4,
                ?5,
                ?6,
                ?7,
                ?8,
                ?9,
                ?10,
                ?11,
                ?12,
                ?13
            )
            ON CONFLICT(source_id, dataset_key, source_version)
            DO UPDATE SET
                imported_at = excluded.imported_at,
                record_count = excluded.record_count,
                checksum_sha256 = excluded.checksum_sha256,
                source_artifact_sha256 = excluded.source_artifact_sha256,
                storage_path = excluded.storage_path,
                artifact_size_bytes = excluded.artifact_size_bytes,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
            ",
            params![
                dataset_id,
                F1DB_VERSION,
                F1DB_PUBLISHED_AT,
                snapshot.record_count,
                snapshot.snapshot_sha256,
                source.0,
                F1DB_RELEASE_URL,
                source.2,
                source.3,
                source.4,
                snapshot.archive_sha256,
                snapshot.path.display().to_string(),
                snapshot.file_size_bytes as i64,
            ],
        )
        .map_err(|error| format!("Unable to register F1DB dataset: {error}"))?;

    transaction
        .execute(
            "
            UPDATE f1_data_sources
            SET
                terms_review_status = 'reviewed',
                is_enabled = 1,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
            WHERE source_id = 'f1db'
            ",
            [],
        )
        .map_err(|error| format!("Unable to update F1DB source status: {error}"))?;

    transaction
        .execute(
            "
            UPDATE f1_import_runs
            SET
                status = 'succeeded',
                finished_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                records_read = ?1,
                records_inserted = ?1,
                artifact_checksum_sha256 = ?2
            WHERE import_run_id = ?3
              AND status = 'running'
            ",
            params![
                snapshot.record_count,
                snapshot.archive_sha256,
                import_run_id,
            ],
        )
        .map_err(|error| format!("Unable to complete F1DB import run: {error}"))?;

    transaction
        .commit()
        .map_err(|error| format!("Unable to commit F1DB dataset registration: {error}"))?;

    Ok(F1DbImportResult {
        dataset_id,
        source_version: F1DB_VERSION.to_string(),
        snapshot_path: snapshot.path.display().to_string(),
        snapshot_sha256: snapshot.snapshot_sha256.clone(),
        archive_sha256: snapshot.archive_sha256.clone(),
        file_size_bytes: snapshot.file_size_bytes,
        record_count: snapshot.record_count,
        import_run_id: Some(import_run_id),
        already_imported: false,
    })
}

fn find_existing_snapshot(connection: &Connection) -> Result<Option<F1DbImportResult>, String> {
    let existing: Option<(String, String, i64, Option<String>, Option<String>, i64)> = connection
        .query_row(
            "
            SELECT
                dataset_id,
                storage_path,
                record_count,
                checksum_sha256,
                source_artifact_sha256,
                artifact_size_bytes
            FROM f1_datasets
            WHERE source_id = 'f1db'
              AND dataset_key = 'historical-sqlite-database'
              AND source_version = ?1
            ",
            params![F1DB_VERSION],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .optional()
        .map_err(|error| format!("Unable to inspect previous F1DB import: {error}"))?;

    let Some((dataset_id, path, record_count, snapshot_sha256, archive_sha256, file_size_bytes)) =
        existing
    else {
        return Ok(None);
    };

    let snapshot_path = PathBuf::from(&path);

    if !snapshot_path.exists() {
        return Ok(None);
    }

    let expected_snapshot_sha = snapshot_sha256.ok_or_else(|| {
        "The registered F1DB snapshot has no checksum. Manual repair is required.".to_string()
    })?;

    let actual_snapshot_sha = sha256_file(&snapshot_path)?;

    if actual_snapshot_sha != expected_snapshot_sha {
        return Err(
            "The registered F1DB snapshot checksum does not match. The file was not overwritten."
                .to_string(),
        );
    }

    let actual_record_count = validate_snapshot(&snapshot_path)?;

    if actual_record_count != record_count {
        return Err(
            "The registered F1DB snapshot record count has changed. Manual repair is required."
                .to_string(),
        );
    }

    Ok(Some(F1DbImportResult {
        dataset_id,
        source_version: F1DB_VERSION.to_string(),
        snapshot_path: path,
        snapshot_sha256: expected_snapshot_sha,
        archive_sha256: archive_sha256.unwrap_or_default(),
        file_size_bytes: file_size_bytes.max(0) as u64,
        record_count,
        import_run_id: None,
        already_imported: true,
    }))
}

async fn download_and_prepare_snapshot(
    application_data_directory: &Path,
) -> Result<PreparedSnapshot, String> {
    let client = Client::builder()
        .user_agent(format!("Apexory/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|error| format!("Unable to create download client: {error}"))?;

    let response = client
        .get(F1DB_ARCHIVE_URL)
        .send()
        .await
        .map_err(|error| format!("Unable to download F1DB release: {error}"))?
        .error_for_status()
        .map_err(|error| format!("F1DB download returned an HTTP error: {error}"))?;

    if let Some(content_length) = response.content_length() {
        if content_length > MAX_ARCHIVE_BYTES as u64 {
            return Err("The F1DB archive exceeds the configured download size limit.".to_string());
        }
    }

    let archive_bytes = response
        .bytes()
        .await
        .map_err(|error| format!("Unable to read F1DB release archive: {error}"))?;

    if archive_bytes.len() > MAX_ARCHIVE_BYTES {
        return Err("The downloaded F1DB archive exceeds the configured size limit.".to_string());
    }

    let archive_sha256 = sha256_bytes(&archive_bytes);

    if archive_sha256 != F1DB_ARCHIVE_SHA256 {
        return Err(format!(
            "F1DB archive checksum mismatch. Expected {F1DB_ARCHIVE_SHA256}, received {archive_sha256}."
        ));
    }

    let staging_directory = application_data_directory
        .join("f1-sources")
        .join(".staging");

    fs::create_dir_all(&staging_directory)
        .map_err(|error| format!("Unable to create F1DB staging directory: {error}"))?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock error: {error}"))?
        .as_nanos();

    let extracted_path = staging_directory.join(format!("f1db-import-{timestamp}.db"));

    let extraction_result = (|| -> Result<(), String> {
        let cursor = Cursor::new(archive_bytes.as_ref());

        let mut archive = ZipArchive::new(cursor)
            .map_err(|error| format!("F1DB ZIP archive is invalid: {error}"))?;

        let mut matching_entries = Vec::new();

        for index in 0..archive.len() {
            let entry = archive
                .by_index(index)
                .map_err(|error| format!("Unable to inspect ZIP entry: {error}"))?;

            let entry_name = entry
                .name()
                .map_err(|error| format!("Unable to read ZIP entry name: {error}"))?;

            let file_name = Path::new(entry_name.as_ref())
                .file_name()
                .and_then(|name| name.to_str());

            if entry.is_file() && file_name == Some(F1DB_DATABASE_NAME) {
                matching_entries.push((index, entry.size()));
            }
        }

        if matching_entries.len() != 1 {
            return Err(format!(
                "Expected exactly one '{F1DB_DATABASE_NAME}' file in the archive; found {}.",
                matching_entries.len()
            ));
        }

        let (entry_index, expected_size) = matching_entries[0];

        if expected_size == 0 || expected_size > MAX_DATABASE_BYTES {
            return Err(
                "The extracted F1DB database size is outside the permitted range.".to_string(),
            );
        }

        let mut entry = archive
            .by_index(entry_index)
            .map_err(|error| format!("Unable to open F1DB database entry: {error}"))?;

        let mut output = File::options()
            .write(true)
            .create_new(true)
            .open(&extracted_path)
            .map_err(|error| format!("Unable to create staged F1DB database: {error}"))?;

        let copied_bytes = io::copy(&mut entry, &mut output)
            .map_err(|error| format!("Unable to extract F1DB database: {error}"))?;

        if copied_bytes != expected_size {
            return Err(format!(
                "Extracted F1DB database size mismatch. Expected {expected_size}, received {copied_bytes}."
            ));
        }

        output
            .flush()
            .map_err(|error| format!("Unable to flush extracted F1DB database: {error}"))?;

        output
            .sync_all()
            .map_err(|error| format!("Unable to sync extracted F1DB database: {error}"))?;

        Ok(())
    })();

    if let Err(error) = extraction_result {
        let _ = fs::remove_file(&extracted_path);
        return Err(error);
    }

    let validation = validate_snapshot(&extracted_path);

    let record_count = match validation {
        Ok(value) => value,
        Err(error) => {
            let _ = fs::remove_file(&extracted_path);
            return Err(format!("F1DB database validation failed: {error}"));
        }
    };

    let snapshot_sha256 = match sha256_file(&extracted_path) {
        Ok(value) => value,
        Err(error) => {
            let _ = fs::remove_file(&extracted_path);
            return Err(error);
        }
    };

    let file_size_bytes = match fs::metadata(&extracted_path) {
        Ok(metadata) => metadata.len(),
        Err(error) => {
            let _ = fs::remove_file(&extracted_path);
            return Err(format!(
                "Unable to inspect extracted F1DB database: {error}"
            ));
        }
    };

    let release_directory = application_data_directory
        .join("f1-sources")
        .join("f1db")
        .join(F1DB_VERSION);

    fs::create_dir_all(&release_directory)
        .map_err(|error| format!("Unable to create F1DB release directory: {error}"))?;

    let final_path = release_directory.join(F1DB_DATABASE_NAME);

    if final_path.exists() {
        let _ = fs::remove_file(&extracted_path);

        return Err(format!(
            "An unregistered F1DB snapshot already exists at '{}'. It was not overwritten.",
            final_path.display()
        ));
    }

    fs::rename(&extracted_path, &final_path)
        .map_err(|error| format!("Unable to publish validated F1DB snapshot: {error}"))?;

    let _ = fs::remove_dir(&staging_directory);

    Ok(PreparedSnapshot {
        path: final_path,
        snapshot_sha256,
        archive_sha256,
        file_size_bytes,
        record_count,
    })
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

    let f1db_dataset: Option<(String, i64, Option<String>, Option<String>, String)> = connection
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
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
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
        Some((version, count, path, checksum, imported_at)) => (
            Some(version),
            Some(count),
            path,
            checksum,
            Some(imported_at),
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
