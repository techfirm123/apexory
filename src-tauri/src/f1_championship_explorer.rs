use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::Serialize;
use tauri::{AppHandle, Manager};

const SNAPSHOT_FILE_NAME: &str = "f1db.sqlite3";
const LIBRARY_DATABASE_NAME: &str = "f1-library.sqlite3";
const DATASET_KEY: &str = "historical-sqlite-database";

const REQUIRED_TABLES: [&str; 11] = [
    "season",
    "race",
    "driver",
    "country",
    "constructor",
    "engine_manufacturer",
    "season_driver_standing",
    "season_constructor_standing",
    "season_driver",
    "season_constructor",
    "season_entrant_driver",
];

// ============================================================
// DATA CONTRACTS
// ============================================================

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionshipSeasons {
    pub source_version: String,
    pub seasons: Vec<ChampionshipSeasonOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionshipSeasonOption {
    pub year: i64,
    pub race_count: i64,
    pub driver_entries: i64,
    pub constructor_entries: i64,
    pub driver_champion_recorded: bool,
    pub constructor_champion_recorded: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionshipDriverStanding {
    pub position_display_order: i64,
    pub position_number: Option<i64>,
    pub position_text: String,

    pub driver_id: String,
    pub driver_name: String,
    pub driver_full_name: String,
    pub abbreviation: String,
    pub permanent_number: Option<String>,
    pub nationality: Option<String>,
    pub constructor_names: Option<String>,

    pub points: f64,
    pub championship_won: bool,

    pub race_starts: i64,
    pub race_wins: i64,
    pub podiums: i64,
    pub pole_positions: i64,
    pub fastest_laps: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionshipConstructorStanding {
    pub position_display_order: i64,
    pub position_number: Option<i64>,
    pub position_text: String,

    pub constructor_id: String,
    pub constructor_name: String,
    pub constructor_full_name: String,
    pub country: Option<String>,

    pub engine_manufacturer_id: String,
    pub engine_manufacturer_name: Option<String>,

    pub points: f64,
    pub championship_won: bool,

    pub race_starts: i64,
    pub race_wins: i64,
    pub podiums: i64,
    pub pole_positions: i64,
    pub fastest_laps: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionshipSeasonData {
    pub source_version: String,
    pub year: i64,
    pub race_count: i64,
    pub driver_standings: Vec<ChampionshipDriverStanding>,
    pub constructor_standings: Vec<ChampionshipConstructorStanding>,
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

    let snapshot_connection = Connection::open_with_flags(
        &canonical_snapshot,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| format!("Unable to open F1DB in read-only mode: {error}"))?;

    snapshot_connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(|error| format!("Unable to configure the F1DB read timeout: {error}"))?;

    snapshot_connection
        .execute_batch(
            "
            PRAGMA query_only = ON;
            PRAGMA trusted_schema = OFF;
            ",
        )
        .map_err(|error| format!("Unable to enforce read-only F1DB access: {error}"))?;

    let required_table_count: i64 = snapshot_connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM sqlite_master
            WHERE type = 'table'
              AND name IN (
                'season',
                'race',
                'driver',
                'country',
                'constructor',
                'engine_manufacturer',
                'season_driver_standing',
                'season_constructor_standing',
                'season_driver',
                'season_constructor',
                'season_entrant_driver'
              )
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the installed F1DB schema: {error}"))?;

    if required_table_count != REQUIRED_TABLES.len() as i64 {
        return Err(
            "The installed F1DB snapshot is missing tables required by Championship Explorer."
                .into(),
        );
    }

    Ok((snapshot_connection, source_version))
}

// ============================================================
// SEASON INDEX
// ============================================================

fn query_championship_seasons(
    connection: &Connection,
    source_version: &str,
) -> Result<ChampionshipSeasons, String> {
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
                    FROM season_driver_standing ds
                    WHERE ds.year = s.year
                ) AS driver_entries,

                (
                    SELECT COUNT(*)
                    FROM season_constructor_standing cs
                    WHERE cs.year = s.year
                ) AS constructor_entries,

                EXISTS (
                    SELECT 1
                    FROM season_driver_standing ds
                    WHERE ds.year = s.year
                      AND ds.championship_won = 1
                ) AS driver_champion_recorded,

                EXISTS (
                    SELECT 1
                    FROM season_constructor_standing cs
                    WHERE cs.year = s.year
                      AND cs.championship_won = 1
                ) AS constructor_champion_recorded

            FROM season s
            ORDER BY s.year DESC
            ",
        )
        .map_err(|error| format!("Unable to prepare the championship season query: {error}"))?;

    let rows = statement
        .query_map([], |row| {
            Ok(ChampionshipSeasonOption {
                year: row.get(0)?,
                race_count: row.get(1)?,
                driver_entries: row.get(2)?,
                constructor_entries: row.get(3)?,
                driver_champion_recorded: row.get(4)?,
                constructor_champion_recorded: row.get(5)?,
            })
        })
        .map_err(|error| format!("Unable to query championship seasons: {error}"))?;

    let mut seasons = Vec::new();

    for row in rows {
        seasons
            .push(row.map_err(|error| format!("Unable to read a championship season: {error}"))?);
    }

    Ok(ChampionshipSeasons {
        source_version: source_version.to_string(),
        seasons,
    })
}

// ============================================================
// DRIVER STANDINGS
// ============================================================

fn query_driver_standings(
    connection: &Connection,
    year: i64,
) -> Result<Vec<ChampionshipDriverStanding>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                standing.position_display_order,
                standing.position_number,
                standing.position_text,

                d.id,
                d.name,
                d.full_name,
                d.abbreviation,
                d.permanent_number,

                nationality.name,

                NULLIF(
                    (
                        SELECT group_concat(team.team_name, ' · ')
                        FROM (
                            SELECT DISTINCT c.full_name AS team_name
                            FROM season_entrant_driver sed
                            INNER JOIN constructor c
                                ON c.id = sed.constructor_id
                            WHERE sed.year = standing.year
                              AND sed.driver_id = standing.driver_id
                              AND sed.test_driver = 0
                            ORDER BY c.full_name COLLATE NOCASE
                        ) AS team
                    ),
                    ''
                ) AS constructor_names,

                standing.points,
                standing.championship_won,

                COALESCE(stats.total_race_starts, 0),
                COALESCE(stats.total_race_wins, 0),
                COALESCE(stats.total_podiums, 0),
                COALESCE(stats.total_pole_positions, 0),
                COALESCE(stats.total_fastest_laps, 0)

            FROM season_driver_standing standing

            INNER JOIN driver d
                ON d.id = standing.driver_id

            LEFT JOIN country nationality
                ON nationality.id = d.nationality_country_id

            LEFT JOIN season_driver stats
                ON stats.year = standing.year
               AND stats.driver_id = standing.driver_id

            WHERE standing.year = ?1

            ORDER BY
                standing.position_display_order ASC,
                d.full_name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare the driver championship query: {error}"))?;

    let rows = statement
        .query_map(params![year], |row| {
            Ok(ChampionshipDriverStanding {
                position_display_order: row.get(0)?,
                position_number: row.get(1)?,
                position_text: row.get(2)?,

                driver_id: row.get(3)?,
                driver_name: row.get(4)?,
                driver_full_name: row.get(5)?,
                abbreviation: row.get(6)?,
                permanent_number: row.get(7)?,

                nationality: row.get(8)?,
                constructor_names: row.get(9)?,

                points: row.get(10)?,
                championship_won: row.get(11)?,

                race_starts: row.get(12)?,
                race_wins: row.get(13)?,
                podiums: row.get(14)?,
                pole_positions: row.get(15)?,
                fastest_laps: row.get(16)?,
            })
        })
        .map_err(|error| format!("Unable to query driver championship standings: {error}"))?;

    let mut standings = Vec::new();

    for row in rows {
        standings.push(
            row.map_err(|error| format!("Unable to read a driver championship entry: {error}"))?,
        );
    }

    Ok(standings)
}

// ============================================================
// CONSTRUCTOR STANDINGS
// ============================================================

fn query_constructor_standings(
    connection: &Connection,
    year: i64,
) -> Result<Vec<ChampionshipConstructorStanding>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                standing.position_display_order,
                standing.position_number,
                standing.position_text,

                c.id,
                c.name,
                c.full_name,
                country.name,

                standing.engine_manufacturer_id,
                em.name,

                standing.points,
                standing.championship_won,

                COALESCE(stats.total_race_starts, 0),
                COALESCE(stats.total_race_wins, 0),
                COALESCE(stats.total_podiums, 0),
                COALESCE(stats.total_pole_positions, 0),
                COALESCE(stats.total_fastest_laps, 0)

            FROM season_constructor_standing standing

            INNER JOIN constructor c
                ON c.id = standing.constructor_id

            LEFT JOIN country
                ON country.id = c.country_id

            LEFT JOIN engine_manufacturer em
                ON em.id = standing.engine_manufacturer_id

            LEFT JOIN season_constructor stats
                ON stats.year = standing.year
               AND stats.constructor_id = standing.constructor_id

            WHERE standing.year = ?1

            ORDER BY
                standing.position_display_order ASC,
                c.full_name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| {
            format!("Unable to prepare the constructor championship query: {error}")
        })?;

    let rows = statement
        .query_map(params![year], |row| {
            Ok(ChampionshipConstructorStanding {
                position_display_order: row.get(0)?,
                position_number: row.get(1)?,
                position_text: row.get(2)?,

                constructor_id: row.get(3)?,
                constructor_name: row.get(4)?,
                constructor_full_name: row.get(5)?,
                country: row.get(6)?,

                engine_manufacturer_id: row.get(7)?,
                engine_manufacturer_name: row.get(8)?,

                points: row.get(9)?,
                championship_won: row.get(10)?,

                race_starts: row.get(11)?,
                race_wins: row.get(12)?,
                podiums: row.get(13)?,
                pole_positions: row.get(14)?,
                fastest_laps: row.get(15)?,
            })
        })
        .map_err(|error| format!("Unable to query constructor championship standings: {error}"))?;

    let mut standings = Vec::new();

    for row in rows {
        standings.push(row.map_err(|error| {
            format!("Unable to read a constructor championship entry: {error}")
        })?);
    }

    Ok(standings)
}

// ============================================================
// SELECTED SEASON
// ============================================================

fn query_championship_season(
    connection: &Connection,
    source_version: &str,
    year: i64,
) -> Result<ChampionshipSeasonData, String> {
    let season_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM season WHERE year = ?1)",
            params![year],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to validate the selected championship season: {error}"))?;

    if !season_exists {
        return Err(format!(
            "The F1DB snapshot does not contain the {year} season."
        ));
    }

    let race_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM race WHERE year = ?1",
            params![year],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to count races for {year}: {error}"))?;

    let driver_standings = query_driver_standings(connection, year)?;

    let constructor_standings = query_constructor_standings(connection, year)?;

    Ok(ChampionshipSeasonData {
        source_version: source_version.to_string(),
        year,
        race_count,
        driver_standings,
        constructor_standings,
    })
}

// ============================================================
// TAURI COMMANDS
// ============================================================

#[tauri::command]
pub fn get_f1_championship_seasons(app: AppHandle) -> Result<ChampionshipSeasons, String> {
    let (connection, source_version) = open_snapshot_connection(&app)?;

    query_championship_seasons(&connection, &source_version)
}

#[tauri::command]
pub fn get_f1_championship_season(
    app: AppHandle,
    year: i64,
) -> Result<ChampionshipSeasonData, String> {
    let (connection, source_version) = open_snapshot_connection(&app)?;

    query_championship_season(&connection, &source_version, year)
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_fixture() -> Connection {
        let connection = Connection::open_in_memory().expect("Fixture database should open");

        connection
            .execute_batch(
                "
                CREATE TABLE season (
                    year INTEGER PRIMARY KEY
                );

                CREATE TABLE race (
                    id INTEGER PRIMARY KEY,
                    year INTEGER NOT NULL
                );

                CREATE TABLE country (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL
                );

                CREATE TABLE driver (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    full_name TEXT NOT NULL,
                    abbreviation TEXT NOT NULL,
                    permanent_number TEXT,
                    nationality_country_id TEXT
                );

                CREATE TABLE constructor (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    full_name TEXT NOT NULL,
                    country_id TEXT NOT NULL
                );

                CREATE TABLE engine_manufacturer (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL
                );

                CREATE TABLE season_driver_standing (
                    year INTEGER NOT NULL,
                    position_display_order INTEGER NOT NULL,
                    position_number INTEGER,
                    position_text TEXT NOT NULL,
                    driver_id TEXT NOT NULL,
                    points REAL NOT NULL,
                    championship_won BOOLEAN NOT NULL
                );

                CREATE TABLE season_constructor_standing (
                    year INTEGER NOT NULL,
                    position_display_order INTEGER NOT NULL,
                    position_number INTEGER,
                    position_text TEXT NOT NULL,
                    constructor_id TEXT NOT NULL,
                    engine_manufacturer_id TEXT NOT NULL,
                    points REAL NOT NULL,
                    championship_won BOOLEAN NOT NULL
                );

                CREATE TABLE season_driver (
                    year INTEGER NOT NULL,
                    driver_id TEXT NOT NULL,
                    total_race_starts INTEGER NOT NULL,
                    total_race_wins INTEGER NOT NULL,
                    total_podiums INTEGER NOT NULL,
                    total_pole_positions INTEGER NOT NULL,
                    total_fastest_laps INTEGER NOT NULL
                );

                CREATE TABLE season_constructor (
                    year INTEGER NOT NULL,
                    constructor_id TEXT NOT NULL,
                    total_race_starts INTEGER NOT NULL,
                    total_race_wins INTEGER NOT NULL,
                    total_podiums INTEGER NOT NULL,
                    total_pole_positions INTEGER NOT NULL,
                    total_fastest_laps INTEGER NOT NULL
                );

                CREATE TABLE season_entrant_driver (
                    year INTEGER NOT NULL,
                    driver_id TEXT NOT NULL,
                    constructor_id TEXT NOT NULL,
                    test_driver BOOLEAN NOT NULL
                );

                INSERT INTO season (year) VALUES (2024);

                INSERT INTO race (id, year) VALUES
                    (1, 2024),
                    (2, 2024);

                INSERT INTO country (id, name) VALUES
                    ('nl', 'Netherlands'),
                    ('at', 'Austria');

                INSERT INTO driver (
                    id, name, full_name, abbreviation,
                    permanent_number, nationality_country_id
                )
                VALUES (
                    'max-verstappen',
                    'Max Verstappen',
                    'Max Emilian Verstappen',
                    'VER',
                    '1',
                    'nl'
                );

                INSERT INTO constructor (
                    id, name, full_name, country_id
                )
                VALUES (
                    'red-bull',
                    'Red Bull',
                    'Oracle Red Bull Racing',
                    'at'
                );

                INSERT INTO engine_manufacturer (id, name)
                VALUES ('honda-rbpt', 'Honda RBPT');

                INSERT INTO season_driver_standing (
                    year, position_display_order, position_number,
                    position_text, driver_id, points, championship_won
                )
                VALUES (
                    2024, 1, 1, '1st',
                    'max-verstappen', 437, 1
                );

                INSERT INTO season_constructor_standing (
                    year, position_display_order, position_number,
                    position_text, constructor_id,
                    engine_manufacturer_id, points, championship_won
                )
                VALUES (
                    2024, 1, 1, '1st',
                    'red-bull', 'honda-rbpt', 860.5, 1
                );

                INSERT INTO season_driver (
                    year, driver_id, total_race_starts,
                    total_race_wins, total_podiums,
                    total_pole_positions, total_fastest_laps
                )
                VALUES (
                    2024, 'max-verstappen',
                    24, 9, 14, 8, 5
                );

                INSERT INTO season_constructor (
                    year, constructor_id, total_race_starts,
                    total_race_wins, total_podiums,
                    total_pole_positions, total_fastest_laps
                )
                VALUES (
                    2024, 'red-bull', 48, 9, 15, 8, 5
                );

                INSERT INTO season_entrant_driver (
                    year, driver_id, constructor_id, test_driver
                )
                VALUES (
                    2024, 'max-verstappen', 'red-bull', 0
                );
                ",
            )
            .expect("Fixture schema and data should initialize");

        connection
    }

    #[test]
    fn lists_seasons_with_standing_and_champion_metadata() {
        let connection = create_fixture();

        let result =
            query_championship_seasons(&connection, "test").expect("Season options should load");

        assert_eq!(result.source_version, "test");
        assert_eq!(result.seasons.len(), 1);

        let season = &result.seasons[0];

        assert_eq!(season.year, 2024);
        assert_eq!(season.race_count, 2);
        assert_eq!(season.driver_entries, 1);
        assert_eq!(season.constructor_entries, 1);
        assert!(season.driver_champion_recorded);
        assert!(season.constructor_champion_recorded);
    }

    #[test]
    fn loads_driver_and_constructor_standings_for_a_season() {
        let connection = create_fixture();

        let result = query_championship_season(&connection, "test", 2024)
            .expect("Championship season should load");

        assert_eq!(result.year, 2024);
        assert_eq!(result.race_count, 2);

        assert_eq!(result.driver_standings.len(), 1);

        let driver = &result.driver_standings[0];

        assert_eq!(driver.driver_id, "max-verstappen");
        assert_eq!(driver.driver_full_name, "Max Emilian Verstappen");
        assert_eq!(driver.nationality.as_deref(), Some("Netherlands"));
        assert_eq!(
            driver.constructor_names.as_deref(),
            Some("Oracle Red Bull Racing")
        );
        assert_eq!(driver.points, 437.0);
        assert!(driver.championship_won);
        assert_eq!(driver.race_wins, 9);

        assert_eq!(result.constructor_standings.len(), 1);

        let constructor = &result.constructor_standings[0];

        assert_eq!(constructor.constructor_id, "red-bull");
        assert_eq!(
            constructor.engine_manufacturer_name.as_deref(),
            Some("Honda RBPT")
        );
        assert_eq!(constructor.points, 860.5);
        assert!(constructor.championship_won);
        assert_eq!(constructor.race_wins, 9);
    }

    #[test]
    fn rejects_a_year_missing_from_the_snapshot() {
        let connection = create_fixture();

        let result = query_championship_season(&connection, "test", 1950);

        assert!(result.is_err());
    }

    #[test]
    fn returns_empty_constructor_standings_when_no_constructor_title_exists() {
        let connection = create_fixture();

        connection
            .execute(
                "
                DELETE FROM season_constructor_standing
                WHERE year = ?1
                ",
                params![2024],
            )
            .expect("Constructor standings should be removable from fixture");

        let result = query_championship_seasons(&connection, "test")
            .expect("Season options should still load");

        assert!(!result.seasons[0].constructor_champion_recorded);
        assert_eq!(result.seasons[0].constructor_entries, 0);
    }
}
