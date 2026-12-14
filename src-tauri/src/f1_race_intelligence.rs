use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::Serialize;
use tauri::{AppHandle, Manager};

const SNAPSHOT_FILE_NAME: &str = "f1db.sqlite3";
const LIBRARY_DATABASE_NAME: &str = "f1-library.sqlite3";
const DATASET_KEY: &str = "historical-sqlite-database";

const REQUIRED_TABLES: [&str; 4] = ["race", "race_data", "driver", "constructor"];

// ============================================================
// DATA CONTRACTS
// ============================================================

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceIntelligence {
    pub source_version: String,
    pub race_id: i64,
    pub coverage: RaceIntelligenceCoverage,
    pub pit_stops: Vec<PitStopEvent>,
    pub fastest_laps: Vec<FastestLapRecord>,
    pub race_movement: Vec<RaceMovementRecord>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceIntelligenceCoverage {
    pub pit_stop_events: i64,
    pub drivers_with_pit_stops: i64,
    pub fastest_lap_records: i64,
    pub race_movement_records: i64,
    pub has_pit_stop_data: bool,
    pub has_fastest_lap_data: bool,
    pub has_race_movement_data: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PitStopEvent {
    pub position_display_order: i64,
    pub stop_number: Option<i64>,
    pub lap: Option<i64>,
    pub time: Option<String>,
    pub time_millis: Option<i64>,

    pub driver_number: String,
    pub driver_id: String,
    pub driver_name: String,
    pub abbreviation: String,

    pub constructor_id: String,
    pub constructor_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FastestLapRecord {
    pub position_display_order: i64,
    pub position_number: Option<i64>,
    pub position_text: String,

    pub driver_number: String,
    pub driver_id: String,
    pub driver_name: String,
    pub abbreviation: String,

    pub constructor_id: String,
    pub constructor_name: String,

    pub lap: Option<i64>,
    pub time: Option<String>,
    pub time_millis: Option<i64>,
    pub gap: Option<String>,
    pub gap_millis: Option<i64>,
    pub interval: Option<String>,
    pub interval_millis: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceMovementRecord {
    pub position_display_order: i64,

    pub finish_position_number: Option<i64>,
    pub finish_position_text: String,

    pub grid_position_number: Option<i64>,
    pub grid_position_text: Option<String>,

    // The recorded F1DB value. We do not reconstruct lap-by-lap positions.
    pub positions_gained: Option<i64>,

    // The count recorded on the final race classification.
    pub reported_pit_stops: Option<i64>,

    // Count of individual PIT_STOP records available in this snapshot.
    pub recorded_pit_stop_count: i64,

    pub driver_number: String,
    pub driver_id: String,
    pub driver_name: String,
    pub abbreviation: String,

    pub constructor_id: String,
    pub constructor_name: String,
}

// ============================================================
// READ-ONLY SNAPSHOT ACCESS
//
// This follows the same registry and path-validation rules used
// by the existing Race Explorer. The source database is never
// opened in read/write mode.
// ============================================================

fn open_snapshot_connection(app: &AppHandle) -> Result<(Connection, String), String> {
    let app_data_directory = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Unable to locate Apexory application storage: {error}"))?;

    let library_database_path = app_data_directory.join(LIBRARY_DATABASE_NAME);

    let metadata_connection = Connection::open_with_flags(
        &library_database_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| format!("Unable to open the F1 library registry: {error}"))?;

    metadata_connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(|error| format!("Unable to configure the F1 library read timeout: {error}"))?;

    let registered_snapshot: Option<(String, Option<String>)> = metadata_connection
        .query_row(
            "
            SELECT source_version, storage_path
            FROM f1_datasets
            WHERE source_id = 'f1db'
              AND dataset_key = ?1
            ORDER BY imported_at DESC
            LIMIT 1
            ",
            params![DATASET_KEY],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|error| format!("Unable to locate the installed F1DB snapshot: {error}"))?;

    let (source_version, registered_path) = registered_snapshot.ok_or_else(|| {
        "F1DB is not installed. Install a release from Application Settings first.".to_string()
    })?;

    let registered_path = registered_path
        .ok_or_else(|| "The registered F1DB dataset has no storage path.".to_string())?;

    let expected_root = app_data_directory.join("f1-sources").join("f1db");

    let canonical_root = fs::canonicalize(&expected_root)
        .map_err(|error| format!("Unable to resolve F1DB snapshot storage: {error}"))?;

    let canonical_snapshot = fs::canonicalize(PathBuf::from(registered_path))
        .map_err(|error| format!("Unable to resolve the installed F1DB snapshot: {error}"))?;

    if !canonical_snapshot.is_file() {
        return Err("The registered F1DB snapshot is not a regular file.".into());
    }

    if !canonical_snapshot.starts_with(&canonical_root) {
        return Err(
            "The registered F1DB snapshot is outside the permitted storage directory.".into(),
        );
    }

    if canonical_snapshot
        .file_name()
        .and_then(|name| name.to_str())
        != Some(SNAPSHOT_FILE_NAME)
    {
        return Err("The registered F1DB snapshot filename is invalid.".into());
    }

    let connection = Connection::open_with_flags(
        &canonical_snapshot,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| format!("Unable to open F1DB in read-only mode: {error}"))?;

    connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(|error| format!("Unable to configure the F1DB read timeout: {error}"))?;

    connection
        .execute_batch(
            "
            PRAGMA query_only = ON;
            PRAGMA trusted_schema = OFF;
            ",
        )
        .map_err(|error| format!("Unable to enforce read-only F1DB access: {error}"))?;

    let required_table_count: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM sqlite_master
            WHERE type = 'table'
              AND name IN ('race', 'race_data', 'driver', 'constructor')
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the installed F1DB schema: {error}"))?;

    if required_table_count != REQUIRED_TABLES.len() as i64 {
        return Err(
            "The installed F1DB snapshot is missing tables required by Race Intelligence.".into(),
        );
    }

    Ok((connection, source_version))
}

// ============================================================
// PIT-STOP EVENTS
// ============================================================

fn query_pit_stops(connection: &Connection, race_id: i64) -> Result<Vec<PitStopEvent>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                rd.position_display_order,
                rd.pit_stop_stop,
                rd.pit_stop_lap,
                rd.pit_stop_time,
                rd.pit_stop_time_millis,

                rd.driver_number,
                rd.driver_id,
                d.full_name,
                d.abbreviation,

                rd.constructor_id,
                con.full_name

            FROM race_data rd

            INNER JOIN driver d
                ON d.id = rd.driver_id

            INNER JOIN constructor con
                ON con.id = rd.constructor_id

            WHERE rd.race_id = ?1
              AND rd.type = 'PIT_STOP'

            ORDER BY
                CASE WHEN rd.pit_stop_lap IS NULL THEN 1 ELSE 0 END,
                rd.pit_stop_lap ASC,
                rd.driver_id ASC,
                rd.pit_stop_stop ASC,
                rd.position_display_order ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare the pit-stop query: {error}"))?;

    let rows = statement
        .query_map(params![race_id], |row| {
            Ok(PitStopEvent {
                position_display_order: row.get(0)?,
                stop_number: row.get(1)?,
                lap: row.get(2)?,
                time: row.get(3)?,
                time_millis: row.get(4)?,

                driver_number: row.get(5)?,
                driver_id: row.get(6)?,
                driver_name: row.get(7)?,
                abbreviation: row.get(8)?,

                constructor_id: row.get(9)?,
                constructor_name: row.get(10)?,
            })
        })
        .map_err(|error| format!("Unable to query pit stops: {error}"))?;

    let mut pit_stops = Vec::new();

    for row in rows {
        pit_stops.push(row.map_err(|error| format!("Unable to read a pit-stop record: {error}"))?);
    }

    Ok(pit_stops)
}

// ============================================================
// FASTEST-LAP RECORDS
// ============================================================

fn query_fastest_laps(
    connection: &Connection,
    race_id: i64,
) -> Result<Vec<FastestLapRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                rd.position_display_order,
                rd.position_number,
                rd.position_text,

                rd.driver_number,
                rd.driver_id,
                d.full_name,
                d.abbreviation,

                rd.constructor_id,
                con.full_name,

                rd.fastest_lap_lap,
                rd.fastest_lap_time,
                rd.fastest_lap_time_millis,
                rd.fastest_lap_gap,
                rd.fastest_lap_gap_millis,
                rd.fastest_lap_interval,
                rd.fastest_lap_interval_millis

            FROM race_data rd

            INNER JOIN driver d
                ON d.id = rd.driver_id

            INNER JOIN constructor con
                ON con.id = rd.constructor_id

            WHERE rd.race_id = ?1
              AND rd.type = 'FASTEST_LAP'

            ORDER BY
                CASE WHEN rd.fastest_lap_time_millis IS NULL THEN 1 ELSE 0 END,
                rd.fastest_lap_time_millis ASC,
                rd.position_display_order ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare the fastest-lap query: {error}"))?;

    let rows = statement
        .query_map(params![race_id], |row| {
            Ok(FastestLapRecord {
                position_display_order: row.get(0)?,
                position_number: row.get(1)?,
                position_text: row.get(2)?,

                driver_number: row.get(3)?,
                driver_id: row.get(4)?,
                driver_name: row.get(5)?,
                abbreviation: row.get(6)?,

                constructor_id: row.get(7)?,
                constructor_name: row.get(8)?,

                lap: row.get(9)?,
                time: row.get(10)?,
                time_millis: row.get(11)?,
                gap: row.get(12)?,
                gap_millis: row.get(13)?,
                interval: row.get(14)?,
                interval_millis: row.get(15)?,
            })
        })
        .map_err(|error| format!("Unable to query fastest laps: {error}"))?;

    let mut fastest_laps = Vec::new();

    for row in rows {
        fastest_laps
            .push(row.map_err(|error| format!("Unable to read a fastest-lap record: {error}"))?);
    }

    Ok(fastest_laps)
}

// ============================================================
// GRID-TO-FINISH MOVEMENT
// ============================================================

fn query_race_movement(
    connection: &Connection,
    race_id: i64,
) -> Result<Vec<RaceMovementRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                rd.position_display_order,

                rd.position_number,
                rd.position_text,

                rd.race_grid_position_number,
                rd.race_grid_position_text,

                rd.race_positions_gained,
                rd.race_pit_stops,

                (
                    SELECT COUNT(*)
                    FROM race_data pit
                    WHERE pit.race_id = rd.race_id
                      AND pit.type = 'PIT_STOP'
                      AND pit.driver_id = rd.driver_id
                ),

                rd.driver_number,
                rd.driver_id,
                d.full_name,
                d.abbreviation,

                rd.constructor_id,
                con.full_name

            FROM race_data rd

            INNER JOIN driver d
                ON d.id = rd.driver_id

            INNER JOIN constructor con
                ON con.id = rd.constructor_id

            WHERE rd.race_id = ?1
              AND rd.type = 'RACE_RESULT'

            ORDER BY rd.position_display_order ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare the race movement query: {error}"))?;

    let rows = statement
        .query_map(params![race_id], |row| {
            Ok(RaceMovementRecord {
                position_display_order: row.get(0)?,

                finish_position_number: row.get(1)?,
                finish_position_text: row.get(2)?,

                grid_position_number: row.get(3)?,
                grid_position_text: row.get(4)?,

                positions_gained: row.get(5)?,
                reported_pit_stops: row.get(6)?,
                recorded_pit_stop_count: row.get(7)?,

                driver_number: row.get(8)?,
                driver_id: row.get(9)?,
                driver_name: row.get(10)?,
                abbreviation: row.get(11)?,

                constructor_id: row.get(12)?,
                constructor_name: row.get(13)?,
            })
        })
        .map_err(|error| format!("Unable to query race movement: {error}"))?;

    let mut race_movement = Vec::new();

    for row in rows {
        race_movement
            .push(row.map_err(|error| format!("Unable to read a race movement record: {error}"))?);
    }

    Ok(race_movement)
}

// ============================================================
// RACE INTELLIGENCE AGGREGATE
// ============================================================

fn query_race_intelligence(
    connection: &Connection,
    source_version: &str,
    race_id: i64,
) -> Result<RaceIntelligence, String> {
    if race_id <= 0 {
        return Err("The requested race identifier is invalid.".into());
    }

    let race_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM race WHERE id = ?1)",
            params![race_id],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to verify the requested race: {error}"))?;

    if !race_exists {
        return Err(format!(
            "Race {race_id} was not found in the F1DB snapshot."
        ));
    }

    let pit_stops = query_pit_stops(connection, race_id)?;
    let fastest_laps = query_fastest_laps(connection, race_id)?;
    let race_movement = query_race_movement(connection, race_id)?;

    let drivers_with_pit_stops: HashSet<&str> = pit_stops
        .iter()
        .map(|event| event.driver_id.as_str())
        .collect();

    let coverage = RaceIntelligenceCoverage {
        pit_stop_events: pit_stops.len() as i64,
        drivers_with_pit_stops: drivers_with_pit_stops.len() as i64,
        fastest_lap_records: fastest_laps.len() as i64,
        race_movement_records: race_movement.len() as i64,
        has_pit_stop_data: !pit_stops.is_empty(),
        has_fastest_lap_data: !fastest_laps.is_empty(),
        has_race_movement_data: !race_movement.is_empty(),
    };

    Ok(RaceIntelligence {
        source_version: source_version.to_string(),
        race_id,
        coverage,
        pit_stops,
        fastest_laps,
        race_movement,
    })
}

// ============================================================
// TAURI COMMAND
// ============================================================

#[tauri::command]
pub fn get_f1_race_intelligence(app: AppHandle, race_id: i64) -> Result<RaceIntelligence, String> {
    let (connection, source_version) = open_snapshot_connection(&app)?;

    query_race_intelligence(&connection, &source_version, race_id)
}

// ============================================================
// UNIT TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_fixture() -> Connection {
        let connection =
            Connection::open_in_memory().expect("In-memory SQLite database should open");

        connection
            .execute_batch(
                "
                CREATE TABLE race (
                    id INTEGER PRIMARY KEY
                );

                CREATE TABLE driver (
                    id TEXT PRIMARY KEY,
                    full_name TEXT NOT NULL,
                    abbreviation TEXT NOT NULL
                );

                CREATE TABLE constructor (
                    id TEXT PRIMARY KEY,
                    full_name TEXT NOT NULL
                );

                CREATE TABLE race_data (
                    race_id INTEGER NOT NULL,
                    type TEXT NOT NULL,
                    position_display_order INTEGER NOT NULL,
                    position_number INTEGER,
                    position_text TEXT NOT NULL,
                    driver_number TEXT NOT NULL,
                    driver_id TEXT NOT NULL,
                    constructor_id TEXT NOT NULL,

                    race_grid_position_number INTEGER,
                    race_grid_position_text TEXT,
                    race_positions_gained INTEGER,
                    race_pit_stops INTEGER,

                    pit_stop_stop INTEGER,
                    pit_stop_lap INTEGER,
                    pit_stop_time TEXT,
                    pit_stop_time_millis INTEGER,

                    fastest_lap_lap INTEGER,
                    fastest_lap_time TEXT,
                    fastest_lap_time_millis INTEGER,
                    fastest_lap_gap TEXT,
                    fastest_lap_gap_millis INTEGER,
                    fastest_lap_interval TEXT,
                    fastest_lap_interval_millis INTEGER
                );

                INSERT INTO race (id)
                VALUES (101);

                INSERT INTO driver (id, full_name, abbreviation)
                VALUES
                    ('driver-a', 'Driver Alpha', 'ALP'),
                    ('driver-b', 'Driver Bravo', 'BRV');

                INSERT INTO constructor (id, full_name)
                VALUES ('team-a', 'Team Alpha');
                ",
            )
            .expect("Fixture schema should be created");

        connection
    }

    fn seed_fixture_results(connection: &Connection) {
        connection
            .execute_batch(
                "
                INSERT INTO race_data (
                    race_id, type, position_display_order,
                    position_number, position_text,
                    driver_number, driver_id, constructor_id,
                    race_grid_position_number, race_grid_position_text,
                    race_positions_gained, race_pit_stops
                )
                VALUES
                    (
                        101, 'RACE_RESULT', 1,
                        1, '1', '10', 'driver-a', 'team-a',
                        3, '3', 2, 2
                    ),
                    (
                        101, 'RACE_RESULT', 2,
                        2, '2', '20', 'driver-b', 'team-a',
                        1, '1', -1, 1
                    );

                INSERT INTO race_data (
                    race_id, type, position_display_order,
                    position_number, position_text,
                    driver_number, driver_id, constructor_id,
                    pit_stop_stop, pit_stop_lap,
                    pit_stop_time, pit_stop_time_millis
                )
                VALUES
                    (
                        101, 'PIT_STOP', 1,
                        1, '1', '10', 'driver-a', 'team-a',
                        1, 14, '2.4', 2400
                    ),
                    (
                        101, 'PIT_STOP', 2,
                        1, '1', '20', 'driver-b', 'team-a',
                        1, 21, '2.5', 2500
                    ),
                    (
                        101, 'PIT_STOP', 3,
                        2, '2', '10', 'driver-a', 'team-a',
                        2, 38, '2.7', 2700
                    );

                INSERT INTO race_data (
                    race_id, type, position_display_order,
                    position_number, position_text,
                    driver_number, driver_id, constructor_id,
                    fastest_lap_lap, fastest_lap_time,
                    fastest_lap_time_millis, fastest_lap_gap,
                    fastest_lap_gap_millis, fastest_lap_interval,
                    fastest_lap_interval_millis
                )
                VALUES
                    (
                        101, 'FASTEST_LAP', 1,
                        2, '2', '10', 'driver-a', 'team-a',
                        47, '1:23.456', 83456, '+0.457', 457, '+0.457', 457
                    ),
                    (
                        101, 'FASTEST_LAP', 2,
                        1, '1', '20', 'driver-b', 'team-a',
                        43, '1:22.999', 82999, NULL, NULL, '+0.457', 457
                    );
                ",
            )
            .expect("Fixture result data should be inserted");
    }

    #[test]
    fn pit_stops_are_ordered_by_race_lap() {
        let connection = create_fixture();
        seed_fixture_results(&connection);

        let pit_stops = query_pit_stops(&connection, 101).expect("Pit stops should be queried");

        assert_eq!(pit_stops.len(), 3);
        assert_eq!(pit_stops[0].lap, Some(14));
        assert_eq!(pit_stops[1].lap, Some(21));
        assert_eq!(pit_stops[2].lap, Some(38));
    }

    #[test]
    fn fastest_laps_are_ordered_by_recorded_milliseconds() {
        let connection = create_fixture();
        seed_fixture_results(&connection);

        let fastest_laps =
            query_fastest_laps(&connection, 101).expect("Fastest laps should be queried");

        assert_eq!(fastest_laps.len(), 2);
        assert_eq!(fastest_laps[0].driver_id, "driver-b");
        assert_eq!(fastest_laps[0].time_millis, Some(82999));
        assert_eq!(fastest_laps[1].driver_id, "driver-a");
    }

    #[test]
    fn race_movement_uses_recorded_grid_and_positions_gained() {
        let connection = create_fixture();
        seed_fixture_results(&connection);

        let movement =
            query_race_movement(&connection, 101).expect("Race movement should be queried");

        assert_eq!(movement.len(), 2);

        assert_eq!(movement[0].driver_id, "driver-a");
        assert_eq!(movement[0].grid_position_number, Some(3));
        assert_eq!(movement[0].finish_position_number, Some(1));
        assert_eq!(movement[0].positions_gained, Some(2));
        assert_eq!(movement[0].recorded_pit_stop_count, 2);

        assert_eq!(movement[1].driver_id, "driver-b");
        assert_eq!(movement[1].positions_gained, Some(-1));
        assert_eq!(movement[1].recorded_pit_stop_count, 1);
    }

    #[test]
    fn intelligence_reports_empty_coverage_when_events_are_unavailable() {
        let connection = create_fixture();

        let intelligence = query_race_intelligence(&connection, "test", 101)
            .expect("An existing race with no event records should load");

        assert!(intelligence.pit_stops.is_empty());
        assert!(intelligence.fastest_laps.is_empty());
        assert!(intelligence.race_movement.is_empty());

        assert!(!intelligence.coverage.has_pit_stop_data);
        assert!(!intelligence.coverage.has_fastest_lap_data);
        assert!(!intelligence.coverage.has_race_movement_data);
    }

    #[test]
    fn intelligence_returns_all_three_race_datasets() {
        let connection = create_fixture();
        seed_fixture_results(&connection);

        let intelligence = query_race_intelligence(&connection, "test", 101)
            .expect("Race intelligence should load");

        assert_eq!(intelligence.source_version, "test");
        assert_eq!(intelligence.race_id, 101);

        assert_eq!(intelligence.coverage.pit_stop_events, 3);
        assert_eq!(intelligence.coverage.drivers_with_pit_stops, 2);
        assert_eq!(intelligence.coverage.fastest_lap_records, 2);
        assert_eq!(intelligence.coverage.race_movement_records, 2);

        assert!(intelligence.coverage.has_pit_stop_data);
        assert!(intelligence.coverage.has_fastest_lap_data);
        assert!(intelligence.coverage.has_race_movement_data);
    }

    #[test]
    fn rejects_invalid_race_identifiers() {
        let connection = create_fixture();

        let result = query_race_intelligence(&connection, "test", 0);

        assert!(result.is_err());
    }

    #[test]
    fn rejects_races_that_do_not_exist() {
        let connection = create_fixture();

        let result = query_race_intelligence(&connection, "test", 999);

        assert!(result.is_err());
    }
}
