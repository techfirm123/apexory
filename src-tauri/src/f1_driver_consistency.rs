use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use serde::Serialize;
use tauri::State;

use super::f1_library::F1LibraryState;
use super::f1_library::driver_explorer::open_snapshot_connection;

const MAX_DRIVER_ID_LENGTH: usize = 100;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverConsistency {
    pub source_version: String,
    pub driver_id: String,
    pub coverage: DriverConsistencyCoverage,
    pub overall: DriverConsistencySummary,
    pub seasons: Vec<DriverSeasonConsistency>,
    pub non_classified_outcomes: Vec<DriverOutcomeCount>,
    pub retirement_reasons: Vec<DriverOutcomeCount>,
    pub sprint: DriverSprintConsistency,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverConsistencyCoverage {
    pub grand_prix_entries: i64,
    pub entries_with_lap_data: i64,
    pub entries_with_retirement_reason: i64,
    pub entries_without_start_evidence: i64,
    pub seasons_with_race_results: i64,
    pub has_grand_prix_data: bool,
    pub has_sprint_data: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverConsistencySummary {
    pub identifiable_starts: i64,
    pub classified_finishes: i64,
    pub non_classified_starts: i64,
    pub entries_without_start_evidence: i64,
    pub points_scoring_events: i64,
    pub total_points: f64,
    pub podiums: i64,
    pub wins: i64,
    pub recorded_retirements: i64,
    pub classified_finish_rate: Option<f64>,
    pub points_scoring_rate: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverSeasonConsistency {
    pub year: i64,
    pub grand_prix_entries: i64,
    pub identifiable_starts: i64,
    pub classified_finishes: i64,
    pub non_classified_starts: i64,
    pub entries_without_start_evidence: i64,
    pub points_scoring_events: i64,
    pub total_points: f64,
    pub recorded_retirements: i64,
    pub classified_finish_rate: Option<f64>,
    pub points_scoring_rate: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverOutcomeCount {
    pub classification: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverSprintConsistency {
    pub sprint_entries: i64,
    pub points_scoring_events: i64,
    pub total_points: f64,
}

#[derive(Debug)]
struct RaceRecord {
    year: i64,
    position_number: Option<i64>,
    position_text: Option<String>,
    race_laps: Option<i64>,
    race_points: Option<f64>,
    retirement_reason: Option<String>,
}

#[derive(Debug, Default, Clone)]
struct MutableSummary {
    entries: i64,
    starts: i64,
    classified_finishes: i64,
    non_classified_starts: i64,
    entries_without_start_evidence: i64,
    points_scoring_events: i64,
    total_points: f64,
    podiums: i64,
    wins: i64,
    recorded_retirements: i64,
}

impl MutableSummary {
    fn add(&mut self, record: &RaceRecord) {
        self.entries += 1;

        let status = record
            .position_text
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();

        let has_start_evidence = record.race_laps.unwrap_or(0) > 0
            || record.position_number.is_some()
            || record.retirement_reason.is_some()
            || matches!(status.as_str(), "DNF" | "NC" | "DSQ" | "EX");

        if !has_start_evidence {
            self.entries_without_start_evidence += 1;
            return;
        }

        self.starts += 1;

        if let Some(position) = record.position_number {
            if position > 0 {
                self.classified_finishes += 1;

                if position == 1 {
                    self.wins += 1;
                }

                if position <= 3 {
                    self.podiums += 1;
                }
            } else {
                self.non_classified_starts += 1;
            }
        } else {
            self.non_classified_starts += 1;
        }

        if record.race_points.is_some_and(|points| points > 0.0) {
            self.points_scoring_events += 1;
        }

        self.total_points += record.race_points.unwrap_or(0.0);

        if record.retirement_reason.is_some() {
            self.recorded_retirements += 1;
        }
    }

    fn classified_finish_rate(&self) -> Option<f64> {
        percentage(self.classified_finishes, self.starts)
    }

    fn points_scoring_rate(&self) -> Option<f64> {
        percentage(self.points_scoring_events, self.starts)
    }
}

fn percentage(numerator: i64, denominator: i64) -> Option<f64> {
    if denominator <= 0 {
        None
    } else {
        Some((numerator as f64 / denominator as f64) * 100.0)
    }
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
              AND name IN ('driver', 'race', 'race_data')
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Unable to inspect the F1DB consistency schema: {error}"))?;

    if required_table_count != 3 {
        return Err(
            "The installed F1DB snapshot is missing tables required for driver consistency analysis."
                .into(),
        );
    }

    Ok(())
}

fn query_grand_prix_records(
    connection: &Connection,
    driver_id: &str,
) -> Result<Vec<RaceRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                r.year,
                rd.position_number,
                rd.position_text,
                rd.race_laps,
                rd.race_points,
                rd.race_reason_retired

            FROM race_data rd

            INNER JOIN race r
                ON r.id = rd.race_id

            WHERE rd.driver_id = ?1
              AND rd.type = 'RACE_RESULT'

            ORDER BY r.year ASC, r.round ASC, r.id ASC
            ",
        )
        .map_err(|error| format!("Unable to prepare driver consistency query: {error}"))?;

    statement
        .query_map(params![driver_id], |row| {
            Ok(RaceRecord {
                year: row.get(0)?,
                position_number: row.get(1)?,
                position_text: row.get(2)?,
                race_laps: row.get(3)?,
                race_points: row.get(4)?,
                retirement_reason: row.get(5)?,
            })
        })
        .map_err(|error| format!("Unable to query driver Grand Prix records: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Unable to read driver Grand Prix records: {error}"))
}

fn query_sprint_consistency(
    connection: &Connection,
    driver_id: &str,
) -> Result<DriverSprintConsistency, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                COUNT(*),
                SUM(CASE
                    WHEN race_points > 0 THEN 1
                    ELSE 0
                END),
                SUM(COALESCE(race_points, 0))

            FROM race_data

            WHERE driver_id = ?1
              AND type = 'SPRINT_RACE_RESULT'
            ",
        )
        .map_err(|error| format!("Unable to prepare driver sprint consistency query: {error}"))?;

    statement
        .query_row(params![driver_id], |row| {
            Ok(DriverSprintConsistency {
                sprint_entries: row.get::<_, i64>(0)?,
                points_scoring_events: row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                total_points: row.get::<_, Option<f64>>(2)?.unwrap_or(0.0),
            })
        })
        .map_err(|error| format!("Unable to query driver sprint consistency: {error}"))
}

fn query_non_classified_outcomes(records: &[RaceRecord]) -> Vec<DriverOutcomeCount> {
    let mut counts = BTreeMap::<String, i64>::new();

    for record in records {
        let classification = record
            .position_text
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();

        if classification.is_empty() || record.position_number.is_some() {
            continue;
        }

        *counts.entry(classification).or_insert(0) += 1;
    }

    counts
        .into_iter()
        .map(|(classification, count)| DriverOutcomeCount {
            classification,
            count,
        })
        .collect()
}

fn query_retirement_reasons(records: &[RaceRecord]) -> Vec<DriverOutcomeCount> {
    let mut counts = BTreeMap::<String, i64>::new();

    for record in records {
        let Some(reason) = record.retirement_reason.as_deref() else {
            continue;
        };

        let reason = reason.trim();

        if reason.is_empty() {
            continue;
        }

        *counts.entry(reason.to_string()).or_insert(0) += 1;
    }

    let mut results = counts
        .into_iter()
        .map(|(classification, count)| DriverOutcomeCount {
            classification,
            count,
        })
        .collect::<Vec<_>>();

    results.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.classification.cmp(&right.classification))
    });

    results
}

fn query_driver_consistency(
    connection: &Connection,
    source_version: &str,
    driver_id: &str,
) -> Result<DriverConsistency, String> {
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

    let records = query_grand_prix_records(connection, driver_id)?;

    let mut overall = MutableSummary::default();
    let mut seasons = BTreeMap::<i64, MutableSummary>::new();

    let mut entries_with_lap_data = 0_i64;
    let mut entries_with_retirement_reason = 0_i64;

    for record in &records {
        overall.add(record);

        seasons.entry(record.year).or_default().add(record);

        if record.race_laps.is_some() {
            entries_with_lap_data += 1;
        }

        if record.retirement_reason.is_some() {
            entries_with_retirement_reason += 1;
        }
    }

    let season_records = seasons
        .into_iter()
        .map(|(year, summary)| DriverSeasonConsistency {
            year,
            grand_prix_entries: summary.entries,
            identifiable_starts: summary.starts,
            classified_finishes: summary.classified_finishes,
            non_classified_starts: summary.non_classified_starts,
            entries_without_start_evidence: summary.entries_without_start_evidence,
            points_scoring_events: summary.points_scoring_events,
            total_points: summary.total_points,
            recorded_retirements: summary.recorded_retirements,
            classified_finish_rate: summary.classified_finish_rate(),
            points_scoring_rate: summary.points_scoring_rate(),
        })
        .collect::<Vec<_>>();

    let sprint = query_sprint_consistency(connection, driver_id)?;

    let non_classified_outcomes = query_non_classified_outcomes(&records);
    let retirement_reasons = query_retirement_reasons(&records);

    let coverage = DriverConsistencyCoverage {
        grand_prix_entries: records.len() as i64,
        entries_with_lap_data,
        entries_with_retirement_reason,
        entries_without_start_evidence: overall.entries_without_start_evidence,
        seasons_with_race_results: season_records.len() as i64,
        has_grand_prix_data: !records.is_empty(),
        has_sprint_data: sprint.sprint_entries > 0,
    };

    let summary = DriverConsistencySummary {
        identifiable_starts: overall.starts,
        classified_finishes: overall.classified_finishes,
        non_classified_starts: overall.non_classified_starts,
        entries_without_start_evidence: overall.entries_without_start_evidence,
        points_scoring_events: overall.points_scoring_events,
        total_points: overall.total_points,
        podiums: overall.podiums,
        wins: overall.wins,
        recorded_retirements: overall.recorded_retirements,
        classified_finish_rate: overall.classified_finish_rate(),
        points_scoring_rate: overall.points_scoring_rate(),
    };

    Ok(DriverConsistency {
        source_version: source_version.to_string(),
        driver_id: driver_id.to_string(),
        coverage,
        overall: summary,
        seasons: season_records,
        non_classified_outcomes,
        retirement_reasons,
        sprint,
    })
}

#[tauri::command]
pub fn get_f1db_driver_consistency(
    library: State<'_, F1LibraryState>,
    driver_id: String,
) -> Result<DriverConsistency, String> {
    let driver_id = driver_id.trim();

    validate_driver_id(driver_id)?;

    let (connection, source_version) = open_snapshot_connection(library.inner())?;

    query_driver_consistency(&connection, &source_version, driver_id)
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
                    type TEXT NOT NULL,
                    position_number INTEGER,
                    position_text TEXT,
                    race_laps INTEGER,
                    race_points REAL,
                    race_reason_retired TEXT
                );

                INSERT INTO driver VALUES ('driver-a'), ('driver-b');

                INSERT INTO race VALUES
                    (1, 2020, 1, '2020-03-15', 'Opening Grand Prix'),
                    (2, 2020, 2, '2020-03-22', 'Second Grand Prix'),
                    (3, 2020, 3, '2020-03-29', 'Third Grand Prix'),
                    (4, 2021, 1, '2021-03-21', 'Next Season Grand Prix');

                INSERT INTO race_data VALUES
                    (1, 'driver-a', 'RACE_RESULT', 1, '1', 58, 25, NULL),
                    (2, 'driver-a', 'RACE_RESULT', NULL, 'DNF', 32, 0, 'Engine'),
                    (3, 'driver-a', 'RACE_RESULT', NULL, 'DNS', NULL, 0, NULL),
                    (4, 'driver-a', 'RACE_RESULT', 5, '5', 56, 10, NULL),

                    (1, 'driver-a', 'SPRINT_RACE_RESULT', 3, '3', 17, 6, NULL),
                    (2, 'driver-a', 'SPRINT_RACE_RESULT', 8, '8', 17, 0, NULL),

                    (1, 'driver-b', 'RACE_RESULT', NULL, 'DNQ', NULL, 0, NULL);
                ",
            )
            .unwrap();

        connection
    }

    #[test]
    fn calculates_grand_prix_consistency_without_counting_dns_as_a_start() {
        let connection = fixture();

        let result = query_driver_consistency(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.overall.identifiable_starts, 3);
        assert_eq!(result.overall.classified_finishes, 2);
        assert_eq!(result.overall.non_classified_starts, 1);
        assert_eq!(result.overall.wins, 1);
        assert_eq!(result.overall.podiums, 1);
        assert_eq!(result.overall.points_scoring_events, 2);
        assert_eq!(result.overall.total_points, 35.0);
        assert_eq!(result.overall.recorded_retirements, 1);
        assert_eq!(result.coverage.grand_prix_entries, 4);
        assert_eq!(result.coverage.entries_without_start_evidence, 1);
    }

    #[test]
    fn calculates_rates_using_identifiable_starts_only() {
        let connection = fixture();

        let result = query_driver_consistency(&connection, "test", "driver-a").unwrap();

        assert_eq!(
            result.overall.classified_finish_rate,
            Some((2.0 / 3.0) * 100.0)
        );

        assert_eq!(
            result.overall.points_scoring_rate,
            Some((2.0 / 3.0) * 100.0)
        );
    }

    #[test]
    fn keeps_sprint_results_separate_from_grand_prix_metrics() {
        let connection = fixture();

        let result = query_driver_consistency(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.sprint.sprint_entries, 2);
        assert_eq!(result.sprint.points_scoring_events, 1);
        assert_eq!(result.sprint.total_points, 6.0);

        assert_eq!(result.overall.identifiable_starts, 3);
        assert_eq!(result.overall.total_points, 35.0);
    }

    #[test]
    fn groups_non_classified_outcomes_without_treating_them_as_retirements() {
        let connection = fixture();

        let result = query_driver_consistency(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.non_classified_outcomes.len(), 2);
        assert_eq!(result.non_classified_outcomes[0].classification, "DNF");
        assert_eq!(result.non_classified_outcomes[1].classification, "DNS");

        assert_eq!(result.overall.recorded_retirements, 1);
    }

    #[test]
    fn groups_explicit_retirement_reasons_separately() {
        let connection = fixture();

        connection
            .execute(
                "
                UPDATE race_data
                SET race_reason_retired = 'Engine'
                WHERE race_id = 4
                  AND driver_id = 'driver-a'
                  AND type = 'RACE_RESULT'
                ",
                [],
            )
            .unwrap();

        let result = query_driver_consistency(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.retirement_reasons.len(), 1);
        assert_eq!(result.retirement_reasons[0].classification, "Engine");
        assert_eq!(result.retirement_reasons[0].count, 2);
    }

    #[test]
    fn returns_season_level_consistency_in_chronological_order() {
        let connection = fixture();

        let result = query_driver_consistency(&connection, "test", "driver-a").unwrap();

        assert_eq!(result.seasons.len(), 2);
        assert_eq!(result.seasons[0].year, 2020);
        assert_eq!(result.seasons[0].grand_prix_entries, 3);
        assert_eq!(result.seasons[0].identifiable_starts, 2);
        assert_eq!(result.seasons[1].year, 2021);
        assert_eq!(result.seasons[1].classified_finishes, 1);
    }

    #[test]
    fn returns_empty_consistency_for_a_valid_driver_without_race_results() {
        let connection = fixture();

        let result = query_driver_consistency(&connection, "test", "driver-b").unwrap();

        assert_eq!(result.coverage.grand_prix_entries, 1);
        assert_eq!(result.overall.identifiable_starts, 0);
        assert_eq!(result.overall.classified_finish_rate, None);
        assert_eq!(result.overall.points_scoring_rate, None);
    }

    #[test]
    fn rejects_unknown_drivers() {
        let connection = fixture();

        assert!(query_driver_consistency(&connection, "test", "unknown-driver").is_err());
    }

    #[test]
    fn rejects_invalid_driver_identifiers() {
        assert!(validate_driver_id("").is_err());
        assert!(validate_driver_id(&"x".repeat(101)).is_err());
        assert!(validate_driver_id("invalid\nid").is_err());
    }

    #[test]
    fn percentage_returns_none_for_zero_denominator() {
        assert_eq!(percentage(0, 0), None);
        assert_eq!(percentage(1, 0), None);
        assert_eq!(percentage(1, 2), Some(50.0));
    }
}
