
import { useEffect, useMemo, useState } from "react";
import {
  Activity,
  Award,
  ChevronDown,
  Flag,
  LoaderCircle,
  ShieldCheck,
  Trophy,
  TrendingUp
} from "lucide-react";

import { getF1DbDriverSeasonPerformance } from "../lib/f1-drivers";

import type {
  DriverSeasonPerformance,
  DriverSeasonPerformanceRecord
} from "../types/f1-driver-season-performance";

import "../f1-driver-season-performance.css";

interface Props {
  driverId: string;
}

function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 1
  }).format(value);
}

function formatPoints(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 2
  }).format(value);
}

function formatAverage(value: number | null): string {
  return value === null ? "—" : value.toFixed(2);
}

function championshipLabel(
  season: DriverSeasonPerformanceRecord
): string {
  if (season.championshipPositionText) {
    return season.championshipPositionText;
  }

  if (season.championshipPosition !== null) {
    return `P${season.championshipPosition}`;
  }

  return "Not recorded";
}

function CareerPointsChart({
  seasons,
  selectedYear,
  onSelect
}: {
  seasons: DriverSeasonPerformanceRecord[];
  selectedYear: number;
  onSelect: (year: number) => void;
}) {
  const width = 760;
  const height = 190;
  const left = 42;
  const right = 18;
  const top = 18;
  const bottom = 32;

  const plotWidth = width - left - right;
  const plotHeight = height - top - bottom;

  const maxPoints = Math.max(
    1,
    ...seasons.map((season) => season.points)
  );

  const points = seasons.map((season, index) => {
    const x =
      seasons.length === 1
        ? left + plotWidth / 2
        : left + (index / (seasons.length - 1)) * plotWidth;

    const y =
      top + plotHeight - (season.points / maxPoints) * plotHeight;

    return { x, y, season };
  });

  const line = points
    .map((point, index) =>
      `${index === 0 ? "M" : "L"} ${point.x} ${point.y}`
    )
    .join(" ");

  const area = points.length > 0
    ? `${line} L ${points[points.length - 1].x} ${top + plotHeight} L ${points[0].x} ${top + plotHeight} Z`
    : "";

  return (
    <div className="di-season-chart">
      <div className="di-season-chart-heading">
        <div>
          <span className="di-season-eyebrow">CAREER PROGRESSION</span>
          <h4>Championship points by season</h4>
        </div>
        <span className="di-season-chart-unit">POINTS</span>
      </div>

      {seasons.length === 0 ? (
        <div className="di-season-empty">
          No season records available.
        </div>
      ) : (
        <>
          <svg
            className="di-season-chart-svg"
            viewBox={`0 0 ${width} ${height}`}
            role="img"
            aria-label="Career championship points by season. Select a point to inspect a season."
          >
            {[0, 0.5, 1].map((fraction) => {
              const y = top + plotHeight * fraction;
              const value = maxPoints * (1 - fraction);

              return (
                <g key={fraction}>
                  <line
                    x1={left}
                    y1={y}
                    x2={width - right}
                    y2={y}
                    className="di-season-chart-gridline"
                  />
                  <text
                    x={left - 9}
                    y={y + 3}
                    textAnchor="end"
                    className="di-season-chart-axis"
                  >
                    {formatNumber(value)}
                  </text>
                </g>
              );
            })}

            <path d={area} className="di-season-chart-area" />
            <path d={line} className="di-season-chart-line" />

            {points.map(({ x, y, season }) => (
              <g
                key={season.year}
                className={
                  season.year === selectedYear
                    ? "di-season-chart-point is-selected"
                    : "di-season-chart-point"
                }
                role="button"
                tabIndex={0}
                aria-label={`${season.year}: ${formatPoints(season.points)} points`}
                onClick={() => onSelect(season.year)}
                onKeyDown={(event) => {
                  if (event.key === "Enter" || event.key === " ") {
                    event.preventDefault();
                    onSelect(season.year);
                  }
                }}
              >
                <circle
                  cx={x}
                  cy={y}
                  r={season.year === selectedYear ? 6 : 4}
                />
                <text
                  x={x}
                  y={height - 9}
                  textAnchor="middle"
                  className="di-season-chart-year"
                >
                  {season.year}
                </text>
              </g>
            ))}
          </svg>

          <div className="di-season-chart-hint">
            Select a season point to inspect its performance.
          </div>
        </>
      )}
    </div>
  );
}

function SeasonMetric({
  label,
  value,
  description
}: {
  label: string;
  value: string;
  description?: string;
}) {
  return (
    <div className="di-season-metric">
      <span>{label}</span>
      <strong>{value}</strong>
      {description && <small>{description}</small>}
    </div>
  );
}

function SeasonDetail({
  season
}: {
  season: DriverSeasonPerformanceRecord;
}) {
  return (
    <div className="di-season-detail">
      <div className="di-season-detail-heading">
        <div>
          <span className="di-season-eyebrow">
            SELECTED SEASON
          </span>
          <h4>{season.year} Season</h4>
        </div>

        {season.championshipWon && (
          <span className="di-season-champion">
            <Trophy size={13} />
            WORLD CHAMPION
          </span>
        )}
      </div>

      <div className="di-season-metric-grid">
        <SeasonMetric
          label="CHAMPIONSHIP"
          value={championshipLabel(season)}
        />
        <SeasonMetric
          label="POINTS"
          value={formatPoints(season.points)}
        />
        <SeasonMetric
          label="RACE WINS"
          value={formatNumber(season.raceWins)}
        />
        <SeasonMetric
          label="PODIUMS"
          value={formatNumber(season.podiums)}
        />
        <SeasonMetric
          label="POLES"
          value={formatNumber(season.polePositions)}
        />
        <SeasonMetric
          label="FASTEST LAPS"
          value={formatNumber(season.fastestLaps)}
        />
        <SeasonMetric
          label="RACE STARTS"
          value={formatNumber(season.raceStarts)}
          description={`${formatNumber(season.raceEntries)} entries`}
        />
      </div>

      <div className="di-season-performance-block">
        <div className="di-season-subheading">
          <TrendingUp size={15} />
          <strong>Performance averages</strong>
        </div>

        <div className="di-season-average-grid">
          <div>
            <span>Qualifying</span>
            <strong>{formatAverage(season.averageQualifyingPosition)}</strong>
            <small>
              {formatNumber(season.qualifyingEvents)} events
            </small>
          </div>

          <div>
            <span>Starting grid</span>
            <strong>{formatAverage(season.averageGridPosition)}</strong>
            <small>
              {formatNumber(season.gridPositionEvents)} events
            </small>
          </div>

          <div>
            <span>Race finish</span>
            <strong>{formatAverage(season.averageFinishPosition)}</strong>
            <small>
              {formatNumber(season.raceResultEvents)} results
            </small>
          </div>

          <div>
            <span>Positions gained</span>
            <strong>
              {season.averagePositionsGained === null
                ? "—"
                : `${season.averagePositionsGained > 0 ? "+" : ""}${formatAverage(season.averagePositionsGained)}`}
            </strong>
            <small>Average per race</small>
          </div>
        </div>
      </div>

      <div className="di-season-constructors">
        <div className="di-season-subheading">
          <Flag size={15} />
          <strong>Constructor performance</strong>
          <span>
            {season.constructors.length}{" "}
            {season.constructors.length === 1 ? "team" : "teams"}
          </span>
        </div>

        {season.constructors.length === 0 ? (
          <div className="di-season-empty">
            Constructor-level event data is unavailable for this season.
          </div>
        ) : (
          <div className="di-season-constructor-list">
            {season.constructors.map((constructor) => (
              <article
                className="di-season-constructor-card"
                key={constructor.constructorId}
              >
                <div className="di-season-constructor-heading">
                  <strong>{constructor.constructorName}</strong>
                  <span>
                    {formatPoints(constructor.points)} points
                  </span>
                </div>

                <div className="di-season-constructor-stats">
                  <div>
                    <span>Wins</span>
                    <strong>{constructor.raceWins}</strong>
                  </div>
                  <div>
                    <span>Podiums</span>
                    <strong>{constructor.podiums}</strong>
                  </div>
                  <div>
                    <span>Qualifying avg.</span>
                    <strong>
                      {formatAverage(constructor.averageQualifyingPosition)}
                    </strong>
                  </div>
                  <div>
                    <span>Finish avg.</span>
                    <strong>
                      {formatAverage(constructor.averageFinishPosition)}
                    </strong>
                  </div>
                </div>
              </article>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

export default function F1DriverSeasonPerformance({
  driverId
}: Props) {
  const [data, setData] = useState<DriverSeasonPerformance | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selectedYear, setSelectedYear] = useState<number | null>(null);
  const [reload, setReload] = useState(0);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setData(null);
    setSelectedYear(null);

    void getF1DbDriverSeasonPerformance(driverId)
      .then((result) => {
        if (!active) return;

        setData(result);
        setSelectedYear(
          result.seasons.length > 0
            ? result.seasons[result.seasons.length - 1].year
            : null
        );
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [driverId, reload]);

  const selectedSeason = useMemo(
    () =>
      data?.seasons.find((season) => season.year === selectedYear) ?? null,
    [data, selectedYear]
  );

  if (loading) {
    return (
      <section className="di-season-section">
        <div className="di-season-state" role="status">
          <LoaderCircle size={22} className="driver-spinning" />
          <strong>Building season history</strong>
          <span>Loading championship and performance records...</span>
        </div>
      </section>
    );
  }

  if (error) {
    return (
      <section className="di-season-section">
        <div className="di-season-state is-error" role="alert">
          <ShieldCheck size={22} />
          <strong>Season performance unavailable</strong>
          <span>{error}</span>
          <button
            type="button"
            onClick={() => setReload((value) => value + 1)}
          >
            Retry
          </button>
        </div>
      </section>
    );
  }

  if (!data || data.seasons.length === 0) {
    return (
      <section className="di-season-section">
        <div className="di-season-state">
          <Activity size={22} />
          <strong>No season history available</strong>
          <span>
            The installed F1DB snapshot contains no season records for this driver.
          </span>
        </div>
      </section>
    );
  }

  const { coverage } = data;

  return (
    <section className="di-season-section">
      <div className="di-season-section-heading">
        <div>
          <span className="di-season-eyebrow">
            DRIVER INTELLIGENCE
          </span>
          <h3>Season performance</h3>
          <p>
            Career progression, championship outcomes and constructor
            performance across every recorded season.
          </p>
        </div>

        <span className="di-season-heading-icon">
          <Award size={21} />
        </span>
      </div>

      <div className="di-season-coverage">
        <div>
          <strong>{coverage.totalSeasons}</strong>
          <span>SEASONS</span>
        </div>
        <div>
          <strong>{coverage.seasonsWithQualifying}</strong>
          <span>WITH QUALIFYING</span>
        </div>
        <div>
          <strong>{coverage.seasonsWithRaceResults}</strong>
          <span>WITH RACE RESULTS</span>
        </div>
        <div>
          <strong>{coverage.seasonsWithConstructorData}</strong>
          <span>WITH TEAM DATA</span>
        </div>
      </div>

      <CareerPointsChart
        seasons={data.seasons}
        selectedYear={selectedYear ?? data.seasons[0].year}
        onSelect={setSelectedYear}
      />

      <div className="di-season-selector-row">
        <div>
          <span className="di-season-eyebrow">SEASON EXPLORER</span>
          <h4>Inspect a season</h4>
        </div>

        <label className="di-season-select-wrap">
          <span className="sr-only">Select season</span>
          <select
            value={selectedYear ?? ""}
            onChange={(event) =>
              setSelectedYear(Number(event.target.value))
            }
          >
            {data.seasons.map((season) => (
              <option key={season.year} value={season.year}>
                {season.year}
              </option>
            ))}
          </select>
          <ChevronDown size={15} />
        </label>
      </div>

      {selectedSeason && <SeasonDetail season={selectedSeason} />}

      <div className="di-season-attribution">
        <ShieldCheck size={14} />
        <span>
          Source: F1DB {data.sourceVersion}. Championship standings use
          official season records. Performance averages use available
          numeric event positions only; missing data is not treated as zero.
        </span>
      </div>
    </section>
  );
}
