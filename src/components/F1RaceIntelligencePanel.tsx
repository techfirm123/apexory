import { useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";

import {
  Activity,
  ArrowDownRight,
  ArrowUpRight,
  Flag,
  Gauge,
  LoaderCircle,
  RefreshCw,
  ShieldCheck,
  Timer,
  Trophy,
  Wrench
} from "lucide-react";

import { getF1RaceIntelligence } from "../lib/f1-race-intelligence";

import type {
  FastestLapRecord,
  PitStopEvent,
  RaceIntelligence,
  RaceMovementRecord
} from "../types/f1-race-intelligence";

import "../f1-race-intelligence.css";

type RaceIntelligenceView =
  | "pit-stops"
  | "fastest-laps"
  | "race-movement";

type F1RaceIntelligencePanelProps = {
  raceId: number;
  raceLaps: number;
  onOpenDriver: (driverId: string) => void;
  onOpenConstructor: (constructorId: string) => void;
};

type PitStopDriverGroup = {
  driverId: string;
  driverNumber: string;
  driverName: string;
  abbreviation: string;
  constructorId: string;
  constructorName: string;
  events: PitStopEvent[];
};

function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 0
  }).format(value);
}

function formatStopDuration(value: string | null): string {
  if (!value) {
    return "—";
  }

  const numericValue = Number(value);

  if (Number.isFinite(numericValue)) {
    return `${value} s`;
  }

  return value;
}

function formatPosition(
  positionNumber: number | null,
  positionText: string
): string {
  if (positionText.trim()) {
    return positionText;
  }

  return positionNumber === null
    ? "—"
    : String(positionNumber);
}

function formatPositionsGained(value: number | null): string {
  if (value === null) {
    return "Not recorded";
  }

  if (value > 0) {
    return `+${value}`;
  }

  return String(value);
}

function getMovementLabel(value: number | null): string {
  if (value === null) {
    return "NOT RECORDED";
  }

  if (value > 0) {
    return "DRIVERS GAINED";
  }

  if (value < 0) {
    return "DRIVERS LOST";
  }

  return "POSITION HELD";
}

function getMovementClass(value: number | null): string {
  if (value === null) {
    return "race-intel-movement-neutral";
  }

  if (value > 0) {
    return "race-intel-movement-positive";
  }

  if (value < 0) {
    return "race-intel-movement-negative";
  }

  return "race-intel-movement-neutral";
}

function groupPitStops(events: PitStopEvent[]): PitStopDriverGroup[] {
  const groups = new Map<string, PitStopDriverGroup>();

  for (const event of events) {
    let group = groups.get(event.driverId);

    if (!group) {
      group = {
        driverId: event.driverId,
        driverNumber: event.driverNumber,
        driverName: event.driverName,
        abbreviation: event.abbreviation,
        constructorId: event.constructorId,
        constructorName: event.constructorName,
        events: []
      };

      groups.set(event.driverId, group);
    }

    group.events.push(event);
  }

  return Array.from(groups.values()).sort((left, right) => {
    const leftLap = Math.min(
      ...left.events.map(
        (event) => event.lap ?? Number.MAX_SAFE_INTEGER
      )
    );

    const rightLap = Math.min(
      ...right.events.map(
        (event) => event.lap ?? Number.MAX_SAFE_INTEGER
      )
    );

    return leftLap - rightLap;
  });
}

function RaceIntelligenceLoading() {
  return (
    <div className="race-intel-state" role="status">
      <LoaderCircle size={24} className="race-intel-spinning" />
      <strong>Building race intelligence</strong>
      <span>
        Reading recorded race events from your local F1DB snapshot.
      </span>
    </div>
  );
}

function RaceIntelligenceError({
  message,
  onRetry
}: {
  message: string;
  onRetry: () => void;
}) {
  return (
    <div className="race-intel-state race-intel-state-error" role="alert">
      <Activity size={24} />
      <strong>Unable to load race intelligence</strong>
      <span>{message}</span>

      <button
        type="button"
        className="race-intel-retry"
        onClick={onRetry}
      >
        <RefreshCw size={13} />
        Retry
      </button>
    </div>
  );
}

function RaceIntelligenceEmpty({
  icon,
  title,
  message
}: {
  icon: ReactNode;
  title: string;
  message: string;
}) {
  return (
    <div className="race-intel-empty">
      <span className="race-intel-empty-icon">{icon}</span>
      <strong>{title}</strong>
      <p>{message}</p>
    </div>
  );
}

// ============================================================
// PIT-STOP TIMELINE
// ============================================================

function PitStopTimeline({
  events,
  raceLaps,
  onOpenDriver,
  onOpenConstructor
}: {
  events: PitStopEvent[];
  raceLaps: number;
  onOpenDriver: (driverId: string) => void;
  onOpenConstructor: (constructorId: string) => void;
}) {
  const groups = useMemo(() => groupPitStops(events), [events]);

  const timelineLaps = Math.max(
    1,
    raceLaps,
    ...events.map((event) => event.lap ?? 0)
  );

  if (events.length === 0) {
    return (
      <RaceIntelligenceEmpty
        icon={<Wrench size={20} />}
        title="No pit-stop events recorded"
        message="The installed F1DB snapshot does not contain individual pit-stop event records for this Grand Prix. The absence of records does not mean that no stops occurred."
      />
    );
  }

  return (
    <div className="race-intel-pit-view">
      <div className="race-intel-analysis-intro">
        <div>
          <strong>Strategy timeline</strong>
          <p>
            Recorded pit-stop events positioned against the scheduled
            race distance.
          </p>
        </div>

        <span>{formatNumber(events.length)} RECORDED STOPS</span>
      </div>

      <div className="race-intel-lanes">
        {groups.map((group) => (
          <div
            className="race-intel-lane"
            key={group.driverId}
          >
            <div className="race-intel-lane-driver">
              <span className="race-intel-driver-number">
                {group.driverNumber || group.abbreviation}
              </span>

              <div>
                <button
                  type="button"
                  className="race-intel-driver-link"
                  onClick={() => onOpenDriver(group.driverId)}
                >
                  {group.driverName}
                </button>

                <button
                  type="button"
                  className="race-intel-constructor-link"
                  onClick={() =>
                    onOpenConstructor(group.constructorId)
                  }
                >
                  {group.constructorName}
                </button>
              </div>
            </div>

            <div className="race-intel-lane-track">
              <span className="race-intel-lane-baseline" />

              {group.events.map((event, index) => {
                if (event.lap === null) {
                  return null;
                }

                const left = Math.min(
                  100,
                  Math.max(
                    0,
                    (event.lap / timelineLaps) * 100
                  )
                );

                return (
                  <span
                    key={`${group.driverId}:${event.stopNumber ?? index}:${event.positionDisplayOrder}`}
                    className="race-intel-stop-marker"
                    style={{ left: `${left}%` }}
                    title={`${group.abbreviation} · Stop ${event.stopNumber ?? index + 1} · Lap ${event.lap}`}
                  >
                    <span>{event.stopNumber ?? index + 1}</span>
                  </span>
                );
              })}
            </div>

            <div className="race-intel-lane-total">
              {group.events.length}
              <small>STOPS</small>
            </div>
          </div>
        ))}
      </div>

      <div className="race-intel-timeline-scale">
        <span>LAP 1</span>
        <span>
          LAP {Math.max(1, Math.round(timelineLaps / 2))}
        </span>
        <span>LAP {timelineLaps}</span>
      </div>

      <div className="race-intel-subheading">
        <div>
          <strong>Recorded stop events</strong>
          <span>Individual event details from F1DB</span>
        </div>
      </div>

      <div className="race-intel-table-scroll">
        <table className="race-intel-table">
          <thead>
            <tr>
              <th>DRIVER</th>
              <th>CONSTRUCTOR</th>
              <th>STOP</th>
              <th>LAP</th>
              <th>DURATION</th>
            </tr>
          </thead>

          <tbody>
            {events.map((event, index) => (
              <tr
                key={`${event.driverId}:${event.stopNumber ?? index}:${event.positionDisplayOrder}`}
              >
                <td>
                  <button
                    type="button"
                    className="race-intel-table-driver"
                    onClick={() => onOpenDriver(event.driverId)}
                  >
                    <span>
                      {event.driverNumber || event.abbreviation}
                    </span>
                    {event.driverName}
                  </button>
                </td>

                <td>
                  <button
                    type="button"
                    className="race-intel-table-constructor"
                    onClick={() =>
                      onOpenConstructor(event.constructorId)
                    }
                  >
                    {event.constructorName}
                  </button>
                </td>

                <td>{event.stopNumber ?? "—"}</td>
                <td>
                  {event.lap === null ? "—" : `L${event.lap}`}
                </td>
                <td className="race-intel-table-time">
                  {formatStopDuration(event.time)}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

// ============================================================
// FASTEST-LAP COMPARISON
// ============================================================

function FastestLapComparison({
  entries,
  onOpenDriver,
  onOpenConstructor
}: {
  entries: FastestLapRecord[];
  onOpenDriver: (driverId: string) => void;
  onOpenConstructor: (constructorId: string) => void;
}) {
  if (entries.length === 0) {
    return (
      <RaceIntelligenceEmpty
        icon={<Timer size={20} />}
        title="Fastest-lap records unavailable"
        message="The installed F1DB snapshot does not contain fastest-lap records for this Grand Prix."
      />
    );
  }

  const recordedTimes = entries
    .map((entry) => entry.timeMillis)
    .filter((value): value is number => value !== null);

  const fastestMillis =
    recordedTimes.length > 0
      ? Math.min(...recordedTimes)
      : null;

  const slowestMillis =
    recordedTimes.length > 0
      ? Math.max(...recordedTimes)
      : null;

  const timeRange =
    fastestMillis !== null && slowestMillis !== null
      ? Math.max(0, slowestMillis - fastestMillis)
      : 0;

  const fastestEntry =
    fastestMillis === null
      ? null
      : entries.find(
          (entry) => entry.timeMillis === fastestMillis
        ) ?? null;

  return (
    <div className="race-intel-fastest-view">
      <div className="race-intel-analysis-intro">
        <div>
          <strong>Fastest-lap comparison</strong>
          <p>
            Compare each recorded driver's fastest race lap. Bars are
            normalized against the quickest recorded time.
          </p>
        </div>

        <span>{formatNumber(entries.length)} RECORDS</span>
      </div>

      {fastestEntry && (
        <div className="race-intel-fastest-leader">
          <span className="race-intel-fastest-leader-icon">
            <Trophy size={18} />
          </span>

          <div>
            <small>QUICKEST RECORDED LAP</small>
            <strong>{fastestEntry.driverName}</strong>
          </div>

          <span className="race-intel-fastest-leader-time">
            {fastestEntry.time ?? "—"}
          </span>
        </div>
      )}

      <div className="race-intel-fastest-list">
        {entries.map((entry, index) => {
          const delta =
            entry.timeMillis !== null && fastestMillis !== null
              ? entry.timeMillis - fastestMillis
              : null;

          const barWidth =
            delta === null
              ? 0
              : timeRange === 0
                ? 100
                : Math.max(
                    38,
                    100 - (delta / timeRange) * 62
                  );

          return (
            <div
              className={`race-intel-fastest-row ${
                index === 0
                  ? "race-intel-fastest-row-best"
                  : ""
              }`}
              key={`${entry.driverId}:${entry.positionDisplayOrder}`}
            >
              <span className="race-intel-fastest-rank">
                {formatPosition(
                  entry.positionNumber,
                  entry.positionText
                )}
              </span>

              <div className="race-intel-fastest-driver">
                <button
                  type="button"
                  className="race-intel-driver-link"
                  onClick={() => onOpenDriver(entry.driverId)}
                >
                  {entry.driverName}
                </button>

                <button
                  type="button"
                  className="race-intel-constructor-link"
                  onClick={() =>
                    onOpenConstructor(entry.constructorId)
                  }
                >
                  {entry.constructorName}
                </button>
              </div>

              <div className="race-intel-fastest-bar-area">
                <div className="race-intel-fastest-bar-track">
                  <span
                    className="race-intel-fastest-bar"
                    style={{ width: `${barWidth}%` }}
                  />
                </div>

                <small>
                  {delta === null
                    ? "TIME NOT RECORDED"
                    : delta === 0
                      ? "FASTEST"
                      : `+${delta.toLocaleString()} ms`}
                </small>
              </div>

              <div className="race-intel-fastest-metrics">
                <strong>{entry.time ?? "—"}</strong>
                <span>
                  {entry.lap === null
                    ? "LAP —"
                    : `LAP ${entry.lap}`}
                </span>
              </div>
            </div>
          );
        })}
      </div>

      <div className="race-intel-chart-note">
        <span />
        Relative comparison of recorded fastest-lap times, not a
        lap-by-lap pace trace.
      </div>
    </div>
  );
}

// ============================================================
// GRID-TO-FINISH MOVEMENT
// ============================================================

function RaceMovement({
  entries,
  onOpenDriver,
  onOpenConstructor
}: {
  entries: RaceMovementRecord[];
  onOpenDriver: (driverId: string) => void;
  onOpenConstructor: (constructorId: string) => void;
}) {
  if (entries.length === 0) {
    return (
      <RaceIntelligenceEmpty
        icon={<Flag size={20} />}
        title="Race movement records unavailable"
        message="The installed F1DB snapshot does not contain a race classification from which to compare starting grid and finishing positions."
      />
    );
  }

  const classifiedEntries = entries.filter(
    (entry) =>
      entry.gridPositionNumber !== null ||
      entry.finishPositionNumber !== null
  );

  return (
    <div className="race-intel-movement-view">
      <div className="race-intel-analysis-intro">
        <div>
          <strong>Grid to finish</strong>
          <p>
            Compare each driver's recorded starting grid and final
            classification. Position gains are shown as supplied by F1DB.
          </p>
        </div>

        <span>
          {formatNumber(entries.length)} CLASSIFICATION ROWS
        </span>
      </div>

      <div className="race-intel-movement-summary">
        <div>
          <span className="race-intel-movement-summary-icon">
            <ArrowUpRight size={17} />
          </span>
          <strong>
            {formatNumber(
              entries.filter(
                (entry) => (entry.positionsGained ?? 0) > 0
              ).length
            )}
          </strong>
          <small>DRIVERS GAINED</small>
        </div>

        <div>
          <span className="race-intel-movement-summary-icon">
            <ArrowDownRight size={17} />
          </span>
          <strong>
            {formatNumber(
              entries.filter(
                (entry) => (entry.positionsGained ?? 0) < 0
              ).length
            )}
          </strong>
          <small>DRIVERS LOST</small>
        </div>

        <div>
          <span className="race-intel-movement-summary-icon">
            <Flag size={16} />
          </span>
          <strong>{formatNumber(entries.length)}</strong>
          <small>RACE CLASSIFICATION</small>
        </div>
      </div>

      {classifiedEntries.length === 0 ? (
        <RaceIntelligenceEmpty
          icon={<Flag size={20} />}
          title="Grid and finish positions unavailable"
          message="Race classification rows are present, but the snapshot does not contain numeric grid or finishing positions for these entries."
        />
      ) : (
        <div className="race-intel-table-scroll">
          <table className="race-intel-table race-intel-movement-table">
            <thead>
              <tr>
                <th>DRIVER</th>
                <th>CONSTRUCTOR</th>
                <th>STARTED</th>
                <th>FINISHED</th>
                <th>POSITIONS</th>
                <th>RECORDED STOPS</th>
              </tr>
            </thead>

            <tbody>
              {entries.map((entry) => (
                <tr
                  key={`${entry.driverId}:${entry.positionDisplayOrder}`}
                >
                  <td>
                    <button
                      type="button"
                      className="race-intel-table-driver"
                      onClick={() => onOpenDriver(entry.driverId)}
                    >
                      <span>
                        {entry.driverNumber || entry.abbreviation}
                      </span>
                      {entry.driverName}
                    </button>
                  </td>

                  <td>
                    <button
                      type="button"
                      className="race-intel-table-constructor"
                      onClick={() =>
                        onOpenConstructor(entry.constructorId)
                      }
                    >
                      {entry.constructorName}
                    </button>
                  </td>

                  <td>
                    {entry.gridPositionText ??
                      (entry.gridPositionNumber === null
                        ? "—"
                        : entry.gridPositionNumber)}
                  </td>

                  <td>
                    {formatPosition(
                      entry.finishPositionNumber,
                      entry.finishPositionText
                    )}
                  </td>

                  <td>
                    <span
                      className={`race-intel-movement-badge ${getMovementClass(entry.positionsGained)}`}
                    >
                      {entry.positionsGained !== null &&
                        entry.positionsGained > 0 && (
                          <ArrowUpRight size={12} />
                        )}

                      {entry.positionsGained !== null &&
                        entry.positionsGained < 0 && (
                          <ArrowDownRight size={12} />
                        )}

                      {formatPositionsGained(entry.positionsGained)}
                    </span>

                    <small className="race-intel-movement-label">
                      {getMovementLabel(entry.positionsGained)}
                    </small>
                  </td>

                  <td>
                    <div className="race-intel-stop-count">
                      <strong>
                        {entry.recordedPitStopCount}
                      </strong>
                      <span>
                        event
                        {entry.recordedPitStopCount === 1
                          ? ""
                          : "s"}
                      </span>

                      {entry.reportedPitStops !== null &&
                        entry.reportedPitStops !==
                          entry.recordedPitStopCount && (
                          <small>
                            Classification reports{" "}
                            {entry.reportedPitStops}
                          </small>
                        )}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}

// ============================================================
// MAIN PANEL
// ============================================================

export default function F1RaceIntelligencePanel({
  raceId,
  raceLaps,
  onOpenDriver,
  onOpenConstructor
}: F1RaceIntelligencePanelProps) {
  const [data, setData] = useState<RaceIntelligence | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [activeView, setActiveView] =
    useState<RaceIntelligenceView>("pit-stops");

  const [reloadVersion, setReloadVersion] = useState(0);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setData(null);

    void getF1RaceIntelligence(raceId)
      .then((result) => {
        if (!active) {
          return;
        }

        setData(result);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (!active) {
          return;
        }

        setError(
          cause instanceof Error ? cause.message : String(cause)
        );
      })
      .finally(() => {
        if (active) {
          setLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [raceId, reloadVersion]);

  const handleRetry = () => {
    setReloadVersion((current) => current + 1);
  };

  const tabs: {
    id: RaceIntelligenceView;
    label: string;
    count: number;
    icon: typeof Wrench;
  }[] = [
    {
      id: "pit-stops",
      label: "Pit-stop strategy",
      count: data?.coverage.pitStopEvents ?? 0,
      icon: Wrench
    },
    {
      id: "fastest-laps",
      label: "Fastest laps",
      count: data?.coverage.fastestLapRecords ?? 0,
      icon: Timer
    },
    {
      id: "race-movement",
      label: "Grid to finish",
      count: data?.coverage.raceMovementRecords ?? 0,
      icon: Flag
    }
  ];

  return (
    <section className="race-intel-panel">
      <div className="race-intel-heading">
        <div>
          <span className="race-intel-eyebrow">
            <span />
            THE RACE STORY
          </span>

          <h2>Race weekend intelligence</h2>

          <p>
            Explore strategy events, fastest laps and race-day
            movement using recorded historical data.
          </p>
        </div>

        {data && (
          <span className="race-intel-source">
            <span />
            F1DB · {data.sourceVersion}
          </span>
        )}
      </div>

      {loading && <RaceIntelligenceLoading />}

      {error && !loading && (
        <RaceIntelligenceError
          message={error}
          onRetry={handleRetry}
        />
      )}

      {!loading && !error && data && (
        <>
          <div className="race-intel-metrics">
            <div className="race-intel-metric">
              <span className="race-intel-metric-icon">
                <Wrench size={16} />
              </span>

              <div>
                <strong>
                  {formatNumber(data.coverage.pitStopEvents)}
                </strong>
                <small>PIT-STOP EVENTS</small>
              </div>

              <span className="race-intel-metric-detail">
                {formatNumber(data.coverage.driversWithPitStops)} drivers
              </span>
            </div>

            <div className="race-intel-metric">
              <span className="race-intel-metric-icon">
                <Gauge size={16} />
              </span>

              <div>
                <strong>
                  {formatNumber(data.coverage.fastestLapRecords)}
                </strong>
                <small>FASTEST-LAP RECORDS</small>
              </div>

              <span className="race-intel-metric-detail">
                Recorded times
              </span>
            </div>

            <div className="race-intel-metric">
              <span className="race-intel-metric-icon">
                <Activity size={16} />
              </span>

              <div>
                <strong>
                  {formatNumber(data.coverage.raceMovementRecords)}
                </strong>
                <small>RACE CLASSIFICATION</small>
              </div>

              <span className="race-intel-metric-detail">
                Grid & finish
              </span>
            </div>
          </div>

          <div
            className="race-intel-tabs"
            role="tablist"
            aria-label="Race intelligence views"
          >
            {tabs.map((tab) => {
              const Icon = tab.icon;
              const selected = activeView === tab.id;

              return (
                <button
                  type="button"
                  role="tab"
                  aria-selected={selected}
                  aria-controls="race-intel-tab-panel"
                  className={
                    selected
                      ? "race-intel-tab race-intel-tab-active"
                      : "race-intel-tab"
                  }
                  key={tab.id}
                  onClick={() => setActiveView(tab.id)}
                >
                  <Icon size={15} />
                  {tab.label}
                  <span>{formatNumber(tab.count)}</span>
                </button>
              );
            })}
          </div>

          <div
            id="race-intel-tab-panel"
            className="race-intel-content"
            role="tabpanel"
          >
            {activeView === "pit-stops" && (
              <PitStopTimeline
                events={data.pitStops}
                raceLaps={raceLaps}
                onOpenDriver={onOpenDriver}
                onOpenConstructor={onOpenConstructor}
              />
            )}

            {activeView === "fastest-laps" && (
              <FastestLapComparison
                entries={data.fastestLaps}
                onOpenDriver={onOpenDriver}
                onOpenConstructor={onOpenConstructor}
              />
            )}

            {activeView === "race-movement" && (
              <RaceMovement
                entries={data.raceMovement}
                onOpenDriver={onOpenDriver}
                onOpenConstructor={onOpenConstructor}
              />
            )}
          </div>

          <div className="race-intel-footnote">
            <ShieldCheck size={14} />
            <span>
              Historical F1DB records only. This view does not
              reconstruct lap-by-lap positions, individual lap times
              or tyre stints where those details are not present in
              the installed source.
            </span>
          </div>
        </>
      )}
    </section>
  );
}