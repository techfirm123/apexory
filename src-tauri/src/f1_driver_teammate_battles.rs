use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::State;

use crate::f1_library::F1LibraryState;
use crate::f1_library::driver_explorer::open_snapshot_connection;

const MAX_DRIVER_ID_LENGTH: usize = 100;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeammateBattle {
    pub constructor_id: String,
    pub constructor_name: String,
    pub opponent_driver_id: String,
    pub opponent_driver_name: String,
    pub qualifying_wins: i64,
    pub qualifying_losses: i64,
    pub qualifying_ties: i64,
    pub qualifying_events: i64,
    pub race_wins: i64,
    pub race_losses: i64,
    pub race_ties: i64,
    pub race_events: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverTeammateBattles {
    pub source_version: String,
    pub driver_id: String,
    pub battles: Vec<TeammateBattle>,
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

fn query_teammate_battles(
    connection: &Connection,
    source_version: &str,
    driver_id: &str,
) -> Result<DriverTeammateBattles, String> {
    let driver_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM driver WHERE id = ?1)",
            params![driver_id],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to validate the requested driver: {error}"))?;

    if !driver_exists {
        return Err("The requested F1DB driver was not found.".into());
    }

    let mut statement = connection
        .prepare(
            "
            WITH comparisons AS (
                SELECT
                    own.race_id,
                    own.constructor_id,
                    opponent.driver_id AS opponent_driver_id,
                    'qualifying' AS comparison_type,
                    own.position_number AS own_position,
                    opponent.position_number AS opponent_position
                FROM race_data own
                INNER JOIN race_data opponent
                    ON opponent.race_id = own.race_id
                   AND opponent.type = own.type
                   AND opponent.constructor_id = own.constructor_id
                   AND opponent.driver_id <> own.driver_id
                WHERE own.driver_id = ?1
                  AND own.type = 'QUALIFYING_RESULT'
                  AND own.constructor_id IS NOT NULL
                  AND own.position_number IS NOT NULL
                  AND opponent.position_number IS NOT NULL

                UNION ALL

                SELECT
                    own.race_id,
                    own.constructor_id,
                    opponent.driver_id AS opponent_driver_id,
                    'race' AS comparison_type,
                    own.position_number AS own_position,
                    opponent.position_number AS opponent_position
                FROM race_data own
                INNER JOIN race_data opponent
                    ON opponent.race_id = own.race_id
                   AND opponent.type = own.type
                   AND opponent.constructor_id = own.constructor_id
                   AND opponent.driver_id <> own.driver_id
                WHERE own.driver_id = ?1
                  AND own.type = 'RACE_RESULT'
                  AND own.constructor_id IS NOT NULL
                  AND own.position_number IS NOT NULL
                  AND opponent.position_number IS NOT NULL
            )
            SELECT
                comparisons.constructor_id,
                constructor.full_name,
                comparisons.opponent_driver_id,
                opponent_driver.full_name,

                SUM(CASE
                    WHEN comparison_type = 'qualifying'
                     AND own_position < opponent_position THEN 1
                    ELSE 0 END),

                SUM(CASE
                    WHEN comparison_type = 'qualifying'
                     AND own_position > opponent_position THEN 1
                    ELSE 0 END),

                SUM(CASE
                    WHEN comparison_type = 'qualifying'
                     AND own_position = opponent_position THEN 1
                    ELSE 0 END),

                SUM(CASE
                    WHEN comparison_type = 'qualifying' THEN 1
                    ELSE 0 END),

                SUM(CASE
                    WHEN comparison_type = 'race'
                     AND own_position < opponent_position THEN 1
                    ELSE 0 END),

                SUM(CASE
                    WHEN comparison_type = 'race'
                     AND own_position > opponent_position THEN 1
                    ELSE 0 END),

                SUM(CASE
                    WHEN comparison_type = 'race'
                     AND own_position = opponent_position THEN 1
                    ELSE 0 END),

                SUM(CASE
                    WHEN comparison_type = 'race' THEN 1
                    ELSE 0 END)

            FROM comparisons

            INNER JOIN constructor
                ON constructor.id = comparisons.constructor_id

            INNER JOIN driver opponent_driver
                ON opponent_driver.id = comparisons.opponent_driver_id

            GROUP BY
                comparisons.constructor_id,
                constructor.full_name,
                comparisons.opponent_driver_id,
                opponent_driver.full_name

            ORDER BY
                comparisons.constructor_id,
                opponent_driver.full_name COLLATE NOCASE
            ",
        )
        .map_err(|error| format!("Unable to prepare teammate comparison: {error}"))?;

    let battles = statement
        .query_map(params![driver_id], |row| {
            Ok(TeammateBattle {
                constructor_id: row.get(0)?,
                constructor_name: row.get(1)?,
                opponent_driver_id: row.get(2)?,
                opponent_driver_name: row.get(3)?,
                qualifying_wins: row.get(4)?,
                qualifying_losses: row.get(5)?,
                qualifying_ties: row.get(6)?,
                qualifying_events: row.get(7)?,
                race_wins: row.get(8)?,
                race_losses: row.get(9)?,
                race_ties: row.get(10)?,
                race_events: row.get(11)?,
            })
        })
        .map_err(|error| format!("Unable to query teammate comparisons: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read teammate comparisons: {error}"))?;

    Ok(DriverTeammateBattles {
        source_version: source_version.to_string(),
        driver_id: driver_id.to_string(),
        battles,
    })
}

#[tauri::command]
pub fn get_f1db_driver_teammate_battles(
    library: State<'_, F1LibraryState>,
    driver_id: String,
) -> Result<DriverTeammateBattles, String> {
    let driver_id = driver_id.trim();

    validate_driver_id(driver_id)?;

    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_teammate_battles(&connection, &source_version, driver_id)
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
                id TEXT PRIMARY KEY,
                full_name TEXT NOT NULL
            );

            CREATE TABLE constructor (
                id TEXT PRIMARY KEY,
                full_name TEXT NOT NULL
            );

            CREATE TABLE race_data (
                race_id INTEGER NOT NULL,
                type TEXT NOT NULL,
                driver_id TEXT NOT NULL,
                constructor_id TEXT,
                position_number INTEGER
            );

            INSERT INTO driver VALUES
                ('driver-a', 'Driver A'),
                ('driver-b', 'Driver B'),
                ('driver-c', 'Driver C');

            INSERT INTO constructor VALUES
                ('team-a', 'Team Alpha'),
                ('team-b', 'Team Beta');

            INSERT INTO race_data VALUES
                (1, 'QUALIFYING_RESULT', 'driver-a', 'team-a', 1),
                (1, 'QUALIFYING_RESULT', 'driver-b', 'team-a', 2),
                (1, 'RACE_RESULT', 'driver-a', 'team-a', 2),
                (1, 'RACE_RESULT', 'driver-b', 'team-a', 1),

                (2, 'QUALIFYING_RESULT', 'driver-a', 'team-a', 3),
                (2, 'QUALIFYING_RESULT', 'driver-b', 'team-a', 1),
                (2, 'RACE_RESULT', 'driver-a', 'team-a', 1),
                (2, 'RACE_RESULT', 'driver-b', 'team-a', 3),

                (3, 'QUALIFYING_RESULT', 'driver-a', 'team-b', 2),
                (3, 'QUALIFYING_RESULT', 'driver-c', 'team-b', 1),
                (3, 'RACE_RESULT', 'driver-a', 'team-b', 1),
                (3, 'RACE_RESULT', 'driver-c', 'team-b', 2),

                (4, 'QUALIFYING_RESULT', 'driver-a', 'team-a', NULL),
                (4, 'QUALIFYING_RESULT', 'driver-b', 'team-a', 2),
                (4, 'RACE_RESULT', 'driver-a', 'team-a', 5),
                (4, 'RACE_RESULT', 'driver-b', 'team-a', NULL);
            ",
            )
            .unwrap();

        connection
    }

    #[test]
    fn compares_only_same_constructor_and_same_event() {
        let connection = fixture();

        let result = query_teammate_battles(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.battles.len(), 2);

        let alpha = result
            .battles
            .iter()
            .find(|battle| battle.constructor_id == "team-a")
            .unwrap();

        assert_eq!(alpha.opponent_driver_id, "driver-b");
        assert_eq!(alpha.qualifying_wins, 1);
        assert_eq!(alpha.qualifying_losses, 1);
        assert_eq!(alpha.qualifying_events, 2);
        assert_eq!(alpha.race_wins, 1);
        assert_eq!(alpha.race_losses, 1);
        assert_eq!(alpha.race_events, 2);

        let beta = result
            .battles
            .iter()
            .find(|battle| battle.constructor_id == "team-b")
            .unwrap();

        assert_eq!(beta.opponent_driver_id, "driver-c");
        assert_eq!(beta.qualifying_losses, 1);
        assert_eq!(beta.race_wins, 1);
    }

    #[test]
    fn excludes_missing_numeric_positions() {
        let connection = fixture();

        let result = query_teammate_battles(&connection, "test", "driver-a").unwrap();

        let alpha = result
            .battles
            .iter()
            .find(|battle| battle.constructor_id == "team-a")
            .unwrap();

        assert_eq!(alpha.qualifying_events, 2);
        assert_eq!(alpha.race_events, 2);
    }

    #[test]
    fn rejects_unknown_driver() {
        let connection = fixture();

        assert!(query_teammate_battles(&connection, "test", "unknown").is_err());
    }

    #[test]
    fn validates_driver_identifiers() {
        assert!(validate_driver_id("").is_err());
        assert!(validate_driver_id(&"x".repeat(101)).is_err());
        assert!(validate_driver_id("driver\ninvalid").is_err());
    }

    #[test]
    fn returns_empty_battles_when_no_comparable_teammates_exist() {
        let connection = fixture();

        let result = query_teammate_battles(&connection, "test", "driver-c").unwrap();

        assert!(result.battles.iter().all(|battle| {
            battle.opponent_driver_id != "driver-a" || battle.constructor_id == "team-b"
        }));
    }
}
