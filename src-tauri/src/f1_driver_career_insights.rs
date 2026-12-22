use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use tauri::State;

use super::f1_library::F1LibraryState;
use super::f1_library::driver_explorer::open_snapshot_connection;

const MAX_DRIVER_ID_LENGTH: usize = 100;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverCareerInsights {
    pub source_version: String,
    pub driver_id: String,
    pub milestones: Vec<DriverCareerMilestone>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverCareerMilestone {
    pub kind: String,
    pub label: String,
    pub year: i64,
    pub date: Option<String>,
    pub round: Option<i64>,
    pub race_id: Option<i64>,
    pub event_name: Option<String>,
    pub constructor_id: Option<String>,
    pub constructor_name: Option<String>,
    pub result: Option<String>,
    pub points: Option<f64>,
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

fn validate_schema(connection: &Connection) -> Result<(), String> {
    let required_table_count: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM sqlite_master
            WHERE type = 'table'
              AND name IN (
                  'driver',
                  'race',
                  'race_data',
                  'constructor',
                  'season_driver_standing'
              )
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the F1DB career-insights schema: {error}"))?;

    if required_table_count != 5 {
        return Err(
            "The installed F1DB snapshot is missing tables required for career insights.".into(),
        );
    }

    Ok(())
}

fn query_result_milestone(
    connection: &Connection,
    driver_id: &str,
    kind: &str,
    label: &str,
    condition: &str,
    result_expression: &str,
    points_expression: &str,
) -> Result<Option<DriverCareerMilestone>, String> {
    let query = format!(
        "
        SELECT
            r.year,
            r.date,
            r.round,
            r.id,
            r.official_name,
            rd.constructor_id,
            c.full_name,
            {result_expression},
            {points_expression}

        FROM race_data rd

        INNER JOIN race r
            ON r.id = rd.race_id

        LEFT JOIN constructor c
            ON c.id = rd.constructor_id

        WHERE rd.driver_id = ?1
          AND {condition}

        ORDER BY
            r.date ASC,
            r.year ASC,
            r.round ASC,
            r.id ASC

        LIMIT 1
        "
    );

    connection
        .query_row(&query, params![driver_id], |row| {
            Ok(DriverCareerMilestone {
                kind: kind.to_string(),
                label: label.to_string(),
                year: row.get(0)?,
                date: row.get(1)?,
                round: row.get(2)?,
                race_id: row.get(3)?,
                event_name: row.get(4)?,
                constructor_id: row.get(5)?,
                constructor_name: row.get(6)?,
                result: row.get(7)?,
                points: row.get(8)?,
            })
        })
        .optional()
        .map_err(|error| format!("Unable to query the {label} career milestone: {error}"))
}

fn query_first_championship(
    connection: &Connection,
    driver_id: &str,
) -> Result<Option<DriverCareerMilestone>, String> {
    connection
        .query_row(
            "
            SELECT
                sds.year,
                NULL,
                NULL,
                NULL,
                NULL,
                NULL,
                NULL,
                COALESCE(sds.position_text, '1'),
                sds.points

            FROM season_driver_standing sds

            WHERE sds.driver_id = ?1
              AND sds.championship_won = 1

            ORDER BY sds.year ASC
            LIMIT 1
            ",
            params![driver_id],
            |row| {
                Ok(DriverCareerMilestone {
                    kind: "first_championship".into(),
                    label: "First Drivers' Championship".into(),
                    year: row.get(0)?,
                    date: row.get(1)?,
                    round: row.get(2)?,
                    race_id: row.get(3)?,
                    event_name: row.get(4)?,
                    constructor_id: row.get(5)?,
                    constructor_name: row.get(6)?,
                    result: row.get(7)?,
                    points: row.get(8)?,
                })
            },
        )
        .optional()
        .map_err(|error| format!("Unable to query the first championship milestone: {error}"))
}

fn query_driver_career_insights(
    connection: &Connection,
    source_version: &str,
    driver_id: &str,
) -> Result<DriverCareerInsights, String> {
    validate_schema(connection)?;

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

    let mut milestones = Vec::new();

    let definitions = [
        (
            "first_grand_prix_entry",
            "First Grand Prix entry",
            "rd.type = 'RACE_RESULT'",
            "rd.position_text",
            "NULL",
        ),
        (
            "first_points",
            "First championship points",
            "rd.type IN ('RACE_RESULT', 'SPRINT_RACE_RESULT')
             AND rd.race_points > 0",
            "rd.position_text",
            "rd.race_points",
        ),
        (
            "first_podium",
            "First Grand Prix podium",
            "rd.type = 'RACE_RESULT'
             AND rd.position_number BETWEEN 1 AND 3",
            "rd.position_text",
            "rd.race_points",
        ),
        (
            "first_win",
            "First Grand Prix victory",
            "rd.type = 'RACE_RESULT'
             AND rd.position_number = 1",
            "rd.position_text",
            "rd.race_points",
        ),
        (
            "first_pole",
            "First pole position",
            "rd.type = 'RACE_RESULT'
             AND rd.race_pole_position = 1",
            "rd.position_text",
            "rd.race_points",
        ),
    ];

    for (kind, label, condition, result_expression, points_expression) in definitions {
        if let Some(milestone) = query_result_milestone(
            connection,
            driver_id,
            kind,
            label,
            condition,
            result_expression,
            points_expression,
        )? {
            milestones.push(milestone);
        }
    }

    if let Some(milestone) = query_first_championship(connection, driver_id)? {
        milestones.push(milestone);
    }

    let milestone_order = [
        "first_grand_prix_entry",
        "first_points",
        "first_podium",
        "first_win",
        "first_pole",
        "first_championship",
    ];

    milestones.sort_by(|left, right| {
        left.year
            .cmp(&right.year)
            .then_with(|| left.date.cmp(&right.date))
            .then_with(|| left.round.cmp(&right.round))
            .then_with(|| {
                let left_order = milestone_order
                    .iter()
                    .position(|kind| *kind == left.kind)
                    .unwrap_or(usize::MAX);

                let right_order = milestone_order
                    .iter()
                    .position(|kind| *kind == right.kind)
                    .unwrap_or(usize::MAX);

                left_order.cmp(&right_order)
            })
    });

    Ok(DriverCareerInsights {
        source_version: source_version.to_string(),
        driver_id: driver_id.to_string(),
        milestones,
    })
}

#[tauri::command]
pub fn get_f1db_driver_career_insights(
    library: State<'_, F1LibraryState>,
    driver_id: String,
) -> Result<DriverCareerInsights, String> {
    let driver_id = driver_id.trim();

    validate_driver_id(driver_id)?;

    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_driver_career_insights(&connection, &source_version, driver_id)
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
                    driver_id TEXT NOT NULL,
                    constructor_id TEXT,
                    type TEXT NOT NULL,
                    position_number INTEGER,
                    position_text TEXT,
                    race_points REAL,
                    race_pole_position INTEGER
                );

                CREATE TABLE season_driver_standing (
                    year INTEGER NOT NULL,
                    driver_id TEXT NOT NULL,
                    position_text TEXT,
                    points REAL,
                    championship_won INTEGER
                );

                INSERT INTO driver VALUES ('driver-a');

                INSERT INTO constructor VALUES
                    ('team-a', 'Team Alpha'),
                    ('team-b', 'Team Beta');

                INSERT INTO race VALUES
                    (1, 2020, 1, '2020-03-15', 'Opening Grand Prix'),
                    (2, 2020, 2, '2020-03-22', 'Second Grand Prix'),
                    (3, 2020, 3, '2020-03-29', 'Third Grand Prix'),
                    (4, 2021, 1, '2021-03-21', 'Next Season Grand Prix');

                INSERT INTO race_data VALUES
                    (1, 'driver-a', 'team-a', 'RACE_RESULT', 8, '8', 4, 0),
                    (1, 'driver-a', 'team-a', 'SPRINT_RACE_RESULT', 4, '4', 5, 0),
                    (2, 'driver-a', 'team-a', 'RACE_RESULT', 3, '3', 15, 0),
                    (3, 'driver-a', 'team-a', 'RACE_RESULT', 1, '1', 25, 1),
                    (4, 'driver-a', 'team-b', 'RACE_RESULT', 2, '2', 18, 0);

                INSERT INTO season_driver_standing VALUES
                    (2020, 'driver-a', '2', 200, 0),
                    (2021, 'driver-a', '1', 250, 1);
                ",
            )
            .unwrap();

        connection
    }

    #[test]
    fn returns_all_available_milestones_in_chronological_order() {
        let connection = fixture();

        let result = query_driver_career_insights(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.milestones.len(), 6);

        assert_eq!(result.milestones[0].kind, "first_grand_prix_entry");
        assert_eq!(result.milestones[0].year, 2020);
        assert_eq!(result.milestones[0].round, Some(1));

        assert_eq!(result.milestones[1].kind, "first_points");
        assert_eq!(result.milestones[1].race_id, Some(1));
        assert_eq!(result.milestones[1].points, Some(4.0));

        assert_eq!(result.milestones[2].kind, "first_podium");
        assert_eq!(result.milestones[2].race_id, Some(2));

        assert_eq!(result.milestones[3].kind, "first_win");
        assert_eq!(result.milestones[3].race_id, Some(3));

        assert_eq!(result.milestones[4].kind, "first_pole");
        assert_eq!(result.milestones[4].race_id, Some(3));

        assert_eq!(result.milestones[5].kind, "first_championship");
        assert_eq!(result.milestones[5].year, 2021);
    }

    #[test]
    fn includes_sprint_points_in_first_points_milestone_search() {
        let connection = fixture();

        connection
            .execute(
                "
                UPDATE race_data
                SET race_points = 0
                WHERE race_id = 1
                  AND type = 'RACE_RESULT'
                ",
                [],
            )
            .unwrap();

        let result = query_driver_career_insights(&connection, "test", "driver-a").unwrap();

        let first_points = result
            .milestones
            .iter()
            .find(|milestone| milestone.kind == "first_points")
            .unwrap();

        assert_eq!(first_points.race_id, Some(1));
        assert_eq!(first_points.points, Some(5.0));
    }

    #[test]
    fn does_not_infer_podiums_from_non_numeric_positions() {
        let connection = fixture();

        connection
            .execute(
                "
                UPDATE race_data
                SET position_number = NULL,
                    position_text = 'DNF'
                WHERE race_id = 2
                  AND type = 'RACE_RESULT'
                ",
                [],
            )
            .unwrap();

        let result = query_driver_career_insights(&connection, "test", "driver-a").unwrap();

        let first_podium = result
            .milestones
            .iter()
            .find(|milestone| milestone.kind == "first_podium")
            .unwrap();

        assert_eq!(first_podium.race_id, Some(3));
    }

    #[test]
    fn leaves_unavailable_milestones_absent() {
        let connection = fixture();

        connection
            .execute_batch(
                "
                DELETE FROM race_data
                WHERE type = 'RACE_RESULT'
                  AND race_pole_position = 1;

                DELETE FROM season_driver_standing
                WHERE championship_won = 1;
                ",
            )
            .unwrap();

        let result = query_driver_career_insights(&connection, "test", "driver-a").unwrap();

        assert!(
            !result
                .milestones
                .iter()
                .any(|milestone| milestone.kind == "first_pole")
        );

        assert!(
            !result
                .milestones
                .iter()
                .any(|milestone| milestone.kind == "first_championship")
        );
    }

    #[test]
    fn rejects_unknown_driver() {
        let connection = fixture();

        assert!(query_driver_career_insights(&connection, "test", "unknown").is_err());
    }

    #[test]
    fn rejects_invalid_driver_identifiers() {
        assert!(validate_driver_id("").is_err());
        assert!(validate_driver_id(&"x".repeat(101)).is_err());
        assert!(validate_driver_id("invalid\nid").is_err());
    }
}
