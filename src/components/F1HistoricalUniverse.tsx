
import { useEffect, useRef, useState } from "react";
import type { FormEvent } from "react";

import {
  ArrowLeft,
  ArrowRight,
  Award,
  CalendarDays,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  Flag,
  LoaderCircle,
  MapPin,
  Medal,
  Search,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  Timer,
  Trophy,
  UserRound,
  Users,
  X
} from "lucide-react";

import F1ConstructorExplorer from "./F1ConstructorExplorer";
import F1ChampionshipExplorer from "./F1ChampionshipExplorer";
import F1RaceExplorer from "./F1RaceExplorer";
import F1DriverEventPerformance from "./F1DriverEventPerformance";

import {
  getF1DbDriver,
  getF1DbDriverFilterOptions,
  listF1DbDrivers
} from "../lib/f1-drivers";

import type { RaceExplorerContext } from "../types/f1-races";

import type {
  DriverFilterOptions,
  DriverListRequest,
  DriverPage,
  DriverProfile,
  DriverSortBy
} from "../types/f1-drivers";

import "../f1-driver-explorer.css";
import "../f1-constructor-explorer.css";
import "../f1-driver-performance.css";

const PAGE_SIZE = 25;
const SEARCH_DEBOUNCE_MS = 200;

const SORT_OPTIONS: {
  value: DriverSortBy;
  label: string;
}[] = [
  { value: "wins", label: "Most race wins" },
  { value: "championships", label: "Most championships" },
  { value: "podiums", label: "Most podiums" },
  { value: "poles", label: "Most pole positions" },
  { value: "points", label: "Most career points" },
  { value: "fastest_laps", label: "Most fastest laps" },
  { value: "starts", label: "Most race starts" },
  { value: "name", label: "Name A–Z" }
];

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

function formatDate(value: string | null): string {
  if (!value) {
    return "—";
  }

  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);

  if (!match) {
    return value;
  }

  const [, year, month, day] = match;

  const date = new Date(Date.UTC(
    Number(year),
    Number(month) - 1,
    Number(day)
  ));

  return new Intl.DateTimeFormat(undefined, {
    day: "numeric",
    month: "short",
    year: "numeric",
    timeZone: "UTC"
  }).format(date);
}

function getPositionLabel(
  position: number | null,
  positionText: string | null
): string {
  if (positionText) {
    return positionText;
  }

  return position ? `P${position}` : "—";
}

function getSortDirection(sortBy: DriverSortBy): "asc" | "desc" {
  return sortBy === "name" ? "asc" : "desc";
}

function formatTeamNames(teamNames: string | null): string {
  if (!teamNames) {
    return "No recorded team affiliation";
  }

  return teamNames
    .split(",")
    .map((name) => name.trim())
    .filter(Boolean)
    .join(" · ");
}

// ============================================================
// DRIVER PROFILE
// ============================================================

function DriverProfileDialog({
  driverId,
  onClose,
  onOpenConstructor
}: {
  driverId: string;
  onClose: () => void;
  onOpenConstructor: (constructorId: string) => void;
}) {
  const [profile, setProfile] = useState<DriverProfile | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    void getF1DbDriver(driverId)
      .then((result) => {
        if (active) {
          setProfile(result);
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
        if (active) {
          setLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [driverId]);

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        onClose();
      }
    }

    window.addEventListener("keydown", handleKeyDown);

    return () => {
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, [onClose]);

  const statistics = profile
    ? [
        {
          label: "World titles",
          value: formatNumber(profile.championshipWins),
          icon: Trophy
        },
        {
          label: "Race wins",
          value: formatNumber(profile.raceWins),
          icon: Award
        },
        {
          label: "Podiums",
          value: formatNumber(profile.podiums),
          icon: Medal
        },
        {
          label: "Pole positions",
          value: formatNumber(profile.polePositions),
          icon: Flag
        },
        {
          label: "Fastest laps",
          value: formatNumber(profile.fastestLaps),
          icon: Timer
        },
        {
          label: "Career points",
          value: formatPoints(profile.points),
          icon: Sparkles
        }
      ]
    : [];

  return (
    <div
      className="driver-dialog-backdrop"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <section
        className="driver-profile-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="driver-profile-title"
      >
        <header className="driver-dialog-topbar">
          <div className="driver-dialog-context">
            <span>F1 HISTORICAL UNIVERSE</span>
            <ChevronRight size={13} />
            <strong>DRIVER PROFILE</strong>
          </div>

          <button
            type="button"
            className="driver-dialog-close"
            onClick={onClose}
            aria-label="Close driver profile"
          >
            <X size={18} />
          </button>
        </header>

        {loading && (
          <div className="driver-dialog-state" role="status">
            <LoaderCircle size={24} className="driver-spinning" />
            <strong>Loading career profile</strong>
            <span>Reading the driver's historical record...</span>
          </div>
        )}

        {error && !loading && (
          <div className="driver-dialog-state driver-dialog-error" role="alert">
            <ShieldCheck size={24} />
            <strong>Driver profile unavailable</strong>
            <span>{error}</span>
          </div>
        )}

        {profile && !loading && (
          <div className="driver-profile-content">
            {/* Identity */}

            <section className="driver-profile-hero">
              <div className="driver-profile-monogram">
                {profile.abbreviation}
              </div>

              <div className="driver-profile-identity">
                <span className="driver-profile-eyebrow">
                  DRIVER CAREER ARCHIVE
                </span>

                <h2 id="driver-profile-title">{profile.fullName}</h2>

                <div className="driver-profile-meta">
                  {profile.permanentNumber && (
                    <span className="driver-profile-number">
                      #{profile.permanentNumber}
                    </span>
                  )}

                  <span>{profile.abbreviation}</span>

                  {profile.nationality && (
                    <>
                      <span className="driver-meta-divider" />
                      <span>{profile.nationality}</span>
                    </>
                  )}
                </div>
              </div>

              {profile.championshipWins > 0 && (
                <div className="driver-champion-mark">
                  <Trophy size={15} />
                  <span>
                    {profile.championshipWins === 1
                      ? "WORLD CHAMPION"
                      : `${profile.championshipWins}× WORLD CHAMPION`}
                  </span>
                </div>
              )}
            </section>

            {/* Personal facts */}

            <section className="driver-profile-facts">
              <div>
                <CalendarDays size={15} />
                <span>
                  <small>DATE OF BIRTH</small>
                  <strong>{formatDate(profile.dateOfBirth)}</strong>
                </span>
              </div>

              <div>
                <MapPin size={15} />
                <span>
                  <small>PLACE OF BIRTH</small>
                  <strong>
                    {[profile.placeOfBirth, profile.birthCountry]
                      .filter(Boolean)
                      .join(", ") || "Not recorded"}
                  </strong>
                </span>
              </div>

              <div>
                <Flag size={15} />
                <span>
                  <small>NATIONALITY</small>
                  <strong>
                    {[profile.nationality, profile.secondNationality]
                      .filter(Boolean)
                      .join(" / ") || "Not recorded"}
                  </strong>
                </span>
              </div>
            </section>

            {/* Career statistics */}

            <section className="driver-profile-statistics">
              {statistics.map((statistic) => {
                const Icon = statistic.icon;

                return (
                  <div
                    className="driver-profile-stat"
                    key={statistic.label}
                  >
                    <span className="driver-profile-stat-icon">
                      <Icon size={16} />
                    </span>

                    <strong>{statistic.value}</strong>
                    <small>{statistic.label}</small>
                  </div>
                );
              })}
            </section>

            <section className="driver-profile-secondary-stats">
              <div>
                <span>Race entries</span>
                <strong>{formatNumber(profile.raceEntries)}</strong>
              </div>

              <div>
                <span>Race starts</span>
                <strong>{formatNumber(profile.raceStarts)}</strong>
              </div>

              <div>
                <span>Race laps</span>
                <strong>{formatNumber(profile.raceLaps)}</strong>
              </div>

              <div>
                <span>Sprint wins</span>
                <strong>{formatNumber(profile.sprintRaceWins)}</strong>
              </div>

              <div>
                <span>Driver of the day</span>
                <strong>{formatNumber(profile.driverOfTheDay)}</strong>
              </div>

              <div>
                <span>Grand slams</span>
                <strong>{formatNumber(profile.grandSlams)}</strong>
              </div>
            </section>

            {/* Driver event performance intelligence */}

            <F1DriverEventPerformance driverId={driverId} />

            {/* Constructor affiliations */}

            <section className="driver-season-section">
              <div className="driver-season-heading">
                <div>
                  <span className="driver-section-eyebrow">
                    CONSTRUCTOR AFFILIATIONS
                  </span>
                  <h3>Team history</h3>
                </div>

                <span className="driver-season-count">
                  {profile.teamHistory.length} AFFILIATIONS
                </span>
              </div>

              {profile.teamHistory.length === 0 ? (
                <div className="driver-empty-seasons">
                  No constructor affiliations are recorded for this driver.
                </div>
              ) : (
                <div className="driver-season-table-wrap">
                  <table className="driver-season-table">
                    <thead>
                      <tr>
                        <th>Season</th>
                        <th>Constructor</th>
                        <th>Role</th>
                        <th>Rounds</th>
                      </tr>
                    </thead>

                    <tbody>
                      {profile.teamHistory.map((affiliation, index) => (
                        <tr
                          key={`${affiliation.year}-${affiliation.constructorId}-${index}`}
                        >
                          <td>
                            <strong>{affiliation.year}</strong>
                          </td>

                          <td>
                            <button
                              type="button"
                              className="driver-constructor-link"
                              onClick={() => {
                                onOpenConstructor(affiliation.constructorId);
                              }}
                            >
                              {affiliation.constructorFullName}
                              <ChevronRight size={13} />
                            </button>
                          </td>

                          <td>{affiliation.role}</td>
                          <td>{affiliation.rounds ?? "—"}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>

            {/* Season-by-season career timeline */}

            <section className="driver-season-section">
              <div className="driver-season-heading">
                <div>
                  <span className="driver-section-eyebrow">
                    CAREER TIMELINE
                  </span>
                  <h3>Season record</h3>
                </div>

                <span className="driver-season-count">
                  {profile.seasons.length} SEASONS
                </span>
              </div>

              {profile.seasons.length === 0 ? (
                <div className="driver-empty-seasons">
                  No season-level records are available for this driver.
                </div>
              ) : (
                <div className="driver-season-table-wrap">
                  <table className="driver-season-table">
                    <thead>
                      <tr>
                        <th>Season</th>
                        <th>Position</th>
                        <th>Starts</th>
                        <th>Wins</th>
                        <th>Podiums</th>
                        <th>Poles</th>
                        <th>Points</th>
                      </tr>
                    </thead>

                    <tbody>
                      {profile.seasons.map((season) => (
                        <tr key={season.year}>
                          <td>
                            <strong>{season.year}</strong>

                            {season.championshipWon && (
                              <span
                                className="driver-season-champion"
                                title="World Drivers' Champion"
                              >
                                <Trophy size={12} />
                              </span>
                            )}
                          </td>

                          <td>
                            {getPositionLabel(
                              season.championshipPosition,
                              season.championshipPositionText
                            )}
                          </td>

                          <td>{formatNumber(season.raceStarts)}</td>
                          <td>{formatNumber(season.raceWins)}</td>
                          <td>{formatNumber(season.podiums)}</td>
                          <td>{formatNumber(season.polePositions)}</td>
                          <td>{formatPoints(season.points)}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>

            <div className="driver-profile-attribution">
              <ShieldCheck size={14} />
              <span>
                Historical statistics and constructor affiliations from F1DB.
                Team entries represent recorded season affiliations, not a
                claim about a driver's current team.
              </span>
            </div>
          </div>
        )}
      </section>
    </div>
  );
}

export default function F1HistoricalUniverse({
  onReturn
}: {
  onReturn: () => void;
}) {
  const [filterOptions, setFilterOptions] =
    useState<DriverFilterOptions | null>(null);

  const [optionsLoading, setOptionsLoading] = useState(true);
  const [optionsError, setOptionsError] = useState<string | null>(null);

  const [pageData, setPageData] = useState<DriverPage | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [searchDraft, setSearchDraft] = useState("");
  const [search, setSearch] = useState("");
  const [nationalityId, setNationalityId] = useState("");
  const [sortBy, setSortBy] = useState<DriverSortBy>("wins");
  const [page, setPage] = useState(1);
  const [reloadVersion, setReloadVersion] = useState(0);

  const [selectedDriverId, setSelectedDriverId] =
    useState<string | null>(null);

  const [showConstructors, setShowConstructors] = useState(false);
  const [initialConstructorId, setInitialConstructorId] =
    useState<string | null>(null);

  const [showChampionships, setShowChampionships] = useState(false);
  const [showRaces, setShowRaces] = useState(false);

  const [raceContext, setRaceContext] = useState<RaceExplorerContext>({
    selectedYear: null,
    selectedRaceId: null,
    activeView: "race"
  });

  const [
    returnToRacesAfterConstructor,
    setReturnToRacesAfterConstructor
  ] = useState(false);

  const [
    returnToRacesAfterDriver,
    setReturnToRacesAfterDriver
  ] = useState(false);

  const [
    returnToChampionshipsAfterConstructor,
    setReturnToChampionshipsAfterConstructor
  ] = useState(false);

  const [
    returnToChampionshipsAfterDriver,
    setReturnToChampionshipsAfterDriver
  ] = useState(false);

  const requestSequence = useRef(0);

  // Load nationality options and archive totals once.
  useEffect(() => {
    let active = true;

    void getF1DbDriverFilterOptions()
      .then((result) => {
        if (active) {
          setFilterOptions(result);
          setOptionsError(null);
        }
      })
      .catch((cause: unknown) => {
        if (active) {
          setOptionsError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active) {
          setOptionsLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, []);

  // Debounced live search.
  useEffect(() => {
    const timeoutId = window.setTimeout(() => {
      const nextSearch = searchDraft.trim();

      if (nextSearch !== search) {
        setPage(1);
        setLoading(true);
        setSearch(nextSearch);
      }
    }, SEARCH_DEBOUNCE_MS);

    return () => {
      window.clearTimeout(timeoutId);
    };
  }, [searchDraft, search]);

  // Search in SQLite through Rust.
  // Request sequencing prevents old responses replacing newer searches.
  useEffect(() => {
    let active = true;
    const sequence = ++requestSequence.current;

    const request: DriverListRequest = {
      search,
      nationalityId: nationalityId || undefined,
      sortBy,
      sortDirection: getSortDirection(sortBy),
      page,
      pageSize: PAGE_SIZE
    };

    void listF1DbDrivers(request)
      .then((result) => {
        if (active && sequence === requestSequence.current) {
          setPageData(result);
          setError(null);
          setLoading(false);
        }
      })
      .catch((cause: unknown) => {
        if (active && sequence === requestSequence.current) {
          setError(
            cause instanceof Error ? cause.message : String(cause)
          );
          setLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [search, nationalityId, sortBy, page, reloadVersion]);

  const changeSearch = (value: string) => {
    const nextSearch = value.trim();

    setSearchDraft(value);

    if (nextSearch !== search || page !== 1) {
      requestSequence.current += 1;
      setPage(1);
      setLoading(true);
      setError(null);
    }
  };

  const applySearch = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();

    requestSequence.current += 1;
    setSearch(searchDraft.trim());
    setPage(1);
    setLoading(true);
    setError(null);
  };

  const clearSearch = () => {
    requestSequence.current += 1;
    setSearchDraft("");
    setSearch("");
    setPage(1);
    setLoading(true);
    setError(null);
    setReloadVersion((current) => current + 1);
  };

  const clearFilters = () => {
    requestSequence.current += 1;
    setSearchDraft("");
    setSearch("");
    setNationalityId("");
    setSortBy("wins");
    setPage(1);
    setLoading(true);
    setError(null);
    setReloadVersion((current) => current + 1);
  };

  const changeNationality = (value: string) => {
    requestSequence.current += 1;
    setLoading(true);
    setNationalityId(value);
    setPage(1);
  };

  const changeSort = (value: DriverSortBy) => {
    requestSequence.current += 1;
    setLoading(true);
    setSortBy(value);
    setPage(1);
  };

  const changePage = (nextPage: number) => {
    if (!pageData || loading) {
      return;
    }

    if (nextPage < 1 || nextPage > pageData.totalPages) {
      return;
    }

    requestSequence.current += 1;
    setLoading(true);
    setPage(nextPage);
  };

  const retry = () => {
    requestSequence.current += 1;
    setLoading(true);
    setError(null);
    setReloadVersion((current) => current + 1);
  };

  const openDriver = (driverId: string) => {
    setReturnToChampionshipsAfterDriver(false);
    setSelectedDriverId(driverId);
  };

  const closeDriver = () => {
    setSelectedDriverId(null);

    if (returnToChampionshipsAfterDriver) {
      setReturnToChampionshipsAfterDriver(false);
      setShowChampionships(true);
      return;
    }

    if (returnToRacesAfterDriver) {
      setReturnToRacesAfterDriver(false);
      setShowRaces(true);
    }
  };

  const openConstructor = (constructorId: string) => {
    const shouldReturnToChampionships =
      returnToChampionshipsAfterDriver;

    const shouldReturnToRaces =
      returnToRacesAfterDriver || showRaces;

    setReturnToChampionshipsAfterDriver(false);
    setReturnToRacesAfterDriver(false);

    setReturnToChampionshipsAfterConstructor(
      shouldReturnToChampionships
    );

    setReturnToRacesAfterConstructor(shouldReturnToRaces);

    setSelectedDriverId(null);
    setInitialConstructorId(constructorId);
    setShowConstructors(true);
  };

  const openConstructorDirectory = () => {
    setReturnToChampionshipsAfterConstructor(false);
    setReturnToRacesAfterConstructor(false);
    setInitialConstructorId(null);
    setShowConstructors(true);
  };

  const returnToDrivers = () => {
    setShowConstructors(false);
    setInitialConstructorId(null);

    if (returnToRacesAfterConstructor) {
      setReturnToRacesAfterConstructor(false);
      setShowRaces(true);
      return;
    }

    if (returnToChampionshipsAfterConstructor) {
      setReturnToChampionshipsAfterConstructor(false);
      setShowChampionships(true);
    }
  };

  const openDriverFromConstructor = (driverId: string) => {
    setReturnToChampionshipsAfterDriver(
      returnToChampionshipsAfterConstructor
    );

    setReturnToRacesAfterDriver(returnToRacesAfterConstructor);

    setReturnToChampionshipsAfterConstructor(false);
    setReturnToRacesAfterConstructor(false);

    setShowConstructors(false);
    setInitialConstructorId(null);
    setSelectedDriverId(driverId);
  };

  const openChampionshipArchive = () => {
    setReturnToChampionshipsAfterConstructor(false);
    setReturnToChampionshipsAfterDriver(false);
    setReturnToRacesAfterConstructor(false);
    setReturnToRacesAfterDriver(false);

    setShowConstructors(false);
    setShowRaces(false);
    setShowChampionships(true);
  };

  const openRaceArchive = () => {
    setReturnToChampionshipsAfterConstructor(false);
    setReturnToChampionshipsAfterDriver(false);
    setReturnToRacesAfterConstructor(false);
    setReturnToRacesAfterDriver(false);

    setShowConstructors(false);
    setShowChampionships(false);
    setShowRaces(true);
  };

  const openDriverFromRace = (driverId: string) => {
    setReturnToChampionshipsAfterDriver(false);
    setReturnToRacesAfterDriver(true);
    setSelectedDriverId(driverId);
  };

  const openConstructorFromRace = (constructorId: string) => {
    setReturnToChampionshipsAfterConstructor(false);
    setReturnToRacesAfterConstructor(true);
    setInitialConstructorId(constructorId);
    setShowConstructors(true);
  };

  const openDriverFromChampionship = (driverId: string) => {
    setReturnToChampionshipsAfterDriver(true);
    setReturnToRacesAfterDriver(false);
    setSelectedDriverId(driverId);
    setShowChampionships(false);
  };

  const openConstructorFromChampionship = (constructorId: string) => {
    setReturnToChampionshipsAfterConstructor(false);
    setReturnToRacesAfterConstructor(false);
    setInitialConstructorId(constructorId);
    setShowChampionships(false);
    setShowConstructors(true);
  };

  const firstResult = pageData && pageData.totalCount > 0
    ? (pageData.page - 1) * pageData.pageSize + 1
    : 0;

  const lastResult = pageData
    ? Math.min(
        pageData.page * pageData.pageSize,
        pageData.totalCount
      )
    : 0;

  // Keep navigation context when moving between archive experiences.
  if (showConstructors) {
    return (
      <F1ConstructorExplorer
        initialConstructorId={initialConstructorId}
        onReturn={returnToDrivers}
        onOpenDriver={openDriverFromConstructor}
      />
    );
  }

  if (showChampionships) {
    return (
      <F1ChampionshipExplorer
        onReturn={() => setShowChampionships(false)}
        onOpenDriver={openDriverFromChampionship}
        onOpenConstructor={openConstructorFromChampionship}
      />
    );
  }

  if (showRaces) {
    return (
      <>
        <F1RaceExplorer
          initialYear={raceContext.selectedYear}
          initialRaceId={raceContext.selectedRaceId}
          initialView={raceContext.activeView}
          onContextChange={setRaceContext}
          onReturn={() => setShowRaces(false)}
          onOpenDriver={openDriverFromRace}
          onOpenConstructor={openConstructorFromRace}
        />

        {selectedDriverId && (
          <DriverProfileDialog
            key={selectedDriverId}
            driverId={selectedDriverId}
            onClose={closeDriver}
            onOpenConstructor={openConstructor}
          />
        )}
      </>
    );
  }

  return (
    <div className="page-content driver-explorer-page">
      {/* Page heading */}

      <div className="driver-explorer-heading">
        <div className="driver-explorer-heading-copy">
          <button
            type="button"
            className="driver-back-link"
            onClick={onReturn}
          >
            <ArrowLeft size={14} />
            COMMAND CENTRE
          </button>

          <div className="page-eyebrow">
            <span className="eyebrow-line" />
            THE ARCHIVE · F1 HISTORICAL UNIVERSE
          </div>

          <h1>
            The people who
            <br />
            <span>shaped Formula 1.</span>
          </h1>

          <p>
            Explore the drivers, careers and championship records that define
            the history of the sport.
          </p>
        </div>

        <div className="driver-heading-actions">
          <button
            type="button"
            className="constructor-explorer-entry"
            onClick={openConstructorDirectory}
          >
            <Users size={15} />
            Explore constructors
            <ChevronRight size={14} />
          </button>

          <button
            type="button"
            className="constructor-explorer-entry"
            onClick={openChampionshipArchive}
          >
            <Trophy size={15} />
            Championship archive
            <ChevronRight size={14} />
          </button>

          <button
            type="button"
            className="constructor-explorer-entry"
            onClick={openRaceArchive}
          >
            <Flag size={15} />
            Race archive
            <ChevronRight size={14} />
          </button>

          <div className="driver-source-badge">
            <span className="driver-source-indicator" />
            <div>
              <strong>F1DB DATASET</strong>

              <span>
                {pageData?.sourceVersion ??
                  filterOptions?.sourceVersion ??
                  "LOCAL SNAPSHOT"}
              </span>
            </div>
          </div>
        </div>
      </div>

      {/* Archive overview */}

      <section className="driver-overview-strip">
        <div className="driver-overview-intro">
          <span className="driver-overview-icon">
            <UserRound size={17} />
          </span>

          <div>
            <strong>Driver archive</strong>
            <span>Historical career records</span>
          </div>
        </div>

        <div className="driver-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.totalDrivers)
              : optionsLoading
                ? "—"
                : "Unavailable"}
          </strong>
          <span>DRIVERS</span>
        </div>

        <div className="driver-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.championshipWinners)
              : "—"}
          </strong>
          <span>CHAMPIONS</span>
        </div>

        <div className="driver-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.nationalities.length)
              : "—"}
          </strong>
          <span>NATIONALITIES</span>
        </div>
      </section>

      {optionsError && (
        <div className="driver-explorer-alert" role="alert">
          <ShieldCheck size={16} />
          <span>{optionsError}</span>
        </div>
      )}

      {/* Driver directory */}

      <section className="driver-directory-panel">
        <div className="driver-directory-heading">
          <div>
            <span className="driver-section-eyebrow">
              EXPLORE THE GRID
            </span>
            <h2>Driver directory</h2>
            <p>
              Search drivers or teams and open a driver to explore their career.
            </p>
          </div>

          <span className="driver-directory-count">
            {pageData
              ? `${formatNumber(pageData.totalCount)} MATCHING DRIVERS`
              : "LOCAL HISTORICAL DATA"}
          </span>
        </div>

        {/* Search and filters */}

        <div className="driver-filter-toolbar">
          <form
            className="driver-search-form"
            onSubmit={applySearch}
          >
            <Search size={17} />

            <input
              type="search"
              value={searchDraft}
              onChange={(event) => changeSearch(event.target.value)}
              placeholder="Search driver, team, abbreviation or racing number..."
              aria-label="Search drivers and teams"
            />

            {searchDraft && (
              <button
                type="button"
                className="driver-search-clear"
                onClick={clearSearch}
                aria-label="Clear driver search"
              >
                <X size={14} />
              </button>
            )}

            {loading && (
              <LoaderCircle
                size={15}
                className="driver-spinning"
                aria-label="Updating results"
              />
            )}
          </form>

          <label className="driver-filter-control">
            <span>
              <Flag size={14} />
              NATIONALITY
            </span>

            <select
              value={nationalityId}
              onChange={(event) => changeNationality(event.target.value)}
              disabled={optionsLoading || !filterOptions}
              aria-label="Filter by nationality"
            >
              <option value="">All nationalities</option>

              {filterOptions?.nationalities.map((nationality) => (
                <option
                  value={nationality.id}
                  key={nationality.id}
                >
                  {nationality.name} ({nationality.driverCount})
                </option>
              ))}
            </select>
          </label>

          <label className="driver-filter-control driver-sort-control">
            <span>
              <SlidersHorizontal size={14} />
              SORT BY
            </span>

            <select
              value={sortBy}
              onChange={(event) => {
                changeSort(event.target.value as DriverSortBy);
              }}
              aria-label="Sort drivers"
            >
              {SORT_OPTIONS.map((option) => (
                <option value={option.value} key={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
        </div>

        {/* Active filters */}

        {(search || nationalityId) && (
          <div className="driver-active-filters">
            <span>ACTIVE FILTERS</span>

            {search && (
              <button
                type="button"
                onClick={() => {
                  requestSequence.current += 1;
                  setLoading(true);
                  setSearch("");
                  setSearchDraft("");
                  setPage(1);
                }}
              >
                Search: {search}
                <X size={12} />
              </button>
            )}

            {nationalityId && (
              <button
                type="button"
                onClick={() => changeNationality("")}
              >
                {filterOptions?.nationalities.find(
                  (item) => item.id === nationalityId
                )?.name ?? "Nationality"}
                <X size={12} />
              </button>
            )}

            <button
              type="button"
              className="driver-clear-filters"
              onClick={clearFilters}
            >
              Clear all
            </button>
          </div>
        )}

        {/* Driver results */}

        <div className="driver-directory-table">
          <div className="driver-list-header">
            <span>DRIVER</span>
            <span>CAREER STARTS</span>
            <span>WINS</span>
            <span>PODIUMS</span>
            <span>POLES</span>
            <span>POINTS</span>
            <span aria-hidden="true" />
          </div>

          {loading && (
            <div className="driver-list-state" role="status">
              <LoaderCircle size={22} className="driver-spinning" />
              <strong>Searching the F1 archive</strong>
              <span>
                Matching drivers and constructor affiliations...
              </span>
            </div>
          )}

          {error && !loading && (
            <div className="driver-list-state driver-list-error" role="alert">
              <ShieldCheck size={24} />
              <strong>Unable to load the driver archive</strong>
              <span>{error}</span>

              <button
                type="button"
                className="driver-retry-button"
                onClick={retry}
              >
                <ArrowRight size={14} />
                Retry query
              </button>
            </div>
          )}

          {!loading && !error && pageData?.items.length === 0 && (
            <div className="driver-list-state">
              <Search size={24} />
              <strong>No drivers found</strong>
              <span>
                Try a different driver, team or search term, or remove one
                of the filters.
              </span>

              <button
                type="button"
                className="driver-retry-button"
                onClick={clearFilters}
              >
                Clear search and filters
              </button>
            </div>
          )}

          {!loading && !error && pageData && pageData.items.length > 0 && (
            <div className="driver-list-body">
              {pageData.items.map((driver) => (
                <button
                  type="button"
                  className="driver-list-row"
                  key={driver.id}
                  onClick={() => openDriver(driver.id)}
                  aria-label={`Open career profile for ${driver.fullName}`}
                >
                  <span className="driver-list-identity">
                    <span className="driver-list-number">
                      {driver.permanentNumber ?? driver.abbreviation}
                    </span>

                    <span className="driver-list-name">
                      <strong>{driver.fullName}</strong>

                      <small>
                        {driver.abbreviation}
                        <span>·</span>
                        {driver.nationality}
                      </small>

                      {driver.latestTeamNames && (
                        <small>
                          <span>TEAM</span>
                          {formatTeamNames(driver.latestTeamNames)}
                          {driver.latestTeamSeason !== null &&
                            driver.latestTeamSeason !== undefined &&
                            ` · ${driver.latestTeamSeason}`}
                        </small>
                      )}
                    </span>
                  </span>

                  <span className="driver-list-metric">
                    {formatNumber(driver.raceStarts)}
                  </span>

                  <span className="driver-list-metric driver-list-wins">
                    {formatNumber(driver.raceWins)}
                  </span>

                  <span className="driver-list-metric">
                    {formatNumber(driver.podiums)}
                  </span>

                  <span className="driver-list-metric">
                    {formatNumber(driver.polePositions)}
                  </span>

                  <span className="driver-list-points">
                    {formatPoints(driver.points)}
                  </span>

                  <span className="driver-list-open">
                    <ChevronRight size={17} />
                  </span>
                </button>
              ))}
            </div>
          )}
        </div>

        {/* Pagination */}

        <footer className="driver-directory-footer">
          <div className="driver-page-summary">
            {pageData && pageData.totalCount > 0
              ? `Showing ${formatNumber(firstResult)}–${formatNumber(lastResult)} of ${formatNumber(pageData.totalCount)} drivers`
              : pageData
                ? "No matching drivers"
                : "Waiting for driver records"}
          </div>

          <div className="driver-pagination">
            <button
              type="button"
              onClick={() => changePage(page - 1)}
              disabled={loading || page <= 1}
              aria-label="Previous page"
            >
              <ChevronLeft size={16} />
            </button>

            <span>
              PAGE <strong>{pageData?.totalPages ? page : 0}</strong>
              {" "}OF{" "}
              <strong>{pageData?.totalPages ?? 0}</strong>
            </span>

            <button
              type="button"
              onClick={() => changePage(page + 1)}
              disabled={
                loading ||
                !pageData ||
                page >= pageData.totalPages
              }
              aria-label="Next page"
            >
              <ChevronRight size={16} />
            </button>
          </div>
        </footer>
      </section>

      <div className="driver-explorer-footnote">
        <CheckCircle2 size={14} />
        <span>
          Read-only access · Original F1DB snapshot remains unchanged ·
          Historical career and constructor records reflect the installed dataset
        </span>
      </div>

      {selectedDriverId && (
        <DriverProfileDialog
          key={selectedDriverId}
          driverId={selectedDriverId}
          onClose={closeDriver}
          onOpenConstructor={openConstructor}
        />
      )}
    </div>
  );
}
