
import { useEffect, useState } from "react";

import {
  ArrowLeft,
  CalendarDays,
  CheckCircle2,
  Flag,
  Gauge,
  MapPin,
  Route,
  Ruler,
  ShieldCheck,
  Trophy,
  X
} from "lucide-react";

import { getF1dbCircuit } from "../lib/f1-circuits";

import type {
  CircuitProfile,
  CircuitRaceHistory
} from "../types/f1-circuits";

import { useCircuitRaceNavigation } from "./F1CircuitNavigationContext";

import "../f1-circuit-profile.css";
import "../f1-circuit-profile-interactions.css";
import "../f1-circuit-race-navigation.css";

function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 0
  }).format(value);
}

function formatLength(value: number): string {
  return `${value.toFixed(3)} km`;
}

function formatDistance(value: number): string {
  return `${value.toFixed(3)} km`;
}

function formatDate(value: string): string {
  if (!value) {
    return "Date not recorded";
  }

  const date = new Date(`${value}T00:00:00Z`);

  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return new Intl.DateTimeFormat(undefined, {
    day: "numeric",
    month: "short",
    year: "numeric",
    timeZone: "UTC"
  }).format(date);
}

function formatYearRange(
  firstYear: number | null,
  lastYear: number | null
): string {
  if (firstYear === null || lastYear === null) {
    return "No recorded races";
  }

  return firstYear === lastYear
    ? String(firstYear)
    : `${firstYear} — ${lastYear}`;
}

function formatCircuitType(value: string): string {
  switch (value) {
    case "RACE":
      return "Race circuit";
    case "ROAD":
      return "Road circuit";
    case "STREET":
      return "Street circuit";
    default:
      return value.replaceAll("_", " ").toLowerCase();
  }
}

function formatDirection(value: string): string {
  if (value === "UNKNOWN") {
    return "Direction not recorded";
  }

  return `${value.toLowerCase()} direction`;
}

function CircuitProfileState({
  title,
  message,
  error,
  onRetry
}: {
  title: string;
  message: string;
  error?: boolean;
  onRetry?: () => void;
}) {
  return (
    <div
      className={`circuit-profile-state ${
        error ? "circuit-profile-state-error" : ""
      }`}
      role={error ? "alert" : "status"}
    >
      {error ? (
        <ShieldCheck size={25} />
      ) : (
        <span className="circuit-profile-state-spinner" />
      )}

      <strong>{title}</strong>
      <p>{message}</p>

      {onRetry && (
        <button type="button" onClick={onRetry}>
          Retry profile
        </button>
      )}
    </div>
  );
}

function CircuitTypeBadge({ value }: { value: string }) {
  return (
    <span
      className={`circuit-profile-type circuit-profile-type-${value.toLowerCase()}`}
    >
      <span />
      {formatCircuitType(value)}
    </span>
  );
}

function CircuitRaceRow({
  race,
  onOpenRace
}: {
  race: CircuitRaceHistory;
  onOpenRace: (year: number, raceId: number) => void;
}) {
  return (
    <button
      type="button"
      className="circuit-race-entry circuit-race-entry-selectable"
      onClick={() => onOpenRace(race.year, race.id)}
      aria-label={`Open ${race.year} ${race.grandPrixFullName}, round ${race.round}`}
    >
      <span className="circuit-race-year">
        <strong>{race.year}</strong>
        <span>ROUND {race.round}</span>
      </span>

      <span className="circuit-race-main">
        <strong>{race.grandPrixFullName}</strong>
        <span>{race.officialName}</span>
        <small>{formatDate(race.date)}</small>
      </span>

      <span className="circuit-race-layout">
        <span>LAYOUT</span>
        <strong>{race.circuitLayoutId}</strong>
      </span>

      <span className="circuit-race-metrics">
        <span>
          <Ruler size={12} />
          {formatLength(race.courseLength)}
        </span>
        <span>
          <Route size={12} />
          {formatNumber(race.turns)} turns
        </span>
        <span>
          <Flag size={12} />
          {formatNumber(race.laps)} laps
        </span>
        <span>
          <Gauge size={12} />
          {formatDistance(race.distance)}
        </span>
      </span>
    </button>
  );
}

export default function F1CircuitProfile({
  circuitId,
  onBack
}: {
  circuitId: string;
  onBack: () => void;
}) {
  const navigation = useCircuitRaceNavigation();

  const [profile, setProfile] = useState<CircuitProfile | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showAllRaces, setShowAllRaces] = useState(false);
  const [reloadVersion, setReloadVersion] = useState(0);

  const [selectedLayoutId, setSelectedLayoutId] = useState<string | null>(
    null
  );

  const [selectedGrandPrixId, setSelectedGrandPrixId] = useState<
    string | null
  >(null);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);

    void getF1dbCircuit(circuitId)
      .then((result) => {
        if (active) {
          setProfile(result);
          setError(null);
          setSelectedLayoutId(null);
          setSelectedGrandPrixId(null);
          setShowAllRaces(false);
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
  }, [circuitId, reloadVersion]);

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        if (selectedLayoutId || selectedGrandPrixId) {
          setSelectedLayoutId(null);
          setSelectedGrandPrixId(null);
          setShowAllRaces(false);
          return;
        }

        onBack();
      }
    }

    window.addEventListener("keydown", handleKeyDown);

    return () => {
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, [onBack, selectedLayoutId, selectedGrandPrixId]);

  const circuit = profile?.circuit;
  const raceHistory = profile?.raceHistory ?? [];

  const filteredRaces = raceHistory.filter((race) => {
    const matchesLayout =
      selectedLayoutId === null ||
      race.circuitLayoutId === selectedLayoutId;

    const matchesGrandPrix =
      selectedGrandPrixId === null ||
      race.grandPrixId === selectedGrandPrixId;

    return matchesLayout && matchesGrandPrix;
  });

  const visibleRaces = showAllRaces
    ? filteredRaces
    : filteredRaces.slice(0, 20);

  const hasActiveFilters =
    selectedLayoutId !== null || selectedGrandPrixId !== null;

  const selectedLayout = profile?.layouts.find(
    (layout) => layout.id === selectedLayoutId
  );

  const selectedGrandPrix = profile?.grandPrixHistory.find(
    (event) => event.grandPrixId === selectedGrandPrixId
  );

  function toggleLayout(layoutId: string) {
    setSelectedLayoutId((current) =>
      current === layoutId ? null : layoutId
    );
    setShowAllRaces(false);
  }

  function toggleGrandPrix(grandPrixId: string) {
    setSelectedGrandPrixId((current) =>
      current === grandPrixId ? null : grandPrixId
    );
    setShowAllRaces(false);
  }

  function clearHistoryFilters() {
    setSelectedLayoutId(null);
    setSelectedGrandPrixId(null);
    setShowAllRaces(false);
  }

  const statistics = circuit
    ? [
        {
          label: "FORMULA 1 RACES",
          value: formatNumber(circuit.totalRacesHeld),
          icon: Flag
        },
        {
          label: "LAYOUT CONFIGURATIONS",
          value: formatNumber(circuit.layoutCount),
          icon: Route
        },
        {
          label: "CURRENT LENGTH",
          value: formatLength(circuit.length),
          icon: Ruler
        },
        {
          label: "CURRENT TURNS",
          value: formatNumber(circuit.turns),
          icon: Gauge
        }
      ]
    : [];

  return (
    <div className="page-content circuit-profile-page">
      <div className="circuit-profile-topbar">
        <button
          type="button"
          className="circuit-profile-back"
          onClick={onBack}
        >
          <ArrowLeft size={14} />
          CIRCUIT DIRECTORY
        </button>

        <div className="circuit-profile-source">
          <span />
          <div>
            <strong>F1DB HISTORICAL RECORD</strong>
            <small>
              {profile?.sourceVersion ?? "LOCAL SNAPSHOT"}
            </small>
          </div>
        </div>
      </div>

      {loading && (
        <CircuitProfileState
          title="Opening circuit archive"
          message="Reading circuit identity, layout configurations and race history from the local F1DB snapshot..."
        />
      )}

      {error && !loading && (
        <CircuitProfileState
          title="Circuit profile unavailable"
          message={error}
          error
          onRetry={() => setReloadVersion((value) => value + 1)}
        />
      )}

      {circuit && !loading && !error && profile && (
        <>
          <section className="circuit-profile-hero">
            <div className="circuit-profile-hero-copy">
              <span className="circuit-profile-eyebrow">
                THE CIRCUIT ARCHIVE
              </span>

              <h1 id="circuit-profile-title">
                {circuit.fullName}
              </h1>

              <div className="circuit-profile-location">
                <MapPin size={15} />
                <span>
                  {circuit.placeName}, {circuit.country}
                </span>
              </div>

              {circuit.previousNames && (
                <p className="circuit-profile-former-names">
                  <span>PREVIOUSLY KNOWN AS</span>
                  {circuit.previousNames}
                </p>
              )}

              <div className="circuit-profile-badges">
                <CircuitTypeBadge value={circuit.circuitType} />
                <span className="circuit-profile-direction">
                  {formatDirection(circuit.direction)}
                </span>
              </div>
            </div>

            <div className="circuit-profile-hero-mark">
              <span className="circuit-profile-hero-ring circuit-profile-hero-ring-one" />
              <span className="circuit-profile-hero-ring circuit-profile-hero-ring-two" />
              <span className="circuit-profile-hero-ring circuit-profile-hero-ring-three" />
              <div>
                <MapPin size={31} strokeWidth={1.3} />
                <small>F1 VENUE</small>
              </div>
              <span className="circuit-profile-coordinates">
                {circuit.latitude.toFixed(4)}° / {circuit.longitude.toFixed(4)}°
              </span>
            </div>
          </section>

          <section className="circuit-profile-statistics">
            {statistics.map((statistic) => {
              const Icon = statistic.icon;

              return (
                <div
                  className="circuit-profile-stat"
                  key={statistic.label}
                >
                  <span className="circuit-profile-stat-icon">
                    <Icon size={16} />
                  </span>
                  <strong>{statistic.value}</strong>
                  <small>{statistic.label}</small>
                </div>
              );
            })}
          </section>

          <section className="circuit-profile-history-strip">
            <div>
              <CalendarDays size={16} />
              <span>RECORDED RACE HISTORY</span>
            </div>
            <strong>
              {formatYearRange(
                circuit.firstRaceYear,
                circuit.lastRaceYear
              )}
            </strong>
            <small>
              {circuit.firstRaceYear !== null &&
              circuit.lastRaceYear !== null
                ? `${circuit.lastRaceYear - circuit.firstRaceYear + 1} calendar years between first and latest recorded race`
                : "No race dates recorded for this circuit"}
            </small>
          </section>

          <section className="circuit-profile-section">
            <div className="circuit-profile-section-heading">
              <div>
                <span>01 / CONFIGURATION HISTORY</span>
                <h2>How the circuit has evolved</h2>
                <p>
                  Select a configuration to explore the races held on it.
                  You can combine a layout with a Grand Prix event below.
                </p>
              </div>
              <span className="circuit-profile-section-count">
                {profile.layouts.length} LAYOUTS
              </span>
            </div>

            {profile.layouts.length === 0 ? (
              <div className="circuit-profile-empty">
                No layout configurations are recorded for this circuit.
              </div>
            ) : (
              <div className="circuit-layout-list">
                {profile.layouts.map((layout, index) => {
                  const selected = selectedLayoutId === layout.id;

                  return (
                    <button
                      type="button"
                      className={`circuit-layout-card circuit-layout-card-selectable ${
                        layout.effective
                          ? "circuit-layout-card-effective"
                          : ""
                      } ${
                        selected
                          ? "circuit-layout-card-selected"
                          : ""
                      }`}
                      key={layout.id}
                      onClick={() => toggleLayout(layout.id)}
                      aria-pressed={selected}
                      aria-label={`${
                        selected ? "Remove filter for" : "Filter races by"
                      } layout ${layout.id}`}
                    >
                      <span className="circuit-layout-index">
                        {String(index + 1).padStart(2, "0")}
                      </span>

                      <span className="circuit-layout-identity">
                        <span className="circuit-layout-identity-title">
                          <strong>{layout.id}</strong>
                          {layout.effective && (
                            <span className="circuit-layout-current">
                              CURRENT CONFIGURATION
                            </span>
                          )}
                          {selected && (
                            <span className="circuit-layout-selected-label">
                              SELECTED
                            </span>
                          )}
                        </span>
                        <small>
                          {formatYearRange(
                            layout.firstRaceYear,
                            layout.lastRaceYear
                          )}
                        </small>
                      </span>

                      <span className="circuit-layout-facts">
                        <span>
                          <Ruler size={13} />
                          <strong>{formatLength(layout.length)}</strong>
                          <small>LENGTH</small>
                        </span>
                        <span>
                          <Route size={13} />
                          <strong>{formatNumber(layout.turns)}</strong>
                          <small>TURNS</small>
                        </span>
                        <span>
                          <Flag size={13} />
                          <strong>{formatNumber(layout.raceCount)}</strong>
                          <small>RACES</small>
                        </span>
                      </span>
                    </button>
                  );
                })}
              </div>
            )}
          </section>

          <section className="circuit-profile-section">
            <div className="circuit-profile-section-heading">
              <div>
                <span>02 / EVENT HERITAGE</span>
                <h2>Grand Prix hosted here</h2>
                <p>
                  Select an event to explore its races at this circuit.
                  Event and layout selections can be combined.
                </p>
              </div>
              <span className="circuit-profile-section-count">
                {profile.grandPrixHistory.length} EVENTS
              </span>
            </div>

            {profile.grandPrixHistory.length === 0 ? (
              <div className="circuit-profile-empty">
                No Grand Prix history is recorded for this circuit.
              </div>
            ) : (
              <div className="circuit-grand-prix-list">
                {profile.grandPrixHistory.map((event, index) => {
                  const selected =
                    selectedGrandPrixId === event.grandPrixId;

                  return (
                    <button
                      type="button"
                      className={`circuit-grand-prix-card circuit-grand-prix-card-selectable ${
                        selected
                          ? "circuit-grand-prix-card-selected"
                          : ""
                      }`}
                      key={event.grandPrixId}
                      onClick={() => toggleGrandPrix(event.grandPrixId)}
                      aria-pressed={selected}
                      aria-label={`${
                        selected ? "Remove filter for" : "Filter races by"
                      } ${event.grandPrixFullName}`}
                    >
                      <span className="circuit-grand-prix-index">
                        {String(index + 1).padStart(2, "0")}
                      </span>

                      <span className="circuit-grand-prix-identity">
                        <strong>{event.grandPrixFullName}</strong>
                        <small>
                          {formatDate(event.firstRaceDate)}
                          {" — "}
                          {formatDate(event.lastRaceDate)}
                        </small>
                      </span>

                      <span className="circuit-grand-prix-span">
                        <span>RECORDED SPAN</span>
                        <strong>
                          {formatYearRange(
                            event.firstYear,
                            event.lastYear
                          )}
                        </strong>
                      </span>

                      <span className="circuit-grand-prix-count">
                        <Trophy size={14} />
                        <strong>{formatNumber(event.raceCount)}</strong>
                        <small>RACES</small>
                      </span>
                    </button>
                  );
                })}
              </div>
            )}
          </section>

          <section className="circuit-profile-section circuit-profile-races-section">
            <div className="circuit-profile-section-heading">
              <div>
                <span>03 / THE RACE ARCHIVE</span>
                <h2>
                  {hasActiveFilters
                    ? "Filtered race archive"
                    : "Every recorded race"}
                </h2>
                <p>
                  Select a race to open its complete weekend, classifications
                  and session results in Race Explorer.
                </p>
              </div>
              <span className="circuit-profile-section-count">
                {formatNumber(filteredRaces.length)} OF{" "}
                {formatNumber(raceHistory.length)} RACES
              </span>
            </div>

            {hasActiveFilters && (
              <div className="circuit-history-filter-summary">
                <div className="circuit-history-filter-chips">
                  {selectedLayout && (
                    <span className="circuit-history-filter-chip">
                      <Route size={12} />
                      {selectedLayout.id}
                    </span>
                  )}

                  {selectedGrandPrix && (
                    <span className="circuit-history-filter-chip">
                      <Trophy size={12} />
                      {selectedGrandPrix.grandPrixName}
                    </span>
                  )}
                </div>

                <button
                  type="button"
                  className="circuit-history-clear-button"
                  onClick={clearHistoryFilters}
                >
                  <X size={13} />
                  CLEAR FILTERS
                </button>
              </div>
            )}

            {raceHistory.length === 0 ? (
              <div className="circuit-profile-empty">
                No individual race records are available for this circuit.
              </div>
            ) : filteredRaces.length === 0 ? (
              <div className="circuit-profile-empty circuit-profile-filter-empty">
                <span className="circuit-history-empty-mark" aria-hidden="true">
                  <Route size={21} />
                </span>
                <strong>No races match this combination</strong>
                <span>
                  Try removing one of the selected filters to see more
                  historical records.
                </span>
                <button
                  type="button"
                  onClick={clearHistoryFilters}
                >
                  Show all recorded races
                </button>
              </div>
            ) : (
              <>
                <div className="circuit-race-list">
                  {visibleRaces.map((race) => (
                    <CircuitRaceRow
                      key={race.id}
                      race={race}
                      onOpenRace={(year, raceId) =>
                        navigation?.onOpenRace(year, raceId)
                      }
                    />
                  ))}
                </div>

                {filteredRaces.length > 20 && (
                  <button
                    type="button"
                    className="circuit-race-expand"
                    onClick={() => setShowAllRaces((value) => !value)}
                  >
                    {showAllRaces
                      ? "SHOW FIRST 20 RACES"
                      : `SHOW ALL ${formatNumber(filteredRaces.length)} RACES`}
                    <span>{showAllRaces ? "−" : "+"}</span>
                  </button>
                )}
              </>
            )}
          </section>

          <footer className="circuit-profile-footnote">
            <CheckCircle2 size={14} />
            <span>
              Read-only historical record · Data from the installed F1DB
              snapshot · Event measurements reflect each recorded race
            </span>
          </footer>
        </>
      )}
    </div>
  );
}
