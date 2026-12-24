
import { useEffect, useRef, useState } from "react";

import {
  ArrowLeft,
  Award,
  CalendarDays,
  ChevronDown,
  ChevronRight,
  Flag,
  LoaderCircle,
  Medal,
  ShieldCheck,
  Trophy,
  Users
} from "lucide-react";

import {
  getF1ChampionshipSeason,
  getF1ChampionshipSeasons
} from "../lib/f1-championships";

import type {
  ChampionshipConstructorStanding,
  ChampionshipDriverStanding,
  ChampionshipSeasonData,
  ChampionshipSeasonOption,
  ChampionshipSeasons
} from "../types/f1-championships";

import "../f1-championship-explorer.css";

import { useExploreReturnLabel } from "./F1ExploreReturnContext";

type StandingView = "drivers" | "constructors";

export type ChampionshipExplorerContext = {
  selectedYear: number | null;
  activeView: StandingView;
};

type F1ChampionshipExplorerProps = {
  onReturn: () => void;
  onOpenDriver: (driverId: string) => void;
  onOpenConstructor: (constructorId: string) => void;
  initialYear?: number | null;
  initialView?: StandingView;
  onContextChange?: (context: ChampionshipExplorerContext) => void;
};

function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 0
  }).format(value);
}

function formatPoints(value: number): string {
  return new Intl.NumberFormat(undefined, {
    minimumFractionDigits: 0,
    maximumFractionDigits: 2
  }).format(value);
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

function getPointsGap(
  points: number,
  leaderPoints: number,
  displayOrder: number
): string {
  if (displayOrder === 1) {
    return "LEADER";
  }

  const difference = Math.max(0, leaderPoints - points);

  return `${formatPoints(difference)} PTS`;
}

function findChampion<T extends { championshipWon: boolean }>(
  standings: T[]
): T | null {
  return standings.find((standing) => standing.championshipWon) ?? null;
}

function getSeasonLeader<T extends { championshipWon: boolean }>(
  standings: T[]
): T | null {
  return findChampion(standings) ?? standings[0] ?? null;
}

function getSeasonMargin(
  points: number | undefined,
  runnerUpPoints: number | undefined
): string {
  if (points === undefined || runnerUpPoints === undefined) {
    return "—";
  }

  return `${formatPoints(Math.max(0, points - runnerUpPoints))} PTS`;
}

function SeasonChampionCard({
  kind,
  name,
  detail,
  points,
  recorded,
  emptyLabel
}: {
  kind: "drivers" | "constructors";
  name: string | null;
  detail: string | null;
  points: number | null;
  recorded: boolean;
  emptyLabel: string;
}) {
  const isDriver = kind === "drivers";

  return (
    <article
      className={`championship-champion-card ${
        isDriver
          ? "championship-champion-driver"
          : "championship-champion-constructor"
      }`}
    >
      <div className="championship-champion-card-top">
        <span className="championship-champion-icon">
          {isDriver ? <Medal size={18} /> : <Trophy size={18} />}
        </span>

        <span className="championship-champion-label">
          {recorded
            ? isDriver
              ? "WORLD DRIVERS' CHAMPION"
              : "WORLD CONSTRUCTORS' CHAMPION"
            : name
              ? isDriver
                ? "DRIVERS' POINTS LEADER"
                : "CONSTRUCTORS' POINTS LEADER"
              : isDriver
                ? "DRIVERS' CHAMPIONSHIP"
                : "CONSTRUCTORS' CHAMPIONSHIP"}
        </span>
      </div>

      {name ? (
        <>
          <strong className="championship-champion-name">{name}</strong>

          <span className="championship-champion-detail">
            {detail || "—"}
          </span>

          <div className="championship-champion-points">
            <strong>{formatPoints(points ?? 0)}</strong>
            <span>POINTS</span>
          </div>
        </>
      ) : (
        <div className="championship-champion-empty">
          {emptyLabel}
        </div>
      )}

      {recorded && (
        <span className="championship-champion-confirmed">
          <Award size={13} />
          TITLE RECORDED BY F1DB
        </span>
      )}
    </article>
  );
}

function DriverStandingsTable({
  standings,
  onOpenDriver
}: {
  standings: ChampionshipDriverStanding[];
  onOpenDriver: (driverId: string) => void;
}) {
  if (standings.length === 0) {
    return (
      <div className="championship-table-empty">
        <Users size={25} />
        <strong>No driver standings recorded</strong>
        <span>
          The installed F1DB snapshot has no driver championship entries
          for this season.
        </span>
      </div>
    );
  }

  const leaderPoints = standings[0]?.points ?? 0;

  return (
    <div className="championship-table-scroll">
      <div className="championship-standings-table championship-driver-table">
        <div className="championship-table-header">
          <span>POS</span>
          <span>DRIVER</span>
          <span>POINTS</span>
          <span>WINS</span>
          <span>PODIUMS</span>
          <span>POLES</span>
          <span>STARTS</span>
          <span>GAP</span>
          <span aria-hidden="true" />
        </div>

        <div className="championship-table-body">
          {standings.map((standing) => (
            <button
              type="button"
              className={`championship-standing-row ${
                standing.championshipWon
                  ? "championship-standing-winner"
                  : ""
              }`}
              key={standing.driverId}
              onClick={() => onOpenDriver(standing.driverId)}
              aria-label={`Open profile for ${standing.driverFullName}`}
            >
              <span className="championship-standing-position">
                {formatPosition(
                  standing.positionNumber,
                  standing.positionText,
                  standing.positionDisplayOrder
                )}
              </span>

              <span className="championship-standing-identity">
                <span className="championship-standing-identity-top">
                  <strong>{standing.driverFullName}</strong>

                  {standing.championshipWon && (
                    <span className="championship-row-champion-tag">
                      CHAMPION
                    </span>
                  )}
                </span>

                <small>
                  {standing.abbreviation}
                  {standing.permanentNumber
                    ? ` · #${standing.permanentNumber}`
                    : ""}
                  {standing.nationality
                    ? ` · ${standing.nationality}`
                    : ""}
                </small>

                {standing.constructorNames && (
                  <small className="championship-standing-team">
                    {standing.constructorNames}
                  </small>
                )}
              </span>

              <span className="championship-standing-points">
                {formatPoints(standing.points)}
              </span>

              <span className="championship-standing-metric">
                {formatNumber(standing.raceWins)}
              </span>

              <span className="championship-standing-metric">
                {formatNumber(standing.podiums)}
              </span>

              <span className="championship-standing-metric">
                {formatNumber(standing.polePositions)}
              </span>

              <span className="championship-standing-metric">
                {formatNumber(standing.raceStarts)}
              </span>

              <span className="championship-standing-gap">
                {getPointsGap(
                  standing.points,
                  leaderPoints,
                  standing.positionDisplayOrder
                )}
              </span>

              <span className="championship-standing-open">
                <ChevronRight size={16} />
              </span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}

function ConstructorStandingsTable({
  standings,
  onOpenConstructor
}: {
  standings: ChampionshipConstructorStanding[];
  onOpenConstructor: (constructorId: string) => void;
}) {
  if (standings.length === 0) {
    return (
      <div className="championship-table-empty">
        <Trophy size={25} />
        <strong>No constructors' championship for this season</strong>
        <span>
          Constructor championship standings are not present in the
          installed F1DB snapshot for this season.
        </span>
      </div>
    );
  }

  const leaderPoints = standings[0]?.points ?? 0;

  return (
    <div className="championship-table-scroll">
      <div className="championship-standings-table championship-constructor-table">
        <div className="championship-table-header">
          <span>POS</span>
          <span>CONSTRUCTOR</span>
          <span>POINTS</span>
          <span>WINS</span>
          <span>PODIUMS</span>
          <span>POLES</span>
          <span>STARTS</span>
          <span>GAP</span>
          <span aria-hidden="true" />
        </div>

        <div className="championship-table-body">
          {standings.map((standing) => (
            <button
              type="button"
              className={`championship-standing-row ${
                standing.championshipWon
                  ? "championship-standing-winner"
                  : ""
              }`}
              key={`${standing.constructorId}:${standing.engineManufacturerId}`}
              onClick={() => onOpenConstructor(standing.constructorId)}
              aria-label={`Open profile for ${standing.constructorFullName}`}
            >
              <span className="championship-standing-position">
                {formatPosition(
                  standing.positionNumber,
                  standing.positionText,
                  standing.positionDisplayOrder
                )}
              </span>

              <span className="championship-standing-identity">
                <span className="championship-standing-identity-top">
                  <strong>{standing.constructorFullName}</strong>

                  {standing.championshipWon && (
                    <span className="championship-row-champion-tag">
                      CHAMPION
                    </span>
                  )}
                </span>

                <small>
                  {standing.country ?? "Country not recorded"}
                </small>

                {standing.engineManufacturerName && (
                  <small className="championship-standing-team">
                    Engine · {standing.engineManufacturerName}
                  </small>
                )}
              </span>

              <span className="championship-standing-points">
                {formatPoints(standing.points)}
              </span>

              <span className="championship-standing-metric">
                {formatNumber(standing.raceWins)}
              </span>

              <span className="championship-standing-metric">
                {formatNumber(standing.podiums)}
              </span>

              <span className="championship-standing-metric">
                {formatNumber(standing.polePositions)}
              </span>

              <span className="championship-standing-metric">
                {formatNumber(standing.raceStarts)}
              </span>

              <span className="championship-standing-gap">
                {getPointsGap(
                  standing.points,
                  leaderPoints,
                  standing.positionDisplayOrder
                )}
              </span>

              <span className="championship-standing-open">
                <ChevronRight size={16} />
              </span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}

export default function F1ChampionshipExplorer({
  onReturn,
  onOpenDriver,
  onOpenConstructor,
  initialYear = null,
  initialView = "drivers",
  onContextChange
}: F1ChampionshipExplorerProps) {
  const [seasonIndex, setSeasonIndex] =
    useState<ChampionshipSeasons | null>(null);

  const [seasonsLoading, setSeasonsLoading] = useState(true);
  const [seasonsError, setSeasonsError] = useState<string | null>(null);

  const [selectedYear, setSelectedYear] =
    useState<number | null>(initialYear);

  const [seasonData, setSeasonData] =
    useState<ChampionshipSeasonData | null>(null);

  const [seasonLoading, setSeasonLoading] = useState(false);
  const [seasonError, setSeasonError] = useState<string | null>(null);

  const [activeView, setActiveView] =
    useState<StandingView>(initialView);

  const requestSequence = useRef(0);

  // Report the current explorer context to the parent.
  useEffect(() => {
    onContextChange?.({
      selectedYear,
      activeView
    });
  }, [selectedYear, activeView, onContextChange]);

  // Load the season index once.
  useEffect(() => {
    let active = true;

    void getF1ChampionshipSeasons()
      .then((result) => {
        if (!active) {
          return;
        }

        setSeasonIndex(result);
        setSeasonsError(null);

        if (result.seasons.length > 0) {
          setSelectedYear((current) => current ?? result.seasons[0].year);
        }
      })
      .catch((cause: unknown) => {
        if (active) {
          setSeasonsError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active) {
          setSeasonsLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, []);

  // Load the selected season.
  useEffect(() => {
    if (selectedYear === null) {
      setSeasonData(null);
      setSeasonLoading(false);
      return;
    }

    let active = true;
    const sequence = ++requestSequence.current;

    setSeasonLoading(true);
    setSeasonData(null);
    setSeasonError(null);

    void getF1ChampionshipSeason(selectedYear)
      .then((result) => {
        if (active && sequence === requestSequence.current) {
          setSeasonData(result);
          setSeasonError(null);
        }
      })
      .catch((cause: unknown) => {
        if (active && sequence === requestSequence.current) {
          setSeasonError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active && sequence === requestSequence.current) {
          setSeasonLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [selectedYear]);

  const selectedSeasonOption: ChampionshipSeasonOption | undefined =
    seasonIndex?.seasons.find((season) => season.year === selectedYear);

  const driverStandings = seasonData?.driverStandings ?? [];
  const constructorStandings = seasonData?.constructorStandings ?? [];

  const driverChampion = findChampion(driverStandings);
  const constructorChampion = findChampion(constructorStandings);

  const driverLeader = getSeasonLeader(driverStandings);
  const constructorLeader = getSeasonLeader(constructorStandings);

  const driverMargin = driverChampion
    ? getSeasonMargin(
        driverChampion.points,
        driverStandings.find(
          (standing) => standing.driverId !== driverChampion.driverId
        )?.points
      )
    : "NOT RECORDED";

  const constructorMargin = constructorChampion
    ? getSeasonMargin(
        constructorChampion.points,
        constructorStandings.find(
          (standing) =>
            standing.constructorId !== constructorChampion.constructorId
        )?.points
      )
    : "NOT RECORDED";

  const refreshSeason = () => {
    if (selectedYear === null) {
      return;
    }

    const nextYear = selectedYear;
    setSelectedYear(null);

    window.setTimeout(() => {
      setSelectedYear(nextYear);
    }, 0);
  };

  const returnLabel = useExploreReturnLabel();

  return (
    <div className="page-content championship-explorer-page">
      <header className="championship-explorer-heading">
        <div className="championship-explorer-heading-copy">
          <button
            type="button"
            className="championship-back-link"
            onClick={onReturn}
          >
            <ArrowLeft size={14} />
            {returnLabel}
          </button>

          <div className="page-eyebrow">
            <span className="eyebrow-line" />
            THE ARCHIVE · WORLD CHAMPIONSHIPS
          </div>

          <h1>
            Every season.
            <br />
            <span>Every title fight.</span>
          </h1>

          <p>
            Explore drivers' and constructors' championship standings,
            compare season performance and follow the people and teams
            behind every campaign.
          </p>
        </div>

        <div className="championship-season-control">
          <label htmlFor="championship-season-select">
            <CalendarDays size={15} />
            SELECT SEASON
          </label>

          <div className="championship-season-select-wrap">
            <select
              id="championship-season-select"
              value={selectedYear ?? ""}
              onChange={(event) => {
                const nextYear = Number(event.target.value);
                if (Number.isInteger(nextYear)) {
                  setSelectedYear(nextYear);
                }
              }}
              disabled={seasonsLoading || !seasonIndex?.seasons.length}
            >
              {seasonIndex?.seasons.map((season) => (
                <option key={season.year} value={season.year}>
                  {season.year}
                  {" · "}
                  {season.raceCount} {season.raceCount === 1 ? "race" : "races"}
                </option>
              ))}
            </select>

            <ChevronDown size={16} aria-hidden="true" />
          </div>

          <span className="championship-season-source">
            {seasonIndex?.sourceVersion ?? "LOCAL F1DB SNAPSHOT"}
          </span>
        </div>
      </header>

      {seasonsError && (
        <div className="championship-explorer-alert" role="alert">
          <ShieldCheck size={16} />
          <span>{seasonsError}</span>
        </div>
      )}

      <section className="championship-season-overview">
        <div className="championship-season-overview-lead">
          <span className="championship-overview-icon">
            <Trophy size={19} />
          </span>

          <div>
            <span className="championship-overview-eyebrow">
              SELECTED CAMPAIGN
            </span>
            <strong>{selectedYear ?? "—"}</strong>
            <small>Formula One World Championship</small>
          </div>
        </div>

        <div className="championship-overview-stat">
          <strong>
            {seasonData
              ? formatNumber(seasonData.raceCount)
              : selectedSeasonOption
                ? formatNumber(selectedSeasonOption.raceCount)
                : "—"}
          </strong>
          <span>GRAND PRIX</span>
        </div>

        <div className="championship-overview-stat">
          <strong>
            {seasonData
              ? formatNumber(seasonData.driverStandings.length)
              : selectedSeasonOption
                ? formatNumber(selectedSeasonOption.driverEntries)
                : "—"}
          </strong>
          <span>DRIVER ENTRIES</span>
        </div>

        <div className="championship-overview-stat">
          <strong>
            {seasonData
              ? formatNumber(seasonData.constructorStandings.length)
              : selectedSeasonOption
                ? formatNumber(selectedSeasonOption.constructorEntries)
                : "—"}
          </strong>
          <span>CONSTRUCTOR ENTRIES</span>
        </div>
      </section>

      {seasonLoading && (
        <div className="championship-loading-state" role="status">
          <LoaderCircle size={23} className="championship-spinning" />
          <strong>Loading {selectedYear} championship records</strong>
          <span>Reading the installed F1DB snapshot...</span>
        </div>
      )}

      {seasonError && !seasonLoading && (
        <div className="championship-error-state" role="alert">
          <ShieldCheck size={23} />
          <strong>Unable to load this championship season</strong>
          <span>{seasonError}</span>

          <button
            type="button"
            className="championship-retry-button"
            onClick={refreshSeason}
          >
            Retry season query
            <ChevronRight size={14} />
          </button>
        </div>
      )}

      {!seasonLoading && !seasonError && seasonData && (
        <>
          <section className="championship-champion-grid">
            <SeasonChampionCard
              kind="drivers"
              name={driverLeader?.driverFullName ?? null}
              detail={
                driverLeader
                  ? [
                      driverLeader.nationality,
                      driverLeader.abbreviation
                    ].filter(Boolean).join(" · ")
                  : null
              }
              points={driverLeader?.points ?? null}
              recorded={driverChampion !== null}
              emptyLabel="No driver championship result recorded."
            />

            <SeasonChampionCard
              kind="constructors"
              name={constructorLeader?.constructorFullName ?? null}
              detail={
                constructorLeader
                  ? [
                      constructorLeader.country,
                      constructorLeader.engineManufacturerName
                    ].filter(Boolean).join(" · ")
                  : null
              }
              points={constructorLeader?.points ?? null}
              recorded={constructorChampion !== null}
              emptyLabel="No constructors' championship result recorded for this season."
            />
          </section>

          <section className="championship-comparison-strip">
            <div className="championship-comparison-heading">
              <span className="championship-comparison-icon">
                <Award size={17} />
              </span>
              <div>
                <strong>Championship margins</strong>
                <span>Difference between the title winner and runner-up</span>
              </div>
            </div>

            <div className="championship-comparison-metric">
              <span>DRIVERS' TITLE MARGIN</span>
              <strong>{driverMargin}</strong>
            </div>

            <div className="championship-comparison-metric">
              <span>CONSTRUCTORS' TITLE MARGIN</span>
              <strong>{constructorMargin}</strong>
            </div>
          </section>

          <section className="championship-standings-panel">
            <div className="championship-standings-heading">
              <div>
                <span className="championship-section-eyebrow">
                  OFFICIAL SEASON TABLES
                </span>
                <h2>Championship standings</h2>
                <p>
                  Compare points, race performance and the margin to
                  the season leader.
                </p>
              </div>

              <span className="championship-source-badge">
                <span />
                F1DB · {seasonData.sourceVersion}
              </span>
            </div>

            <div className="championship-standings-tabs" role="tablist">
              <button
                type="button"
                role="tab"
                aria-selected={activeView === "drivers"}
                className={
                  activeView === "drivers"
                    ? "championship-tab championship-tab-active"
                    : "championship-tab"
                }
                onClick={() => setActiveView("drivers")}
              >
                <Users size={15} />
                Drivers
                <span>{formatNumber(driverStandings.length)}</span>
              </button>

              <button
                type="button"
                role="tab"
                aria-selected={activeView === "constructors"}
                className={
                  activeView === "constructors"
                    ? "championship-tab championship-tab-active"
                    : "championship-tab"
                }
                onClick={() => setActiveView("constructors")}
              >
                <Flag size={15} />
                Constructors
                <span>{formatNumber(constructorStandings.length)}</span>
              </button>
            </div>

            <div className="championship-table-caption">
              <span>
                {activeView === "drivers"
                  ? "DRIVERS' CHAMPIONSHIP"
                  : "CONSTRUCTORS' CHAMPIONSHIP"}
              </span>
              <span>SELECT AN ENTRY TO OPEN ITS PROFILE</span>
            </div>

            {activeView === "drivers" ? (
              <DriverStandingsTable
                standings={driverStandings}
                onOpenDriver={onOpenDriver}
              />
            ) : (
              <ConstructorStandingsTable
                standings={constructorStandings}
                onOpenConstructor={onOpenConstructor}
              />
            )}
          </section>

          <div className="championship-explorer-footnote">
            <ShieldCheck size={14} />
            <span>
              Read-only access · Original F1DB snapshot remains unchanged ·
              Official standings points and championship flags are kept
              separate from supporting season performance statistics.
            </span>
          </div>
        </>
      )}

      {!seasonsLoading &&
        !seasonsError &&
        seasonIndex?.seasons.length === 0 && (
          <div className="championship-error-state">
            <CalendarDays size={24} />
            <strong>No seasons are available</strong>
            <span>
              The installed F1DB snapshot does not contain season records.
            </span>
          </div>
        )}
    </div>
  );
}
