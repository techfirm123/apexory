use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const SNAPSHOT_FILE_NAME: &str = "f1db.sqlite3";
const LIBRARY_DATABASE_NAME: &str = "f1-library.sqlite3";
const DATASET_KEY: &str = "historical-sqlite-database";

const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const MAX_SEARCH_LENGTH: usize = 80;
const MAX_ID_LENGTH: usize = 100;

const REQUIRED_TABLES: [&str; 6] = [
    "constructor",
    "country",
    "season_constructor",
    "season_constructor_standing",
    "season_entrant_driver",
    "constructor_chronology",
];

// ============================================================
// DATA CONTRACTS
// ============================================================

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConstructorListRequest {
    pub search: Option<String>,
    pub country_id: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructorSummary {
    pub id: String,
    pub name: String,
    pub full_name: String,
    pub country: String,
    pub country_id: String,

    pub championship_wins: i64,
    pub race_entries: i64,
    pub race_starts: i64,
    pub race_wins: i64,
    pub one_and_two_finishes: i64,
    pub race_laps: i64,
    pub podiums: i64,
    pub podium_races: i64,
    pub points: f64,
    pub championship_points: f64,
    pub pole_positions: i64,
    pub fastest_laps: i64,
    pub sprint_race_starts: i64,
    pub sprint_race_wins: i64,

    pub latest_season: Option<i64>,
    pub latest_championship_position: Option<i64>,
    pub latest_championship_position_text: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructorPage {
    pub source_version: String,
    pub page: u32,
    pub page_size: u32,
    pub total_count: i64,
    pub total_pages: u32,
    pub items: Vec<ConstructorSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructorCountry {
    pub id: String,
    pub name: String,
    pub constructor_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructorFilterOptions {
    pub source_version: String,
    pub total_constructors: i64,
    pub championship_winners: i64,
    pub countries: Vec<ConstructorCountry>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructorSeason {
    pub year: i64,
    pub championship_position: Option<i64>,
    pub championship_position_text: Option<String>,
    pub best_starting_grid_position: Option<i64>,
    pub best_race_result: Option<i64>,
    pub best_sprint_race_result: Option<i64>,
    pub race_entries: i64,
    pub race_starts: i64,
    pub race_wins: i64,
    pub one_and_two_finishes: i64,
    pub race_laps: i64,
    pub podiums: i64,
    pub podium_races: i64,
    pub points: f64,
    pub pole_positions: i64,
    pub fastest_laps: i64,
    pub sprint_race_starts: i64,
    pub sprint_race_wins: i64,
    pub championship_won: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructorDriverAffiliation {
    pub year: i64,
    pub driver_id: String,
    pub driver_name: String,
    pub driver_full_name: String,
    pub abbreviation: String,
    pub permanent_number: Option<String>,
    pub role: String,
    pub rounds: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedConstructor {
    pub constructor_id: String,
    pub constructor_name: String,
    pub year_from: i64,
    pub year_to: Option<i64>,
    pub relationship_direction: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructorProfile {
    pub id: String,
    pub name: String,
    pub full_name: String,
    pub country: String,

    pub best_championship_position: Option<i64>,
    pub best_starting_grid_position: Option<i64>,
    pub best_race_result: Option<i64>,
    pub best_sprint_race_result: Option<i64>,

    pub championship_wins: i64,
    pub race_entries: i64,
    pub race_starts: i64,
    pub race_wins: i64,
    pub one_and_two_finishes: i64,
    pub race_laps: i64,
    pub podiums: i64,
    pub podium_races: i64,
    pub points: f64,
    pub championship_points: f64,
    pub pole_positions: i64,
    pub fastest_laps: i64,
    pub sprint_race_starts: i64,
    pub sprint_race_wins: i64,

    pub seasons: Vec<ConstructorSeason>,
    pub drivers: Vec<ConstructorDriverAffiliation>,
    pub related_constructors: Vec<RelatedConstructor>,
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
    .map_err(|error| format!("Unable to open the F1DB snapshot in read-only mode: {error}"))?;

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
                'constructor',
                'country',
                'season_constructor',
                'season_constructor_standing',
                'season_entrant_driver',
                'constructor_chronology'
              )
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the installed F1DB schema: {error}"))?;

    if required_table_count != REQUIRED_TABLES.len() as i64 {
        return Err(
            "The installed F1DB snapshot is missing tables required by Constructor Explorer."
                .into(),
        );
    }

    Ok((connection, source_version))
}

// ============================================================
// REQUEST VALIDATION
// ============================================================

fn normalize_search(search: Option<String>) -> Result<String, String> {
    let value = search.unwrap_or_default().trim().to_string();

    if value.chars().count() > MAX_SEARCH_LENGTH {
        return Err(format!(
            "Constructor search cannot exceed {MAX_SEARCH_LENGTH} characters."
        ));
    }

    if value.chars().any(char::is_control) {
        return Err("Constructor search contains unsupported control characters.".into());
    }

    Ok(value)
}

fn normalize_country_id(country_id: Option<String>) -> Result<Option<String>, String> {
    let Some(value) = country_id else {
        return Ok(None);
    };

    let value = value.trim().to_string();

    if value.is_empty() {
        return Ok(None);
    }

    if value.len() > MAX_ID_LENGTH || value.chars().any(char::is_control) {
        return Err("The selected constructor country filter is invalid.".into());
    }

    Ok(Some(value))
}

fn escape_like(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn resolve_sort(
    sort_by: Option<&str>,
    sort_direction: Option<&str>,
) -> Result<(&'static str, &'static str), String> {
    let sort_by = sort_by.unwrap_or("championships");

    let (expression, default_direction) = match sort_by {
        "name" => ("c.full_name COLLATE NOCASE", "ASC"),
        "championships" => ("c.total_championship_wins", "DESC"),
        "wins" => ("c.total_race_wins", "DESC"),
        "podiums" => ("c.total_podiums", "DESC"),
        "points" => ("c.total_points", "DESC"),
        "poles" => ("c.total_pole_positions", "DESC"),
        "entries" => ("c.total_race_entries", "DESC"),
        "fastest_laps" => ("c.total_fastest_laps", "DESC"),
        _ => return Err("The selected constructor sort option is invalid.".into()),
    };

    let direction = match sort_direction {
        None => default_direction,
        Some("asc") => "ASC",
        Some("desc") => "DESC",
        Some(_) => {
            return Err("The requested sort direction is invalid.".into());
        }
    };

    Ok((expression, direction))
}

fn resolve_pagination(
    page: Option<u32>,
    page_size: Option<u32>,
) -> Result<(u32, u32, i64), String> {
    let page = page.unwrap_or(1).max(1);

    let page_size = page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);

    let offset = (u64::from(page) - 1)
        .checked_mul(u64::from(page_size))
        .ok_or_else(|| "Constructor pagination offset overflowed.".to_string())?;

    let offset = i64::try_from(offset)
        .map_err(|_| "Constructor pagination offset is too large.".to_string())?;

    Ok((page, page_size, offset))
}

// ============================================================
// CONSTRUCTOR DIRECTORY
// ============================================================

fn query_constructor_page(
    connection: &Connection,
    source_version: &str,
    request: ConstructorListRequest,
) -> Result<ConstructorPage, String> {
    let search = normalize_search(request.search)?;
    let country_id = normalize_country_id(request.country_id)?;

    let (sort_expression, sort_direction) = resolve_sort(
        request.sort_by.as_deref(),
        request.sort_direction.as_deref(),
    )?;

    let (page, page_size, offset) = resolve_pagination(request.page, request.page_size)?;

    let search_pattern = format!("%{}%", escape_like(&search));

    let total_count: i64 = connection
        .query_row(
            r#"
            SELECT COUNT(*)
            FROM constructor c
            INNER JOIN country country
                ON country.id = c.country_id
            WHERE (?1 IS NULL OR c.country_id = ?1)
              AND (
                    ?2 = ''
                    OR c.name COLLATE NOCASE LIKE ?3 ESCAPE '\'
                    OR c.full_name COLLATE NOCASE LIKE ?3 ESCAPE '\'
                    OR country.name COLLATE NOCASE LIKE ?3 ESCAPE '\'
              )
            "#,
            params![country_id.as_deref(), search, search_pattern],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to count matching F1DB constructors: {error}"))?;

    let query = format!(
        r#"
        SELECT
            c.id,
            c.name,
            c.full_name,
            country.name,
            c.country_id,

            c.total_championship_wins,
            c.total_race_entries,
            c.total_race_starts,
            c.total_race_wins,
            c.total_1_and_2_finishes,
            c.total_race_laps,
            c.total_podiums,
            c.total_podium_races,
            c.total_points,
            c.total_championship_points,
            c.total_pole_positions,
            c.total_fastest_laps,
            c.total_sprint_race_starts,
            c.total_sprint_race_wins,

            latest.year,
            latest.position_number,
            latest.position_text

        FROM constructor c

        INNER JOIN country country
            ON country.id = c.country_id

        LEFT JOIN season_constructor latest
            ON latest.constructor_id = c.id
           AND latest.year = (
                SELECT MAX(sc.year)
                FROM season_constructor sc
                WHERE sc.constructor_id = c.id
           )

        WHERE (?1 IS NULL OR c.country_id = ?1)
          AND (
                ?2 = ''
                OR c.name COLLATE NOCASE LIKE ?3 ESCAPE '\'
                OR c.full_name COLLATE NOCASE LIKE ?3 ESCAPE '\'
                OR country.name COLLATE NOCASE LIKE ?3 ESCAPE '\'
          )

        ORDER BY {sort_expression} {sort_direction},
                 c.full_name COLLATE NOCASE ASC

        LIMIT ?4 OFFSET ?5
        "#
    );

    let mut statement = connection
        .prepare(&query)
        .map_err(|error| format!("Unable to prepare the F1DB constructor query: {error}"))?;

    let items = statement
        .query_map(
            params![
                country_id.as_deref(),
                search,
                search_pattern,
                i64::from(page_size),
                offset
            ],
            |row| {
                Ok(ConstructorSummary {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    full_name: row.get(2)?,
                    country: row.get(3)?,
                    country_id: row.get(4)?,

                    championship_wins: row.get(5)?,
                    race_entries: row.get(6)?,
                    race_starts: row.get(7)?,
                    race_wins: row.get(8)?,
                    one_and_two_finishes: row.get(9)?,
                    race_laps: row.get(10)?,
                    podiums: row.get(11)?,
                    podium_races: row.get(12)?,
                    points: row.get(13)?,
                    championship_points: row.get(14)?,
                    pole_positions: row.get(15)?,
                    fastest_laps: row.get(16)?,
                    sprint_race_starts: row.get(17)?,
                    sprint_race_wins: row.get(18)?,

                    latest_season: row.get(19)?,
                    latest_championship_position: row.get(20)?,
                    latest_championship_position_text: row.get(21)?,
                })
            },
        )
        .map_err(|error| format!("Unable to execute the F1DB constructor query: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read F1DB constructor results: {error}"))?;

    let total_pages = if total_count == 0 {
        0
    } else {
        ((total_count as u64 + u64::from(page_size) - 1) / u64::from(page_size)) as u32
    };

    Ok(ConstructorPage {
        source_version: source_version.to_string(),
        page,
        page_size,
        total_count,
        total_pages,
        items,
    })
}

// ============================================================
// FILTER OPTIONS
// ============================================================

fn query_constructor_filter_options(
    connection: &Connection,
    source_version: &str,
) -> Result<ConstructorFilterOptions, String> {
    let total_constructors: i64 = connection
        .query_row("SELECT COUNT(*) FROM constructor", [], |row| row.get(0))
        .map_err(|error| format!("Unable to count F1DB constructors: {error}"))?;

    let championship_winners: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM constructor
            WHERE total_championship_wins > 0
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to count F1DB constructor champions: {error}"))?;

    let mut statement = connection
        .prepare(
            "
            SELECT
                country.id,
                country.name,
                COUNT(constructor.id)
            FROM constructor
            INNER JOIN country
                ON country.id = constructor.country_id
            GROUP BY country.id, country.name
            ORDER BY country.name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare constructor country options: {error}"))?;

    let countries = statement
        .query_map([], |row| {
            Ok(ConstructorCountry {
                id: row.get(0)?,
                name: row.get(1)?,
                constructor_count: row.get(2)?,
            })
        })
        .map_err(|error| format!("Unable to query constructor countries: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read constructor country options: {error}"))?;

    Ok(ConstructorFilterOptions {
        source_version: source_version.to_string(),
        total_constructors,
        championship_winners,
        countries,
    })
}

// ============================================================
// CONSTRUCTOR PROFILE: SEASON PERFORMANCE
// ============================================================

fn query_constructor_seasons(
    connection: &Connection,
    constructor_id: &str,
) -> Result<Vec<ConstructorSeason>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                sc.year,
                sc.position_number,
                sc.position_text,
                sc.best_starting_grid_position,
                sc.best_race_result,
                sc.best_sprint_race_result,
                sc.total_race_entries,
                sc.total_race_starts,
                sc.total_race_wins,
                sc.total_1_and_2_finishes,
                sc.total_race_laps,
                sc.total_podiums,
                sc.total_podium_races,
                sc.total_points,
                sc.total_pole_positions,
                sc.total_fastest_laps,
                sc.total_sprint_race_starts,
                sc.total_sprint_race_wins,

                COALESCE(
                    (
                        SELECT MAX(
                            CASE
                                WHEN standing.championship_won = 1 THEN 1
                                ELSE 0
                            END
                        )
                        FROM season_constructor_standing standing
                        WHERE standing.year = sc.year
                          AND standing.constructor_id = sc.constructor_id
                    ),
                    0
                )

            FROM season_constructor sc

            WHERE sc.constructor_id = ?1

            ORDER BY sc.year DESC
            ",
        )
        .map_err(|error| format!("Unable to prepare constructor season history: {error}"))?;

    statement
        .query_map(params![constructor_id], |row| {
            Ok(ConstructorSeason {
                year: row.get(0)?,
                championship_position: row.get(1)?,
                championship_position_text: row.get(2)?,
                best_starting_grid_position: row.get(3)?,
                best_race_result: row.get(4)?,
                best_sprint_race_result: row.get(5)?,
                race_entries: row.get(6)?,
                race_starts: row.get(7)?,
                race_wins: row.get(8)?,
                one_and_two_finishes: row.get(9)?,
                race_laps: row.get(10)?,
                podiums: row.get(11)?,
                podium_races: row.get(12)?,
                points: row.get(13)?,
                pole_positions: row.get(14)?,
                fastest_laps: row.get(15)?,
                sprint_race_starts: row.get(16)?,
                sprint_race_wins: row.get(17)?,
                championship_won: row.get::<_, i64>(18)? != 0,
            })
        })
        .map_err(|error| format!("Unable to query constructor season history: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read constructor season history: {error}"))
}

// ============================================================
// CONSTRUCTOR PROFILE: DRIVER LINE-UPS
// ============================================================

fn query_constructor_drivers(
    connection: &Connection,
    constructor_id: &str,
) -> Result<Vec<ConstructorDriverAffiliation>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                affiliation.year,
                driver.id,
                driver.name,
                driver.full_name,
                driver.abbreviation,
                driver.permanent_number,

                CASE
                    WHEN MAX(
                        CASE WHEN affiliation.test_driver = 1 THEN 1 ELSE 0 END
                    ) = 1
                    AND MAX(
                        CASE WHEN affiliation.test_driver = 0 THEN 1 ELSE 0 END
                    ) = 1
                        THEN 'Race & test'
                    WHEN MAX(
                        CASE WHEN affiliation.test_driver = 1 THEN 1 ELSE 0 END
                    ) = 1
                        THEN 'Test driver'
                    ELSE 'Race driver'
                END,

                GROUP_CONCAT(
                    DISTINCT COALESCE(
                        NULLIF(affiliation.rounds_text, ''),
                        affiliation.rounds
                    )
                )

            FROM season_entrant_driver affiliation

            INNER JOIN driver
                ON driver.id = affiliation.driver_id

            WHERE affiliation.constructor_id = ?1

            GROUP BY
                affiliation.year,
                driver.id,
                driver.name,
                driver.full_name,
                driver.abbreviation,
                driver.permanent_number

            ORDER BY
                affiliation.year DESC,
                driver.full_name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare constructor driver affiliations: {error}"))?;

    statement
        .query_map(params![constructor_id], |row| {
            Ok(ConstructorDriverAffiliation {
                year: row.get(0)?,
                driver_id: row.get(1)?,
                driver_name: row.get(2)?,
                driver_full_name: row.get(3)?,
                abbreviation: row.get(4)?,
                permanent_number: row.get(5)?,
                role: row.get(6)?,
                rounds: row.get(7)?,
            })
        })
        .map_err(|error| format!("Unable to query constructor driver affiliations: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read constructor driver affiliations: {error}"))
}

// ============================================================
// CONSTRUCTOR PROFILE: HISTORICAL IDENTITIES
// ============================================================

fn query_related_constructors(
    connection: &Connection,
    constructor_id: &str,
) -> Result<Vec<RelatedConstructor>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                constructor_id,
                constructor_name,
                year_from,
                year_to,
                relationship_direction
            FROM (
                SELECT
                    other.id AS constructor_id,
                    other.full_name AS constructor_name,
                    chronology.year_from AS year_from,
                    chronology.year_to AS year_to,
                    'Related from this constructor' AS relationship_direction
                FROM constructor_chronology chronology
                INNER JOIN constructor other
                    ON other.id = chronology.other_constructor_id
                WHERE chronology.constructor_id = ?1

                UNION ALL

                SELECT
                    source.id AS constructor_id,
                    source.full_name AS constructor_name,
                    chronology.year_from AS year_from,
                    chronology.year_to AS year_to,
                    'Related to this constructor' AS relationship_direction
                FROM constructor_chronology chronology
                INNER JOIN constructor source
                    ON source.id = chronology.constructor_id
                WHERE chronology.other_constructor_id = ?1
            )
            ORDER BY year_from DESC, constructor_name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare constructor chronology: {error}"))?;

    statement
        .query_map(params![constructor_id], |row| {
            Ok(RelatedConstructor {
                constructor_id: row.get(0)?,
                constructor_name: row.get(1)?,
                year_from: row.get(2)?,
                year_to: row.get(3)?,
                relationship_direction: row.get(4)?,
            })
        })
        .map_err(|error| format!("Unable to query constructor chronology: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read constructor chronology: {error}"))
}

// ============================================================
// CONSTRUCTOR PROFILE
// ============================================================

fn query_constructor_profile(
    connection: &Connection,
    constructor_id: &str,
) -> Result<ConstructorProfile, String> {
    let mut profile = connection
        .query_row(
            "
            SELECT
                c.id,
                c.name,
                c.full_name,
                country.name,

                c.best_championship_position,
                c.best_starting_grid_position,
                c.best_race_result,
                c.best_sprint_race_result,

                c.total_championship_wins,
                c.total_race_entries,
                c.total_race_starts,
                c.total_race_wins,
                c.total_1_and_2_finishes,
                c.total_race_laps,
                c.total_podiums,
                c.total_podium_races,
                c.total_points,
                c.total_championship_points,
                c.total_pole_positions,
                c.total_fastest_laps,
                c.total_sprint_race_starts,
                c.total_sprint_race_wins

            FROM constructor c

            INNER JOIN country
                ON country.id = c.country_id

            WHERE c.id = ?1
            ",
            params![constructor_id],
            |row| {
                Ok(ConstructorProfile {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    full_name: row.get(2)?,
                    country: row.get(3)?,

                    best_championship_position: row.get(4)?,
                    best_starting_grid_position: row.get(5)?,
                    best_race_result: row.get(6)?,
                    best_sprint_race_result: row.get(7)?,

                    championship_wins: row.get(8)?,
                    race_entries: row.get(9)?,
                    race_starts: row.get(10)?,
                    race_wins: row.get(11)?,
                    one_and_two_finishes: row.get(12)?,
                    race_laps: row.get(13)?,
                    podiums: row.get(14)?,
                    podium_races: row.get(15)?,
                    points: row.get(16)?,
                    championship_points: row.get(17)?,
                    pole_positions: row.get(18)?,
                    fastest_laps: row.get(19)?,
                    sprint_race_starts: row.get(20)?,
                    sprint_race_wins: row.get(21)?,

                    seasons: Vec::new(),
                    drivers: Vec::new(),
                    related_constructors: Vec::new(),
                })
            },
        )
        .optional()
        .map_err(|error| format!("Unable to query the F1DB constructor profile: {error}"))?
        .ok_or_else(|| "The requested F1DB constructor was not found.".to_string())?;

    profile.seasons = query_constructor_seasons(connection, constructor_id)?;

    profile.drivers = query_constructor_drivers(connection, constructor_id)?;

    profile.related_constructors = query_related_constructors(connection, constructor_id)?;

    Ok(profile)
}

// ============================================================
// TAURI COMMANDS
// ============================================================

#[tauri::command]
pub fn list_f1db_constructors(
    app: AppHandle,
    request: ConstructorListRequest,
) -> Result<ConstructorPage, String> {
    let (connection, source_version) = open_snapshot_connection(&app)?;

    query_constructor_page(&connection, &source_version, request)
}

#[tauri::command]
pub fn get_f1db_constructor_filter_options(
    app: AppHandle,
) -> Result<ConstructorFilterOptions, String> {
    let (connection, source_version) = open_snapshot_connection(&app)?;

    query_constructor_filter_options(&connection, &source_version)
}

#[tauri::command]
pub fn get_f1db_constructor(
    app: AppHandle,
    constructor_id: String,
) -> Result<ConstructorProfile, String> {
    let constructor_id = constructor_id.trim();

    if constructor_id.is_empty()
        || constructor_id.len() > MAX_ID_LENGTH
        || constructor_id.chars().any(char::is_control)
    {
        return Err("The requested constructor identifier is invalid.".into());
    }

    let (connection, _) = open_snapshot_connection(&app)?;

    query_constructor_profile(&connection, constructor_id)
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_constructor_fixture() -> Connection {
        let connection = Connection::open_in_memory().expect("Fixture database should open");

        connection
            .execute_batch(
                "
                CREATE TABLE country (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL
                );

                CREATE TABLE constructor (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    full_name TEXT NOT NULL,
                    country_id TEXT NOT NULL,
                    best_championship_position INTEGER,
                    best_starting_grid_position INTEGER,
                    best_race_result INTEGER,
                    best_sprint_race_result INTEGER,
                    total_championship_wins INTEGER NOT NULL,
                    total_race_entries INTEGER NOT NULL,
                    total_race_starts INTEGER NOT NULL,
                    total_race_wins INTEGER NOT NULL,
                    total_1_and_2_finishes INTEGER NOT NULL,
                    total_race_laps INTEGER NOT NULL,
                    total_podiums INTEGER NOT NULL,
                    total_podium_races INTEGER NOT NULL,
                    total_points REAL NOT NULL,
                    total_championship_points REAL NOT NULL,
                    total_pole_positions INTEGER NOT NULL,
                    total_fastest_laps INTEGER NOT NULL,
                    total_sprint_race_starts INTEGER NOT NULL,
                    total_sprint_race_wins INTEGER NOT NULL
                );

                CREATE TABLE season_constructor (
                    year INTEGER NOT NULL,
                    constructor_id TEXT NOT NULL,
                    position_number INTEGER,
                    position_text TEXT,
                    best_starting_grid_position INTEGER,
                    best_race_result INTEGER,
                    best_sprint_race_result INTEGER,
                    total_race_entries INTEGER NOT NULL,
                    total_race_starts INTEGER NOT NULL,
                    total_race_wins INTEGER NOT NULL,
                    total_1_and_2_finishes INTEGER NOT NULL,
                    total_race_laps INTEGER NOT NULL,
                    total_podiums INTEGER NOT NULL,
                    total_podium_races INTEGER NOT NULL,
                    total_points REAL NOT NULL,
                    total_pole_positions INTEGER NOT NULL,
                    total_fastest_laps INTEGER NOT NULL,
                    total_sprint_race_starts INTEGER NOT NULL,
                    total_sprint_race_wins INTEGER NOT NULL
                );

                CREATE TABLE season_constructor_standing (
                    year INTEGER NOT NULL,
                    position_display_order INTEGER NOT NULL,
                    position_number INTEGER,
                    position_text TEXT NOT NULL,
                    constructor_id TEXT NOT NULL,
                    engine_manufacturer_id TEXT NOT NULL,
                    points REAL NOT NULL,
                    championship_won INTEGER NOT NULL
                );

                CREATE TABLE season_entrant_driver (
                    year INTEGER NOT NULL,
                    entrant_id TEXT NOT NULL,
                    constructor_id TEXT NOT NULL,
                    engine_manufacturer_id TEXT NOT NULL,
                    driver_id TEXT NOT NULL,
                    rounds TEXT,
                    rounds_text TEXT,
                    test_driver INTEGER NOT NULL
                );

                CREATE TABLE driver (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    full_name TEXT NOT NULL,
                    abbreviation TEXT NOT NULL,
                    permanent_number TEXT
                );

                CREATE TABLE constructor_chronology (
                    constructor_id TEXT NOT NULL,
                    position_display_order INTEGER NOT NULL,
                    other_constructor_id TEXT NOT NULL,
                    year_from INTEGER NOT NULL,
                    year_to INTEGER
                );

                INSERT INTO country (id, name) VALUES
                    ('italy', 'Italy'),
                    ('britain', 'United Kingdom');

                INSERT INTO constructor (
                    id, name, full_name, country_id,
                    best_championship_position, best_starting_grid_position,
                    best_race_result, best_sprint_race_result,
                    total_championship_wins, total_race_entries,
                    total_race_starts, total_race_wins,
                    total_1_and_2_finishes, total_race_laps,
                    total_podiums, total_podium_races,
                    total_points, total_championship_points,
                    total_pole_positions, total_fastest_laps,
                    total_sprint_race_starts, total_sprint_race_wins
                ) VALUES
                    ('ferrari', 'Ferrari', 'Scuderia Ferrari', 'italy',
                     1, 1, 1, 1, 16, 1100, 1080, 240,
                     85, 220000, 820, 500, 10000, 10000,
                     250, 260, 40, 10),
                    ('mercedes', 'Mercedes', 'Mercedes', 'britain',
                     1, 1, 1, 1, 8, 350, 340, 120,
                     40, 70000, 280, 180, 7000, 7000,
                     130, 100, 20, 8);

                INSERT INTO season_constructor (
                    year, constructor_id, position_number, position_text,
                    best_starting_grid_position, best_race_result,
                    best_sprint_race_result, total_race_entries,
                    total_race_starts, total_race_wins,
                    total_1_and_2_finishes, total_race_laps,
                    total_podiums, total_podium_races, total_points,
                    total_pole_positions, total_fastest_laps,
                    total_sprint_race_starts, total_sprint_race_wins
                ) VALUES
                    (2024, 'ferrari', 2, '2', 1, 1, NULL, 24, 24, 5,
                     2, 1400, 15, 10, 650, 4, 5, 6, 1),
                    (2025, 'ferrari', 1, '1', 1, 1, NULL, 24, 24, 8,
                     3, 1500, 20, 14, 720, 6, 7, 6, 2);

                INSERT INTO season_constructor_standing (
                    year, position_display_order, position_number,
                    position_text, constructor_id, engine_manufacturer_id,
                    points, championship_won
                ) VALUES
                    (2025, 1, 1, '1', 'ferrari', 'engine-a', 720, 1);

                INSERT INTO driver (id, name, full_name, abbreviation, permanent_number)
                VALUES
                    ('driver-a', 'Driver Alpha', 'Driver Alpha', 'ALP', '7'),
                    ('driver-b', 'Driver Beta', 'Driver Beta', 'BET', '9');

                INSERT INTO season_entrant_driver (
                    year, entrant_id, constructor_id,
                    engine_manufacturer_id, driver_id,
                    rounds, rounds_text, test_driver
                ) VALUES
                    (2024, 'entrant-a', 'ferrari', 'engine-a',
                     'driver-a', '1-24', 'Rounds 1–24', 0),
                    (2025, 'entrant-a', 'ferrari', 'engine-a',
                     'driver-a', '1-24', 'Rounds 1–24', 0),
                    (2025, 'entrant-b', 'ferrari', 'engine-a',
                     'driver-b', 'Testing', 'Testing', 1);

                INSERT INTO constructor_chronology (
                    constructor_id, position_display_order,
                    other_constructor_id, year_from, year_to
                ) VALUES
                    ('ferrari', 1, 'mercedes', 1950, 1955);
                ",
            )
            .expect("Constructor fixture should be created");

        connection
    }

    #[test]
    fn escapes_search_wildcards() {
        assert_eq!(escape_like("50%_off\\"), "50\\%\\_off\\\\");
    }

    #[test]
    fn rejects_unknown_sort_options() {
        assert!(resolve_sort(Some("arbitrary_sql"), None).is_err());
        assert!(resolve_sort(Some("wins"), Some("sideways")).is_err());
    }

    #[test]
    fn applies_safe_pagination_limits() {
        let (page, page_size, offset) = resolve_pagination(Some(2), Some(500)).unwrap();

        assert_eq!(page, 2);
        assert_eq!(page_size, MAX_PAGE_SIZE);
        assert_eq!(offset, 100);
    }

    #[test]
    fn constructor_directory_returns_sorted_paginated_results() {
        let connection = create_constructor_fixture();

        let result = query_constructor_page(
            &connection,
            "v-test",
            ConstructorListRequest {
                search: None,
                country_id: None,
                sort_by: Some("championships".into()),
                sort_direction: None,
                page: Some(1),
                page_size: Some(1),
            },
        )
        .unwrap();

        assert_eq!(result.total_count, 2);
        assert_eq!(result.total_pages, 2);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].id, "ferrari");
        assert_eq!(result.items[0].championship_wins, 16);
        assert_eq!(result.items[0].latest_season, Some(2025));
    }

    #[test]
    fn constructor_directory_searches_name_and_country() {
        let connection = create_constructor_fixture();

        let result = query_constructor_page(
            &connection,
            "v-test",
            ConstructorListRequest {
                search: Some("Italy".into()),
                country_id: None,
                sort_by: Some("name".into()),
                sort_direction: None,
                page: Some(1),
                page_size: Some(25),
            },
        )
        .unwrap();

        assert_eq!(result.total_count, 1);
        assert_eq!(result.items[0].id, "ferrari");
    }

    #[test]
    fn constructor_profile_returns_seasons_and_driver_lineups() {
        let connection = create_constructor_fixture();

        let profile = query_constructor_profile(&connection, "ferrari").unwrap();

        assert_eq!(profile.seasons.len(), 2);
        assert_eq!(profile.seasons[0].year, 2025);
        assert_eq!(profile.seasons[0].championship_position, Some(1));
        assert!(profile.seasons[0].championship_won);

        assert_eq!(profile.drivers.len(), 3);

        assert_eq!(profile.drivers[0].year, 2025);
        assert_eq!(profile.drivers[0].driver_id, "driver-a");
        assert_eq!(profile.drivers[0].role, "Race driver");

        assert_eq!(profile.drivers[1].year, 2025);
        assert_eq!(profile.drivers[1].driver_id, "driver-b");
        assert_eq!(profile.drivers[1].role, "Test driver");
    }

    #[test]
    fn constructor_profile_returns_chronology() {
        let connection = create_constructor_fixture();

        let related = query_related_constructors(&connection, "ferrari").unwrap();

        assert_eq!(related.len(), 1);
        assert_eq!(related[0].constructor_id, "mercedes");
        assert_eq!(related[0].year_from, 1950);
        assert_eq!(related[0].year_to, Some(1955));
    }
}
