use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::Serialize;
use tauri::{AppHandle, Manager};

const SNAPSHOT_FILE_NAME: &str = "f1db.sqlite3";
const LIBRARY_DATABASE_NAME: &str = "f1-library.sqlite3";
const DATASET_KEY: &str = "historical-sqlite-database";

const REQUIRED_TABLES: [&str; 9] = [
    "season",
    "race",
    "race_data",
    "grand_prix",
    "circuit",
    "circuit_layout",
    "country",
    "driver",
    "constructor",
];

// ============================================================
// DATA CONTRACTS
// ============================================================

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceSeasonIndex {
    pub source_version: String,
    pub seasons: Vec<RaceSeasonOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceSeasonOption {
    pub year: i64,
    pub race_count: i64,
    pub completed_race_count: i64,
    pub sprint_race_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceSeasonCalendar {
    pub source_version: String,
    pub year: i64,
    pub races: Vec<RaceSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceSummary {
    pub id: i64,
    pub year: i64,
    pub round: i64,
    pub date: String,

    pub official_name: String,

    pub grand_prix_id: String,
    pub grand_prix_name: String,
    pub grand_prix_full_name: String,
    pub grand_prix_country: Option<String>,

    pub circuit_id: String,
    pub circuit_name: String,
    pub circuit_full_name: String,
    pub place_name: String,
    pub circuit_country: Option<String>,

    pub circuit_type: String,
    pub direction: String,
    pub course_length: f64,
    pub turns: i64,
    pub laps: i64,
    pub distance: f64,

    pub drivers_championship_decider: bool,
    pub constructors_championship_decider: bool,

    pub has_results: bool,
    pub result_count: i64,

    pub has_qualifying: bool,
    pub qualifying_result_count: i64,

    pub has_sprint: bool,
    pub sprint_result_count: i64,

    pub winner_driver_id: Option<String>,
    pub winner_name: Option<String>,
    pub winner_constructor_id: Option<String>,
    pub winner_constructor_name: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceWeekendDetail {
    pub source_version: String,
    pub race: RaceSummary,
    pub race_results: Vec<RaceResultEntry>,
    pub qualifying_results: Vec<QualifyingResultEntry>,
    pub sprint_results: Vec<SprintResultEntry>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceResultEntry {
    pub position_display_order: i64,
    pub position_number: Option<i64>,
    pub position_text: String,

    pub driver_number: String,
    pub driver_id: String,
    pub driver_name: String,
    pub abbreviation: String,

    pub constructor_id: String,
    pub constructor_name: String,

    pub laps: Option<i64>,
    pub time: Option<String>,
    pub time_penalty: Option<String>,
    pub gap: Option<String>,
    pub gap_laps: Option<i64>,
    pub points: Option<f64>,

    pub grid_position_number: Option<i64>,
    pub grid_position_text: Option<String>,
    pub positions_gained: Option<i64>,
    pub pit_stops: Option<i64>,

    pub fastest_lap: bool,
    pub pole_position: bool,
    pub driver_of_the_day: bool,
    pub grand_slam: bool,

    pub reason_retired: Option<String>,
    pub shared_car: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QualifyingResultEntry {
    pub session_type: String,

    pub position_display_order: i64,
    pub position_number: Option<i64>,
    pub position_text: String,

    pub driver_number: String,
    pub driver_id: String,
    pub driver_name: String,
    pub abbreviation: String,

    pub constructor_id: String,
    pub constructor_name: String,

    pub time: Option<String>,
    pub q1: Option<String>,
    pub q2: Option<String>,
    pub q3: Option<String>,
    pub gap: Option<String>,
    pub laps: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SprintResultEntry {
    pub position_display_order: i64,
    pub position_number: Option<i64>,
    pub position_text: String,

    pub driver_number: String,
    pub driver_id: String,
    pub driver_name: String,
    pub abbreviation: String,

    pub constructor_id: String,
    pub constructor_name: String,

    pub laps: Option<i64>,
    pub time: Option<String>,
    pub gap: Option<String>,
    pub gap_laps: Option<i64>,
    pub points: Option<f64>,

    pub grid_position_number: Option<i64>,
    pub grid_position_text: Option<String>,
    pub positions_gained: Option<i64>,
    pub reason_retired: Option<String>,
}

// ============================================================
// READ-ONLY SNAPSHOT ACCESS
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
              AND name IN (
                'season',
                'race',
                'race_data',
                'grand_prix',
                'circuit',
                'circuit_layout',
                'country',
                'driver',
                'constructor'
              )
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the installed F1DB schema: {error}"))?;

    if required_table_count != REQUIRED_TABLES.len() as i64 {
        return Err(
            "The installed F1DB snapshot is missing tables required by Race Explorer.".into(),
        );
    }

    Ok((connection, source_version))
}

// ============================================================
// RACE SUMMARY QUERY
// ============================================================

const RACE_SUMMARY_SELECT: &str = "
    SELECT
        r.id,
        r.year,
        r.round,
        r.date,
        r.official_name,

        gp.id,
        gp.name,
        gp.full_name,
        COALESCE(gp_country.name, circuit_country.name),

        c.id,
        c.name,
        c.full_name,
        c.place_name,
        circuit_country.name,

        r.circuit_type,
        r.direction,
        r.course_length,
        r.turns,
        r.laps,
        r.distance,

        r.drivers_championship_decider,
        r.constructors_championship_decider,

        (
            SELECT COUNT(*)
            FROM race_data rd
            WHERE rd.race_id = r.id
              AND rd.type = 'RACE_RESULT'
        ),

        (
            SELECT COUNT(*)
            FROM race_data rd
            WHERE rd.race_id = r.id
              AND rd.type IN (
                  'QUALIFYING_RESULT',
                  'QUALIFYING_1_RESULT',
                  'QUALIFYING_2_RESULT'
              )
        ),

        (
            SELECT COUNT(*)
            FROM race_data rd
            WHERE rd.race_id = r.id
              AND rd.type = 'SPRINT_RACE_RESULT'
        ),

        (
            SELECT rd.driver_id
            FROM race_data rd
            WHERE rd.race_id = r.id
              AND rd.type = 'RACE_RESULT'
            ORDER BY rd.position_display_order
            LIMIT 1
        ),

        (
            SELECT d.full_name
            FROM race_data rd
            INNER JOIN driver d
                ON d.id = rd.driver_id
            WHERE rd.race_id = r.id
              AND rd.type = 'RACE_RESULT'
            ORDER BY rd.position_display_order
            LIMIT 1
        ),

        (
            SELECT rd.constructor_id
            FROM race_data rd
            WHERE rd.race_id = r.id
              AND rd.type = 'RACE_RESULT'
            ORDER BY rd.position_display_order
            LIMIT 1
        ),

        (
            SELECT con.full_name
            FROM race_data rd
            INNER JOIN constructor con
                ON con.id = rd.constructor_id
            WHERE rd.race_id = r.id
              AND rd.type = 'RACE_RESULT'
            ORDER BY rd.position_display_order
            LIMIT 1
        ),

        r.sprint_race_date

    FROM race r

    INNER JOIN grand_prix gp
        ON gp.id = r.grand_prix_id

    LEFT JOIN country gp_country
        ON gp_country.id = gp.country_id

    INNER JOIN circuit c
        ON c.id = r.circuit_id

    LEFT JOIN country circuit_country
        ON circuit_country.id = c.country_id
";

fn map_race_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<RaceSummary> {
    // These offsets correspond to the SELECT list above.
    let result_count: i64 = row.get(22)?;
    let qualifying_result_count: i64 = row.get(23)?;
    let sprint_result_count: i64 = row.get(24)?;
    let sprint_race_date: Option<String> = row.get(29)?;

    Ok(RaceSummary {
        id: row.get(0)?,
        year: row.get(1)?,
        round: row.get(2)?,
        date: row.get(3)?,
        official_name: row.get(4)?,

        grand_prix_id: row.get(5)?,
        grand_prix_name: row.get(6)?,
        grand_prix_full_name: row.get(7)?,
        grand_prix_country: row.get(8)?,

        circuit_id: row.get(9)?,
        circuit_name: row.get(10)?,
        circuit_full_name: row.get(11)?,
        place_name: row.get(12)?,
        circuit_country: row.get(13)?,

        circuit_type: row.get(14)?,
        direction: row.get(15)?,
        course_length: row.get(16)?,
        turns: row.get(17)?,
        laps: row.get(18)?,
        distance: row.get(19)?,

        drivers_championship_decider: row.get(20)?,
        constructors_championship_decider: row.get(21)?,

        has_results: result_count > 0,
        result_count,

        has_qualifying: qualifying_result_count > 0,
        qualifying_result_count,

        has_sprint: sprint_race_date.is_some() || sprint_result_count > 0,
        sprint_result_count,

        winner_driver_id: row.get(25)?,
        winner_name: row.get(26)?,
        winner_constructor_id: row.get(27)?,
        winner_constructor_name: row.get(28)?,
    })
}

// ============================================================
// SEASON INDEX
// ============================================================

fn query_race_seasons(
    connection: &Connection,
    source_version: &str,
) -> Result<RaceSeasonIndex, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                s.year,

                (
                    SELECT COUNT(*)
                    FROM race r
                    WHERE r.year = s.year
                ) AS race_count,

                (
                    SELECT COUNT(*)
                    FROM race r
                    WHERE r.year = s.year
                      AND EXISTS (
                          SELECT 1
                          FROM race_data rd
                          WHERE rd.race_id = r.id
                            AND rd.type = 'RACE_RESULT'
                      )
                ) AS completed_race_count,

                (
                    SELECT COUNT(*)
                    FROM race r
                    WHERE r.year = s.year
                      AND (
                          r.sprint_race_date IS NOT NULL
                          OR EXISTS (
                              SELECT 1
                              FROM race_data rd
                              WHERE rd.race_id = r.id
                                AND rd.type = 'SPRINT_RACE_RESULT'
                          )
                      )
                ) AS sprint_race_count

            FROM season s
            ORDER BY s.year DESC
            ",
        )
        .map_err(|error| format!("Unable to prepare the race season query: {error}"))?;

    let rows = statement
        .query_map([], |row| {
            Ok(RaceSeasonOption {
                year: row.get(0)?,
                race_count: row.get(1)?,
                completed_race_count: row.get(2)?,
                sprint_race_count: row.get(3)?,
            })
        })
        .map_err(|error| format!("Unable to query race seasons: {error}"))?;

    let mut seasons = Vec::new();

    for row in rows {
        seasons.push(row.map_err(|error| format!("Unable to read a race season: {error}"))?);
    }

    Ok(RaceSeasonIndex {
        source_version: source_version.to_string(),
        seasons,
    })
}

// ============================================================
// SEASON CALENDAR
// ============================================================

fn query_race_season(
    connection: &Connection,
    source_version: &str,
    year: i64,
) -> Result<RaceSeasonCalendar, String> {
    if !(1950..=2100).contains(&year) {
        return Err("The requested Formula 1 season is outside the supported range.".into());
    }

    let season_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM season WHERE year = ?1)",
            params![year],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to verify the requested season: {error}"))?;

    if !season_exists {
        return Err(format!(
            "The F1DB snapshot does not contain the {year} season."
        ));
    }

    let sql = format!("{RACE_SUMMARY_SELECT} WHERE r.year = ?1 ORDER BY r.round DESC");

    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| format!("Unable to prepare the {year} race calendar: {error}"))?;

    let rows = statement
        .query_map(params![year], map_race_summary)
        .map_err(|error| format!("Unable to query the {year} race calendar: {error}"))?;

    let mut races = Vec::new();

    for row in rows {
        races.push(row.map_err(|error| format!("Unable to read a race calendar entry: {error}"))?);
    }

    Ok(RaceSeasonCalendar {
        source_version: source_version.to_string(),
        year,
        races,
    })
}

// ============================================================
// SELECTED RACE
// ============================================================

fn query_race_summary(connection: &Connection, race_id: i64) -> Result<RaceSummary, String> {
    let sql = format!("{RACE_SUMMARY_SELECT} WHERE r.id = ?1");

    connection
        .query_row(&sql, params![race_id], map_race_summary)
        .optional()
        .map_err(|error| format!("Unable to load the selected Grand Prix: {error}"))?
        .ok_or_else(|| format!("Race {race_id} was not found in the F1DB snapshot."))
}

fn query_race_results(
    connection: &Connection,
    race_id: i64,
) -> Result<Vec<RaceResultEntry>, String> {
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

                rd.race_laps,
                rd.race_time,
                rd.race_time_penalty,
                rd.race_gap,
                rd.race_gap_laps,
                rd.race_points,

                rd.race_grid_position_number,
                rd.race_grid_position_text,
                rd.race_positions_gained,
                rd.race_pit_stops,

                rd.race_fastest_lap,
                rd.race_pole_position,
                rd.race_driver_of_the_day,
                rd.race_grand_slam,

                rd.race_reason_retired,
                rd.race_shared_car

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
        .map_err(|error| format!("Unable to prepare the race classification query: {error}"))?;

    let rows = statement
        .query_map(params![race_id], |row| {
            Ok(RaceResultEntry {
                position_display_order: row.get(0)?,
                position_number: row.get(1)?,
                position_text: row.get(2)?,

                driver_number: row.get(3)?,
                driver_id: row.get(4)?,
                driver_name: row.get(5)?,
                abbreviation: row.get(6)?,

                constructor_id: row.get(7)?,
                constructor_name: row.get(8)?,

                laps: row.get(9)?,
                time: row.get(10)?,
                time_penalty: row.get(11)?,
                gap: row.get(12)?,
                gap_laps: row.get(13)?,
                points: row.get(14)?,

                grid_position_number: row.get(15)?,
                grid_position_text: row.get(16)?,
                positions_gained: row.get(17)?,
                pit_stops: row.get(18)?,

                fastest_lap: row.get::<_, Option<bool>>(19)?.unwrap_or(false),
                pole_position: row.get::<_, Option<bool>>(20)?.unwrap_or(false),
                driver_of_the_day: row.get::<_, Option<bool>>(21)?.unwrap_or(false),
                grand_slam: row.get::<_, Option<bool>>(22)?.unwrap_or(false),

                reason_retired: row.get(23)?,
                shared_car: row.get::<_, Option<bool>>(24)?.unwrap_or(false),
            })
        })
        .map_err(|error| format!("Unable to query the race classification: {error}"))?;

    let mut results = Vec::new();

    for row in rows {
        results.push(
            row.map_err(|error| format!("Unable to read a race classification entry: {error}"))?,
        );
    }

    Ok(results)
}

fn query_qualifying_results(
    connection: &Connection,
    race_id: i64,
) -> Result<Vec<QualifyingResultEntry>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                rd.type,

                rd.position_display_order,
                rd.position_number,
                rd.position_text,

                rd.driver_number,
                rd.driver_id,
                d.full_name,
                d.abbreviation,

                rd.constructor_id,
                con.full_name,

                rd.qualifying_time,
                rd.qualifying_q1,
                rd.qualifying_q2,
                rd.qualifying_q3,
                rd.qualifying_gap,
                rd.qualifying_laps

            FROM race_data rd

            INNER JOIN driver d
                ON d.id = rd.driver_id

            INNER JOIN constructor con
                ON con.id = rd.constructor_id

            WHERE rd.race_id = ?1
              AND rd.type IN (
                  'QUALIFYING_RESULT',
                  'QUALIFYING_1_RESULT',
                  'QUALIFYING_2_RESULT'
              )

            ORDER BY
                rd.type ASC,
                rd.position_display_order ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare the qualifying query: {error}"))?;

    let rows = statement
        .query_map(params![race_id], |row| {
            Ok(QualifyingResultEntry {
                session_type: row.get(0)?,

                position_display_order: row.get(1)?,
                position_number: row.get(2)?,
                position_text: row.get(3)?,

                driver_number: row.get(4)?,
                driver_id: row.get(5)?,
                driver_name: row.get(6)?,
                abbreviation: row.get(7)?,

                constructor_id: row.get(8)?,
                constructor_name: row.get(9)?,

                time: row.get(10)?,
                q1: row.get(11)?,
                q2: row.get(12)?,
                q3: row.get(13)?,
                gap: row.get(14)?,
                laps: row.get(15)?,
            })
        })
        .map_err(|error| format!("Unable to query qualifying results: {error}"))?;

    let mut results = Vec::new();

    for row in rows {
        results.push(row.map_err(|error| format!("Unable to read a qualifying result: {error}"))?);
    }

    Ok(results)
}

fn query_sprint_results(
    connection: &Connection,
    race_id: i64,
) -> Result<Vec<SprintResultEntry>, String> {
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

                rd.race_laps,
                rd.race_time,
                rd.race_gap,
                rd.race_gap_laps,
                rd.race_points,

                rd.race_grid_position_number,
                rd.race_grid_position_text,
                rd.race_positions_gained,
                rd.race_reason_retired

            FROM race_data rd

            INNER JOIN driver d
                ON d.id = rd.driver_id

            INNER JOIN constructor con
                ON con.id = rd.constructor_id

            WHERE rd.race_id = ?1
              AND rd.type = 'SPRINT_RACE_RESULT'

            ORDER BY rd.position_display_order ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare the sprint classification query: {error}"))?;

    let rows = statement
        .query_map(params![race_id], |row| {
            Ok(SprintResultEntry {
                position_display_order: row.get(0)?,
                position_number: row.get(1)?,
                position_text: row.get(2)?,

                driver_number: row.get(3)?,
                driver_id: row.get(4)?,
                driver_name: row.get(5)?,
                abbreviation: row.get(6)?,

                constructor_id: row.get(7)?,
                constructor_name: row.get(8)?,

                laps: row.get(9)?,
                time: row.get(10)?,
                gap: row.get(11)?,
                gap_laps: row.get(12)?,
                points: row.get(13)?,

                grid_position_number: row.get(14)?,
                grid_position_text: row.get(15)?,
                positions_gained: row.get(16)?,
                reason_retired: row.get(17)?,
            })
        })
        .map_err(|error| format!("Unable to query sprint results: {error}"))?;

    let mut results = Vec::new();

    for row in rows {
        results.push(row.map_err(|error| format!("Unable to read a sprint result: {error}"))?);
    }

    Ok(results)
}

fn query_race_detail(
    connection: &Connection,
    source_version: &str,
    race_id: i64,
) -> Result<RaceWeekendDetail, String> {
    if race_id <= 0 {
        return Err("The requested race identifier is invalid.".into());
    }

    let race = query_race_summary(connection, race_id)?;
    let race_results = query_race_results(connection, race_id)?;
    let qualifying_results = query_qualifying_results(connection, race_id)?;
    let sprint_results = query_sprint_results(connection, race_id)?;

    Ok(RaceWeekendDetail {
        source_version: source_version.to_string(),
        race,
        race_results,
        qualifying_results,
        sprint_results,
    })
}

// ============================================================
// TAURI COMMANDS
// ============================================================

#[tauri::command]
pub fn get_f1_race_seasons(app: AppHandle) -> Result<RaceSeasonIndex, String> {
    let (connection, source_version) = open_snapshot_connection(&app)?;

    query_race_seasons(&connection, &source_version)
}

#[tauri::command]
pub fn get_f1_race_season(app: AppHandle, year: i64) -> Result<RaceSeasonCalendar, String> {
    let (connection, source_version) = open_snapshot_connection(&app)?;

    query_race_season(&connection, &source_version, year)
}

#[tauri::command]
pub fn get_f1_race_detail(app: AppHandle, race_id: i64) -> Result<RaceWeekendDetail, String> {
    let (connection, source_version) = open_snapshot_connection(&app)?;

    query_race_detail(&connection, &source_version, race_id)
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
                CREATE TABLE season (
                    year INTEGER PRIMARY KEY
                );

                CREATE TABLE country (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL
                );

                CREATE TABLE grand_prix (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    full_name TEXT NOT NULL,
                    country_id TEXT
                );

                CREATE TABLE circuit (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    full_name TEXT NOT NULL,
                    place_name TEXT NOT NULL,
                    country_id TEXT NOT NULL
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

                CREATE TABLE race (
                    id INTEGER PRIMARY KEY,
                    year INTEGER NOT NULL,
                    round INTEGER NOT NULL,
                    date TEXT NOT NULL,
                    official_name TEXT NOT NULL,
                    grand_prix_id TEXT NOT NULL,
                    circuit_id TEXT NOT NULL,
                    circuit_type TEXT NOT NULL,
                    direction TEXT NOT NULL,
                    course_length REAL NOT NULL,
                    turns INTEGER NOT NULL,
                    laps INTEGER NOT NULL,
                    distance REAL NOT NULL,
                    drivers_championship_decider INTEGER NOT NULL,
                    constructors_championship_decider INTEGER NOT NULL,
                    sprint_race_date TEXT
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

                    race_shared_car INTEGER,
                    race_laps INTEGER,
                    race_time TEXT,
                    race_time_penalty TEXT,
                    race_gap TEXT,
                    race_gap_laps INTEGER,
                    race_points REAL,
                    race_grid_position_number INTEGER,
                    race_grid_position_text TEXT,
                    race_positions_gained INTEGER,
                    race_pit_stops INTEGER,
                    race_fastest_lap INTEGER,
                    race_pole_position INTEGER,
                    race_driver_of_the_day INTEGER,
                    race_grand_slam INTEGER,
                    race_reason_retired TEXT,

                    qualifying_time TEXT,
                    qualifying_q1 TEXT,
                    qualifying_q2 TEXT,
                    qualifying_q3 TEXT,
                    qualifying_gap TEXT,
                    qualifying_laps INTEGER
                );

                INSERT INTO season (year)
                VALUES (2025), (2026);

                INSERT INTO country (id, name)
                VALUES
                    ('gb', 'United Kingdom'),
                    ('it', 'Italy');

                INSERT INTO grand_prix (id, name, full_name, country_id)
                VALUES (
                    'british',
                    'British Grand Prix',
                    'British Grand Prix',
                    'gb'
                );

                INSERT INTO circuit (id, name, full_name, place_name, country_id)
                VALUES (
                    'silverstone',
                    'Silverstone',
                    'Silverstone Circuit',
                    'Silverstone',
                    'gb'
                );

                INSERT INTO driver (id, full_name, abbreviation)
                VALUES
                    ('driver-1', 'Driver One', 'ONE'),
                    ('driver-2', 'Driver Two', 'TWO');

                INSERT INTO constructor (id, full_name)
                VALUES
                    ('team-1', 'Team One'),
                    ('team-2', 'Team Two');

                INSERT INTO race (
                    id,
                    year,
                    round,
                    date,
                    official_name,
                    grand_prix_id,
                    circuit_id,
                    circuit_type,
                    direction,
                    course_length,
                    turns,
                    laps,
                    distance,
                    drivers_championship_decider,
                    constructors_championship_decider,
                    sprint_race_date
                )
                VALUES (
                    100,
                    2025,
                    24,
                    '2025-12-07',
                    'Formula 1 British Grand Prix 2025',
                    'british',
                    'silverstone',
                    'RACE',
                    'CLOCKWISE',
                    5.891,
                    18,
                    52,
                    306.198,
                    0,
                    0,
                    '2025-12-06'
                );

                INSERT INTO race_data (
                    race_id,
                    type,
                    position_display_order,
                    position_number,
                    position_text,
                    driver_number,
                    driver_id,
                    constructor_id,
                    race_laps,
                    race_time,
                    race_gap,
                    race_points,
                    race_grid_position_number,
                    race_grid_position_text,
                    race_positions_gained,
                    race_pit_stops,
                    race_fastest_lap,
                    race_pole_position,
                    race_driver_of_the_day,
                    race_grand_slam,
                    race_reason_retired
                )
                VALUES
                    (
                        100, 'RACE_RESULT', 1, 1, '1', '1',
                        'driver-1', 'team-1', 52, '1:30:00.000',
                        'Winner', 25, 1, '1', 0, 2, 1, 1, 1, 1, NULL
                    ),
                    (
                        100, 'RACE_RESULT', 2, 2, '2', '2',
                        'driver-2', 'team-2', 52, '1:30:05.000',
                        '+5.000', 18, 3, '3', 1, 2, 0, 0, 0, 0, NULL
                    );

                INSERT INTO race_data (
                    race_id,
                    type,
                    position_display_order,
                    position_number,
                    position_text,
                    driver_number,
                    driver_id,
                    constructor_id,
                    qualifying_time,
                    qualifying_q1,
                    qualifying_q2,
                    qualifying_q3,
                    qualifying_gap,
                    qualifying_laps
                )
                VALUES
                    (
                        100, 'QUALIFYING_RESULT', 1, 1, '1', '1',
                        'driver-1', 'team-1', '1:20.000',
                        '1:21.000', '1:20.500', '1:20.000', 'Pole', 15
                    ),
                    (
                        100, 'QUALIFYING_RESULT', 2, 2, '2', '2',
                        'driver-2', 'team-2', '1:20.500',
                        '1:21.500', '1:20.800', '1:20.500', '+0.500', 15
                    );

                INSERT INTO race_data (
                    race_id,
                    type,
                    position_display_order,
                    position_number,
                    position_text,
                    driver_number,
                    driver_id,
                    constructor_id,
                    race_laps,
                    race_time,
                    race_gap,
                    race_points,
                    race_grid_position_number,
                    race_grid_position_text,
                    race_positions_gained
                )
                VALUES
                    (
                        100, 'SPRINT_RACE_RESULT', 1, 1, '1', '1',
                        'driver-1', 'team-1', 19, '28:00.000',
                        'Winner', 8, 1, '1', 0
                    );
                ",
            )
            .expect("Race fixture should be created");

        connection
    }

    #[test]
    fn lists_seasons_with_race_and_sprint_counts() {
        let connection = create_fixture();

        let result = query_race_seasons(&connection, "v2026.23.0")
            .expect("Race season index should be available");

        assert_eq!(result.source_version, "v2026.23.0");
        assert_eq!(result.seasons.len(), 2);

        let season = result
            .seasons
            .iter()
            .find(|season| season.year == 2025)
            .expect("2025 season should exist");

        assert_eq!(season.race_count, 1);
        assert_eq!(season.completed_race_count, 1);
        assert_eq!(season.sprint_race_count, 1);
    }

    #[test]
    fn returns_race_calendar_with_circuit_and_winner() {
        let connection = create_fixture();

        let result = query_race_season(&connection, "v2026.23.0", 2025)
            .expect("Race calendar should be available");

        assert_eq!(result.year, 2025);
        assert_eq!(result.races.len(), 1);

        let race = &result.races[0];

        assert_eq!(race.id, 100);
        assert_eq!(race.round, 24);
        assert_eq!(race.grand_prix_name, "British Grand Prix");
        assert_eq!(race.circuit_name, "Silverstone");
        assert_eq!(race.circuit_country.as_deref(), Some("United Kingdom"));
        assert!(race.has_results);
        assert!(race.has_qualifying);
        assert!(race.has_sprint);
        assert_eq!(race.winner_driver_id.as_deref(), Some("driver-1"));
        assert_eq!(race.winner_name.as_deref(), Some("Driver One"));
        assert_eq!(race.winner_constructor_name.as_deref(), Some("Team One"));
    }

    #[test]
    fn loads_race_qualifying_and_sprint_classifications() {
        let connection = create_fixture();

        let result = query_race_detail(&connection, "v2026.23.0", 100)
            .expect("Race weekend detail should load");

        assert_eq!(result.race.id, 100);
        assert_eq!(result.race_results.len(), 2);
        assert_eq!(result.qualifying_results.len(), 2);
        assert_eq!(result.sprint_results.len(), 1);

        assert_eq!(result.race_results[0].driver_name, "Driver One");
        assert_eq!(result.race_results[0].points, Some(25.0));
        assert!(result.race_results[0].fastest_lap);
        assert!(result.race_results[0].pole_position);

        assert_eq!(
            result.qualifying_results[0].session_type,
            "QUALIFYING_RESULT"
        );
        assert_eq!(result.qualifying_results[0].q3.as_deref(), Some("1:20.000"));

        assert_eq!(result.sprint_results[0].driver_name, "Driver One");
        assert_eq!(result.sprint_results[0].points, Some(8.0));
    }

    #[test]
    fn rejects_unknown_season() {
        let connection = create_fixture();

        let result = query_race_season(&connection, "v2026.23.0", 1950);

        assert!(result.is_err());
    }

    #[test]
    fn rejects_unknown_race() {
        let connection = create_fixture();

        let result = query_race_detail(&connection, "v2026.23.0", 999);

        assert!(result.is_err());
    }

    #[test]
    fn rejects_invalid_race_identifier() {
        let connection = create_fixture();

        let result = query_race_detail(&connection, "v2026.23.0", 0);

        assert!(result.is_err());
    }
}
