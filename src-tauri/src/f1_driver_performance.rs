use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::State;

use crate::f1_library::F1LibraryState;
use crate::f1_library::driver_explorer::open_snapshot_connection;

const MAX_DRIVER_ID_LENGTH: usize = 100;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverEventPerformanceCoverage {
    pub total_events: i64,
    pub events_with_qualifying: i64,
    pub events_with_race_result: i64,
    pub events_with_grid_position: i64,
    pub has_qualifying_data: bool,
    pub has_race_result_data: bool,
    pub has_grid_position_data: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverEventPerformanceRecord {
    pub race_id: i64,
    pub year: i64,
    pub round: i64,
    pub date: String,
    pub official_name: String,

    pub constructor_id: Option<String>,
    pub constructor_name: Option<String>,

    pub qualifying_position_number: Option<i64>,
    pub qualifying_position_text: Option<String>,
    pub qualifying_time: Option<String>,
    pub qualifying_q1: Option<String>,
    pub qualifying_q2: Option<String>,
    pub qualifying_q3: Option<String>,
    pub qualifying_laps: Option<i64>,

    pub grid_position_number: Option<i64>,
    pub grid_position_text: Option<String>,

    pub finish_position_number: Option<i64>,
    pub finish_position_text: Option<String>,
    pub race_laps: Option<i64>,
    pub race_time: Option<String>,
    pub race_points: Option<f64>,
    pub positions_gained: Option<i64>,
    pub retirement_reason: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverEventPerformance {
    pub source_version: String,
    pub driver_id: String,
    pub coverage: DriverEventPerformanceCoverage,
    pub events: Vec<DriverEventPerformanceRecord>,
}

fn validate_driver_id(driver_id: &str) -> Result<(), String> {
    if driver_id.is_empty()
        || driver_id.len() > MAX_DRIVER_ID_LENGTH
        || driver_id.chars().any(char::is_control)
    {
        return Err("The requested driver identifier is invalid.".into());
    }

    Ok(())
}

fn validate_event_schema(connection: &Connection) -> Result<(), String> {
    let required_table_count: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM sqlite_master
            WHERE type = 'table'
              AND name IN ('race', 'race_data', 'constructor', 'driver')
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the F1DB event-performance schema: {error}"))?;

    if required_table_count != 4 {
        return Err(
            "The installed F1DB snapshot is missing tables required for driver event performance."
                .into(),
        );
    }

    Ok(())
}

fn query_driver_event_performance(
    connection: &Connection,
    source_version: &str,
    driver_id: &str,
) -> Result<DriverEventPerformance, String> {
    validate_event_schema(connection)?;

    let driver_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM driver WHERE id = ?1)",
            params![driver_id],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to validate the requested F1DB driver: {error}"))?;

    if !driver_exists {
        return Err("The requested F1DB driver was not found.".into());
    }

    let mut statement = connection
        .prepare(
            "
            SELECT
                r.id,
                r.year,
                r.round,
                r.date,
                r.official_name,

                COALESCE(rr.constructor_id, q.constructor_id),
                c.full_name,

                q.position_number,
                q.position_text,
                q.qualifying_time,
                q.qualifying_q1,
                q.qualifying_q2,
                q.qualifying_q3,
                q.qualifying_laps,

                rr.race_grid_position_number,
                rr.race_grid_position_text,

                rr.position_number,
                rr.position_text,
                rr.race_laps,
                rr.race_time,
                rr.race_points,
                rr.race_positions_gained,
                rr.race_reason_retired

            FROM race r

            INNER JOIN (
                SELECT DISTINCT race_id
                FROM race_data
                WHERE driver_id = ?1
                  AND type IN ('QUALIFYING_RESULT', 'RACE_RESULT')
            ) participation
                ON participation.race_id = r.id

            LEFT JOIN race_data q
                ON q.race_id = r.id
               AND q.driver_id = ?1
               AND q.type = 'QUALIFYING_RESULT'

            LEFT JOIN race_data rr
                ON rr.race_id = r.id
               AND rr.driver_id = ?1
               AND rr.type = 'RACE_RESULT'

            LEFT JOIN constructor c
                ON c.id = COALESCE(rr.constructor_id, q.constructor_id)

            ORDER BY r.year DESC, r.round DESC
            ",
        )
        .map_err(|error| format!("Unable to prepare driver event-performance query: {error}"))?;

    let events = statement
        .query_map(params![driver_id], |row| {
            Ok(DriverEventPerformanceRecord {
                race_id: row.get(0)?,
                year: row.get(1)?,
                round: row.get(2)?,
                date: row.get(3)?,
                official_name: row.get(4)?,

                constructor_id: row.get(5)?,
                constructor_name: row.get(6)?,

                qualifying_position_number: row.get(7)?,
                qualifying_position_text: row.get(8)?,
                qualifying_time: row.get(9)?,
                qualifying_q1: row.get(10)?,
                qualifying_q2: row.get(11)?,
                qualifying_q3: row.get(12)?,
                qualifying_laps: row.get(13)?,

                grid_position_number: row.get(14)?,
                grid_position_text: row.get(15)?,

                finish_position_number: row.get(16)?,
                finish_position_text: row.get(17)?,
                race_laps: row.get(18)?,
                race_time: row.get(19)?,
                race_points: row.get(20)?,
                positions_gained: row.get(21)?,
                retirement_reason: row.get(22)?,
            })
        })
        .map_err(|error| format!("Unable to query driver event-performance records: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read driver event-performance records: {error}"))?;

    let total_events = events.len() as i64;

    let events_with_qualifying = events
        .iter()
        .filter(|event| {
            event.qualifying_position_number.is_some() || event.qualifying_position_text.is_some()
        })
        .count() as i64;

    let events_with_race_result = events
        .iter()
        .filter(|event| {
            event.finish_position_number.is_some() || event.finish_position_text.is_some()
        })
        .count() as i64;

    let events_with_grid_position = events
        .iter()
        .filter(|event| event.grid_position_number.is_some() || event.grid_position_text.is_some())
        .count() as i64;

    let coverage = DriverEventPerformanceCoverage {
        total_events,
        events_with_qualifying,
        events_with_race_result,
        events_with_grid_position,
        has_qualifying_data: events_with_qualifying > 0,
        has_race_result_data: events_with_race_result > 0,
        has_grid_position_data: events_with_grid_position > 0,
    };

    Ok(DriverEventPerformance {
        source_version: source_version.to_string(),
        driver_id: driver_id.to_string(),
        coverage,
        events,
    })
}

#[tauri::command]
pub fn get_f1db_driver_event_performance(
    library: State<'_, F1LibraryState>,
    driver_id: String,
) -> Result<DriverEventPerformance, String> {
    let driver_id = driver_id.trim();

    validate_driver_id(driver_id)?;

    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_driver_event_performance(&connection, &source_version, driver_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_fixture() -> Connection {
        let connection = Connection::open_in_memory().expect("Fixture database should open");

        connection
            .execute_batch(
                "
                CREATE TABLE driver (
                    id TEXT PRIMARY KEY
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
                    official_name TEXT NOT NULL
                );

                CREATE TABLE race_data (
                    race_id INTEGER NOT NULL,
                    type TEXT NOT NULL,
                    driver_id TEXT NOT NULL,
                    constructor_id TEXT NOT NULL,

                    position_number INTEGER,
                    position_text TEXT,

                    qualifying_time TEXT,
                    qualifying_q1 TEXT,
                    qualifying_q2 TEXT,
                    qualifying_q3 TEXT,
                    qualifying_laps INTEGER,

                    race_grid_position_number INTEGER,
                    race_grid_position_text TEXT,

                    race_laps INTEGER,
                    race_time TEXT,
                    race_points REAL,
                    race_positions_gained INTEGER,
                    race_reason_retired TEXT
                );

                INSERT INTO driver (id)
                VALUES ('driver-a');

                INSERT INTO constructor (id, full_name)
                VALUES ('team-a', 'Team Alpha');

                INSERT INTO race (
                    id, year, round, date, official_name
                )
                VALUES
                    (101, 2025, 1, '2025-03-16', 'Australian Grand Prix'),
                    (102, 2024, 2, '2024-03-24', 'Japanese Grand Prix');

                INSERT INTO race_data (
                    race_id, type, driver_id, constructor_id,
                    position_number, position_text,
                    qualifying_time, qualifying_q1,
                    qualifying_q2, qualifying_q3,
                    qualifying_laps
                )
                VALUES
                    (
                        101, 'QUALIFYING_RESULT', 'driver-a', 'team-a',
                        2, '2', '1:15.000', '1:16.000',
                        '1:15.500', '1:15.000', 18
                    ),
                    (
                        102, 'QUALIFYING_RESULT', 'driver-a', 'team-a',
                        4, '4', '1:28.000', '1:29.000',
                        '1:28.500', NULL, 15
                    );

                INSERT INTO race_data (
                    race_id, type, driver_id, constructor_id,
                    position_number, position_text,
                    race_grid_position_number, race_grid_position_text,
                    race_laps, race_time, race_points,
                    race_positions_gained, race_reason_retired
                )
                VALUES
                    (
                        101, 'RACE_RESULT', 'driver-a', 'team-a',
                        1, '1', 2, '2',
                        58, '1:32:00.000', 25.0, 1, NULL
                    );
                ",
            )
            .expect("Fixture schema and records should be created");

        connection
    }

    #[test]
    fn returns_driver_event_records_in_reverse_chronological_order() {
        let connection = create_fixture();

        let result = query_driver_event_performance(&connection, "test", "driver-a")
            .expect("Driver event records should be queried");

        assert_eq!(result.events.len(), 2);
        assert_eq!(result.events[0].race_id, 101);
        assert_eq!(result.events[1].race_id, 102);
        assert_eq!(
            result.events[0].constructor_name.as_deref(),
            Some("Team Alpha")
        );
    }

    #[test]
    fn preserves_missing_race_results_and_grid_positions() {
        let connection = create_fixture();

        let result = query_driver_event_performance(&connection, "test", "driver-a")
            .expect("Driver event records should be queried");

        let recent_event = &result.events[0];
        let older_event = &result.events[1];

        assert_eq!(recent_event.qualifying_position_number, Some(2));
        assert_eq!(recent_event.grid_position_number, Some(2));
        assert_eq!(recent_event.finish_position_number, Some(1));
        assert_eq!(recent_event.positions_gained, Some(1));

        assert_eq!(older_event.qualifying_position_number, Some(4));
        assert_eq!(older_event.grid_position_number, None);
        assert_eq!(older_event.finish_position_number, None);
        assert_eq!(older_event.race_points, None);
    }

    #[test]
    fn reports_event_data_coverage_without_inventing_missing_records() {
        let connection = create_fixture();

        let result = query_driver_event_performance(&connection, "test", "driver-a")
            .expect("Driver event records should be queried");

        assert_eq!(result.coverage.total_events, 2);
        assert_eq!(result.coverage.events_with_qualifying, 2);
        assert_eq!(result.coverage.events_with_race_result, 1);
        assert_eq!(result.coverage.events_with_grid_position, 1);

        assert!(result.coverage.has_qualifying_data);
        assert!(result.coverage.has_race_result_data);
        assert!(result.coverage.has_grid_position_data);
    }

    #[test]
    fn rejects_unknown_drivers() {
        let connection = create_fixture();

        let result = query_driver_event_performance(&connection, "test", "unknown-driver");

        assert!(result.is_err());
    }

    #[test]
    fn rejects_invalid_driver_identifiers() {
        assert!(validate_driver_id("").is_err());
        assert!(validate_driver_id(&"x".repeat(101)).is_err());
        assert!(validate_driver_id("driver\ninvalid").is_err());
    }

    #[test]
    fn supports_a_valid_driver_with_no_event_records() {
        let connection = create_fixture();

        connection
            .execute("INSERT INTO driver (id) VALUES ('driver-b')", [])
            .expect("Second driver should be inserted");

        let result = query_driver_event_performance(&connection, "test", "driver-b")
            .expect("A driver without event records should return an empty result");

        assert!(result.events.is_empty());
        assert_eq!(result.coverage.total_events, 0);
        assert!(!result.coverage.has_qualifying_data);
        assert!(!result.coverage.has_race_result_data);
    }
}
