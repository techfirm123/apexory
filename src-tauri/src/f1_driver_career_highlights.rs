use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::State;

use crate::f1_library::F1LibraryState;
use crate::f1_library::driver_explorer::open_snapshot_connection;

const MAX_DRIVER_ID_LENGTH: usize = 100;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverRaceHighlight {
    pub race_id: i64,
    pub year: i64,
    pub round: i64,
    pub date: String,
    pub event_name: String,
    pub constructor_id: Option<String>,
    pub constructor_name: Option<String>,
    pub qualifying_position: Option<i64>,
    pub grid_position: Option<i64>,
    pub finish_position: Option<i64>,
    pub positions_gained: Option<i64>,
    pub race_points: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverCareerHighlightsCoverage {
    pub grand_prix_events: i64,
    pub events_with_qualifying_position: i64,
    pub events_with_grid_position: i64,
    pub events_with_numeric_finish: i64,
    pub events_with_points: i64,
    pub events_with_positions_gained: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverCareerHighlights {
    pub source_version: String,
    pub driver_id: String,
    pub coverage: DriverCareerHighlightsCoverage,
    pub greatest_recoveries: Vec<DriverRaceHighlight>,
    pub highest_points_hauls: Vec<DriverRaceHighlight>,
    pub best_race_finishes: Vec<DriverRaceHighlight>,
    pub best_qualifying_results: Vec<DriverRaceHighlight>,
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

fn validate_highlights_schema(connection: &Connection) -> Result<(), String> {
    let required_table_count: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM sqlite_master
            WHERE type = 'table'
              AND name IN ('driver', 'race', 'race_data', 'constructor')
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the F1DB career-highlights schema: {error}"))?;

    if required_table_count != 4 {
        return Err(
            "The installed F1DB snapshot is missing tables required for career highlights.".into(),
        );
    }

    Ok(())
}

fn query_driver_career_highlights(
    connection: &Connection,
    source_version: &str,
    driver_id: &str,
) -> Result<DriverCareerHighlights, String> {
    validate_highlights_schema(connection)?;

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

                rr.constructor_id,
                c.full_name,

                q.position_number,

                rr.race_grid_position_number,
                rr.position_number,
                rr.race_positions_gained,
                rr.race_points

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
                ON c.id = rr.constructor_id

            ORDER BY r.year ASC, r.round ASC
            ",
        )
        .map_err(|error| {
            format!("Unable to prepare the driver career-highlights query: {error}")
        })?;

    let events = statement
        .query_map(params![driver_id], |row| {
            Ok(DriverRaceHighlight {
                race_id: row.get(0)?,
                year: row.get(1)?,
                round: row.get(2)?,
                date: row.get(3)?,
                event_name: row.get(4)?,
                constructor_id: row.get(5)?,
                constructor_name: row.get(6)?,
                qualifying_position: row.get(7)?,
                grid_position: row.get(8)?,
                finish_position: row.get(9)?,
                positions_gained: row.get(10)?,
                race_points: row.get(11)?,
            })
        })
        .map_err(|error| format!("Unable to query driver career-highlight records: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read driver career-highlight records: {error}"))?;

    let grand_prix_events = events.len() as i64;

    let events_with_qualifying_position = events
        .iter()
        .filter(|event| event.qualifying_position.is_some())
        .count() as i64;

    let events_with_grid_position = events
        .iter()
        .filter(|event| event.grid_position.is_some())
        .count() as i64;

    let events_with_numeric_finish = events
        .iter()
        .filter(|event| event.finish_position.is_some_and(|position| position > 0))
        .count() as i64;

    let events_with_points = events
        .iter()
        .filter(|event| event.race_points.is_some_and(|points| points > 0.0))
        .count() as i64;

    let events_with_positions_gained = events
        .iter()
        .filter(|event| {
            event.grid_position.is_some()
                && event.finish_position.is_some_and(|position| position > 0)
                && event.positions_gained.is_some()
        })
        .count() as i64;

    let greatest_recovery_value = events
        .iter()
        .filter_map(|event| {
            let grid = event.grid_position?;
            let finish = event.finish_position?;
            let gained = event.positions_gained?;

            if grid > 0 && finish > 0 && gained > 0 {
                Some(gained)
            } else {
                None
            }
        })
        .max();

    let highest_points_value = events
        .iter()
        .filter_map(|event| event.race_points.filter(|points| *points > 0.0))
        .max_by(f64::total_cmp);

    let best_finish_value = events
        .iter()
        .filter_map(|event| event.finish_position.filter(|position| *position > 0))
        .min();

    let best_qualifying_value = events
        .iter()
        .filter_map(|event| event.qualifying_position.filter(|position| *position > 0))
        .min();

    let greatest_recoveries = events
        .iter()
        .filter(|event| {
            greatest_recovery_value.is_some_and(|best| {
                event.positions_gained == Some(best)
                    && event.grid_position.is_some_and(|position| position > 0)
                    && event.finish_position.is_some_and(|position| position > 0)
            })
        })
        .cloned()
        .collect();

    let highest_points_hauls = events
        .iter()
        .filter(|event| highest_points_value.is_some_and(|best| event.race_points == Some(best)))
        .cloned()
        .collect();

    let best_race_finishes = events
        .iter()
        .filter(|event| best_finish_value.is_some_and(|best| event.finish_position == Some(best)))
        .cloned()
        .collect();

    let best_qualifying_results = events
        .iter()
        .filter(|event| {
            best_qualifying_value.is_some_and(|best| event.qualifying_position == Some(best))
        })
        .cloned()
        .collect();

    Ok(DriverCareerHighlights {
        source_version: source_version.to_string(),
        driver_id: driver_id.to_string(),
        coverage: DriverCareerHighlightsCoverage {
            grand_prix_events,
            events_with_qualifying_position,
            events_with_grid_position,
            events_with_numeric_finish,
            events_with_points,
            events_with_positions_gained,
        },
        greatest_recoveries,
        highest_points_hauls,
        best_race_finishes,
        best_qualifying_results,
    })
}

#[tauri::command]
pub fn get_f1db_driver_career_highlights(
    library: State<'_, F1LibraryState>,
    driver_id: String,
) -> Result<DriverCareerHighlights, String> {
    let driver_id = driver_id.trim();

    validate_driver_id(driver_id)?;

    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_driver_career_highlights(&connection, &source_version, driver_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Connection {
        let connection = Connection::open_in_memory().unwrap();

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
                    constructor_id TEXT,
                    position_number INTEGER,
                    race_grid_position_number INTEGER,
                    race_positions_gained INTEGER,
                    race_points REAL
                );

                INSERT INTO driver VALUES ('driver-a');

                INSERT INTO constructor VALUES
                    ('team-a', 'Team Alpha'),
                    ('team-b', 'Team Beta');

                INSERT INTO race VALUES
                    (1, 2024, 1, '2024-03-01', 'Opening Grand Prix'),
                    (2, 2024, 2, '2024-03-15', 'Second Grand Prix'),
                    (3, 2025, 1, '2025-03-01', 'Season Opener'),
                    (4, 2025, 2, '2025-03-15', 'Fourth Grand Prix');

                INSERT INTO race_data VALUES
                    (1, 'QUALIFYING_RESULT', 'driver-a', 'team-a', 3, NULL, NULL, NULL),
                    (1, 'RACE_RESULT', 'driver-a', 'team-a', 1, 8, 7, 25),

                    (2, 'QUALIFYING_RESULT', 'driver-a', 'team-a', 1, NULL, NULL, NULL),
                    (2, 'RACE_RESULT', 'driver-a', 'team-a', 2, 1, -1, 18),

                    (3, 'QUALIFYING_RESULT', 'driver-a', 'team-b', 1, NULL, NULL, NULL),
                    (3, 'RACE_RESULT', 'driver-a', 'team-b', 1, 5, 4, 25),

                    (4, 'QUALIFYING_RESULT', 'driver-a', 'team-b', 4, NULL, NULL, NULL),
                    (4, 'RACE_RESULT', 'driver-a', 'team-b', NULL, 3, NULL, 0);
                ",
            )
            .unwrap();

        connection
    }

    #[test]
    fn returns_greatest_recovery_and_preserves_ties() {
        let connection = fixture();

        connection
            .execute_batch(
                "
                INSERT INTO race VALUES
                    (5, 2025, 3, '2025-03-29', 'Another Recovery');

                INSERT INTO race_data VALUES
                    (5, 'RACE_RESULT', 'driver-a', 'team-b', 2, 9, 7, 18);
                ",
            )
            .unwrap();

        let result = query_driver_career_highlights(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.greatest_recoveries.len(), 2);
        assert!(
            result
                .greatest_recoveries
                .iter()
                .all(|event| event.positions_gained == Some(7))
        );
    }

    #[test]
    fn returns_highest_grand_prix_points_and_preserves_ties() {
        let connection = fixture();

        let result = query_driver_career_highlights(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.highest_points_hauls.len(), 2);
        assert!(
            result
                .highest_points_hauls
                .iter()
                .all(|event| event.race_points == Some(25.0))
        );
    }

    #[test]
    fn returns_best_numeric_race_finish() {
        let connection = fixture();

        let result = query_driver_career_highlights(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.best_race_finishes.len(), 2);
        assert!(
            result
                .best_race_finishes
                .iter()
                .all(|event| event.finish_position == Some(1))
        );
    }

    #[test]
    fn returns_best_numeric_qualifying_result() {
        let connection = fixture();

        let result = query_driver_career_highlights(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.best_qualifying_results.len(), 2);
        assert!(
            result
                .best_qualifying_results
                .iter()
                .all(|event| event.qualifying_position == Some(1))
        );
    }

    #[test]
    fn excludes_missing_and_non_numeric_finish_positions_from_best_finish() {
        let connection = fixture();

        let result = query_driver_career_highlights(&connection, "test", "driver-a").unwrap();

        assert!(
            result
                .best_race_finishes
                .iter()
                .all(|event| event.finish_position == Some(1))
        );
    }

    #[test]
    fn reports_data_coverage_without_inventing_missing_values() {
        let connection = fixture();

        let result = query_driver_career_highlights(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.coverage.grand_prix_events, 4);
        assert_eq!(result.coverage.events_with_qualifying_position, 4);
        assert_eq!(result.coverage.events_with_grid_position, 4);
        assert_eq!(result.coverage.events_with_numeric_finish, 3);
        assert_eq!(result.coverage.events_with_points, 3);
        assert_eq!(result.coverage.events_with_positions_gained, 3);
    }

    #[test]
    fn does_not_include_sprint_results_as_grand_prix_highlights() {
        let connection = fixture();

        connection
            .execute(
                "
                INSERT INTO race_data VALUES
                    (1, 'SPRINT_RACE_RESULT', 'driver-a', 'team-a', 1, NULL, NULL, 8);
                ",
                [],
            )
            .unwrap();

        let result = query_driver_career_highlights(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.coverage.grand_prix_events, 4);
        assert_eq!(result.highest_points_hauls[0].race_points, Some(25.0));
    }

    #[test]
    fn supports_driver_with_no_race_results() {
        let connection = fixture();

        connection
            .execute("INSERT INTO driver VALUES ('driver-b')", [])
            .unwrap();

        let result = query_driver_career_highlights(&connection, "test", "driver-b").unwrap();

        assert_eq!(result.coverage.grand_prix_events, 0);
        assert!(result.greatest_recoveries.is_empty());
        assert!(result.highest_points_hauls.is_empty());
        assert!(result.best_race_finishes.is_empty());
        assert!(result.best_qualifying_results.is_empty());
    }

    #[test]
    fn rejects_unknown_driver() {
        let connection = fixture();

        assert!(query_driver_career_highlights(&connection, "test", "unknown").is_err());
    }

    #[test]
    fn rejects_invalid_driver_identifiers() {
        assert!(validate_driver_id("").is_err());
        assert!(validate_driver_id(&"x".repeat(101)).is_err());
        assert!(validate_driver_id("invalid\nid").is_err());
    }
}
