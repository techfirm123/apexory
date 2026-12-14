use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Client;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

use super::{
    F1DB_ATTRIBUTION, F1DB_LICENSE_IDENTIFIER, F1DB_LICENSE_NAME, F1DbImportResult, F1LibraryState,
    mark_import_failed, sha256_file,
};

const PROGRESS_EVENT: &str = "f1db-import-progress";

const DATASET_KEY: &str = "historical-sqlite-database";
const ARCHIVE_NAME: &str = "f1db-sqlite.zip";
const SNAPSHOT_NAME: &str = "f1db.sqlite3";
const PROVENANCE_NAME: &str = "provenance.json";

const MAX_ARCHIVE_BYTES: u64 = 128 * 1024 * 1024;
const MAX_DATABASE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_PROVENANCE_BYTES: u64 = 1024 * 1024;

const F1_LIBRARY_SCHEMA_VERSION: i64 = 2;

const REQUIRED_TABLES: [&str; 5] = ["driver", "constructor", "circuit", "season", "race"];

static STAGING_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct F1DbImportProgress {
    version: String,
    stage: String,
    percent: Option<u8>,
    downloaded_bytes: u64,
    total_bytes: u64,
    message: String,
}

#[derive(Debug)]
struct PreparedSnapshot {
    final_directory: PathBuf,
    snapshot_path: PathBuf,
    snapshot_sha256: String,
    archive_sha256: String,
    file_size_bytes: u64,
    record_count: i64,
}

#[derive(Debug)]
struct ExistingSnapshotRecord {
    dataset_id: String,
    storage_path: Option<String>,
    record_count: i64,
    snapshot_sha256: Option<String>,
    archive_sha256: Option<String>,
    file_size_bytes: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TableCount {
    table_name: String,
    record_count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ValidationSummary {
    sqlite_integrity_check: String,
    required_tables: Vec<String>,
    table_counts: Vec<TableCount>,
    total_record_count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProvenanceDocument {
    provenance_schema_version: u32,

    source_id: String,
    source_version: String,

    release_name: String,
    release_published_at: String,
    release_url: String,

    archive_name: String,
    archive_url: String,
    archive_entry_name: String,
    archive_size_bytes: u64,
    archive_sha256: String,

    snapshot_file_name: String,
    snapshot_size_bytes: u64,
    snapshot_sha256: String,

    imported_at: String,

    license_identifier: String,
    license_name: String,
    license_url: String,
    attribution_text: String,

    validation: ValidationSummary,

    importer_name: String,
    importer_version: String,
}

fn emit_progress(
    app: &AppHandle,
    version: &str,
    stage: &str,
    percent: Option<u8>,
    downloaded_bytes: u64,
    total_bytes: u64,
    message: impl Into<String>,
) {
    let progress = F1DbImportProgress {
        version: version.to_string(),
        stage: stage.to_string(),
        percent,
        downloaded_bytes,
        total_bytes,
        message: message.into(),
    };

    // A UI listener is optional. An event-delivery failure must not
    // invalidate an otherwise successful data installation.
    let _ = app.emit(PROGRESS_EVENT, progress);
}

fn validate_release_version(version: &str) -> Result<(), String> {
    if version.len() < 3
        || version.len() > 64
        || !version.starts_with('v')
        || !version[1..].chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '+')
        })
    {
        return Err("The selected F1DB release version is invalid.".into());
    }

    Ok(())
}

fn validate_sha256(value: &str) -> Result<(), String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("The release contains an invalid SHA-256 checksum.".into());
    }

    Ok(())
}

fn validate_release_descriptor(release: &crate::f1db_release::F1DbRelease) -> Result<(), String> {
    validate_release_version(&release.version)?;
    validate_sha256(&release.archive_sha256)?;

    if release.source_id != "f1db" {
        return Err("The selected release is not an F1DB release.".into());
    }

    if release.archive_name != ARCHIVE_NAME {
        return Err("The selected release does not reference the expected SQLite archive.".into());
    }

    if release.archive_size_bytes == 0 || release.archive_size_bytes > MAX_ARCHIVE_BYTES {
        return Err("The F1DB archive size is outside the permitted range.".into());
    }

    let expected_archive_url = format!(
        "https://github.com/f1db/f1db/releases/download/{}/{ARCHIVE_NAME}",
        release.version
    );

    if release.archive_url != expected_archive_url {
        return Err(
            "The F1DB archive URL does not match the expected GitHub release asset.".into(),
        );
    }

    let expected_release_url = format!(
        "https://github.com/f1db/f1db/releases/tag/{}",
        release.version
    );

    if release.release_url != expected_release_url {
        return Err("The F1DB release page URL is invalid.".into());
    }

    Ok(())
}

fn path_exists(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!(
            "Unable to inspect snapshot location '{}': {error}",
            path.display()
        )),
    }
}

fn release_directory(library_data_directory: &Path, version: &str) -> PathBuf {
    library_data_directory
        .join("f1-sources")
        .join("f1db")
        .join(version)
}

fn database_schema_version(connection: &Connection) -> Result<i64, String> {
    connection
        .query_row(
            "
            SELECT COALESCE(MAX(version), 0)
            FROM f1_schema_migrations
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to read the F1 library schema version: {error}"))
}

fn ensure_library_is_ready(connection: &Connection) -> Result<(), String> {
    let schema_version = database_schema_version(connection)?;

    if schema_version != F1_LIBRARY_SCHEMA_VERSION {
        return Err(format!(
            "The F1 library schema is version {schema_version}; version \
             {F1_LIBRARY_SCHEMA_VERSION} is required for installation."
        ));
    }

    let source_count: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM f1_data_sources
            WHERE source_id = 'f1db'
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to verify the F1DB source registry: {error}"))?;

    if source_count != 1 {
        return Err("F1DB is not registered in the local data-source registry.".into());
    }

    Ok(())
}

fn utc_now() -> Result<String, String> {
    let connection = Connection::open_in_memory()
        .map_err(|error| format!("Unable to obtain the current UTC time: {error}"))?;

    connection
        .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| {
            row.get(0)
        })
        .map_err(|error| format!("Unable to obtain the current UTC time: {error}"))
}

fn create_import_run(
    connection: &mut Connection,
    release: &crate::f1db_release::F1DbRelease,
) -> Result<i64, String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Unable to begin the F1DB import record: {error}"))?;

    let source: (String, Option<String>, Option<String>, String) = transaction
        .query_row(
            "
            SELECT
                display_name,
                license_identifier,
                license_name,
                attribution_text
            FROM f1_data_sources
            WHERE source_id = 'f1db'
            ",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .map_err(|error| format!("Unable to read F1DB source metadata: {error}"))?;

    if source.1.as_deref() != Some(F1DB_LICENSE_IDENTIFIER) {
        return Err("The registered F1DB licence identifier does not match CC BY 4.0.".into());
    }

    let previous_dataset_count: i64 = transaction
        .query_row(
            "
            SELECT COUNT(*)
            FROM f1_datasets
            WHERE source_id = 'f1db'
              AND dataset_key = ?1
            ",
            params![DATASET_KEY],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect previous F1DB datasets: {error}"))?;

    let operation = if previous_dataset_count == 0 {
        "initial_import"
    } else {
        "refresh"
    };

    transaction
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
                ?1,
                ?2,
                ?3,
                'running',
                ?4,
                ?5,
                ?6,
                ?7,
                ?8,
                ?9
            )
            ",
            params![
                DATASET_KEY,
                release.version,
                operation,
                release.published_at,
                source.0,
                release.release_url,
                source.1,
                source.2,
                source.3,
            ],
        )
        .map_err(|error| format!("Unable to create the F1DB import run: {error}"))?;

    let import_run_id = transaction.last_insert_rowid();

    transaction
        .commit()
        .map_err(|error| format!("Unable to save the F1DB import run: {error}"))?;

    Ok(import_run_id)
}

fn mark_run_failed(library: &F1LibraryState, import_run_id: i64, message: &str) {
    if let Ok(mut connection_guard) = library.connection.lock()
        && let Some(connection) = connection_guard.as_mut()
    {
        mark_import_failed(connection, import_run_id, message);
    }
}

fn read_existing_snapshot(
    connection: &Connection,
    version: &str,
) -> Result<Option<F1DbImportResult>, String> {
    let existing: Option<ExistingSnapshotRecord> = connection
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
              AND dataset_key = ?1
              AND source_version = ?2
            ",
            params![DATASET_KEY, version],
            |row| {
                Ok(ExistingSnapshotRecord {
                    dataset_id: row.get(0)?,
                    storage_path: row.get(1)?,
                    record_count: row.get(2)?,
                    snapshot_sha256: row.get(3)?,
                    archive_sha256: row.get(4)?,
                    file_size_bytes: row.get(5)?,
                })
            },
        )
        .optional()
        .map_err(|error| format!("Unable to inspect an existing F1DB snapshot: {error}"))?;

    let Some(existing) = existing else {
        return Ok(None);
    };

    let snapshot_path = PathBuf::from(existing.storage_path.ok_or_else(|| {
        "The registered F1DB dataset has no storage path. Manual repair is required.".to_string()
    })?);

    if !snapshot_path.is_file() {
        return Err(format!(
            "The registered F1DB snapshot is missing at '{}'. \
             It was not downloaded or overwritten. Manual repair is required.",
            snapshot_path.display()
        ));
    }

    let expected_snapshot_sha256 = existing.snapshot_sha256.ok_or_else(|| {
        "The registered F1DB snapshot has no SHA-256 checksum. Manual repair is required."
            .to_string()
    })?;

    let expected_archive_sha256 = existing.archive_sha256.ok_or_else(|| {
        "The registered F1DB archive has no SHA-256 checksum. Manual repair is required."
            .to_string()
    })?;

    validate_sha256(&expected_snapshot_sha256)?;
    validate_sha256(&expected_archive_sha256)?;

    let metadata = fs::metadata(&snapshot_path)
        .map_err(|error| format!("Unable to inspect the registered F1DB snapshot: {error}"))?;

    if existing.file_size_bytes < 0 || metadata.len() != existing.file_size_bytes as u64 {
        return Err(
            "The registered F1DB snapshot size has changed. Manual repair is required.".into(),
        );
    }

    let actual_snapshot_sha256 = sha256_file(&snapshot_path)?;

    if actual_snapshot_sha256 != expected_snapshot_sha256 {
        return Err("The registered F1DB snapshot checksum does not match. \
             The file was not overwritten."
            .into());
    }

    let validation = validate_snapshot(&snapshot_path)?;

    if validation.total_record_count != existing.record_count {
        return Err("The registered F1DB snapshot record count has changed. \
             Manual repair is required."
            .into());
    }

    let provenance_path = snapshot_path
        .parent()
        .ok_or_else(|| "The registered F1DB snapshot directory is unavailable.".to_string())?
        .join(PROVENANCE_NAME);

    let provenance_metadata = fs::metadata(&provenance_path)
        .map_err(|error| format!("The F1DB provenance file is missing or unreadable: {error}"))?;

    if provenance_metadata.len() > MAX_PROVENANCE_BYTES {
        return Err("The F1DB provenance file exceeds the permitted size.".into());
    }

    let provenance_bytes = fs::read(&provenance_path)
        .map_err(|error| format!("Unable to read the F1DB provenance file: {error}"))?;

    let provenance: ProvenanceDocument = serde_json::from_slice(&provenance_bytes)
        .map_err(|error| format!("The F1DB provenance file is invalid: {error}"))?;

    if provenance.provenance_schema_version != 1
        || provenance.source_version != version
        || provenance.snapshot_sha256 != expected_snapshot_sha256
        || provenance.archive_sha256 != expected_archive_sha256
        || provenance.snapshot_size_bytes != metadata.len()
        || provenance.validation.total_record_count != existing.record_count
    {
        return Err(
            "The F1DB provenance metadata does not match the registered snapshot. \
             Manual repair is required."
                .into(),
        );
    }

    Ok(Some(F1DbImportResult {
        dataset_id: existing.dataset_id,
        source_version: version.to_string(),
        snapshot_path: snapshot_path.display().to_string(),
        snapshot_sha256: expected_snapshot_sha256,
        archive_sha256: expected_archive_sha256,
        file_size_bytes: metadata.len(),
        record_count: existing.record_count,
        import_run_id: None,
        already_imported: true,
    }))
}

fn validate_snapshot(path: &Path) -> Result<ValidationSummary, String> {
    let mut header_file = File::open(path)
        .map_err(|error| format!("Unable to open the extracted F1DB database: {error}"))?;

    let mut header = [0_u8; 16];

    header_file
        .read_exact(&mut header)
        .map_err(|error| format!("Unable to read the SQLite database header: {error}"))?;

    if &header != b"SQLite format 3\0" {
        return Err("The extracted F1DB file is not a SQLite database.".into());
    }

    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| format!("Unable to open the extracted SQLite database: {error}"))?;

    let integrity_check: String = connection
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|error| format!("SQLite integrity validation failed: {error}"))?;

    if integrity_check != "ok" {
        return Err(format!(
            "SQLite integrity validation returned: {integrity_check}"
        ));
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
        .map_err(|error| format!("Unable to inspect the F1DB schema: {error}"))?;

    let table_names = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|error| format!("Unable to read F1DB table names: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to collect F1DB table names: {error}"))?;

    for required_table in REQUIRED_TABLES {
        if !table_names.iter().any(|name| name == required_table) {
            return Err(format!(
                "The F1DB database is missing required table '{required_table}'."
            ));
        }
    }

    let mut table_counts = Vec::with_capacity(table_names.len());
    let mut total_record_count = 0_i64;

    for table_name in &table_names {
        let escaped_name = table_name.replace('"', "\"\"");
        let query = format!("SELECT COUNT(*) FROM \"{escaped_name}\"");

        let record_count: i64 = connection
            .query_row(&query, [], |row| row.get(0))
            .map_err(|error| format!("Unable to validate F1DB table '{table_name}': {error}"))?;

        total_record_count = total_record_count
            .checked_add(record_count)
            .ok_or_else(|| "The F1DB record count overflowed.".to_string())?;

        table_counts.push(TableCount {
            table_name: table_name.clone(),
            record_count,
        });
    }

    if total_record_count <= 0 {
        return Err("The F1DB database contains no records.".into());
    }

    for required_table in REQUIRED_TABLES {
        let query = format!("SELECT COUNT(*) FROM \"{required_table}\"");

        let record_count: i64 =
            connection
                .query_row(&query, [], |row| row.get(0))
                .map_err(|error| {
                    format!("Unable to inspect required F1DB table '{required_table}': {error}")
                })?;

        if record_count == 0 {
            return Err(format!(
                "The required F1DB table '{required_table}' contains no records."
            ));
        }
    }

    Ok(ValidationSummary {
        sqlite_integrity_check: integrity_check,
        required_tables: REQUIRED_TABLES
            .iter()
            .map(|table| (*table).to_string())
            .collect(),
        table_counts,
        total_record_count,
    })
}

async fn download_archive(
    app: &AppHandle,
    release: &crate::f1db_release::F1DbRelease,
    archive_path: &Path,
) -> Result<String, String> {
    let client = Client::builder()
        .user_agent(format!("Apexory/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|error| format!("Unable to create the F1DB download client: {error}"))?;

    let mut response = client
        .get(&release.archive_url)
        .send()
        .await
        .map_err(|error| format!("Unable to download the F1DB archive: {error}"))?
        .error_for_status()
        .map_err(|error| format!("The F1DB download returned an HTTP error: {error}"))?;

    if let Some(content_length) = response.content_length()
        && content_length != release.archive_size_bytes
    {
        return Err(format!(
            "The F1DB archive size reported by the server ({content_length}) \
             does not match the release metadata ({}).",
            release.archive_size_bytes
        ));
    }

    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(archive_path)
        .map_err(|error| format!("Unable to create the staged F1DB archive: {error}"))?;

    let mut hasher = Sha256::new();
    let mut downloaded_bytes = 0_u64;
    let mut last_reported_percent = None;

    emit_progress(
        app,
        &release.version,
        "downloading",
        Some(0),
        0,
        release.archive_size_bytes,
        "Downloading the F1DB SQLite archive...",
    );

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("Unable to read the F1DB download stream: {error}"))?
    {
        let next_size = downloaded_bytes
            .checked_add(chunk.len() as u64)
            .ok_or_else(|| "The F1DB download size overflowed.".to_string())?;

        if next_size > MAX_ARCHIVE_BYTES || next_size > release.archive_size_bytes {
            return Err("The F1DB download exceeded its advertised archive size.".into());
        }

        output
            .write_all(&chunk)
            .map_err(|error| format!("Unable to write the staged F1DB archive: {error}"))?;

        hasher.update(&chunk);
        downloaded_bytes = next_size;

        let percent =
            ((downloaded_bytes as u128 * 100) / release.archive_size_bytes as u128).min(100) as u8;

        if last_reported_percent != Some(percent) {
            emit_progress(
                app,
                &release.version,
                "downloading",
                Some(percent),
                downloaded_bytes,
                release.archive_size_bytes,
                format!("Downloading F1DB archive: {percent}% complete."),
            );

            last_reported_percent = Some(percent);
        }
    }

    if downloaded_bytes != release.archive_size_bytes {
        return Err(format!(
            "The F1DB archive download is incomplete. Expected {} bytes, received {downloaded_bytes}.",
            release.archive_size_bytes
        ));
    }

    output
        .flush()
        .map_err(|error| format!("Unable to flush the staged F1DB archive: {error}"))?;

    output
        .sync_all()
        .map_err(|error| format!("Unable to sync the staged F1DB archive: {error}"))?;

    let actual_sha256 = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();

    if actual_sha256 != release.archive_sha256.to_ascii_lowercase() {
        return Err(format!(
            "F1DB archive checksum mismatch. Expected {}, received {actual_sha256}.",
            release.archive_sha256
        ));
    }

    Ok(actual_sha256)
}

fn find_sqlite_entry(archive: &mut ZipArchive<File>) -> Result<(usize, String, u64), String> {
    let mut matches: Vec<(usize, String, u64)> = Vec::new();

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Unable to inspect F1DB ZIP entry: {error}"))?;

        if !entry.is_file() || entry.size() < 16 {
            continue;
        }

        let entry_name = entry
            .name()
            .map_err(|error| format!("Unable to read F1DB ZIP entry name: {error}"))?
            .to_string();

        let entry_size = entry.size();

        let mut header = [0_u8; 16];

        if entry.read_exact(&mut header).is_ok() && &header == b"SQLite format 3\0" {
            matches.push((index, entry_name, entry_size));
        }
    }

    if matches.len() != 1 {
        return Err(format!(
            "Expected exactly one SQLite database in the F1DB archive; found {}.",
            matches.len()
        ));
    }

    let (index, name, size) = matches.remove(0);

    if size == 0 || size > MAX_DATABASE_BYTES {
        return Err("The extracted F1DB database size is outside the permitted range.".into());
    }

    Ok((index, name, size))
}

fn extract_sqlite_database(
    archive_path: &Path,
    output_path: &Path,
) -> Result<(String, u64), String> {
    let archive_file = File::open(archive_path)
        .map_err(|error| format!("Unable to open the downloaded F1DB archive: {error}"))?;

    let mut archive = ZipArchive::new(archive_file)
        .map_err(|error| format!("The downloaded F1DB ZIP archive is invalid: {error}"))?;

    let (entry_index, entry_name, expected_size) = find_sqlite_entry(&mut archive)?;

    let mut entry = archive
        .by_index(entry_index)
        .map_err(|error| format!("Unable to open the F1DB SQLite archive entry: {error}"))?;

    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output_path)
        .map_err(|error| format!("Unable to create the staged F1DB database: {error}"))?;

    let mut copied_bytes = 0_u64;
    let mut buffer = [0_u8; 64 * 1024];

    loop {
        let bytes_read = entry
            .read(&mut buffer)
            .map_err(|error| format!("Unable to extract the F1DB SQLite database: {error}"))?;

        if bytes_read == 0 {
            break;
        }

        copied_bytes = copied_bytes
            .checked_add(bytes_read as u64)
            .ok_or_else(|| "The extracted F1DB size overflowed.".to_string())?;

        if copied_bytes > MAX_DATABASE_BYTES || copied_bytes > expected_size {
            return Err("The extracted F1DB database exceeded its declared size.".into());
        }

        output
            .write_all(&buffer[..bytes_read])
            .map_err(|error| format!("Unable to write the extracted F1DB database: {error}"))?;
    }

    if copied_bytes != expected_size {
        return Err(format!(
            "Extracted F1DB database size mismatch. Expected {expected_size} bytes, received {copied_bytes}."
        ));
    }

    output
        .flush()
        .map_err(|error| format!("Unable to flush the extracted F1DB database: {error}"))?;

    output
        .sync_all()
        .map_err(|error| format!("Unable to sync the extracted F1DB database: {error}"))?;

    Ok((entry_name, copied_bytes))
}

fn make_file_read_only(path: &Path) -> Result<(), String> {
    let mut permissions = fs::metadata(path)
        .map_err(|error| format!("Unable to inspect snapshot file permissions: {error}"))?
        .permissions();

    permissions.set_readonly(true);

    fs::set_permissions(path, permissions)
        .map_err(|error| format!("Unable to mark the F1DB snapshot read-only: {error}"))
}

fn unique_staging_directory(staging_root: &Path) -> Result<PathBuf, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock error: {error}"))?
        .as_nanos();

    let sequence = STAGING_SEQUENCE.fetch_add(1, Ordering::Relaxed);

    let directory = staging_root.join(format!(
        "f1db-install-{}-{timestamp}-{sequence}",
        std::process::id()
    ));

    fs::create_dir(&directory)
        .map_err(|error| format!("Unable to create the F1DB staging directory: {error}"))?;

    Ok(directory)
}

async fn prepare_snapshot(
    app: &AppHandle,
    library_data_directory: &Path,
    release: &crate::f1db_release::F1DbRelease,
) -> Result<PreparedSnapshot, String> {
    let sources_directory = library_data_directory.join("f1-sources");
    let staging_root = sources_directory.join(".staging");

    fs::create_dir_all(&staging_root)
        .map_err(|error| format!("Unable to create F1DB staging storage: {error}"))?;

    let staging_directory = unique_staging_directory(&staging_root)?;

    let result =
        prepare_snapshot_in_staging(app, library_data_directory, release, &staging_directory).await;

    if result.is_err() {
        let _ = fs::remove_dir_all(&staging_directory);
    }

    result
}

async fn prepare_snapshot_in_staging(
    app: &AppHandle,
    library_data_directory: &Path,
    release: &crate::f1db_release::F1DbRelease,
    staging_directory: &Path,
) -> Result<PreparedSnapshot, String> {
    let archive_path = staging_directory.join(ARCHIVE_NAME);

    let archive_sha256 = download_archive(app, release, &archive_path).await?;

    emit_progress(
        app,
        &release.version,
        "verifying",
        None,
        release.archive_size_bytes,
        release.archive_size_bytes,
        "The downloaded archive passed its SHA-256 check.",
    );

    let snapshot_staging_directory = staging_directory.join("snapshot");

    fs::create_dir(&snapshot_staging_directory)
        .map_err(|error| format!("Unable to create the snapshot staging directory: {error}"))?;

    emit_progress(
        app,
        &release.version,
        "extracting",
        None,
        release.archive_size_bytes,
        release.archive_size_bytes,
        "Inspecting the ZIP archive and extracting its SQLite database...",
    );

    let staged_snapshot_path = snapshot_staging_directory.join(SNAPSHOT_NAME);

    let (archive_entry_name, extracted_size) =
        extract_sqlite_database(&archive_path, &staged_snapshot_path)?;

    emit_progress(
        app,
        &release.version,
        "validating",
        None,
        release.archive_size_bytes,
        release.archive_size_bytes,
        "Checking SQLite integrity, required tables and record counts...",
    );

    let validation = validate_snapshot(&staged_snapshot_path)?;

    let snapshot_sha256 = sha256_file(&staged_snapshot_path)?;

    let actual_size = fs::metadata(&staged_snapshot_path)
        .map_err(|error| format!("Unable to inspect the extracted F1DB database: {error}"))?
        .len();

    if actual_size != extracted_size {
        return Err("The extracted F1DB database size changed during validation.".into());
    }

    make_file_read_only(&staged_snapshot_path)?;

    let imported_at = utc_now()?;

    let provenance = ProvenanceDocument {
        provenance_schema_version: 1,

        source_id: "f1db".into(),
        source_version: release.version.clone(),

        release_name: release.release_name.clone(),
        release_published_at: release.published_at.clone(),
        release_url: release.release_url.clone(),

        archive_name: release.archive_name.clone(),
        archive_url: release.archive_url.clone(),
        archive_entry_name,
        archive_size_bytes: release.archive_size_bytes,
        archive_sha256: archive_sha256.clone(),

        snapshot_file_name: SNAPSHOT_NAME.into(),
        snapshot_size_bytes: actual_size,
        snapshot_sha256: snapshot_sha256.clone(),

        imported_at,

        license_identifier: F1DB_LICENSE_IDENTIFIER.into(),
        license_name: F1DB_LICENSE_NAME.into(),
        license_url: "https://creativecommons.org/licenses/by/4.0/".into(),
        attribution_text: F1DB_ATTRIBUTION.into(),

        validation: validation.clone(),

        importer_name: "Apexory".into(),
        importer_version: env!("CARGO_PKG_VERSION").into(),
    };

    let provenance_bytes = serde_json::to_vec_pretty(&provenance)
        .map_err(|error| format!("Unable to serialize F1DB provenance: {error}"))?;

    if provenance_bytes.len() as u64 > MAX_PROVENANCE_BYTES {
        return Err("The generated F1DB provenance exceeds the permitted size.".into());
    }

    let staged_provenance_path = snapshot_staging_directory.join(PROVENANCE_NAME);

    let mut provenance_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staged_provenance_path)
        .map_err(|error| format!("Unable to create the F1DB provenance file: {error}"))?;

    provenance_file
        .write_all(&provenance_bytes)
        .map_err(|error| format!("Unable to write the F1DB provenance file: {error}"))?;

    provenance_file
        .sync_all()
        .map_err(|error| format!("Unable to sync the F1DB provenance file: {error}"))?;

    let final_directory = release_directory(library_data_directory, &release.version);

    let final_parent = final_directory
        .parent()
        .ok_or_else(|| "The F1DB release storage directory is invalid.".to_string())?;

    fs::create_dir_all(final_parent)
        .map_err(|error| format!("Unable to create F1DB release storage: {error}"))?;

    if path_exists(&final_directory)? {
        return Err(format!(
            "A snapshot directory already exists for {} at '{}'. \
             It was not overwritten. Manual recovery is required.",
            release.version,
            final_directory.display()
        ));
    }

    // Reserving the destination with create_dir prevents replacing an
    // existing version directory. The snapshot is not registered in the
    // library until both files have been moved successfully.
    fs::create_dir(&final_directory).map_err(|error| {
        format!(
            "Unable to reserve the snapshot directory '{}': {error}",
            final_directory.display()
        )
    })?;

    let final_snapshot_path = final_directory.join(SNAPSHOT_NAME);

    let final_provenance_path = final_directory.join(PROVENANCE_NAME);

    let publish_result = (|| -> Result<(), String> {
        fs::rename(&staged_snapshot_path, &final_snapshot_path)
            .map_err(|error| format!("Unable to publish the F1DB database file: {error}"))?;

        fs::rename(&staged_provenance_path, &final_provenance_path)
            .map_err(|error| format!("Unable to publish the F1DB provenance file: {error}"))?;

        Ok(())
    })();

    if let Err(error) = publish_result {
        let _ = fs::remove_dir_all(&final_directory);
        return Err(error);
    }

    let _ = fs::remove_dir_all(staging_directory);

    emit_progress(
        app,
        &release.version,
        "publishing",
        None,
        release.archive_size_bytes,
        release.archive_size_bytes,
        "The validated, read-only snapshot has been published.",
    );

    Ok(PreparedSnapshot {
        final_directory,
        snapshot_path: final_snapshot_path,
        snapshot_sha256,
        archive_sha256,
        file_size_bytes: actual_size,
        record_count: validation.total_record_count,
    })
}

fn register_import_success(
    connection: &mut Connection,
    import_run_id: i64,
    release: &crate::f1db_release::F1DbRelease,
    snapshot: &PreparedSnapshot,
) -> Result<F1DbImportResult, String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Unable to begin F1DB dataset registration: {error}"))?;

    let source: (String, Option<String>, Option<String>, String) = transaction
        .query_row(
            "
            SELECT
                display_name,
                license_identifier,
                license_name,
                attribution_text
            FROM f1_data_sources
            WHERE source_id = 'f1db'
            ",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .map_err(|error| format!("Unable to read F1DB source metadata: {error}"))?;

    if source.1.as_deref() != Some(F1DB_LICENSE_IDENTIFIER) {
        return Err("The registered F1DB licence identifier changed during installation.".into());
    }

    let file_size_bytes = i64::try_from(snapshot.file_size_bytes)
        .map_err(|_| "The F1DB snapshot size exceeds the supported range.".to_string())?;

    let dataset_id = format!("f1db-{}", release.version);

    // Insert-only: an existing version must never be silently overwritten.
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
                ?2,
                ?3,
                ?4,
                strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                ?5,
                ?6,
                ?7,
                ?8,
                ?9,
                ?10,
                ?11,
                ?12,
                ?13,
                ?14
            )
            ",
            params![
                dataset_id,
                DATASET_KEY,
                release.version,
                release.published_at,
                snapshot.record_count,
                snapshot.snapshot_sha256,
                source.0,
                release.release_url,
                source.1,
                source.2,
                source.3,
                snapshot.archive_sha256,
                snapshot.snapshot_path.display().to_string(),
                file_size_bytes,
            ],
        )
        .map_err(|error| format!("Unable to register the F1DB dataset: {error}"))?;

    let updated = transaction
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
        .map_err(|error| format!("Unable to complete the F1DB import run: {error}"))?;

    if updated != 1 {
        return Err(
            "The F1DB dataset was not registered because its import run was no longer active."
                .into(),
        );
    }

    transaction
        .commit()
        .map_err(|error| format!("Unable to commit F1DB dataset registration: {error}"))?;

    Ok(F1DbImportResult {
        dataset_id,
        source_version: release.version.clone(),
        snapshot_path: snapshot.snapshot_path.display().to_string(),
        snapshot_sha256: snapshot.snapshot_sha256.clone(),
        archive_sha256: snapshot.archive_sha256.clone(),
        file_size_bytes: snapshot.file_size_bytes,
        record_count: snapshot.record_count,
        import_run_id: Some(import_run_id),
        already_imported: false,
    })
}

async fn install_latest_inner(
    app: &AppHandle,
    library: &F1LibraryState,
    expected_version: Option<String>,
) -> Result<F1DbImportResult, String> {
    let release = crate::f1db_release::get_latest_f1db_release().await?;

    validate_release_descriptor(&release)?;

    if let Some(expected_version) = expected_version
        && expected_version != release.version
    {
        return Err(format!(
            "The latest F1DB release changed from {expected_version} to {}. \
             Check for the latest release again before installing.",
            release.version
        ));
    }

    let library_data_directory = library
        .path
        .parent()
        .ok_or_else(|| "The F1 library storage directory is unavailable.".to_string())?
        .to_path_buf();

    {
        let connection_guard = library
            .connection
            .lock()
            .map_err(|error| format!("Unable to acquire the F1 library connection: {error}"))?;

        let connection = connection_guard.as_ref().ok_or_else(|| {
            library
                .initialization_error
                .clone()
                .unwrap_or_else(|| "The F1 library database is unavailable.".into())
        })?;

        ensure_library_is_ready(connection)?;

        if let Some(existing) = read_existing_snapshot(connection, &release.version)? {
            emit_progress(
                app,
                &release.version,
                "completed",
                Some(100),
                release.archive_size_bytes,
                release.archive_size_bytes,
                format!(
                    "F1DB {} is already installed and has passed local validation.",
                    release.version
                ),
            );

            return Ok(existing);
        }
    }

    let final_directory = release_directory(&library_data_directory, &release.version);

    if path_exists(&final_directory)? {
        return Err(format!(
            "An unregistered snapshot directory already exists for {} at '{}'. \
             It was not overwritten. Manual recovery is required.",
            release.version,
            final_directory.display()
        ));
    }

    let import_run_id = {
        let mut connection_guard = library
            .connection
            .lock()
            .map_err(|error| format!("Unable to acquire the F1 library connection: {error}"))?;

        let connection = connection_guard.as_mut().ok_or_else(|| {
            library
                .initialization_error
                .clone()
                .unwrap_or_else(|| "The F1 library database is unavailable.".into())
        })?;

        create_import_run(connection, &release)?
    };

    emit_progress(
        app,
        &release.version,
        "downloading",
        Some(0),
        0,
        release.archive_size_bytes,
        "Preparing the F1DB archive download...",
    );

    let snapshot = match prepare_snapshot(app, &library_data_directory, &release).await {
        Ok(snapshot) => snapshot,
        Err(error) => {
            mark_run_failed(library, import_run_id, &error);
            return Err(error);
        }
    };

    emit_progress(
        app,
        &release.version,
        "registering",
        None,
        release.archive_size_bytes,
        release.archive_size_bytes,
        "Registering the validated snapshot in the local F1 library...",
    );

    let registration_result = {
        let mut connection_guard = library
            .connection
            .lock()
            .map_err(|error| format!("Unable to acquire the F1 library connection: {error}"))?;

        let connection = connection_guard.as_mut().ok_or_else(|| {
            library
                .initialization_error
                .clone()
                .unwrap_or_else(|| "The F1 library database is unavailable.".into())
        })?;

        register_import_success(connection, import_run_id, &release, &snapshot)
    };

    match registration_result {
        Ok(result) => {
            emit_progress(
                app,
                &release.version,
                "completed",
                Some(100),
                release.archive_size_bytes,
                release.archive_size_bytes,
                format!(
                    "F1DB {} installed successfully. Validated {} records.",
                    release.version, result.record_count
                ),
            );

            Ok(result)
        }
        Err(error) => {
            // Registration failed. Remove this attempt's just-published
            // directory so a later explicit retry can proceed safely.
            let cleanup_result = fs::remove_dir_all(&snapshot.final_directory);

            let final_error = match cleanup_result {
                Ok(()) => error,
                Err(cleanup_error) => format!(
                    "{error} The snapshot directory could not be removed \
                     and was retained at '{}': {cleanup_error}",
                    snapshot.final_directory.display()
                ),
            };

            mark_run_failed(library, import_run_id, &final_error);

            Err(final_error)
        }
    }
}

pub(super) async fn install_latest(
    app: &AppHandle,
    library: &F1LibraryState,
    expected_version: Option<String>,
) -> Result<F1DbImportResult, String> {
    let version_hint = expected_version.as_deref().unwrap_or("latest").to_string();

    emit_progress(
        app,
        &version_hint,
        "checking",
        None,
        0,
        0,
        "Rechecking the latest stable F1DB release...",
    );

    let result = install_latest_inner(app, library, expected_version).await;

    if let Err(error) = &result {
        emit_progress(app, &version_hint, "failed", None, 0, 0, error.clone());
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_release() -> crate::f1db_release::F1DbRelease {
        crate::f1db_release::F1DbRelease {
            source_id: "f1db".into(),
            version: "v2026.23.0".into(),
            release_name: "F1DB v2026.23.0".into(),
            published_at: "2026-12-06T21:45:59Z".into(),
            release_url: "https://github.com/f1db/f1db/releases/tag/v2026.23.0".into(),
            archive_name: ARCHIVE_NAME.into(),
            archive_url:
                "https://github.com/f1db/f1db/releases/download/v2026.23.0/f1db-sqlite.zip".into(),
            archive_size_bytes: 15_759_428,
            archive_sha256: "07ab1ff7725546e0dccb656f374ba4503ec27d66ed4d257d377866a240d993bc"
                .into(),
        }
    }

    #[test]
    fn accepts_expected_release_descriptor() {
        assert!(validate_release_descriptor(&test_release()).is_ok());
    }

    #[test]
    fn rejects_unsafe_release_version() {
        assert!(validate_release_version("../unexpected").is_err());
        assert!(validate_release_version("v").is_err());
        assert!(validate_release_version("v2026.23.0").is_ok());
    }

    #[test]
    fn rejects_untrusted_archive_url() {
        let mut release = test_release();
        release.archive_url = "https://example.com/f1db-sqlite.zip".into();

        assert!(validate_release_descriptor(&release).is_err());
    }

    #[test]
    fn rejects_wrong_archive_name() {
        let mut release = test_release();
        release.archive_name = "f1db-sql-sqlite.zip".into();

        assert!(validate_release_descriptor(&release).is_err());
    }

    #[test]
    fn rejects_invalid_archive_checksum() {
        let mut release = test_release();
        release.archive_sha256 = "not-a-sha256".into();

        assert!(validate_release_descriptor(&release).is_err());
    }

    #[test]
    fn rejects_archive_size_over_limit() {
        let mut release = test_release();
        release.archive_size_bytes = MAX_ARCHIVE_BYTES + 1;

        assert!(validate_release_descriptor(&release).is_err());
    }

    #[test]
    fn validates_sqlite_fixture_and_counts_tables() {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System clock should be available")
            .as_nanos();

        let path = std::env::temp_dir().join(format!(
            "apexory-f1db-validation-{}-{timestamp}.sqlite3",
            std::process::id()
        ));

        let connection = Connection::open(&path).expect("SQLite fixture should open");

        for table in REQUIRED_TABLES {
            let sql = format!(
                "CREATE TABLE \"{table}\" (id INTEGER PRIMARY KEY); \
                 INSERT INTO \"{table}\" (id) VALUES (1);"
            );

            connection
                .execute_batch(&sql)
                .expect("Required test table should be created");
        }

        drop(connection);

        let validation = validate_snapshot(&path).expect("SQLite fixture should validate");

        assert_eq!(validation.sqlite_integrity_check, "ok");
        assert_eq!(validation.required_tables.len(), 5);
        assert_eq!(validation.table_counts.len(), 5);
        assert_eq!(validation.total_record_count, 5);

        let _ = fs::remove_file(path);
    }
}
