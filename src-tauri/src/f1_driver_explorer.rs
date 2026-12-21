use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::F1LibraryState;

const SNAPSHOT_FILE_NAME: &str = "f1db.sqlite3";
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const MAX_SEARCH_LENGTH: usize = 80;
const MAX_DRIVER_ID_LENGTH: usize = 100;

const REQUIRED_TABLES: [&str; 5] = [
    "driver",
    "country",
    "constructor",
    "season_entrant_driver",
    "season_driver",
];

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DriverListRequest {
    pub search: Option<String>,
    pub nationality_id: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverSummary {
    pub id: String,
    pub name: String,
    pub full_name: String,
    pub abbreviation: String,
    pub permanent_number: Option<String>,
    pub date_of_birth: String,
    pub nationality: String,
    pub nationality_id: String,

    pub championship_wins: i64,
    pub race_starts: i64,
    pub race_wins: i64,
    pub podiums: i64,
    pub points: f64,
    pub pole_positions: i64,
    pub fastest_laps: i64,

    pub latest_team_names: Option<String>,
    pub latest_team_season: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverPage {
    pub source_version: String,
    pub page: u32,
    pub page_size: u32,
    pub total_count: i64,
    pub total_pages: u32,
    pub items: Vec<DriverSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverNationality {
    pub id: String,
    pub name: String,
    pub driver_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverFilterOptions {
    pub source_version: String,
    pub total_drivers: i64,
    pub championship_winners: i64,
    pub nationalities: Vec<DriverNationality>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverSeason {
    pub year: i64,
    pub championship_position: Option<i64>,
    pub championship_position_text: Option<String>,
    pub race_entries: i64,
    pub race_starts: i64,
    pub race_wins: i64,
    pub podiums: i64,
    pub points: f64,
    pub pole_positions: i64,
    pub fastest_laps: i64,
    pub championship_won: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverTeamSeason {
    pub year: i64,
    pub constructor_id: String,
    pub constructor_name: String,
    pub constructor_full_name: String,
    pub role: String,
    pub rounds: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverProfile {
    pub id: String,
    pub name: String,
    pub first_name: String,
    pub last_name: String,
    pub full_name: String,
    pub abbreviation: String,
    pub permanent_number: Option<String>,
    pub gender: String,
    pub date_of_birth: String,
    pub date_of_death: Option<String>,
    pub place_of_birth: String,
    pub birth_country: Option<String>,
    pub nationality: Option<String>,
    pub second_nationality: Option<String>,

    pub best_championship_position: Option<i64>,
    pub best_starting_grid_position: Option<i64>,
    pub best_race_result: Option<i64>,
    pub best_sprint_race_result: Option<i64>,

    pub championship_wins: i64,
    pub race_entries: i64,
    pub race_starts: i64,
    pub race_wins: i64,
    pub race_laps: i64,
    pub podiums: i64,
    pub points: f64,
    pub championship_points: f64,
    pub pole_positions: i64,
    pub fastest_laps: i64,
    pub sprint_race_starts: i64,
    pub sprint_race_wins: i64,
    pub driver_of_the_day: i64,
    pub grand_slams: i64,

    pub seasons: Vec<DriverSeason>,
    pub team_history: Vec<DriverTeamSeason>,
}

// ============================================================
// READ-ONLY SNAPSHOT ACCESS
// ============================================================

pub(crate) fn open_snapshot_connection(
    library: &F1LibraryState,
) -> Result<(Connection, String), String> {
    let registered_snapshot: Option<(String, Option<String>)> = {
        let connection_guard = library
            .connection
            .lock()
            .map_err(|error| format!("Unable to acquire the F1 library connection: {error}"))?;

        let metadata_connection = connection_guard.as_ref().ok_or_else(|| {
            library
                .initialization_error
                .clone()
                .unwrap_or_else(|| "The local F1 data library is unavailable.".to_string())
        })?;

        metadata_connection
            .query_row(
                "
                SELECT source_version, storage_path
                FROM f1_datasets
                WHERE source_id = 'f1db'
                  AND dataset_key = 'historical-sqlite-database'
                ORDER BY imported_at DESC
                LIMIT 1
                ",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|error| format!("Unable to locate the installed F1DB snapshot: {error}"))?
    };

    let (source_version, registered_path) = registered_snapshot.ok_or_else(|| {
        "F1DB is not installed. Install a release from Application Settings first.".to_string()
    })?;

    let registered_path = registered_path
        .ok_or_else(|| "The installed F1DB dataset has no registered storage path.".to_string())?;

    let library_directory = library
        .path
        .parent()
        .ok_or_else(|| "The local F1 library storage directory is unavailable.".to_string())?;

    let expected_root = library_directory.join("f1-sources").join("f1db");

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
    .map_err(|error| format!("Unable to open the F1DB snapshot in read-only mode: {error}"))?;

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
                'driver',
                'country',
                'constructor',
                'season_entrant_driver',
                'season_driver'
              )
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the installed F1DB schema: {error}"))?;

    if required_table_count != REQUIRED_TABLES.len() as i64 {
        return Err(
            "The installed F1DB snapshot is missing tables required by Driver Explorer.".into(),
        );
    }

    Ok((snapshot_connection, source_version))
}

// ============================================================
// QUERY VALIDATION
// ============================================================

fn normalize_search(search: Option<String>) -> Result<String, String> {
    let value = search.unwrap_or_default().trim().to_string();

    if value.chars().count() > MAX_SEARCH_LENGTH {
        return Err(format!(
            "Driver search cannot exceed {MAX_SEARCH_LENGTH} characters."
        ));
    }

    if value.chars().any(char::is_control) {
        return Err("Driver search contains unsupported control characters.".into());
    }

    Ok(value)
}

fn normalize_nationality_id(nationality_id: Option<String>) -> Result<Option<String>, String> {
    let Some(value) = nationality_id else {
        return Ok(None);
    };

    let value = value.trim().to_string();

    if value.is_empty() {
        return Ok(None);
    }

    if value.len() > MAX_DRIVER_ID_LENGTH || value.chars().any(char::is_control) {
        return Err("The selected nationality filter is invalid.".into());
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
    let sort_by = sort_by.unwrap_or("wins");

    let (expression, default_direction) = match sort_by {
        "name" => ("d.full_name COLLATE NOCASE", "ASC"),
        "wins" => ("d.total_race_wins", "DESC"),
        "podiums" => ("d.total_podiums", "DESC"),
        "points" => ("d.total_points", "DESC"),
        "championships" => ("d.total_championship_wins", "DESC"),
        "poles" => ("d.total_pole_positions", "DESC"),
        "starts" => ("d.total_race_starts", "DESC"),
        "fastest_laps" => ("d.total_fastest_laps", "DESC"),
        _ => return Err("The selected driver sort option is invalid.".into()),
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
        .ok_or_else(|| "Driver pagination offset overflowed.".to_string())?;

    let offset =
        i64::try_from(offset).map_err(|_| "Driver pagination offset is too large.".to_string())?;

    Ok((page, page_size, offset))
}

// ============================================================
// DRIVER DIRECTORY
// ============================================================

fn query_driver_page(
    connection: &Connection,
    source_version: &str,
    request: DriverListRequest,
) -> Result<DriverPage, String> {
    let search = normalize_search(request.search)?;
    let nationality_id = normalize_nationality_id(request.nationality_id)?;

    let (sort_expression, sort_direction) = resolve_sort(
        request.sort_by.as_deref(),
        request.sort_direction.as_deref(),
    )?;

    let (page, page_size, offset) = resolve_pagination(request.page, request.page_size)?;

    let escaped_search = escape_like(&search);
    let search_pattern = format!("%{escaped_search}%");

    // Team names are searched across every recorded season affiliation.
    // The latest-team display below is deliberately independent of this
    // search condition.
    let total_count: i64 = connection
        .query_row(
            r#"
            SELECT COUNT(*)
            FROM driver d
            LEFT JOIN country nationality
                ON nationality.id = d.nationality_country_id
            WHERE (?1 IS NULL OR d.nationality_country_id = ?1)
              AND (
                    ?2 = ''
                    OR d.name COLLATE NOCASE LIKE ?3 ESCAPE '\'
                    OR d.full_name COLLATE NOCASE LIKE ?3 ESCAPE '\'
                    OR d.abbreviation COLLATE NOCASE LIKE ?3 ESCAPE '\'
                    OR COALESCE(d.permanent_number, '') LIKE ?3 ESCAPE '\'
                    OR COALESCE(nationality.name, '') COLLATE NOCASE LIKE ?3 ESCAPE '\'
                    OR EXISTS (
                        SELECT 1
                        FROM season_entrant_driver affiliation
                        INNER JOIN constructor c
                            ON c.id = affiliation.constructor_id
                        WHERE affiliation.driver_id = d.id
                          AND (
                                c.name COLLATE NOCASE LIKE ?4 ESCAPE '\'
                                OR c.full_name COLLATE NOCASE LIKE ?4 ESCAPE '\'
                          )
                    )
              )
            "#,
            params![
                nationality_id.as_deref(),
                search,
                search_pattern,
                search_pattern
            ],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to count matching F1DB drivers: {error}"))?;

    let query = format!(
        r#"
        SELECT
            d.id,
            d.name,
            d.full_name,
            d.abbreviation,
            d.permanent_number,
            d.date_of_birth,
            COALESCE(nationality.name, 'Unknown'),
            d.nationality_country_id,
            d.total_championship_wins,
            d.total_race_starts,
            d.total_race_wins,
            d.total_podiums,
            d.total_points,
            d.total_pole_positions,
            d.total_fastest_laps,

            (
                SELECT MAX(affiliation.year)
                FROM season_entrant_driver affiliation
                WHERE affiliation.driver_id = d.id
            ) AS latest_team_season,

            (
    SELECT GROUP_CONCAT(DISTINCT c.full_name)
    FROM season_entrant_driver affiliation
    INNER JOIN constructor c
        ON c.id = affiliation.constructor_id
    WHERE affiliation.driver_id = d.id
      AND affiliation.year = (
          SELECT MAX(latest_affiliation.year)
          FROM season_entrant_driver latest_affiliation
          WHERE latest_affiliation.driver_id = d.id
      )
) AS latest_team_names

        FROM driver d
        LEFT JOIN country nationality
            ON nationality.id = d.nationality_country_id

        WHERE (?1 IS NULL OR d.nationality_country_id = ?1)
          AND (
                ?2 = ''
                OR d.name COLLATE NOCASE LIKE ?3 ESCAPE '\'
                OR d.full_name COLLATE NOCASE LIKE ?3 ESCAPE '\'
                OR d.abbreviation COLLATE NOCASE LIKE ?3 ESCAPE '\'
                OR COALESCE(d.permanent_number, '') LIKE ?3 ESCAPE '\'
                OR COALESCE(nationality.name, '') COLLATE NOCASE LIKE ?3 ESCAPE '\'
                OR EXISTS (
                    SELECT 1
                    FROM season_entrant_driver affiliation
                    INNER JOIN constructor c
                        ON c.id = affiliation.constructor_id
                    WHERE affiliation.driver_id = d.id
                      AND (
                            c.name COLLATE NOCASE LIKE ?4 ESCAPE '\'
                            OR c.full_name COLLATE NOCASE LIKE ?4 ESCAPE '\'
                      )
                )
          )

        ORDER BY {sort_expression} {sort_direction},
                 d.full_name COLLATE NOCASE ASC

        LIMIT ?5 OFFSET ?6
        "#
    );

    let mut statement = connection
        .prepare(&query)
        .map_err(|error| format!("Unable to prepare the F1DB driver query: {error}"))?;

    let items = statement
        .query_map(
            params![
                nationality_id.as_deref(),
                search,
                search_pattern,
                format!("%{}%", escape_like(&search)),
                i64::from(page_size),
                offset
            ],
            |row| {
                Ok(DriverSummary {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    full_name: row.get(2)?,
                    abbreviation: row.get(3)?,
                    permanent_number: row.get(4)?,
                    date_of_birth: row.get(5)?,
                    nationality: row.get(6)?,
                    nationality_id: row.get(7)?,

                    championship_wins: row.get(8)?,
                    race_starts: row.get(9)?,
                    race_wins: row.get(10)?,
                    podiums: row.get(11)?,
                    points: row.get(12)?,
                    pole_positions: row.get(13)?,
                    fastest_laps: row.get(14)?,

                    latest_team_season: row.get(15)?,
                    latest_team_names: row.get(16)?,
                })
            },
        )
        .map_err(|error| format!("Unable to execute the F1DB driver query: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read F1DB driver results: {error}"))?;

    let total_pages = if total_count == 0 {
        0
    } else {
        ((total_count as u64 + u64::from(page_size) - 1) / u64::from(page_size)) as u32
    };

    Ok(DriverPage {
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

fn query_filter_options(
    connection: &Connection,
    source_version: &str,
) -> Result<DriverFilterOptions, String> {
    let total_drivers: i64 = connection
        .query_row("SELECT COUNT(*) FROM driver", [], |row| row.get(0))
        .map_err(|error| format!("Unable to count F1DB drivers: {error}"))?;

    let championship_winners: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM driver
            WHERE total_championship_wins > 0
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to count F1DB championship-winning drivers: {error}"))?;

    let mut statement = connection
        .prepare(
            "
            SELECT
                c.id,
                c.name,
                COUNT(d.id) AS driver_count
            FROM driver d
            INNER JOIN country c
                ON c.id = d.nationality_country_id
            GROUP BY c.id, c.name
            ORDER BY c.name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare F1DB nationality options: {error}"))?;

    let nationalities = statement
        .query_map([], |row| {
            Ok(DriverNationality {
                id: row.get(0)?,
                name: row.get(1)?,
                driver_count: row.get(2)?,
            })
        })
        .map_err(|error| format!("Unable to query F1DB nationalities: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read F1DB nationality options: {error}"))?;

    Ok(DriverFilterOptions {
        source_version: source_version.to_string(),
        total_drivers,
        championship_winners,
        nationalities,
    })
}

// ============================================================
// DRIVER TEAM HISTORY
// ============================================================

fn query_driver_team_history(
    connection: &Connection,
    driver_id: &str,
) -> Result<Vec<DriverTeamSeason>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                affiliation.year,
                c.id,
                c.name,
                c.full_name,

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
                END AS role,

                GROUP_CONCAT(
                    DISTINCT COALESCE(
                        NULLIF(affiliation.rounds_text, ''),
                        affiliation.rounds
                    )
                ) AS rounds

            FROM season_entrant_driver affiliation
            INNER JOIN constructor c
                ON c.id = affiliation.constructor_id

            WHERE affiliation.driver_id = ?1

            GROUP BY
                affiliation.year,
                c.id,
                c.name,
                c.full_name

            ORDER BY
                affiliation.year DESC,
                c.full_name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare F1DB driver team history: {error}"))?;

    statement
        .query_map(params![driver_id], |row| {
            Ok(DriverTeamSeason {
                year: row.get(0)?,
                constructor_id: row.get(1)?,
                constructor_name: row.get(2)?,
                constructor_full_name: row.get(3)?,
                role: row.get(4)?,
                rounds: row.get(5)?,
            })
        })
        .map_err(|error| format!("Unable to query F1DB driver team history: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read F1DB driver team history: {error}"))
}

// ============================================================
// DRIVER PROFILE
// ============================================================

fn query_driver_profile(connection: &Connection, driver_id: &str) -> Result<DriverProfile, String> {
    let profile = connection
        .query_row(
            "
            SELECT
                d.id,
                d.name,
                d.first_name,
                d.last_name,
                d.full_name,
                d.abbreviation,
                d.permanent_number,
                d.gender,
                d.date_of_birth,
                d.date_of_death,
                d.place_of_birth,
                birth_country.name,
                nationality.name,
                second_nationality.name,

                d.best_championship_position,
                d.best_starting_grid_position,
                d.best_race_result,
                d.best_sprint_race_result,

                d.total_championship_wins,
                d.total_race_entries,
                d.total_race_starts,
                d.total_race_wins,
                d.total_race_laps,
                d.total_podiums,
                d.total_points,
                d.total_championship_points,
                d.total_pole_positions,
                d.total_fastest_laps,
                d.total_sprint_race_starts,
                d.total_sprint_race_wins,
                d.total_driver_of_the_day,
                d.total_grand_slams

            FROM driver d

            LEFT JOIN country birth_country
                ON birth_country.id = d.country_of_birth_country_id

            LEFT JOIN country nationality
                ON nationality.id = d.nationality_country_id

            LEFT JOIN country second_nationality
                ON second_nationality.id = d.second_nationality_country_id

            WHERE d.id = ?1
            ",
            params![driver_id],
            |row| {
                Ok(DriverProfile {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    first_name: row.get(2)?,
                    last_name: row.get(3)?,
                    full_name: row.get(4)?,
                    abbreviation: row.get(5)?,
                    permanent_number: row.get(6)?,
                    gender: row.get(7)?,
                    date_of_birth: row.get(8)?,
                    date_of_death: row.get(9)?,
                    place_of_birth: row.get(10)?,
                    birth_country: row.get(11)?,
                    nationality: row.get(12)?,
                    second_nationality: row.get(13)?,

                    best_championship_position: row.get(14)?,
                    best_starting_grid_position: row.get(15)?,
                    best_race_result: row.get(16)?,
                    best_sprint_race_result: row.get(17)?,

                    championship_wins: row.get(18)?,
                    race_entries: row.get(19)?,
                    race_starts: row.get(20)?,
                    race_wins: row.get(21)?,
                    race_laps: row.get(22)?,
                    podiums: row.get(23)?,
                    points: row.get(24)?,
                    championship_points: row.get(25)?,
                    pole_positions: row.get(26)?,
                    fastest_laps: row.get(27)?,
                    sprint_race_starts: row.get(28)?,
                    sprint_race_wins: row.get(29)?,
                    driver_of_the_day: row.get(30)?,
                    grand_slams: row.get(31)?,

                    seasons: Vec::new(),
                    team_history: Vec::new(),
                })
            },
        )
        .optional()
        .map_err(|error| format!("Unable to query the F1DB driver profile: {error}"))?
        .ok_or_else(|| "The requested F1DB driver was not found.".to_string())?;

    let mut profile = profile;

    let mut season_statement = connection
        .prepare(
            "
            SELECT
                sd.year,
                COALESCE(sds.position_number, sd.position_number),
                COALESCE(sds.position_text, sd.position_text),
                sd.total_race_entries,
                sd.total_race_starts,
                sd.total_race_wins,
                sd.total_podiums,
                COALESCE(sds.points, sd.total_points),
                sd.total_pole_positions,
                sd.total_fastest_laps,
                COALESCE(sds.championship_won, 0)

            FROM season_driver sd

            LEFT JOIN season_driver_standing sds
                ON sds.year = sd.year
               AND sds.driver_id = sd.driver_id

            WHERE sd.driver_id = ?1
            ORDER BY sd.year DESC
            ",
        )
        .map_err(|error| format!("Unable to prepare the F1DB driver season history: {error}"))?;

    profile.seasons = season_statement
        .query_map(params![driver_id], |row| {
            Ok(DriverSeason {
                year: row.get(0)?,
                championship_position: row.get(1)?,
                championship_position_text: row.get(2)?,
                race_entries: row.get(3)?,
                race_starts: row.get(4)?,
                race_wins: row.get(5)?,
                podiums: row.get(6)?,
                points: row.get(7)?,
                pole_positions: row.get(8)?,
                fastest_laps: row.get(9)?,
                championship_won: row.get(10)?,
            })
        })
        .map_err(|error| format!("Unable to query F1DB driver season history: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read F1DB driver season history: {error}"))?;

    profile.team_history = query_driver_team_history(connection, driver_id)?;

    Ok(profile)
}

// ============================================================
// TAURI COMMANDS
// ============================================================

#[tauri::command]
pub fn list_f1db_drivers(
    library: State<'_, F1LibraryState>,
    request: DriverListRequest,
) -> Result<DriverPage, String> {
    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_driver_page(&connection, &source_version, request)
}

#[tauri::command]
pub fn get_f1db_driver_filter_options(
    library: State<'_, F1LibraryState>,
) -> Result<DriverFilterOptions, String> {
    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_filter_options(&connection, &source_version)
}

#[tauri::command]
pub fn get_f1db_driver(
    library: State<'_, F1LibraryState>,
    driver_id: String,
) -> Result<DriverProfile, String> {
    let driver_id = driver_id.trim();

    if driver_id.is_empty()
        || driver_id.len() > MAX_DRIVER_ID_LENGTH
        || driver_id.chars().any(char::is_control)
    {
        return Err("The requested driver identifier is invalid.".into());
    }

    let (connection, _) = open_snapshot_connection(library.inner())?;

    query_driver_profile(&connection, driver_id)
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_driver_fixture() -> Connection {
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
                    full_name TEXT NOT NULL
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
                    permanent_number TEXT,
                    date_of_birth TEXT NOT NULL,
                    nationality_country_id TEXT NOT NULL,
                    total_championship_wins INTEGER NOT NULL,
                    total_race_starts INTEGER NOT NULL,
                    total_race_wins INTEGER NOT NULL,
                    total_podiums INTEGER NOT NULL,
                    total_points REAL NOT NULL,
                    total_pole_positions INTEGER NOT NULL,
                    total_fastest_laps INTEGER NOT NULL
                );

                INSERT INTO country (id, name) VALUES
                    ('british', 'United Kingdom'),
                    ('german', 'Germany');

                INSERT INTO constructor (id, name, full_name) VALUES
                    ('red-bull', 'Red Bull', 'Red Bull Racing'),
                    ('mercedes', 'Mercedes', 'Mercedes');

                INSERT INTO driver (
                    id, name, full_name, abbreviation, permanent_number,
                    date_of_birth, nationality_country_id,
                    total_championship_wins, total_race_starts,
                    total_race_wins, total_podiums, total_points,
                    total_pole_positions, total_fastest_laps
                ) VALUES
                    ('driver-a', 'Driver Alpha', 'Driver Alpha', 'ALP', '7',
                     '1990-01-01', 'british', 2, 180, 40, 80, 950.5, 25, 20),
                    ('driver-b', 'Driver Beta', 'Driver Beta', 'BET', '9',
                     '1991-02-02', 'german', 0, 90, 8, 22, 310.0, 4, 3);

                INSERT INTO season_entrant_driver (
                    year, entrant_id, constructor_id,
                    engine_manufacturer_id, driver_id,
                    rounds, rounds_text, test_driver
                ) VALUES
                    (2024, 'entrant-a', 'red-bull', 'engine-a',
                     'driver-a', '1-24', 'Rounds 1–24', 0),
                    (2025, 'entrant-a', 'red-bull', 'engine-a',
                     'driver-a', '1-24', 'Rounds 1–24', 0),
                    (2024, 'entrant-b', 'mercedes', 'engine-b',
                     'driver-b', '1-24', 'Rounds 1–24', 0);
                ",
            )
            .expect("Fixture tables and records should be created");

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
    fn driver_query_returns_paginated_results_sorted_by_wins() {
        let connection = create_driver_fixture();

        let result = query_driver_page(
            &connection,
            "v-test",
            DriverListRequest {
                search: None,
                nationality_id: None,
                sort_by: Some("wins".into()),
                sort_direction: None,
                page: Some(1),
                page_size: Some(1),
            },
        )
        .unwrap();

        assert_eq!(result.total_count, 2);
        assert_eq!(result.total_pages, 2);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].id, "driver-a");
        assert_eq!(result.items[0].latest_team_season, Some(2025));
        assert_eq!(
            result.items[0].latest_team_names.as_deref(),
            Some("Red Bull Racing")
        );
    }

    #[test]
    fn driver_query_filters_by_search_and_nationality() {
        let connection = create_driver_fixture();

        let result = query_driver_page(
            &connection,
            "v-test",
            DriverListRequest {
                search: Some("bet".into()),
                nationality_id: Some("german".into()),
                sort_by: Some("name".into()),
                sort_direction: None,
                page: Some(1),
                page_size: Some(25),
            },
        )
        .unwrap();

        assert_eq!(result.total_count, 1);
        assert_eq!(result.items[0].id, "driver-b");
        assert_eq!(result.items[0].nationality, "Germany");
    }

    #[test]
    fn driver_query_can_find_drivers_by_constructor_name() {
        let connection = create_driver_fixture();

        let result = query_driver_page(
            &connection,
            "v-test",
            DriverListRequest {
                search: Some("red bull".into()),
                nationality_id: None,
                sort_by: Some("name".into()),
                sort_direction: None,
                page: Some(1),
                page_size: Some(25),
            },
        )
        .unwrap();

        assert_eq!(result.total_count, 1);
        assert_eq!(result.items[0].id, "driver-a");
    }

    #[test]
    fn team_history_returns_recorded_constructor_affiliations() {
        let connection = create_driver_fixture();

        let history = query_driver_team_history(&connection, "driver-a").unwrap();

        assert_eq!(history.len(), 2);
        assert_eq!(history[0].year, 2025);
        assert_eq!(history[0].constructor_full_name, "Red Bull Racing");
        assert_eq!(history[0].role, "Race driver");
    }
}
