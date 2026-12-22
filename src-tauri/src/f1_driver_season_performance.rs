use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::State;

use super::f1_library::F1LibraryState;
use super::f1_library::driver_explorer::open_snapshot_connection;

const MAX_DRIVER_ID_LENGTH: usize = 100;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverSeasonPerformance {
    pub source_version: String,
    pub driver_id: String,
    pub coverage: DriverSeasonPerformanceCoverage,
    pub seasons: Vec<DriverSeasonPerformanceRecord>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverSeasonPerformanceCoverage {
    pub total_seasons: i64,
    pub seasons_with_qualifying: i64,
    pub seasons_with_race_results: i64,
    pub seasons_with_grid_positions: i64,
    pub seasons_with_constructor_data: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverSeasonPerformanceRecord {
    pub year: i64,
    pub championship_position: Option<i64>,
    pub championship_position_text: Option<String>,
    pub championship_won: bool,
    pub race_entries: i64,
    pub race_starts: i64,
    pub race_wins: i64,
    pub podiums: i64,
    pub points: f64,
    pub pole_positions: i64,
    pub fastest_laps: i64,
    pub qualifying_events: i64,
    pub race_result_events: i64,
    pub grid_position_events: i64,
    pub average_qualifying_position: Option<f64>,
    pub average_grid_position: Option<f64>,
    pub average_finish_position: Option<f64>,
    pub average_positions_gained: Option<f64>,
    pub constructors: Vec<DriverConstructorSeasonPerformance>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverConstructorSeasonPerformance {
    pub constructor_id: String,
    pub constructor_name: String,
    pub qualifying_events: i64,
    pub race_result_events: i64,
    pub grid_position_events: i64,
    pub average_qualifying_position: Option<f64>,
    pub average_grid_position: Option<f64>,
    pub average_finish_position: Option<f64>,
    pub average_positions_gained: Option<f64>,
    pub race_wins: i64,
    pub podiums: i64,
    pub points: f64,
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

fn validate_season_schema(connection: &Connection) -> Result<(), String> {
    let required_table_count: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM sqlite_master
            WHERE type = 'table'
              AND name IN (
                  'driver',
                  'season_driver',
                  'season_driver_standing',
                  'race',
                  'race_data',
                  'constructor'
              )
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| {
            format!("Unable to inspect the F1DB season-performance schema: {error}")
        })?;

    if required_table_count != 6 {
        return Err(
            "The installed F1DB snapshot is missing tables required for season performance.".into(),
        );
    }

    Ok(())
}

fn query_constructor_seasons(
    connection: &Connection,
    driver_id: &str,
) -> Result<Vec<(i64, DriverConstructorSeasonPerformance)>, String> {
    let mut statement = connection
        .prepare(
            "
            WITH event_results AS (
                SELECT
                    r.year,
                    rd.race_id,
                    rd.constructor_id,

                    MAX(CASE
                        WHEN rd.type = 'QUALIFYING_RESULT'
                        THEN rd.position_number
                    END) AS qualifying_position,

                    MAX(CASE
                        WHEN rd.type = 'RACE_RESULT'
                        THEN rd.race_grid_position_number
                    END) AS grid_position,

                    MAX(CASE
                        WHEN rd.type = 'RACE_RESULT'
                        THEN rd.position_number
                    END) AS finish_position,

                    MAX(CASE
                        WHEN rd.type = 'RACE_RESULT'
                        THEN rd.race_positions_gained
                    END) AS positions_gained,

                    SUM(CASE
                        WHEN rd.type IN (
                            'RACE_RESULT',
                            'SPRINT_RACE_RESULT'
                        )
                        THEN COALESCE(rd.race_points, 0)
                        ELSE 0
                    END) AS constructor_points

                FROM race_data rd
                INNER JOIN race r
                    ON r.id = rd.race_id

                WHERE rd.driver_id = ?1
                  AND rd.type IN (
                      'QUALIFYING_RESULT',
                      'RACE_RESULT',
                      'SPRINT_RACE_RESULT'
                  )
                  AND rd.constructor_id IS NOT NULL

                GROUP BY
                    r.year,
                    rd.race_id,
                    rd.constructor_id
            )

            SELECT
                event_results.year,
                c.id,
                c.full_name,

                SUM(CASE
                    WHEN event_results.qualifying_position IS NOT NULL
                    THEN 1 ELSE 0
                END),

                SUM(CASE
                    WHEN event_results.finish_position IS NOT NULL
                    THEN 1 ELSE 0
                END),

                SUM(CASE
                    WHEN event_results.grid_position IS NOT NULL
                    THEN 1 ELSE 0
                END),

                AVG(event_results.qualifying_position),
                AVG(event_results.grid_position),
                AVG(event_results.finish_position),
                AVG(event_results.positions_gained),

                SUM(CASE
                    WHEN event_results.finish_position = 1
                    THEN 1 ELSE 0
                END),

                SUM(CASE
                    WHEN event_results.finish_position BETWEEN 1 AND 3
                    THEN 1 ELSE 0
                END),

                COALESCE(SUM(event_results.constructor_points), 0)

            FROM event_results

            INNER JOIN constructor c
                ON c.id = event_results.constructor_id

            GROUP BY
                event_results.year,
                c.id,
                c.full_name

            ORDER BY
                event_results.year ASC,
                c.full_name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| {
            format!("Unable to prepare constructor season-performance query: {error}")
        })?;

    let results = statement
        .query_map(params![driver_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                DriverConstructorSeasonPerformance {
                    constructor_id: row.get(1)?,
                    constructor_name: row.get(2)?,
                    qualifying_events: row.get(3)?,
                    race_result_events: row.get(4)?,
                    grid_position_events: row.get(5)?,
                    average_qualifying_position: row.get(6)?,
                    average_grid_position: row.get(7)?,
                    average_finish_position: row.get(8)?,
                    average_positions_gained: row.get(9)?,
                    race_wins: row.get(10)?,
                    podiums: row.get(11)?,
                    points: row.get(12)?,
                },
            ))
        })
        .map_err(|error| {
            format!("Unable to query constructor season-performance records: {error}")
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            format!("Unable to read constructor season-performance records: {error}")
        })?;

    Ok(results)
}

fn query_driver_season_performance(
    connection: &Connection,
    source_version: &str,
    driver_id: &str,
) -> Result<DriverSeasonPerformance, String> {
    validate_season_schema(connection)?;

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

    let constructor_results = query_constructor_seasons(connection, driver_id)?;

    let mut constructors_by_year =
        std::collections::BTreeMap::<i64, Vec<DriverConstructorSeasonPerformance>>::new();

    for (year, constructor) in constructor_results {
        constructors_by_year
            .entry(year)
            .or_default()
            .push(constructor);
    }

    let mut statement = connection
        .prepare(
            "
            WITH event_results AS (
                SELECT
                    r.year,
                    rd.race_id,

                    MAX(CASE
                        WHEN rd.type = 'QUALIFYING_RESULT'
                        THEN rd.position_number
                    END) AS qualifying_position,

                    MAX(CASE
                        WHEN rd.type = 'RACE_RESULT'
                        THEN rd.race_grid_position_number
                    END) AS grid_position,

                    MAX(CASE
                        WHEN rd.type = 'RACE_RESULT'
                        THEN rd.position_number
                    END) AS finish_position,

                    MAX(CASE
                        WHEN rd.type = 'RACE_RESULT'
                        THEN rd.race_positions_gained
                    END) AS positions_gained

                FROM race_data rd
                INNER JOIN race r
                    ON r.id = rd.race_id

                WHERE rd.driver_id = ?1
                  AND rd.type IN (
                      'QUALIFYING_RESULT',
                      'RACE_RESULT'
                  )

                GROUP BY
                    r.year,
                    rd.race_id
            ),

            event_aggregates AS (
                SELECT
                    year,

                    SUM(CASE
                        WHEN qualifying_position IS NOT NULL
                        THEN 1 ELSE 0
                    END) AS qualifying_events,

                    SUM(CASE
                        WHEN finish_position IS NOT NULL
                        THEN 1 ELSE 0
                    END) AS race_result_events,

                    SUM(CASE
                        WHEN grid_position IS NOT NULL
                        THEN 1 ELSE 0
                    END) AS grid_position_events,

                    AVG(qualifying_position) AS average_qualifying_position,
                    AVG(grid_position) AS average_grid_position,
                    AVG(finish_position) AS average_finish_position,
                    AVG(positions_gained) AS average_positions_gained

                FROM event_results
                GROUP BY year
            )

            SELECT
                sd.year,

                COALESCE(sds.position_number, sd.position_number),
                COALESCE(sds.position_text, sd.position_text),
                COALESCE(sds.championship_won, 0),

                sd.total_race_entries,
                sd.total_race_starts,
                sd.total_race_wins,
                sd.total_podiums,
                COALESCE(sds.points, sd.total_points),
                sd.total_pole_positions,
                sd.total_fastest_laps,

                COALESCE(ea.qualifying_events, 0),
                COALESCE(ea.race_result_events, 0),
                COALESCE(ea.grid_position_events, 0),

                ea.average_qualifying_position,
                ea.average_grid_position,
                ea.average_finish_position,
                ea.average_positions_gained

            FROM season_driver sd

            LEFT JOIN season_driver_standing sds
                ON sds.year = sd.year
               AND sds.driver_id = sd.driver_id

            LEFT JOIN event_aggregates ea
                ON ea.year = sd.year

            WHERE sd.driver_id = ?1
            ORDER BY sd.year ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare driver season-performance query: {error}"))?;

    let mut seasons = statement
        .query_map(params![driver_id], |row| {
            let year: i64 = row.get(0)?;

            Ok((
                year,
                DriverSeasonPerformanceRecord {
                    year,
                    championship_position: row.get(1)?,
                    championship_position_text: row.get(2)?,
                    championship_won: row.get::<_, i64>(3)? != 0,
                    race_entries: row.get(4)?,
                    race_starts: row.get(5)?,
                    race_wins: row.get(6)?,
                    podiums: row.get(7)?,
                    points: row.get(8)?,
                    pole_positions: row.get(9)?,
                    fastest_laps: row.get(10)?,
                    qualifying_events: row.get(11)?,
                    race_result_events: row.get(12)?,
                    grid_position_events: row.get(13)?,
                    average_qualifying_position: row.get(14)?,
                    average_grid_position: row.get(15)?,
                    average_finish_position: row.get(16)?,
                    average_positions_gained: row.get(17)?,
                    constructors: Vec::new(),
                },
            ))
        })
        .map_err(|error| format!("Unable to query driver season-performance records: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read driver season-performance records: {error}"))?;

    for (year, season) in &mut seasons {
        season.constructors = constructors_by_year.remove(year).unwrap_or_default();
    }

    let seasons: Vec<DriverSeasonPerformanceRecord> =
        seasons.into_iter().map(|(_, season)| season).collect();

    let total_seasons = seasons.len() as i64;

    let seasons_with_qualifying = seasons
        .iter()
        .filter(|season| season.qualifying_events > 0)
        .count() as i64;

    let seasons_with_race_results = seasons
        .iter()
        .filter(|season| season.race_result_events > 0)
        .count() as i64;

    let seasons_with_grid_positions = seasons
        .iter()
        .filter(|season| season.grid_position_events > 0)
        .count() as i64;

    let seasons_with_constructor_data = seasons
        .iter()
        .filter(|season| !season.constructors.is_empty())
        .count() as i64;

    Ok(DriverSeasonPerformance {
        source_version: source_version.to_string(),
        driver_id: driver_id.to_string(),
        coverage: DriverSeasonPerformanceCoverage {
            total_seasons,
            seasons_with_qualifying,
            seasons_with_race_results,
            seasons_with_grid_positions,
            seasons_with_constructor_data,
        },
        seasons,
    })
}

#[tauri::command]
pub fn get_f1db_driver_season_performance(
    library: State<'_, F1LibraryState>,
    driver_id: String,
) -> Result<DriverSeasonPerformance, String> {
    let driver_id = driver_id.trim();

    validate_driver_id(driver_id)?;

    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_driver_season_performance(&connection, &source_version, driver_id)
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

                CREATE TABLE season_driver (
                    year INTEGER NOT NULL,
                    driver_id TEXT NOT NULL,
                    position_number INTEGER,
                    position_text TEXT,
                    total_race_entries INTEGER NOT NULL,
                    total_race_starts INTEGER NOT NULL,
                    total_race_wins INTEGER NOT NULL,
                    total_podiums INTEGER NOT NULL,
                    total_points REAL NOT NULL,
                    total_pole_positions INTEGER NOT NULL,
                    total_fastest_laps INTEGER NOT NULL
                );

                CREATE TABLE season_driver_standing (
                    year INTEGER NOT NULL,
                    driver_id TEXT NOT NULL,
                    position_number INTEGER,
                    position_text TEXT,
                    points REAL,
                    championship_won INTEGER
                );

                CREATE TABLE race (
                    id INTEGER PRIMARY KEY,
                    year INTEGER NOT NULL
                );

                CREATE TABLE race_data (
                    race_id INTEGER NOT NULL,
                    driver_id TEXT NOT NULL,
                    constructor_id TEXT,
                    type TEXT NOT NULL,
                    position_number INTEGER,
                    race_grid_position_number INTEGER,
                    race_positions_gained INTEGER,
                    race_points REAL
                );

                CREATE TABLE constructor (
                    id TEXT PRIMARY KEY,
                    full_name TEXT NOT NULL
                );

                INSERT INTO driver VALUES ('driver-a');

                INSERT INTO constructor VALUES
                    ('team-a', 'Team Alpha'),
                    ('team-b', 'Team Beta');

                INSERT INTO season_driver VALUES
                    (2024, 'driver-a', 2, '2', 10, 10, 2, 5, 180, 1, 2),
                    (2025, 'driver-a', 1, '1', 12, 12, 5, 8, 250, 3, 4);

                INSERT INTO season_driver_standing VALUES
                    (2024, 'driver-a', 2, '2', 180, 0),
                    (2025, 'driver-a', 1, '1', 250, 1);

                INSERT INTO race VALUES
                    (1, 2024),
                    (2, 2024),
                    (3, 2025);

                INSERT INTO race_data VALUES
                    (1, 'driver-a', 'team-a', 'QUALIFYING_RESULT', 3, NULL, NULL, NULL),
                    (1, 'driver-a', 'team-a', 'RACE_RESULT', 2, 3, 1, 18),
                    (1, 'driver-a', 'team-a', 'SPRINT_RACE_RESULT', 1, NULL, NULL, 3),
                    (2, 'driver-a', 'team-a', 'QUALIFYING_RESULT', 1, NULL, NULL, NULL),
                    (2, 'driver-a', 'team-a', 'RACE_RESULT', 1, 1, 0, 25),
                    (3, 'driver-a', 'team-b', 'QUALIFYING_RESULT', 2, NULL, NULL, NULL),
                    (3, 'driver-a', 'team-b', 'RACE_RESULT', 1, 2, 1, 25);
                ",
            )
            .unwrap();

        connection
    }

    #[test]
    fn returns_seasons_in_chronological_order() {
        let connection = fixture();

        let result = query_driver_season_performance(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.seasons.len(), 2);
        assert_eq!(result.seasons[0].year, 2024);
        assert_eq!(result.seasons[1].year, 2025);
    }

    #[test]
    fn uses_official_season_standings_and_totals() {
        let connection = fixture();

        let result = query_driver_season_performance(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.seasons[0].championship_position, Some(2));
        assert_eq!(result.seasons[0].points, 180.0);
        assert!(!result.seasons[0].championship_won);

        assert_eq!(result.seasons[1].championship_position, Some(1));
        assert_eq!(result.seasons[1].points, 250.0);
        assert!(result.seasons[1].championship_won);
    }

    #[test]
    fn calculates_event_position_averages_from_grand_prix_results_only() {
        let connection = fixture();

        let result = query_driver_season_performance(&connection, "test", "driver-a").unwrap();

        let season = &result.seasons[0];

        assert_eq!(season.qualifying_events, 2);
        assert_eq!(season.race_result_events, 2);
        assert_eq!(season.grid_position_events, 2);
        assert_eq!(season.average_qualifying_position, Some(2.0));
        assert_eq!(season.average_grid_position, Some(2.0));
        assert_eq!(season.average_finish_position, Some(1.5));
        assert_eq!(season.average_positions_gained, Some(0.5));
    }

    #[test]
    fn includes_sprint_points_in_constructor_total_without_changing_gp_metrics() {
        let connection = fixture();

        let result = query_driver_season_performance(&connection, "test", "driver-a").unwrap();

        let season = &result.seasons[0];
        let constructor = &season.constructors[0];

        // Grand Prix points: 18 + 25. Sprint points: 3.
        assert_eq!(constructor.points, 46.0);

        // Sprint result must not become another Grand Prix event or win.
        assert_eq!(constructor.race_result_events, 2);
        assert_eq!(constructor.race_wins, 1);
        assert_eq!(constructor.podiums, 2);
        assert_eq!(constructor.average_finish_position, Some(1.5));
    }

    #[test]
    fn separates_constructor_performance_within_a_season() {
        let connection = fixture();

        let result = query_driver_season_performance(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.seasons[0].constructors.len(), 1);
        assert_eq!(result.seasons[0].constructors[0].constructor_id, "team-a");

        assert_eq!(result.seasons[1].constructors.len(), 1);
        assert_eq!(result.seasons[1].constructors[0].constructor_id, "team-b");
    }

    #[test]
    fn reports_coverage_without_inventing_missing_results() {
        let connection = fixture();

        let result = query_driver_season_performance(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.coverage.total_seasons, 2);
        assert_eq!(result.coverage.seasons_with_qualifying, 2);
        assert_eq!(result.coverage.seasons_with_race_results, 2);
        assert_eq!(result.coverage.seasons_with_grid_positions, 2);
        assert_eq!(result.coverage.seasons_with_constructor_data, 2);
    }

    #[test]
    fn rejects_unknown_driver() {
        let connection = fixture();

        assert!(query_driver_season_performance(&connection, "test", "unknown").is_err());
    }

    #[test]
    fn rejects_invalid_driver_identifiers() {
        assert!(validate_driver_id("").is_err());
        assert!(validate_driver_id(&"x".repeat(101)).is_err());
        assert!(validate_driver_id("invalid\nid").is_err());
    }
}
