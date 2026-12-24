import { useEffect, useMemo, useRef, useState } from "react";
import type { RaceSeasonIndex } from "../types/f1-races";

import {
  ArrowLeft,
  CalendarDays,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  CircleAlert,
  Flag,
  LoaderCircle,
  MapPin,
  RefreshCw,
  ShieldCheck,
  Timer,
  Trophy,
  Zap
} from "lucide-react";

import F1RaceIntelligencePanel from "./F1RaceIntelligencePanel";

import {
  getF1RaceDetail,
  getF1RaceSeason,
  getF1RaceSeasons
} from "../lib/f1-races";

import type {
  RaceExplorerContext,
  RaceResultEntry,
  RaceResultView,
  RaceSeasonCalendar,
  RaceSeasonOption,
  RaceSummary,
  RaceWeekendDetail,
  QualifyingResultEntry,
  SprintResultEntry
} from "../types/f1-races";

import "../f1-race-explorer.css";

import { useExploreReturnLabel } from "./F1ExploreReturnContext";

type F1RaceExplorerProps = {
  onReturn: () => void;
  onOpenDriver: (driverId: string) => void;
  onOpenConstructor: (constructorId: string) => void;

  initialYear: number | null;
  initialRaceId: number | null;
  initialView: RaceResultView;

  onContextChange: (context: RaceExplorerContext) => void;
};

function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 0
  }).format(value);
}

function formatPoints(value: number | null): string {
  if (value === null) {
    return "—";
  }

  return new Intl.NumberFormat(undefined, {
    minimumFractionDigits: 0,
    maximumFractionDigits: 2
  }).format(value);
}

function formatDistance(value: number): string {
  return `${value.toFixed(3)} km`;
}

function formatDate(value: string): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);

  if (!match) {
    return value;
  }

  const [, year, month, day] = match;

  const date = new Date(
    Date.UTC(
      Number(year),
      Number(month) - 1,
      Number(day)
    )
  );

  return new Intl.DateTimeFormat(undefined, {
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "UTC"
  }).format(date);
}

function formatShortDate(value: string): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);

  if (!match) {
    return value;
  }

  const [, year, month, day] = match;

  const date = new Date(
    Date.UTC(
      Number(year),
      Number(month) - 1,
      Number(day)
    )
  );

  return new Intl.DateTimeFormat(undefined, {
    day: "numeric",
    month: "short",
    timeZone: "UTC"
  }).format(date);
}

function formatPosition(
  positionNumber: number | null,
  positionText: string,
  displayOrder: number
): string {
  if (positionText.trim()) {
    return positionText;
  }

  return positionNumber === null
    ? String(displayOrder)
    : String(positionNumber);
}

function formatPositionsGained(value: number | null): string {
  if (value === null) {
    return "—";
  }

  if (value > 0) {
    return `+${value}`;
  }

  return String(value);
}

function formatGap(
  gap: string | null,
  gapLaps: number | null
): string {
  if (gap) {
    return gap;
  }

  if (gapLaps !== null && gapLaps > 0) {
    return `+${gapLaps} ${gapLaps === 1 ? "LAP" : "LAPS"}`;
  }

  return "—";
}

function getRaceResultTime(entry: RaceResultEntry): string {
  if (entry.gap) {
    return entry.gap;
  }

  if (entry.reasonRetired) {
    return entry.reasonRetired;
  }

  if (entry.time) {
    return entry.time;
  }

  return entry.gapLaps
    ? `+${entry.gapLaps} LAPS`
    : "—";
}

function getSessionLabel(sessionType: string): string {
  switch (sessionType) {
    case "QUALIFYING_1_RESULT":
      return "Qualifying 1";

    case "QUALIFYING_2_RESULT":
      return "Qualifying 2";

    case "QUALIFYING_RESULT":
      return "Qualifying";

    default:
      return sessionType.replaceAll("_", " ");
  }
}

function getRaceStatus(race: RaceSummary): {
  label: string;
  complete: boolean;
} {
  if (race.hasResults) {
    return {
      label: "RESULTS AVAILABLE",
      complete: true
    };
  }

  return {
    label: "AWAITING RESULTS",
    complete: false
  };
}

// ============================================================
// SHARED RESULT LINKS
// ============================================================

function DriverResultLink({
  driverNumber,
  driverName,
  abbreviation,
  onClick
}: {
  driverNumber: string;
  driverName: string;
  abbreviation: string;
  onClick: () => void;
}) {
  return (
    <div className="race-result-driver">
      <span className="race-result-driver-number">
        {driverNumber || abbreviation}
      </span>

      <div className="race-result-driver-copy">
        <button
          type="button"
          className="race-result-link race-result-driver-link"
          onClick={onClick}
        >
          {driverName}
        </button>

        <small>{abbreviation}</small>
      </div>
    </div>
  );
}

function ConstructorResultLink({
  constructorName,
  onClick
}: {
  constructorName: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      className="race-result-link race-result-constructor-link"
      onClick={onClick}
    >
      {constructorName}
    </button>
  );
}

// ============================================================
// RACE CLASSIFICATION
// ============================================================

function RaceClassificationTable({
  entries,
  onOpenDriver,
  onOpenConstructor
}: {
  entries: RaceResultEntry[];
  onOpenDriver: (id: string) => void;
  onOpenConstructor: (id: string) => void;
}) {
  if (entries.length === 0) {
    return (
      <div className="race-table-empty">
        <Flag size={25} />
        <strong>Race classification not available</strong>
        <span>
          The installed F1DB snapshot does not contain a race-result
          classification for this Grand Prix.
        </span>
      </div>
    );
  }

  return (
    <div className="race-table-scroll">
      <div className="race-results-table race-classification-table">
        <div className="race-results-header">
          <span>POS</span>
          <span>DRIVER</span>
          <span>CONSTRUCTOR</span>
          <span>GRID</span>
          <span>LAPS</span>
          <span>TIME / GAP</span>
          <span>PTS</span>
          <span>STOPS</span>
        </div>

        <div className="race-results-body">
          {entries.map((entry) => {
            const isWinner = entry.positionDisplayOrder === 1;

            return (
              <div
                className={`race-result-row ${
                  isWinner ? "race-result-row-winner" : ""
                }`}
                key={`${entry.driverId}:${entry.positionDisplayOrder}`}
              >
                <span className="race-result-position">
                  {formatPosition(
                    entry.positionNumber,
                    entry.positionText,
                    entry.positionDisplayOrder
                  )}
                </span>

                <div className="race-result-identity">
                  <DriverResultLink
                    driverNumber={entry.driverNumber}
                    driverName={entry.driverName}
                    abbreviation={entry.abbreviation}
                    onClick={() => onOpenDriver(entry.driverId)}
                  />

                  <div className="race-result-tags">
                    {entry.fastestLap && (
                      <span className="race-result-tag race-result-tag-purple">
                        FASTEST LAP
                      </span>
                    )}

                    {entry.polePosition && (
                      <span className="race-result-tag">
                        POLE
                      </span>
                    )}

                    {entry.driverOfTheDay && (
                      <span className="race-result-tag">
                        DRIVER OF THE DAY
                      </span>
                    )}
                  </div>

                  {entry.reasonRetired && (
                    <small className="race-result-retirement">
                      {entry.reasonRetired}
                    </small>
                  )}
                </div>

                <span className="race-result-constructor">
                  <ConstructorResultLink
                    constructorName={entry.constructorName}
                    onClick={() => onOpenConstructor(entry.constructorId)}
                  />
                </span>

                <span className="race-result-metric">
                  {entry.gridPositionText ??
                    (entry.gridPositionNumber === null
                      ? "—"
                      : entry.gridPositionNumber)}
                </span>

                <span className="race-result-metric">
                  {entry.laps ?? "—"}
                </span>

                <span className="race-result-time">
                  {getRaceResultTime(entry)}
                </span>

                <span className="race-result-points">
                  {formatPoints(entry.points)}
                </span>

                <span className="race-result-metric">
                  {entry.pitStops ?? "—"}
                </span>
              </div>
            );
          })}
        </div>
      </div>

      <div className="race-table-legend">
        <span>
          <span className="race-legend-dot" />
          Official F1DB classification
        </span>
        <span>Grid · Laps · Time / gap · Points · Pit stops</span>
      </div>
    </div>
  );
}

// ============================================================
// QUALIFYING CLASSIFICATION
// ============================================================

function QualifyingClassificationTable({
  entries,
  onOpenDriver,
  onOpenConstructor
}: {
  entries: QualifyingResultEntry[];
  onOpenDriver: (id: string) => void;
  onOpenConstructor: (id: string) => void;
}) {
  if (entries.length === 0) {
    return (
      <div className="race-table-empty">
        <Timer size={25} />
        <strong>Qualifying results not available</strong>
        <span>
          Qualifying is part of the race weekend, but the installed
          snapshot does not contain a classification for this session.
        </span>
      </div>
    );
  }

  return (
    <div className="race-table-scroll">
      <div className="race-results-table race-qualifying-table">
        <div className="race-results-header">
          <span>POS</span>
          <span>DRIVER</span>
          <span>CONSTRUCTOR</span>
          <span>Q1</span>
          <span>Q2</span>
          <span>Q3</span>
          <span>BEST TIME</span>
          <span>GAP</span>
        </div>

        <div className="race-results-body">
          {entries.map((entry, index) => (
            <div
              className={`race-result-row ${
                entry.positionDisplayOrder === 1
                  ? "race-result-row-winner"
                  : ""
              }`}
              key={`${entry.driverId}:${entry.sessionType}:${index}`}
            >
              <span className="race-result-position">
                {formatPosition(
                  entry.positionNumber,
                  entry.positionText,
                  entry.positionDisplayOrder
                )}
              </span>

              <div className="race-result-identity">
                <DriverResultLink
                  driverNumber={entry.driverNumber}
                  driverName={entry.driverName}
                  abbreviation={entry.abbreviation}
                  onClick={() => onOpenDriver(entry.driverId)}
                />

                <small className="race-result-session-label">
                  {getSessionLabel(entry.sessionType)}
                </small>
              </div>

              <span className="race-result-constructor">
                <ConstructorResultLink
                  constructorName={entry.constructorName}
                  onClick={() => onOpenConstructor(entry.constructorId)}
                />
              </span>

              <span className="race-result-session-time">
                {entry.q1 ?? "—"}
              </span>

              <span className="race-result-session-time">
                {entry.q2 ?? "—"}
              </span>

              <span className="race-result-session-time">
                {entry.q3 ?? "—"}
              </span>

              <span className="race-result-time">
                {entry.time ?? "—"}
              </span>

              <span className="race-result-gap">
                {entry.gap ?? "—"}
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

// ============================================================
// SPRINT CLASSIFICATION
// ============================================================

function SprintClassificationTable({
  entries,
  onOpenDriver,
  onOpenConstructor
}: {
  entries: SprintResultEntry[];
  onOpenDriver: (id: string) => void;
  onOpenConstructor: (id: string) => void;
}) {
  if (entries.length === 0) {
    return (
      <div className="race-table-empty">
        <Zap size={25} />
        <strong>Sprint classification not available</strong>
        <span>
          A sprint session is recorded for this Grand Prix, but sprint
          classification data is not present in the installed snapshot.
        </span>
      </div>
    );
  }

  return (
    <div className="race-table-scroll">
      <div className="race-results-table race-sprint-table">
        <div className="race-results-header">
          <span>POS</span>
          <span>DRIVER</span>
          <span>CONSTRUCTOR</span>
          <span>GRID</span>
          <span>LAPS</span>
          <span>TIME / GAP</span>
          <span>PTS</span>
          <span>GAINED</span>
        </div>

        <div className="race-results-body">
          {entries.map((entry) => (
            <div
              className={`race-result-row ${
                entry.positionDisplayOrder === 1
                  ? "race-result-row-winner"
                  : ""
              }`}
              key={`${entry.driverId}:${entry.positionDisplayOrder}`}
            >
              <span className="race-result-position">
                {formatPosition(
                  entry.positionNumber,
                  entry.positionText,
                  entry.positionDisplayOrder
                )}
              </span>

              <div className="race-result-identity">
                <DriverResultLink
                  driverNumber={entry.driverNumber}
                  driverName={entry.driverName}
                  abbreviation={entry.abbreviation}
                  onClick={() => onOpenDriver(entry.driverId)}
                />

                {entry.reasonRetired && (
                  <small className="race-result-retirement">
                    {entry.reasonRetired}
                  </small>
                )}
              </div>

              <span className="race-result-constructor">
                <ConstructorResultLink
                  constructorName={entry.constructorName}
                  onClick={() => onOpenConstructor(entry.constructorId)}
                />
              </span>

              <span className="race-result-metric">
                {entry.gridPositionText ??
                  (entry.gridPositionNumber === null
                    ? "—"
                    : entry.gridPositionNumber)}
              </span>

              <span className="race-result-metric">
                {entry.laps ?? "—"}
              </span>

              <span className="race-result-time">
                {entry.time ?? formatGap(entry.gap, entry.gapLaps)}
              </span>

              <span className="race-result-points">
                {formatPoints(entry.points)}
              </span>

              <span className="race-result-metric">
                {formatPositionsGained(entry.positionsGained)}
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

// ============================================================
// RACE CALENDAR CARD
// ============================================================

function RaceCalendarCard({
  race,
  selected,
  onSelect
}: {
  race: RaceSummary;
  selected: boolean;
  onSelect: () => void;
}) {
  const status = getRaceStatus(race);

  return (
    <button
      type="button"
      className={`race-calendar-card ${
        selected ? "race-calendar-card-selected" : ""
      }`}
      onClick={onSelect}
      aria-label={`Open round ${race.round}, ${race.grandPrixName}`}
    >
      <span className="race-calendar-round">
        <small>ROUND</small>
        <strong>{String(race.round).padStart(2, "0")}</strong>
      </span>

      <span className="race-calendar-card-main">
        <span className="race-calendar-card-topline">
          <span className="race-calendar-country">
            <MapPin size={12} />
            {race.grandPrixCountry ??
              race.circuitCountry ??
              "Location not recorded"}
          </span>

          <span
            className={
              status.complete
                ? "race-calendar-status race-calendar-status-complete"
                : "race-calendar-status"
            }
          >
            <span />
            {status.label}
          </span>
        </span>

        <strong className="race-calendar-grand-prix">
          {race.grandPrixName}
        </strong>

        <small className="race-calendar-circuit">
          {race.circuitName} · {race.placeName}
        </small>

        <span className="race-calendar-card-bottom">
          <span>
            <CalendarDays size={12} />
            {formatShortDate(race.date)}
          </span>

          {race.hasResults && race.winnerName ? (
            <span className="race-calendar-winner">
              <Trophy size={12} />
              {race.winnerName}
            </span>
          ) : (
            <span className="race-calendar-pending">
              {race.hasSprint ? "Sprint weekend" : "Race weekend"}
            </span>
          )}
        </span>
      </span>

      <span className="race-calendar-card-arrow">
        <ChevronRight size={17} />
      </span>
    </button>
  );
}

// ============================================================
// RACE WEEKEND SUMMARY
// ============================================================

function RaceWeekendHero({
  race
}: {
  race: RaceSummary;
}) {
  return (
    <section className="race-weekend-hero">
      <div className="race-weekend-hero-main">
        <div className="race-weekend-eyebrow">
          <span className="race-weekend-live-dot" />
          ROUND {String(race.round).padStart(2, "0")} · {race.year}
        </div>

        <h2>{race.grandPrixFullName}</h2>

        <p>{race.officialName}</p>

        <div className="race-weekend-location">
          <MapPin size={14} />
          <span>
            {race.placeName}
            {race.grandPrixCountry || race.circuitCountry
              ? ` · ${race.grandPrixCountry ?? race.circuitCountry}`
              : ""}
          </span>
          <span className="race-weekend-location-divider" />
          <CalendarDays size={14} />
          <span>{formatDate(race.date)}</span>
        </div>
      </div>

      <div className="race-weekend-winner">
        <span className="race-weekend-winner-icon">
          <Trophy size={18} />
        </span>

        <div>
          <small>RACE WINNER</small>

          {race.winnerName ? (
            <>
              <strong>{race.winnerName}</strong>
              <span>
                {race.winnerConstructorName ?? "Constructor not recorded"}
              </span>
            </>
          ) : (
            <>
              <strong>Not recorded</strong>
              <span>Race results are not available in this snapshot.</span>
            </>
          )}
        </div>
      </div>
    </section>
  );
}

function RaceTrackStats({
  race
}: {
  race: RaceSummary;
}) {
  const stats = [
    {
      label: "CIRCUIT LENGTH",
      value: formatDistance(race.courseLength),
      icon: Flag
    },
    {
      label: "CIRCUIT TURNS",
      value: formatNumber(race.turns),
      icon: Zap
    },
    {
      label: "SCHEDULED LAPS",
      value: formatNumber(race.laps),
      icon: Timer
    },
    {
      label: "RACE DISTANCE",
      value: formatDistance(race.distance),
      icon: MapPin
    }
  ];

  return (
    <section className="race-track-stats">
      <div className="race-track-stats-heading">
        <div>
          <span className="race-section-eyebrow">THE CIRCUIT</span>
          <strong>{race.circuitFullName}</strong>
        </div>

        <span className="race-track-direction">
          {race.direction.replaceAll("_", " ")}
        </span>
      </div>

      <div className="race-track-stats-grid">
        {stats.map((stat) => {
          const Icon = stat.icon;

          return (
            <div className="race-track-stat" key={stat.label}>
              <span className="race-track-stat-icon">
                <Icon size={15} />
              </span>

              <div>
                <strong>{stat.value}</strong>
                <small>{stat.label}</small>
              </div>
            </div>
          );
        })}
      </div>

      {(race.driversChampionshipDecider ||
        race.constructorsChampionshipDecider) && (
        <div className="race-decider-notice">
          <Trophy size={14} />
          <span>
            Championship decider
            {race.driversChampionshipDecider &&
            race.constructorsChampionshipDecider
              ? " · Drivers' and Constructors' titles"
              : race.driversChampionshipDecider
                ? " · Drivers' title"
                : " · Constructors' title"}
          </span>
        </div>
      )}
    </section>
  );
}

// ============================================================
// EMPTY / ERROR STATES
// ============================================================

function RaceLoadingState({
  label
}: {
  label: string;
}) {
  return (
    <div className="race-state-card" role="status">
      <LoaderCircle size={24} className="race-spinning" />
      <strong>{label}</strong>
      <span>Reading the installed F1DB snapshot...</span>
    </div>
  );
}

function RaceErrorState({
  title,
  message,
  onRetry
}: {
  title: string;
  message: string;
  onRetry: () => void;
}) {
  return (
    <div className="race-state-card race-state-card-error" role="alert">
      <CircleAlert size={25} />
      <strong>{title}</strong>
      <span>{message}</span>

      <button
        type="button"
        className="race-retry-button"
        onClick={onRetry}
      >
        <RefreshCw size={13} />
        Retry
      </button>
    </div>
  );
}

// ============================================================
// MAIN EXPLORER
// ============================================================

export default function F1RaceExplorer({
  onReturn,
  onOpenDriver,
  onOpenConstructor,
  initialYear,
  initialRaceId,
  initialView,
  onContextChange
}: F1RaceExplorerProps) {
  const [seasonIndex, setSeasonIndex] =
    useState<RaceSeasonIndex | null>(null);

  const [seasonsLoading, setSeasonsLoading] = useState(true);
  const [seasonsError, setSeasonsError] = useState<string | null>(null);

  const [selectedYear, setSelectedYear] =
    useState<number | null>(initialYear);

  const [calendar, setCalendar] =
    useState<RaceSeasonCalendar | null>(null);

  const [calendarLoading, setCalendarLoading] = useState(false);
  const [calendarError, setCalendarError] = useState<string | null>(null);

  const [selectedRaceId, setSelectedRaceId] =
    useState<number | null>(initialRaceId);

  const [raceDetail, setRaceDetail] =
    useState<RaceWeekendDetail | null>(null);

  const [raceLoading, setRaceLoading] = useState(false);
  const [raceError, setRaceError] = useState<string | null>(null);

  const [activeView, setActiveView] =
    useState<RaceResultView>(initialView);

  const [reloadVersion, setReloadVersion] = useState(0);

  const seasonRequestSequence = useRef(0);
  const calendarRequestSequence = useRef(0);
  const raceRequestSequence = useRef(0);

  // Keep parent navigation context in sync with the current explorer.
  useEffect(() => {
    onContextChange({
      selectedYear,
      selectedRaceId,
      activeView
    });
  }, [selectedYear, selectedRaceId, activeView, onContextChange]);

  // Load the available seasons.
  useEffect(() => {
    let active = true;
    const sequence = ++seasonRequestSequence.current;

    setSeasonsLoading(true);

    void getF1RaceSeasons()
      .then((result) => {
        if (!active || sequence !== seasonRequestSequence.current) {
          return;
        }

        setSeasonIndex(result);
        setSeasonsError(null);

        const initialSeasonExists =
          selectedYear !== null &&
          result.seasons.some((season) => season.year === selectedYear);

        if (!initialSeasonExists) {
          setSelectedYear(result.seasons[0]?.year ?? null);
          setSelectedRaceId(null);
          setActiveView("race");
        }
      })
      .catch((cause: unknown) => {
        if (active && sequence === seasonRequestSequence.current) {
          setSeasonsError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active && sequence === seasonRequestSequence.current) {
          setSeasonsLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [reloadVersion]);

  // Load the calendar for the selected season.
  useEffect(() => {
    if (selectedYear === null) {
      setCalendar(null);
      setCalendarLoading(false);
      return;
    }

    let active = true;
    const sequence = ++calendarRequestSequence.current;

    setCalendar(null);
    setCalendarLoading(true);
    setCalendarError(null);

    void getF1RaceSeason(selectedYear)
      .then((result) => {
        if (!active || sequence !== calendarRequestSequence.current) {
          return;
        }

        setCalendar(result);
        setCalendarError(null);

        setSelectedRaceId((current) => {
          if (current === null) {
            return null;
          }

          return result.races.some((race) => race.id === current)
            ? current
            : null;
        });
      })
      .catch((cause: unknown) => {
        if (active && sequence === calendarRequestSequence.current) {
          setCalendarError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active && sequence === calendarRequestSequence.current) {
          setCalendarLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [selectedYear, reloadVersion]);

  // Load the selected race weekend.
  useEffect(() => {
    if (selectedRaceId === null) {
      setRaceDetail(null);
      setRaceLoading(false);
      setRaceError(null);
      return;
    }

    let active = true;
    const sequence = ++raceRequestSequence.current;

    setRaceDetail(null);
    setRaceLoading(true);
    setRaceError(null);

    void getF1RaceDetail(selectedRaceId)
      .then((result) => {
        if (!active || sequence !== raceRequestSequence.current) {
          return;
        }

        setRaceDetail(result);
        setRaceError(null);
      })
      .catch((cause: unknown) => {
        if (active && sequence === raceRequestSequence.current) {
          setRaceError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active && sequence === raceRequestSequence.current) {
          setRaceLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [selectedRaceId, reloadVersion]);

  const orderedRaces = useMemo(
    () =>
      [...(calendar?.races ?? [])].sort(
        (left, right) => left.round - right.round
      ),
    [calendar]
  );

  const selectedSeason: RaceSeasonOption | null =
    seasonIndex?.seasons.find(
      (season) => season.year === selectedYear
    ) ?? null;

  const availableViews = useMemo<RaceResultView[]>(() => {
    if (!raceDetail) {
      return ["race"];
    }

    const views: RaceResultView[] = ["race"];

    if (
      raceDetail.race.hasQualifying ||
      raceDetail.qualifyingResults.length > 0
    ) {
      views.push("qualifying");
    }

    if (
      raceDetail.race.hasSprint ||
      raceDetail.sprintResults.length > 0
    ) {
      views.push("sprint");
    }

    return views;
  }, [raceDetail]);

  // If a selected race has no corresponding session, fall back to race results.
  useEffect(() => {
    if (raceDetail && !availableViews.includes(activeView)) {
      setActiveView("race");
    }
  }, [raceDetail, availableViews, activeView]);

  const handleSeasonChange = (value: string) => {
    const year = Number(value);

    if (!Number.isInteger(year)) {
      return;
    }

    setSelectedYear(year);
    setSelectedRaceId(null);
    setActiveView("race");
  };

  const handleRaceSelect = (raceId: number) => {
    setSelectedRaceId(raceId);
    setActiveView("race");
  };

  const handleReturnToCalendar = () => {
    setSelectedRaceId(null);
    setActiveView("race");
  };

  const retryAll = () => {
    seasonRequestSequence.current += 1;
    calendarRequestSequence.current += 1;
    raceRequestSequence.current += 1;

    setSeasonsError(null);
    setCalendarError(null);
    setRaceError(null);

    setSeasonsLoading(true);
    setReloadVersion((current) => current + 1);
  };

  const retryCalendar = () => {
    calendarRequestSequence.current += 1;
    setCalendarError(null);
    setCalendarLoading(true);
    setReloadVersion((current) => current + 1);
  };

  const retryRace = () => {
    raceRequestSequence.current += 1;
    setRaceError(null);
    setRaceLoading(true);
    setReloadVersion((current) => current + 1);
  };

  const returnLabel = useExploreReturnLabel();

  return (
    <div className="page-content race-explorer-page">
      {/* Page heading */}

      <div className="race-explorer-heading">
        <div className="race-explorer-heading-copy">
          <button
            type="button"
            className="race-back-link"
            onClick={onReturn}
          >
            <ArrowLeft size={14} />
            {returnLabel}
          </button>

          <div className="race-page-eyebrow">
            <span />
            THE ARCHIVE · RACE & RESULTS EXPLORER
          </div>

          <h1>
            Every Grand Prix.
            <br />
            <span>Every result.</span>
          </h1>

          <p>
            Explore Formula 1 race calendars, circuit details,
            classifications and qualifying performances across the
            sport's history.
          </p>
        </div>

        <div className="race-season-control">
          <label htmlFor="race-season-select">
            <CalendarDays size={14} />
            SELECT SEASON
          </label>

          <select
            id="race-season-select"
            value={selectedYear ?? ""}
            onChange={(event) => handleSeasonChange(event.target.value)}
            disabled={seasonsLoading || !seasonIndex}
          >
            {!seasonIndex?.seasons.length && (
              <option value="">No seasons available</option>
            )}

            {seasonIndex?.seasons.map((season) => (
              <option value={season.year} key={season.year}>
                {season.year}
              </option>
            ))}
          </select>

          <span>
            {seasonIndex?.sourceVersion ?? "LOCAL F1DB SNAPSHOT"}
          </span>
        </div>
      </div>

      {/* Season loading and errors */}

      {seasonsLoading && (
        <RaceLoadingState label="Loading Formula 1 seasons" />
      )}

      {seasonsError && !seasonsLoading && (
        <RaceErrorState
          title="Unable to load the F1 calendar"
          message={seasonsError}
          onRetry={retryAll}
        />
      )}

      {!seasonsLoading && !seasonsError && seasonIndex?.seasons.length === 0 && (
        <div className="race-state-card">
          <CalendarDays size={25} />
          <strong>No seasons are available</strong>
          <span>
            The installed F1DB snapshot does not contain any season records.
          </span>
        </div>
      )}

      {/* Season overview and calendar */}

      {!seasonsLoading &&
        !seasonsError &&
        selectedSeason &&
        !selectedRaceId && (
          <>
            <section className="race-season-overview">
              <div className="race-season-overview-lead">
                <span className="race-season-overview-icon">
                  <Flag size={17} />
                </span>

                <div>
                  <strong>{selectedSeason.year} season</strong>
                  <span>Grand Prix calendar</span>
                </div>
              </div>

              <div className="race-season-overview-stat">
                <strong>{formatNumber(selectedSeason.raceCount)}</strong>
                <span>GRAND PRIX</span>
              </div>

              <div className="race-season-overview-stat">
                <strong>
                  {formatNumber(selectedSeason.completedRaceCount)}
                </strong>
                <span>RESULTS AVAILABLE</span>
              </div>

              <div className="race-season-overview-stat">
                <strong>
                  {formatNumber(selectedSeason.sprintRaceCount)}
                </strong>
                <span>SPRINT WEEKENDS</span>
              </div>
            </section>

            <section className="race-calendar-panel">
              <div className="race-calendar-heading">
                <div>
                  <span className="race-section-eyebrow">
                    THE SEASON JOURNEY
                  </span>
                  <h2>{selectedSeason.year} Race Calendar</h2>
                  <p>
                    Select a Grand Prix to explore its weekend and official
                    classifications.
                  </p>
                </div>

                <span className="race-calendar-count">
                  {calendar
                    ? `${formatNumber(calendar.races.length)} RACES`
                    : "LOCAL HISTORICAL DATA"}
                </span>
              </div>

              {calendarLoading && (
                <RaceLoadingState label="Loading the race calendar" />
              )}

              {calendarError && !calendarLoading && (
                <RaceErrorState
                  title="Unable to load this season"
                  message={calendarError}
                  onRetry={retryCalendar}
                />
              )}

              {!calendarLoading && !calendarError && calendar && (
                <>
                  {orderedRaces.length === 0 ? (
                    <div className="race-table-empty">
                      <CalendarDays size={24} />
                      <strong>No Grand Prix events recorded</strong>
                      <span>
                        No race calendar entries are available for this season.
                      </span>
                    </div>
                  ) : (
                    <div className="race-calendar-grid">
                      {orderedRaces.map((race) => (
                        <RaceCalendarCard
                          key={race.id}
                          race={race}
                          selected={false}
                          onSelect={() => handleRaceSelect(race.id)}
                        />
                      ))}
                    </div>
                  )}
                </>
              )}
            </section>
          </>
        )}

      {/* Selected race weekend */}

      {!seasonsLoading && selectedRaceId !== null && (
        <>
          <button
            type="button"
            className="race-calendar-back"
            onClick={handleReturnToCalendar}
          >
            <ChevronLeft size={15} />
            BACK TO {selectedYear} CALENDAR
          </button>

          {raceLoading && (
            <RaceLoadingState label="Loading Grand Prix weekend" />
          )}

          {raceError && !raceLoading && (
            <RaceErrorState
              title="Unable to load this Grand Prix"
              message={raceError}
              onRetry={retryRace}
            />
          )}

          {!raceLoading && !raceError && raceDetail && (
            <>
              <RaceWeekendHero race={raceDetail.race} />

              <RaceTrackStats race={raceDetail.race} />

              <section className="race-weekend-results-panel">
                <div className="race-weekend-results-heading">
                  <div>
                    <span className="race-section-eyebrow">
                      OFFICIAL SESSION CLASSIFICATIONS
                    </span>
                    <h2>Weekend results</h2>
                    <p>
                      Explore the recorded results for this Grand Prix.
                    </p>
                  </div>

                  <span className="race-results-source">
                    <span />
                    F1DB · {raceDetail.sourceVersion}
                  </span>
                </div>

                <div className="race-results-tabs" role="tablist">
                  {availableViews.map((view) => {
                    const isActive = activeView === view;

                    const label =
                      view === "race"
                        ? "Race"
                        : view === "qualifying"
                          ? "Qualifying"
                          : "Sprint";

                    const Icon =
                      view === "race"
                        ? Flag
                        : view === "qualifying"
                          ? Timer
                          : Zap;

                    const count =
                      view === "race"
                        ? raceDetail.raceResults.length
                        : view === "qualifying"
                          ? raceDetail.qualifyingResults.length
                          : raceDetail.sprintResults.length;

                    return (
                      <button
                        type="button"
                        role="tab"
                        aria-selected={isActive}
                        className={
                          isActive
                            ? "race-results-tab race-results-tab-active"
                            : "race-results-tab"
                        }
                        key={view}
                        onClick={() => setActiveView(view)}
                      >
                        <Icon size={15} />
                        {label}
                        <span>{formatNumber(count)}</span>
                      </button>
                    );
                  })}
                </div>

                <div className="race-results-table-caption">
                  <span>
                    {activeView === "race"
                      ? "GRAND PRIX CLASSIFICATION"
                      : activeView === "qualifying"
                        ? "QUALIFYING CLASSIFICATION"
                        : "SPRINT CLASSIFICATION"}
                  </span>

                  <span>SELECT A DRIVER OR CONSTRUCTOR TO OPEN ITS PROFILE</span>
                </div>

                {activeView === "race" && (
                  <RaceClassificationTable
                    entries={raceDetail.raceResults}
                    onOpenDriver={onOpenDriver}
                    onOpenConstructor={onOpenConstructor}
                  />
                )}

                {activeView === "qualifying" && (
                  <QualifyingClassificationTable
                    entries={raceDetail.qualifyingResults}
                    onOpenDriver={onOpenDriver}
                    onOpenConstructor={onOpenConstructor}
                  />
                )}

                {activeView === "sprint" && (
                  <SprintClassificationTable
                    entries={raceDetail.sprintResults}
                    onOpenDriver={onOpenDriver}
                    onOpenConstructor={onOpenConstructor}
                  />
                )}
              </section>

              <F1RaceIntelligencePanel
                key={raceDetail.race.id}
                raceId={raceDetail.race.id}
                raceLaps={raceDetail.race.laps}
                onOpenDriver={onOpenDriver}
                onOpenConstructor={onOpenConstructor}
              />

              <div className="race-explorer-footnote">
                <ShieldCheck size={14} />
                <span>
                  Read-only access · Original F1DB snapshot remains unchanged ·
                  Classifications and session results reflect the installed dataset.
                </span>
              </div>
            </>
          )}
        </>
      )}

      {!seasonsLoading && !seasonsError && seasonIndex && (
        <div className="race-explorer-source-note">
          <CheckCircle2 size={13} />
          <span>
            Historical data is read directly from the local F1DB snapshot.
            No external service is required to browse the archive.
          </span>
        </div>
      )}
    </div>
  );
}