import { useEffect, useMemo, useState } from "react";
import {
  Activity,
  AlertCircle,
  Flag,
  Gauge,
  RefreshCw,
  ShieldCheck,
  TrendingUp
} from "lucide-react";

import { getF1DbDriverConsistency } from "../lib/f1-drivers";

import type {
  DriverConsistency,
  DriverConsistencyOutcome,
  DriverSeasonConsistency
} from "../types/f1-driver-consistency";

import "../f1-driver-consistency.css";

interface Props {
  driverId: string;
}

function formatNumber(value: number): string {
  return new Intl.NumberFormat().format(value);
}

function formatPoints(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 2
  }).format(value);
}

function formatRate(value: number | null): string {
  if (value === null || !Number.isFinite(value)) {
    return "—";
  }

  return `${value.toFixed(1)}%`;
}

function rateWidth(value: number | null): number {
  if (value === null || !Number.isFinite(value)) {
    return 0;
  }

  return Math.max(0, Math.min(100, value));
}

function OutcomeList({
  title,
  description,
  items,
  emptyMessage,
  limit
}: {
  title: string;
  description: string;
  items: DriverConsistencyOutcome[];
  emptyMessage: string;
  limit?: number;
}) {
  const visibleItems = limit ? items.slice(0, limit) : items;
  const maximum = Math.max(1, ...visibleItems.map((item) => item.count));

  return (
    <div className="di-consistency-breakdown">
      <div className="di-consistency-subheading">
        <div>
          <h4>{title}</h4>
          <p>{description}</p>
        </div>
        <span>{formatNumber(items.length)} TYPES</span>
      </div>

      {visibleItems.length === 0 ? (
        <div className="di-consistency-empty-inline">
          {emptyMessage}
        </div>
      ) : (
        <div className="di-consistency-bars">
          {visibleItems.map((item) => (
            <div
              className="di-consistency-bar-row"
              key={item.classification}
            >
              <span className="di-consistency-bar-label">
                {item.classification}
              </span>

              <div
                className="di-consistency-bar-track"
                aria-label={`${item.classification}: ${item.count}`}
              >
                <span
                  className="di-consistency-bar-fill"
                  style={{
                    width: `${(item.count / maximum) * 100}%`
                  }}
                />
              </div>

              <strong>{formatNumber(item.count)}</strong>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function SeasonTrend({
  seasons
}: {
  seasons: DriverSeasonConsistency[];
}) {
  const plottedSeasons = useMemo(
    () => seasons.filter(
      (season) => season.classifiedFinishRate !== null
    ),
    [seasons]
  );

  if (plottedSeasons.length === 0) {
    return (
      <div className="di-consistency-empty-inline">
        There are no seasons with an identifiable-start sample for this
        driver.
      </div>
    );
  }

  return (
    <div className="di-consistency-trend">
      <div className="di-consistency-trend-axis">
        <span>100%</span>
        <span>75%</span>
        <span>50%</span>
        <span>25%</span>
        <span>0%</span>
      </div>

      <div
        className="di-consistency-trend-chart"
        role="img"
        aria-label="Classified finish rate by season"
      >
        <div className="di-consistency-gridline di-grid-100" />
        <div className="di-consistency-gridline di-grid-75" />
        <div className="di-consistency-gridline di-grid-50" />
        <div className="di-consistency-gridline di-grid-25" />

        {plottedSeasons.map((season) => {
          const rate = rateWidth(season.classifiedFinishRate);

          return (
            <div
              className="di-consistency-season-column"
              key={season.year}
              title={`${season.year}: ${formatRate(season.classifiedFinishRate)} (${season.classifiedFinishes}/${season.identifiableStarts} classified finishes from identifiable starts)`}
            >
              <div className="di-consistency-season-bar-area">
                <span
                  className="di-consistency-season-bar"
                  style={{ height: `${rate}%` }}
                />
              </div>
              <strong>{season.year}</strong>
              <small>{formatRate(season.classifiedFinishRate)}</small>
              <span className="di-consistency-season-sample">
                {season.classifiedFinishes}/{season.identifiableStarts}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}

function MetricCard({
  label,
  value,
  detail,
  icon
}: {
  label: string;
  value: string;
  detail: string;
  icon: React.ReactNode;
}) {
  return (
    <div className="di-consistency-metric">
      <div className="di-consistency-metric-icon">{icon}</div>
      <span>{label}</span>
      <strong>{value}</strong>
      <small>{detail}</small>
    </div>
  );
}

export default function F1DriverConsistency({
  driverId
}: Props) {
  const [data, setData] = useState<DriverConsistency | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reload, setReload] = useState(0);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setData(null);

    void getF1DbDriverConsistency(driverId)
      .then((result) => {
        if (active) {
          setData(result);
        }
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active) {
          setLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [driverId, reload]);

  if (loading) {
    return (
      <section className="di-consistency-section">
        <div className="di-consistency-heading">
          <div>
            <span className="driver-section-eyebrow">
              DRIVER INTELLIGENCE
            </span>
            <h3>Consistency profile</h3>
          </div>
        </div>

        <div className="di-consistency-state" role="status">
          <span className="di-consistency-spinner">
            <RefreshCw size={19} />
          </span>
          <strong>Analysing race consistency</strong>
          <span>Loading classified finishes and race outcomes...</span>
        </div>
      </section>
    );
  }

  if (error) {
    return (
      <section className="di-consistency-section">
        <div className="di-consistency-heading">
          <div>
            <span className="driver-section-eyebrow">
              DRIVER INTELLIGENCE
            </span>
            <h3>Consistency profile</h3>
          </div>
        </div>

        <div className="di-consistency-state di-consistency-error" role="alert">
          <AlertCircle size={21} />
          <strong>Consistency profile unavailable</strong>
          <span>{error}</span>
          <button
            type="button"
            onClick={() => setReload((value) => value + 1)}
          >
            <RefreshCw size={14} />
            Retry
          </button>
        </div>
      </section>
    );
  }

  if (!data || !data.coverage.hasGrandPrixData) {
    return (
      <section className="di-consistency-section">
        <div className="di-consistency-heading">
          <div>
            <span className="driver-section-eyebrow">
              DRIVER INTELLIGENCE
            </span>
            <h3>Consistency profile</h3>
          </div>
        </div>

        <div className="di-consistency-state">
          <Activity size={21} />
          <strong>No Grand Prix consistency data</strong>
          <span>
            The installed F1DB snapshot contains no Grand Prix race-result
            records for this driver.
          </span>
        </div>
      </section>
    );
  }

  const { overall, coverage, sprint } = data;

  return (
    <section className="di-consistency-section">
      <div className="di-consistency-heading">
        <div>
          <span className="driver-section-eyebrow">
            DRIVER INTELLIGENCE
          </span>
          <h3>Consistency profile</h3>
          <p>
            How often the driver converted identifiable Grand Prix starts
            into classified finishes.
          </p>
        </div>

        <span className="di-consistency-source-tag">
          <ShieldCheck size={13} />
          F1DB DATA
        </span>
      </div>

      <div className="di-consistency-hero">
        <div className="di-consistency-rate">
          <span>CLASSIFIED FINISH RATE</span>
          <strong>{formatRate(overall.classifiedFinishRate)}</strong>
          <div className="di-consistency-rate-track">
            <span
              style={{
                width: `${rateWidth(overall.classifiedFinishRate)}%`
              }}
            />
          </div>
          <small>
            {formatNumber(overall.classifiedFinishes)} classified finishes
            from {formatNumber(overall.identifiableStarts)} identifiable
            starts
          </small>
        </div>

        <div className="di-consistency-hero-stats">
          <div>
            <span>WINS</span>
            <strong>{formatNumber(overall.wins)}</strong>
          </div>
          <div>
            <span>PODIUMS</span>
            <strong>{formatNumber(overall.podiums)}</strong>
          </div>
          <div>
            <span>POINTS</span>
            <strong>{formatPoints(overall.totalPoints)}</strong>
          </div>
        </div>
      </div>

      <div className="di-consistency-metrics">
        <MetricCard
          label="IDENTIFIABLE STARTS"
          value={formatNumber(overall.identifiableStarts)}
          detail={`${formatNumber(coverage.grandPrixEntries)} GP result entries`}
          icon={<Flag size={17} />}
        />
        <MetricCard
          label="CLASSIFIED FINISHES"
          value={formatNumber(overall.classifiedFinishes)}
          detail={`${formatNumber(overall.nonClassifiedStarts)} non-classified starts`}
          icon={<ShieldCheck size={17} />}
        />
        <MetricCard
          label="RECORDED RETIREMENTS"
          value={formatNumber(overall.recordedRetirements)}
          detail="Entries with an explicit retirement reason"
          icon={<AlertCircle size={17} />}
        />
        <MetricCard
          label="POINTS-SCORING RATE"
          value={formatRate(overall.pointsScoringRate)}
          detail={`${formatNumber(overall.pointsScoringEvents)} GP events with points`}
          icon={<TrendingUp size={17} />}
        />
      </div>

      <div className="di-consistency-panel">
        <div className="di-consistency-subheading">
          <div>
            <h4>Season consistency trend</h4>
            <p>Classified finish rate by season</p>
          </div>
          <span>{formatNumber(data.seasons.length)} SEASONS</span>
        </div>

        <SeasonTrend seasons={data.seasons} />

        <p className="di-consistency-chart-note">
          Each bar shows classified finishes divided by identifiable starts
          for that season. The sample below each year is
          classified finishes / identifiable starts. Seasons without
          identifiable starts are omitted from the chart.
        </p>
      </div>

      <div className="di-consistency-breakdown-grid">
        <OutcomeList
          title="Non-classified outcomes"
          description="Recorded result classifications without a numeric finish."
          items={data.nonClassifiedOutcomes}
          emptyMessage="No non-classified classifications recorded."
        />

        <OutcomeList
          title="Recorded retirement reasons"
          description="Explicit retirement reasons in the race-result data."
          items={data.retirementReasons}
          emptyMessage="No explicit retirement reasons recorded."
          limit={8}
        />
      </div>

      <div className="di-consistency-sprint">
        <div className="di-consistency-sprint-icon">
          <Gauge size={19} />
        </div>

        <div className="di-consistency-sprint-copy">
          <span>SPRINT RACE RECORD</span>
          <strong>
            {coverage.hasSprintData
              ? `${formatNumber(sprint.sprintEntries)} sprint entries`
              : "No sprint data recorded"}
          </strong>
          <small>
            Sprint results are reported separately and are not included in
            the Grand Prix classified-finish rate.
          </small>
        </div>

        <div className="di-consistency-sprint-stat">
          <span>POINTS</span>
          <strong>{formatPoints(sprint.totalPoints)}</strong>
        </div>

        <div className="di-consistency-sprint-stat">
          <span>SCORING EVENTS</span>
          <strong>{formatNumber(sprint.pointsScoringEvents)}</strong>
        </div>
      </div>

      <div className="di-consistency-coverage">
        <div className="di-consistency-coverage-heading">
          <ShieldCheck size={15} />
          <strong>Data coverage & methodology</strong>
        </div>

        <div className="di-consistency-coverage-grid">
          <span>Grand Prix result entries</span>
          <strong>{formatNumber(coverage.grandPrixEntries)}</strong>

          <span>Entries with lap data</span>
          <strong>{formatNumber(coverage.entriesWithLapData)}</strong>

          <span>Entries with retirement reason</span>
          <strong>{formatNumber(coverage.entriesWithRetirementReason)}</strong>

          <span>Entries without start evidence</span>
          <strong>
            {formatNumber(coverage.entriesWithoutStartEvidence)}
          </strong>

          <span>Seasons with race results</span>
          <strong>{formatNumber(coverage.seasonsWithRaceResults)}</strong>
        </div>

        <p>
          An identifiable start is inferred from recorded race laps, a
          numeric position, an explicit retirement reason, or selected
          non-classified statuses (DNF, NC, DSQ and EX). Entries without
          this evidence are excluded from the classified-finish-rate
          denominator, but remain included in coverage counts.
        </p>

        <p>
          A non-classified result is not automatically a mechanical
          retirement. Recorded retirement counts and retirement reasons
          include only entries with an explicit retirement-reason field.
        </p>

        <p>
          Points-scoring rate is a separate measure and is not used as the
          consistency rate. Sprint results are also kept separate from
          Grand Prix results.
        </p>
      </div>

      <div className="di-consistency-attribution">
        <ShieldCheck size={14} />
        <span>
          Source: F1DB {data.sourceVersion}. Historical classifications
          and recorded evidence may vary in completeness across seasons.
        </span>
      </div>
    </section>
  );
}