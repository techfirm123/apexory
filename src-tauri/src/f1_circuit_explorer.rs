use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::f1_library::{F1LibraryState, driver_explorer};

const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const MAX_SEARCH_LENGTH: usize = 80;
const MAX_ID_LENGTH: usize = 100;

const REQUIRED_TABLES: [&str; 5] = ["circuit", "circuit_layout", "country", "race", "grand_prix"];

// ============================================================
// DATA CONTRACTS
// ============================================================

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CircuitListRequest {
    pub search: Option<String>,
    pub country_id: Option<String>,
    pub circuit_type: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitSummary {
    pub id: String,
    pub name: String,
    pub full_name: String,
    pub previous_names: Option<String>,

    pub circuit_type: String,
    pub direction: String,

    pub place_name: String,
    pub country: String,
    pub country_id: String,

    pub latitude: f64,
    pub longitude: f64,
    pub length: f64,
    pub turns: i64,

    pub total_races_held: i64,
    pub layout_count: i64,
    pub first_race_year: Option<i64>,
    pub last_race_year: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitPage {
    pub source_version: String,
    pub page: u32,
    pub page_size: u32,
    pub total_count: i64,
    pub total_pages: u32,
    pub items: Vec<CircuitSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitCountry {
    pub id: String,
    pub name: String,
    pub circuit_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitTypeOption {
    pub id: String,
    pub circuit_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitFilterOptions {
    pub source_version: String,
    pub total_circuits: i64,
    pub countries: Vec<CircuitCountry>,
    pub circuit_types: Vec<CircuitTypeOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitLayoutSummary {
    pub id: String,
    pub effective: bool,
    pub length: f64,
    pub turns: i64,
    pub race_count: i64,
    pub first_race_year: Option<i64>,
    pub last_race_year: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitGrandPrixHistory {
    pub grand_prix_id: String,
    pub grand_prix_name: String,
    pub grand_prix_full_name: String,
    pub race_count: i64,
    pub first_year: i64,
    pub last_year: i64,
    pub first_race_date: String,
    pub last_race_date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitRaceHistory {
    pub id: i64,
    pub year: i64,
    pub round: i64,
    pub date: String,

    pub grand_prix_id: String,
    pub grand_prix_name: String,
    pub grand_prix_full_name: String,

    pub official_name: String,
    pub circuit_layout_id: String,

    pub course_length: f64,
    pub turns: i64,
    pub laps: i64,
    pub distance: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitProfile {
    pub source_version: String,
    pub circuit: CircuitSummary,
    pub layouts: Vec<CircuitLayoutSummary>,
    pub grand_prix_history: Vec<CircuitGrandPrixHistory>,
    pub race_history: Vec<CircuitRaceHistory>,
}

// ============================================================
// SNAPSHOT ACCESS
// ============================================================

fn open_snapshot_connection(library: &F1LibraryState) -> Result<(Connection, String), String> {
    let (connection, source_version) = driver_explorer::open_snapshot_connection(library)?;

    let required_table_count: i64 = connection
        .query_row(
            "
            SELECT COUNT(*)
            FROM sqlite_master
            WHERE type = 'table'
              AND name IN (
                'circuit',
                'circuit_layout',
                'country',
                'race',
                'grand_prix'
              )
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the F1DB circuit schema: {error}"))?;

    if required_table_count != REQUIRED_TABLES.len() as i64 {
        return Err(
            "The installed F1DB snapshot is missing tables required by Circuit Explorer.".into(),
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
            "Circuit search cannot exceed {MAX_SEARCH_LENGTH} characters."
        ));
    }

    if value.chars().any(char::is_control) {
        return Err("Circuit search contains unsupported control characters.".into());
    }

    Ok(value)
}

fn normalize_filter_id(value: Option<String>, description: &str) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };

    let value = value.trim().to_string();

    if value.is_empty() {
        return Ok(None);
    }

    if value.len() > MAX_ID_LENGTH || value.chars().any(char::is_control) {
        return Err(format!("The selected {description} filter is invalid."));
    }

    Ok(Some(value))
}

fn normalize_circuit_type(value: Option<String>) -> Result<Option<String>, String> {
    let value = normalize_filter_id(value, "circuit type")?;

    match value.as_deref() {
        None => Ok(None),
        Some("RACE" | "ROAD" | "STREET") => Ok(value),
        Some(_) => Err("The selected circuit type is invalid.".into()),
    }
}

fn normalize_circuit_id(circuit_id: &str) -> Result<&str, String> {
    let circuit_id = circuit_id.trim();

    if circuit_id.is_empty()
        || circuit_id.len() > MAX_ID_LENGTH
        || circuit_id.chars().any(char::is_control)
    {
        return Err("The requested circuit identifier is invalid.".into());
    }

    Ok(circuit_id)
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
    let (expression, default_direction) = match sort_by.unwrap_or("name") {
        "name" => ("c.full_name COLLATE NOCASE", "ASC"),
        "races" => ("c.total_races_held", "DESC"),
        "length" => ("c.length", "DESC"),
        "turns" => ("c.turns", "DESC"),
        "first_race" => (
            "(SELECT MIN(r.year) FROM race r WHERE r.circuit_id = c.id)",
            "ASC",
        ),
        "last_race" => (
            "(SELECT MAX(r.year) FROM race r WHERE r.circuit_id = c.id)",
            "DESC",
        ),
        _ => {
            return Err("The selected circuit sort option is invalid.".into());
        }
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
        .ok_or_else(|| "Circuit pagination offset overflowed.".to_string())?;

    let offset =
        i64::try_from(offset).map_err(|_| "Circuit pagination offset is too large.".to_string())?;

    Ok((page, page_size, offset))
}

// ============================================================
// SHARED CIRCUIT QUERY
// ============================================================

const CIRCUIT_SUMMARY_SELECT: &str = "
    SELECT
        c.id,
        c.name,
        c.full_name,
        c.previous_names,

        c.type,
        c.direction,

        c.place_name,
        country.name,
        c.country_id,

        c.latitude,
        c.longitude,
        c.length,
        c.turns,

        c.total_races_held,

        (
            SELECT COUNT(*)
            FROM circuit_layout cl
            WHERE cl.circuit_id = c.id
        ),

        (
            SELECT MIN(r.year)
            FROM race r
            WHERE r.circuit_id = c.id
        ),

        (
            SELECT MAX(r.year)
            FROM race r
            WHERE r.circuit_id = c.id
        )

    FROM circuit c

    INNER JOIN country country
        ON country.id = c.country_id
";

fn map_circuit_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<CircuitSummary> {
    Ok(CircuitSummary {
        id: row.get(0)?,
        name: row.get(1)?,
        full_name: row.get(2)?,
        previous_names: row.get(3)?,

        circuit_type: row.get(4)?,
        direction: row.get(5)?,

        place_name: row.get(6)?,
        country: row.get(7)?,
        country_id: row.get(8)?,

        latitude: row.get(9)?,
        longitude: row.get(10)?,
        length: row.get(11)?,
        turns: row.get(12)?,

        total_races_held: row.get(13)?,
        layout_count: row.get(14)?,
        first_race_year: row.get(15)?,
        last_race_year: row.get(16)?,
    })
}

// ============================================================
// CIRCUIT DIRECTORY
// ============================================================

fn query_circuit_page(
    connection: &Connection,
    source_version: &str,
    request: CircuitListRequest,
) -> Result<CircuitPage, String> {
    let search = normalize_search(request.search)?;

    let country_id = normalize_filter_id(request.country_id, "circuit country")?;

    let circuit_type = normalize_circuit_type(request.circuit_type)?;

    let (sort_expression, sort_direction) = resolve_sort(
        request.sort_by.as_deref(),
        request.sort_direction.as_deref(),
    )?;

    let (page, page_size, offset) = resolve_pagination(request.page, request.page_size)?;

    let search_pattern = format!("%{}%", escape_like(&search));

    let filter_sql = "
        WHERE (?1 IS NULL OR c.country_id = ?1)
          AND (?2 IS NULL OR c.type = ?2)
          AND (
                ?3 = ''
                OR c.name COLLATE NOCASE LIKE ?4 ESCAPE '\\'
                OR c.full_name COLLATE NOCASE LIKE ?4 ESCAPE '\\'
                OR COALESCE(c.previous_names, '') COLLATE NOCASE
                    LIKE ?4 ESCAPE '\\'
                OR c.place_name COLLATE NOCASE LIKE ?4 ESCAPE '\\'
                OR country.name COLLATE NOCASE LIKE ?4 ESCAPE '\\'
          )
    ";

    let count_sql = format!(
        "
        SELECT COUNT(*)
        FROM circuit c
        INNER JOIN country country
            ON country.id = c.country_id
        {filter_sql}
        "
    );

    let total_count: i64 = connection
        .query_row(
            &count_sql,
            params![
                country_id.as_deref(),
                circuit_type.as_deref(),
                search,
                search_pattern
            ],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to count matching F1DB circuits: {error}"))?;

    let query = format!(
        "
        {CIRCUIT_SUMMARY_SELECT}
        {filter_sql}
        ORDER BY {sort_expression} {sort_direction},
                 c.full_name COLLATE NOCASE ASC
        LIMIT ?5 OFFSET ?6
        "
    );

    let mut statement = connection
        .prepare(&query)
        .map_err(|error| format!("Unable to prepare the F1DB circuit query: {error}"))?;

    let items = statement
        .query_map(
            params![
                country_id.as_deref(),
                circuit_type.as_deref(),
                search,
                search_pattern,
                i64::from(page_size),
                offset
            ],
            map_circuit_summary,
        )
        .map_err(|error| format!("Unable to execute the F1DB circuit query: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read F1DB circuit results: {error}"))?;

    let total_pages = if total_count == 0 {
        0
    } else {
        ((total_count as u64 + u64::from(page_size) - 1) / u64::from(page_size)) as u32
    };

    Ok(CircuitPage {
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

fn query_circuit_filter_options(
    connection: &Connection,
    source_version: &str,
) -> Result<CircuitFilterOptions, String> {
    let total_circuits: i64 = connection
        .query_row("SELECT COUNT(*) FROM circuit", [], |row| row.get(0))
        .map_err(|error| format!("Unable to count F1DB circuits: {error}"))?;

    let mut country_statement = connection
        .prepare(
            "
            SELECT
                country.id,
                country.name,
                COUNT(c.id)
            FROM circuit c
            INNER JOIN country country
                ON country.id = c.country_id
            GROUP BY country.id, country.name
            ORDER BY country.name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare circuit country options: {error}"))?;

    let countries = country_statement
        .query_map([], |row| {
            Ok(CircuitCountry {
                id: row.get(0)?,
                name: row.get(1)?,
                circuit_count: row.get(2)?,
            })
        })
        .map_err(|error| format!("Unable to query circuit countries: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read circuit countries: {error}"))?;

    let mut type_statement = connection
        .prepare(
            "
            SELECT
                type,
                COUNT(*)
            FROM circuit
            GROUP BY type
            ORDER BY type ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare circuit type options: {error}"))?;

    let circuit_types = type_statement
        .query_map([], |row| {
            Ok(CircuitTypeOption {
                id: row.get(0)?,
                circuit_count: row.get(1)?,
            })
        })
        .map_err(|error| format!("Unable to query circuit types: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read circuit types: {error}"))?;

    Ok(CircuitFilterOptions {
        source_version: source_version.to_string(),
        total_circuits,
        countries,
        circuit_types,
    })
}

// ============================================================
// CIRCUIT LAYOUT HISTORY
// ============================================================

fn query_circuit_layouts(
    connection: &Connection,
    circuit_id: &str,
) -> Result<Vec<CircuitLayoutSummary>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                cl.id,
                cl.effective,
                cl.length,
                cl.turns,

                COUNT(r.id),
                MIN(r.year),
                MAX(r.year)

            FROM circuit_layout cl

            LEFT JOIN race r
                ON r.circuit_layout_id = cl.id

            WHERE cl.circuit_id = ?1

            GROUP BY
                cl.id,
                cl.effective,
                cl.length,
                cl.turns

            ORDER BY
                cl.effective DESC,
                cl.length DESC,
                cl.id ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare circuit layouts: {error}"))?;

    statement
        .query_map(params![circuit_id], |row| {
            Ok(CircuitLayoutSummary {
                id: row.get(0)?,
                effective: row.get(1)?,
                length: row.get(2)?,
                turns: row.get(3)?,
                race_count: row.get(4)?,
                first_race_year: row.get(5)?,
                last_race_year: row.get(6)?,
            })
        })
        .map_err(|error| format!("Unable to query circuit layouts: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read circuit layouts: {error}"))
}

// ============================================================
// GRAND PRIX HISTORY
// ============================================================

fn query_circuit_grand_prix_history(
    connection: &Connection,
    circuit_id: &str,
) -> Result<Vec<CircuitGrandPrixHistory>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                gp.id,
                gp.name,
                gp.full_name,

                COUNT(r.id),
                MIN(r.year),
                MAX(r.year),
                MIN(r.date),
                MAX(r.date)

            FROM race r

            INNER JOIN grand_prix gp
                ON gp.id = r.grand_prix_id

            WHERE r.circuit_id = ?1

            GROUP BY
                gp.id,
                gp.name,
                gp.full_name

            ORDER BY
    MIN(r.date) ASC,
    gp.full_name COLLATE NOCASE ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare circuit Grand Prix history: {error}"))?;

    statement
        .query_map(params![circuit_id], |row| {
            Ok(CircuitGrandPrixHistory {
                grand_prix_id: row.get(0)?,
                grand_prix_name: row.get(1)?,
                grand_prix_full_name: row.get(2)?,
                race_count: row.get(3)?,
                first_year: row.get(4)?,
                last_year: row.get(5)?,
                first_race_date: row.get(6)?,
                last_race_date: row.get(7)?,
            })
        })
        .map_err(|error| format!("Unable to query circuit Grand Prix history: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read circuit Grand Prix history: {error}"))
}

// ============================================================
// INDIVIDUAL RACE HISTORY
// ============================================================

fn query_circuit_race_history(
    connection: &Connection,
    circuit_id: &str,
) -> Result<Vec<CircuitRaceHistory>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                r.id,
                r.year,
                r.round,
                r.date,

                gp.id,
                gp.name,
                gp.full_name,

                r.official_name,
                r.circuit_layout_id,

                r.course_length,
                r.turns,
                r.laps,
                r.distance

            FROM race r

            INNER JOIN grand_prix gp
                ON gp.id = r.grand_prix_id

            WHERE r.circuit_id = ?1

            ORDER BY
                r.year DESC,
                r.round DESC
            ",
        )
        .map_err(|error| format!("Unable to prepare circuit race history: {error}"))?;

    statement
        .query_map(params![circuit_id], |row| {
            Ok(CircuitRaceHistory {
                id: row.get(0)?,
                year: row.get(1)?,
                round: row.get(2)?,
                date: row.get(3)?,

                grand_prix_id: row.get(4)?,
                grand_prix_name: row.get(5)?,
                grand_prix_full_name: row.get(6)?,

                official_name: row.get(7)?,
                circuit_layout_id: row.get(8)?,

                course_length: row.get(9)?,
                turns: row.get(10)?,
                laps: row.get(11)?,
                distance: row.get(12)?,
            })
        })
        .map_err(|error| format!("Unable to query circuit race history: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read circuit race history: {error}"))
}

// ============================================================
// CIRCUIT PROFILE
// ============================================================

fn query_circuit_profile(
    connection: &Connection,
    source_version: &str,
    circuit_id: &str,
) -> Result<CircuitProfile, String> {
    let sql = format!("{CIRCUIT_SUMMARY_SELECT} WHERE c.id = ?1");

    let circuit = connection
        .query_row(&sql, params![circuit_id], map_circuit_summary)
        .optional()
        .map_err(|error| format!("Unable to query the F1DB circuit profile: {error}"))?
        .ok_or_else(|| format!("Circuit '{circuit_id}' was not found in F1DB."))?;

    let layouts = query_circuit_layouts(connection, circuit_id)?;

    let grand_prix_history = query_circuit_grand_prix_history(connection, circuit_id)?;

    let race_history = query_circuit_race_history(connection, circuit_id)?;

    Ok(CircuitProfile {
        source_version: source_version.to_string(),
        circuit,
        layouts,
        grand_prix_history,
        race_history,
    })
}

// ============================================================
// TAURI COMMANDS
// ============================================================

#[tauri::command]
pub fn list_f1db_circuits(
    library: State<'_, F1LibraryState>,
    request: CircuitListRequest,
) -> Result<CircuitPage, String> {
    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_circuit_page(&connection, &source_version, request)
}

#[tauri::command]
pub fn get_f1db_circuit_filter_options(
    library: State<'_, F1LibraryState>,
) -> Result<CircuitFilterOptions, String> {
    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_circuit_filter_options(&connection, &source_version)
}

#[tauri::command]
pub fn get_f1db_circuit(
    library: State<'_, F1LibraryState>,
    circuit_id: String,
) -> Result<CircuitProfile, String> {
    let circuit_id = normalize_circuit_id(&circuit_id)?;

    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_circuit_profile(&connection, &source_version, circuit_id)
}

// ============================================================
// UNIT TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_fixture() -> Connection {
        let connection = Connection::open_in_memory().expect("Fixture database should open");

        connection
            .execute_batch(
                "
                CREATE TABLE country (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL
                );

                CREATE TABLE circuit (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    full_name TEXT NOT NULL,
                    previous_names TEXT,
                    type TEXT NOT NULL,
                    direction TEXT NOT NULL,
                    place_name TEXT NOT NULL,
                    country_id TEXT NOT NULL,
                    latitude REAL NOT NULL,
                    longitude REAL NOT NULL,
                    length REAL NOT NULL,
                    turns INTEGER NOT NULL,
                    total_races_held INTEGER NOT NULL
                );

                CREATE TABLE circuit_layout (
                    id TEXT PRIMARY KEY,
                    circuit_id TEXT NOT NULL,
                    effective INTEGER NOT NULL,
                    length REAL NOT NULL,
                    turns INTEGER NOT NULL
                );

                CREATE TABLE grand_prix (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    full_name TEXT NOT NULL
                );

                CREATE TABLE race (
                    id INTEGER PRIMARY KEY,
                    year INTEGER NOT NULL,
                    round INTEGER NOT NULL,
                    date TEXT NOT NULL,
                    grand_prix_id TEXT NOT NULL,
                    circuit_id TEXT NOT NULL,
                    circuit_layout_id TEXT NOT NULL,
                    official_name TEXT NOT NULL,
                    course_length REAL NOT NULL,
                    turns INTEGER NOT NULL,
                    laps INTEGER NOT NULL,
                    distance REAL NOT NULL
                );

                INSERT INTO country (id, name)
                VALUES
                    ('gb', 'United Kingdom'),
                    ('it', 'Italy');

                INSERT INTO circuit (
                    id, name, full_name, previous_names,
                    type, direction, place_name, country_id,
                    latitude, longitude, length, turns,
                    total_races_held
                )
                VALUES
                    (
                        'silverstone',
                        'Silverstone',
                        'Silverstone Circuit',
                        'Silverstone Aerodrome',
                        'RACE',
                        'CLOCKWISE',
                        'Silverstone',
                        'gb',
                        52.0786,
                        -1.0169,
                        5.891,
                        18,
                        2
                    ),
                    (
                        'monza',
                        'Monza',
                        'Autodromo Nazionale Monza',
                        NULL,
                        'RACE',
                        'CLOCKWISE',
                        'Monza',
                        'it',
                        45.6156,
                        9.2811,
                        5.793,
                        11,
                        1
                    );

                INSERT INTO circuit_layout (
                    id, circuit_id, effective, length, turns
                )
                VALUES
                    ('silverstone-gp', 'silverstone', 1, 5.891, 18),
                    ('silverstone-short', 'silverstone', 0, 2.638, 6),
                    ('monza-gp', 'monza', 1, 5.793, 11);

                INSERT INTO grand_prix (id, name, full_name)
                VALUES
                    ('british', 'British Grand Prix', 'British Grand Prix'),
                    ('70th', '70th Anniversary Grand Prix',
                     '70th Anniversary Grand Prix'),
                    ('italian', 'Italian Grand Prix', 'Italian Grand Prix');

                INSERT INTO race (
                    id, year, round, date, grand_prix_id,
                    circuit_id, circuit_layout_id, official_name,
                    course_length, turns, laps, distance
                )
                VALUES
                    (
                        100, 2020, 5, '2020-08-02',
                        'british', 'silverstone', 'silverstone-gp',
                        'Formula 1 Pirelli British Grand Prix 2020',
                        5.891, 18, 52, 306.198
                    ),
                    (
                        101, 2020, 6, '2020-08-09',
                        '70th', 'silverstone', 'silverstone-gp',
                        'Formula 1 Emirates 70th Anniversary Grand Prix 2020',
                        5.891, 18, 52, 306.198
                    ),
                    (
                        102, 2021, 10, '2021-09-12',
                        'italian', 'monza', 'monza-gp',
                        'Formula 1 Heineken Gran Premio d’Italia 2021',
                        5.793, 11, 53, 306.72
                    );
                ",
            )
            .expect("Fixture schema and data should be created");

        connection
    }

    #[test]
    fn directory_returns_circuit_statistics() {
        let connection = create_fixture();

        let page = query_circuit_page(&connection, "2026.0.0", CircuitListRequest::default())
            .expect("Circuit directory query should succeed");

        assert_eq!(page.total_count, 2);
        assert_eq!(page.items.len(), 2);

        let silverstone = page
            .items
            .iter()
            .find(|circuit| circuit.id == "silverstone")
            .expect("Silverstone should exist");

        assert_eq!(silverstone.total_races_held, 2);
        assert_eq!(silverstone.layout_count, 2);
        assert_eq!(silverstone.first_race_year, Some(2020));
        assert_eq!(silverstone.last_race_year, Some(2020));
    }

    #[test]
    fn directory_supports_search_and_country_filters() {
        let connection = create_fixture();

        let page = query_circuit_page(
            &connection,
            "2026.0.0",
            CircuitListRequest {
                search: Some("Aerodrome".into()),
                country_id: Some("gb".into()),
                ..Default::default()
            },
        )
        .expect("Filtered circuit query should succeed");

        assert_eq!(page.total_count, 1);
        assert_eq!(page.items[0].id, "silverstone");

        let empty_page = query_circuit_page(
            &connection,
            "2026.0.0",
            CircuitListRequest {
                country_id: Some("it".into()),
                circuit_type: Some("STREET".into()),
                ..Default::default()
            },
        )
        .expect("Empty filtered circuit query should succeed");

        assert_eq!(empty_page.total_count, 0);
        assert!(empty_page.items.is_empty());
    }

    #[test]
    fn circuit_profile_returns_layouts_and_grand_prix_history() {
        let connection = create_fixture();

        let profile = query_circuit_profile(&connection, "2026.0.0", "silverstone")
            .expect("Circuit profile query should succeed");

        assert_eq!(profile.layouts.len(), 2);
        assert_eq!(profile.grand_prix_history.len(), 2);
        assert_eq!(profile.race_history.len(), 2);

        assert_eq!(profile.grand_prix_history[0].grand_prix_id, "british");

        assert_eq!(profile.grand_prix_history[1].grand_prix_id, "70th");

        assert_eq!(profile.race_history[0].year, 2020);
        assert_eq!(profile.race_history[0].circuit_layout_id, "silverstone-gp");
    }

    #[test]
    fn circuit_profile_rejects_unknown_circuit() {
        let connection = create_fixture();

        let result = query_circuit_profile(&connection, "2026.0.0", "unknown");

        assert!(result.is_err());
    }

    #[test]
    fn request_validation_rejects_invalid_values() {
        assert!(normalize_search(Some("x".repeat(81))).is_err());

        assert!(normalize_circuit_type(Some("UNKNOWN".into())).is_err());

        assert!(normalize_circuit_id("").is_err());

        assert!(normalize_filter_id(Some("invalid\nid".into()), "circuit country").is_err());
    }

    #[test]
    fn pagination_is_bounded() {
        let (page, page_size, offset) =
            resolve_pagination(Some(3), Some(500)).expect("Pagination should be valid");

        assert_eq!(page, 3);
        assert_eq!(page_size, MAX_PAGE_SIZE);
        assert_eq!(offset, 200);
    }
}
