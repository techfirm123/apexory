
import { Fragment, useEffect, useMemo, useState } from "react";
import {
  Activity,
  ArrowDownRight,
  ArrowUpRight,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Flag,
  Gauge,
  LoaderCircle,
  ShieldCheck,
  Swords,
  Timer,
  Trophy,
  UserRound,
  ChartNoAxesCombined
} from "lucide-react";

import { getF1DbDriverEventPerformance } from "../lib/f1-drivers";

import type {
  DriverEventPerformance,
  DriverEventPerformanceRecord
} from "../types/f1-driver-performance";

import F1DriverCareerMilestones from "./F1DriverCareerMilestones";
import F1DriverCareerHighlights from "./F1DriverCareerHighlights";
import F1DriverConstructorEras from "./F1DriverConstructorEras";
import F1DriverSeasonPerformance from "./F1DriverSeasonPerformance";
import F1DriverConsistency from "./F1DriverConsistency";
import F1DriverTeammateBattles from "./F1DriverTeammateBattles";

import "../di-driver-career-milestones.css";
import "../di-driver-constructor-eras.css";
import "../f1-driver-career-highlights.css";
import "../f1-driver-intelligence-workspace.css";

import type {
  DriverSeason,
  DriverTeamSeason
} from "../types/f1-drivers";

import F1DriverCareerArchive from "./F1DriverCareerArchive";

interface Props {
  driverId: string;
  teamHistory: DriverTeamSeason[];
  seasons: DriverSeason[];
  onOpenConstructor: (constructorId: string) => void;
}
type DriverTab =
  | "overview"
  | "career"
  | "performance"
  | "head-to-head"
  | "records";

const TABS: {
  id: DriverTab;
  label: string;
  icon: typeof UserRound;
  description: string;
}[] = [
  {
    id: "overview",
    label: "Overview",
    icon: UserRound,
    description: "The defining moments of the driver's career."
  },
  {
    id: "career",
    label: "Career",
    icon: ChartNoAxesCombined,
    description: "Season-by-season progression and constructor history."
  },
  {
    id: "performance",
    label: "Performance",
    icon: Gauge,
    description: "Consistency, qualifying and race performance."
  },
  {
    id: "head-to-head",
    label: "Head-to-head",
    icon: Swords,
    description: "How the driver compared with their teammates."
  },
  {
    id: "records",
    label: "Records",
    icon: Trophy,
    description: "Standout performances and historical records."
  }
];

function formatNumber(value: number): string {
  return new Intl.NumberFormat().format(value);
}

function formatDate(value: string): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);

  if (!match) {
    return value || "Date unavailable";
  }

  const [, year, month, day] = match;
  const date = new Date(
    Date.UTC(Number(year), Number(month) - 1, Number(day))
  );

  return new Intl.DateTimeFormat(undefined, {
    day: "numeric",
    month: "short",
    year: "numeric",
    timeZone: "UTC"
  }).format(date);
}

function positionLabel(
  positionNumber: number | null,
  positionText: string | null
): string {
  if (positionText) {
    return positionText;
  }

  return positionNumber !== null ? `P${positionNumber}` : "—";
}

function comparePositions(
  qualifying: number | null,
  finish: number | null
): "improved" | "unchanged" | "lower" | "unavailable" {
  if (qualifying === null || finish === null) {
    return "unavailable";
  }

  if (finish < qualifying) return "improved";
  if (finish > qualifying) return "lower";

  return "unchanged";
}

function bestQualifyingTime(
  event: DriverEventPerformanceRecord
): string {
  const candidates = [
    event.qualifyingTime,
    event.qualifyingQ3,
    event.qualifyingQ2,
    event.qualifyingQ1
  ];

  return (
    candidates.find(
      (value): value is string =>
        typeof value === "string" && value.trim().length > 0
    ) ?? "Not recorded"
  );
}

function PositionChange({
  event
}: {
  event: DriverEventPerformanceRecord;
}) {
  const result = comparePositions(
    event.qualifyingPositionNumber,
    event.finishPositionNumber
  );

  if (result === "unavailable") {
    return <span className="di-position-neutral">—</span>;
  }

  if (result === "unchanged") {
    return <span className="di-position-neutral">No change</span>;
  }

  const difference = Math.abs(
    event.qualifyingPositionNumber! - event.finishPositionNumber!
  );

  return (
    <span className={`di-position-change di-position-${result}`}>
      {result === "improved"
        ? <ArrowUpRight size={13} />
        : <ArrowDownRight size={13} />}
      {difference}
    </span>
  );
}

function EventDetails({
  event
}: {
  event: DriverEventPerformanceRecord;
}) {
  return (
    <div className="di-event-details">
      <div className="di-event-detail-group">
        <span className="di-detail-heading">
          <Timer size={13} />
          QUALIFYING
        </span>

        <div className="di-detail-grid">
          <span>Best recorded time</span>
          <strong>{bestQualifyingTime(event)}</strong>

          <span>Q1</span>
          <strong>{event.qualifyingQ1 || "—"}</strong>

          <span>Q2</span>
          <strong>{event.qualifyingQ2 || "—"}</strong>

          <span>Q3</span>
          <strong>{event.qualifyingQ3 || "—"}</strong>

          <span>Laps</span>
          <strong>
            {event.qualifyingLaps === null
              ? "—"
              : formatNumber(event.qualifyingLaps)}
          </strong>
        </div>
      </div>

      <div className="di-event-detail-group">
        <span className="di-detail-heading">
          <Flag size={13} />
          RACE
        </span>

        <div className="di-detail-grid">
          <span>Race time</span>
          <strong>{event.raceTime || "Not recorded"}</strong>

          <span>Completed laps</span>
          <strong>
            {event.raceLaps === null
              ? "—"
              : formatNumber(event.raceLaps)}
          </strong>

          <span>Points</span>
          <strong>
            {event.racePoints === null
              ? "—"
              : new Intl.NumberFormat(undefined, {
                  maximumFractionDigits: 2
                }).format(event.racePoints)}
          </strong>

          <span>Positions gained</span>
          <strong>
            {event.positionsGained === null
              ? "—"
              : event.positionsGained > 0
                ? `+${event.positionsGained}`
                : String(event.positionsGained)}
          </strong>

          <span>Retirement</span>
          <strong>{event.retirementReason || "—"}</strong>
        </div>
      </div>
    </div>
  );
}

function EventPerformancePanel({
  driverId
}: {
  driverId: string;
}) {
  const [data, setData] = useState<DriverEventPerformance | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [expandedRaceId, setExpandedRaceId] = useState<number | null>(null);
  const [reload, setReload] = useState(0);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setData(null);
    setExpandedRaceId(null);

    void getF1DbDriverEventPerformance(driverId)
      .then((result) => {
        if (active) {
          setData(result);
          setError(null);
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
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [driverId, reload]);

  const comparison = useMemo(() => {
    const comparable = (data?.events ?? []).filter(
      (event) =>
        event.qualifyingPositionNumber !== null &&
        event.finishPositionNumber !== null
    );

    return comparable.reduce(
      (result, event) => {
        const change = comparePositions(
          event.qualifyingPositionNumber,
          event.finishPositionNumber
        );

        if (change === "improved") result.improved += 1;
        else if (change === "lower") result.lower += 1;
        else if (change === "unchanged") result.unchanged += 1;

        return result;
      },
      { improved: 0, unchanged: 0, lower: 0 }
    );
  }, [data]);

  if (loading) {
    return (
      <div className="di-state" role="status">
        <LoaderCircle size={21} className="driver-spinning" />
        <strong>Analysing event records</strong>
        <span>Loading qualifying and race performance...</span>
      </div>
    );
  }

  if (error) {
    return (
      <div className="di-state di-state-error" role="alert">
        <ShieldCheck size={21} />
        <strong>Event performance unavailable</strong>
        <span>{error}</span>
        <button
          type="button"
          onClick={() => setReload((value) => value + 1)}
        >
          Retry
        </button>
      </div>
    );
  }

  if (!data || data.events.length === 0) {
    return (
      <div className="di-state">
        <Activity size={21} />
        <strong>No event-level records available</strong>
        <span>
          The installed F1DB snapshot contains no qualifying or race
          result records for this driver.
        </span>
      </div>
    );
  }

  return (
    <section className="di-performance-section">
      <div className="di-section-heading">
        <div>
          <span className="driver-section-eyebrow">
            RACE-BY-RACE ANALYSIS
          </span>
          <h3>Event performance</h3>
          <p>
            Qualifying position, starting grid and race finish across
            recorded Grand Prix events.
          </p>
        </div>

        <span className="di-event-total">
          {formatNumber(data.coverage.totalEvents)} EVENTS
        </span>
      </div>

      <div className="di-coverage-grid">
        <div className="di-coverage-card">
          <span>QUALIFYING RECORDS</span>
          <strong>
            {formatNumber(data.coverage.eventsWithQualifying)}
          </strong>
          <small>
            of {formatNumber(data.coverage.totalEvents)} events
          </small>
        </div>

        <div className="di-coverage-card">
          <span>RACE RESULTS</span>
          <strong>
            {formatNumber(data.coverage.eventsWithRaceResult)}
          </strong>
          <small>
            of {formatNumber(data.coverage.totalEvents)} events
          </small>
        </div>

        <div className="di-coverage-card">
          <span>GRID POSITIONS</span>
          <strong>
            {formatNumber(data.coverage.eventsWithGridPosition)}
          </strong>
          <small>
            of {formatNumber(data.coverage.totalEvents)} events
          </small>
        </div>
      </div>

      <div className="di-comparison-panel">
        <div className="di-comparison-heading">
          <div>
            <span className="di-detail-heading">
              <Activity size={14} />
              QUALIFYING TO FINISH
            </span>
            <strong>Race outcome comparison</strong>
          </div>

          <span className="di-comparison-sample">
            {formatNumber(
              comparison.improved +
              comparison.unchanged +
              comparison.lower
            )} comparable events
          </span>
        </div>

        <div className="di-comparison-results">
          <div className="di-comparison-result di-result-improved">
            <ArrowUpRight size={17} />
            <strong>{comparison.improved}</strong>
            <span>Improved</span>
          </div>

          <div className="di-comparison-result di-result-same">
            <CheckCircle2 size={16} />
            <strong>{comparison.unchanged}</strong>
            <span>Unchanged</span>
          </div>

          <div className="di-comparison-result di-result-lower">
            <ArrowDownRight size={17} />
            <strong>{comparison.lower}</strong>
            <span>Lower finish</span>
          </div>
        </div>

        <p className="di-comparison-note">
          Compares numeric qualifying position with numeric race finish.
          Events with missing or unranked values are excluded.
        </p>
      </div>

      <div className="di-events-heading">
        <div>
          <span className="driver-section-eyebrow">
            RACE-BY-RACE RECORD
          </span>
          <h4>Event history</h4>
        </div>
        <span>{formatNumber(data.events.length)} RECORDS</span>
      </div>

      <div className="di-events-table-wrap">
        <table className="di-events-table">
          <thead>
            <tr>
              <th>EVENT</th>
              <th>CONSTRUCTOR</th>
              <th>QUALI</th>
              <th>GRID</th>
              <th>FINISH</th>
              <th>VS QUALI</th>
              <th aria-label="Details" />
            </tr>
          </thead>

          <tbody>
            {data.events.map((event) => {
              const expanded = expandedRaceId === event.raceId;

              return (
                <Fragment key={event.raceId}>
                  <tr>
                    <td className="di-event-name">
                      <strong>{event.officialName}</strong>
                      <small>
                        {event.year} · Round {event.round} · {formatDate(event.date)}
                      </small>
                    </td>

                    <td className="di-constructor-name">
                      {event.constructorName ?? "Not recorded"}
                    </td>

                    <td>
                      {positionLabel(
                        event.qualifyingPositionNumber,
                        event.qualifyingPositionText
                      )}
                    </td>

                    <td>
                      {positionLabel(
                        event.gridPositionNumber,
                        event.gridPositionText
                      )}
                    </td>

                    <td className="di-finish-position">
                      {positionLabel(
                        event.finishPositionNumber,
                        event.finishPositionText
                      )}
                    </td>

                    <td>
                      <PositionChange event={event} />
                    </td>

                    <td>
                      <button
                        type="button"
                        className="di-expand-button"
                        aria-label={
                          expanded
                            ? `Hide details for ${event.officialName}`
                            : `Show details for ${event.officialName}`
                        }
                        aria-expanded={expanded}
                        onClick={() => {
                          setExpandedRaceId(
                            expanded ? null : event.raceId
                          );
                        }}
                      >
                        {expanded
                          ? <ChevronUp size={15} />
                          : <ChevronDown size={15} />}
                      </button>
                    </td>
                  </tr>

                  {expanded && (
                    <tr className="di-expanded-row">
                      <td colSpan={7}>
                        <EventDetails event={event} />
                      </td>
                    </tr>
                  )}
                </Fragment>
              );
            })}
          </tbody>
        </table>
      </div>

      <div className="di-performance-attribution">
        <ShieldCheck size={14} />
        <span>
          Source: F1DB {data.sourceVersion}. Grid position is recorded
          separately from qualifying position. Missing records are not
          interpreted as zero or as a classified finish.
        </span>
      </div>
    </section>
  );
}

export default function F1DriverEventPerformance({
  driverId,
  teamHistory,
  seasons,
  onOpenConstructor
}: Props) {
  const [activeTab, setActiveTab] = useState<DriverTab>("overview");

  useEffect(() => {
    setActiveTab("overview");
  }, [driverId]);

  const activeDefinition = TABS.find((tab) => tab.id === activeTab)!;

  return (
    <section className="di-workspace">
      <div className="di-workspace-heading">
        <div>
          <span className="driver-section-eyebrow">
            DRIVER INTELLIGENCE
          </span>
          <h3>Explore the career</h3>
          <p>{activeDefinition.description}</p>
        </div>
      </div>

      <nav
        className="di-workspace-tabs"
        aria-label="Driver intelligence sections"
      >
        {TABS.map((tab) => {
          const Icon = tab.icon;
          const selected = activeTab === tab.id;

          return (
            <button
              type="button"
              key={tab.id}
              className={`di-workspace-tab${selected ? " is-active" : ""}`}
              aria-current={selected ? "page" : undefined}
              onClick={() => setActiveTab(tab.id)}
            >
              <Icon size={15} />
              <span>{tab.label}</span>
            </button>
          );
        })}
      </nav>

      <div
        className="di-workspace-content"
        key={`${driverId}-${activeTab}`}
      >
        {activeTab === "overview" && (
          <div className="di-workspace-panel">
            <F1DriverCareerMilestones driverId={driverId} />
          </div>
        )}

        {activeTab === "career" && (
  <div className="di-workspace-panel">
    <F1DriverConstructorEras driverId={driverId} />
    <F1DriverSeasonPerformance driverId={driverId} />

    <F1DriverCareerArchive
      teamHistory={teamHistory}
      seasons={seasons}
      onOpenConstructor={onOpenConstructor}
    />
  </div>
)}

        {activeTab === "performance" && (
          <div className="di-workspace-panel">
            <F1DriverConsistency driverId={driverId} />
            <EventPerformancePanel driverId={driverId} />
          </div>
        )}

        {activeTab === "head-to-head" && (
          <div className="di-workspace-panel">
            <F1DriverTeammateBattles driverId={driverId} />
          </div>
        )}

        {activeTab === "records" && (
          <div className="di-workspace-panel">
            <F1DriverCareerHighlights driverId={driverId} />
          </div>
        )}
      </div>
    </section>
  );
}
