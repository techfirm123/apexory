
import { useEffect, useRef, useState } from "react";

import {
  ArrowLeft,
  Award,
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
  Users,
  X
} from "lucide-react";

import {
  getF1DbConstructor,
  getF1DbConstructorFilterOptions,
  listF1DbConstructors
} from "../lib/f1-constructors";

import type {
  ConstructorFilterOptions,
  ConstructorListRequest,
  ConstructorPage,
  ConstructorProfile,
  ConstructorSortBy
} from "../types/f1-constructors";

import "../f1-constructor-explorer.css";

import { useExploreReturnLabel } from "./F1ExploreReturnContext";

const PAGE_SIZE = 25;
const SEARCH_DEBOUNCE_MS = 200;

const SORT_OPTIONS: {
  value: ConstructorSortBy;
  label: string;
}[] = [
  { value: "championships", label: "Most championships" },
  { value: "wins", label: "Most race wins" },
  { value: "podiums", label: "Most podiums" },
  { value: "poles", label: "Most pole positions" },
  { value: "points", label: "Most career points" },
  { value: "entries", label: "Most race entries" },
  { value: "fastest_laps", label: "Most fastest laps" },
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

function getSortDirection(sortBy: ConstructorSortBy): "asc" | "desc" {
  return sortBy === "name" ? "asc" : "desc";
}

function positionLabel(
  position: number | null,
  positionText: string | null
): string {
  return positionText || (position ? `P${position}` : "—");
}

// ============================================================
// CONSTRUCTOR PROFILE
// ============================================================

function ConstructorProfileDialog({
  constructorId,
  onClose,
  onOpenDriver
}: {
  constructorId: string;
  onClose: () => void;
  onOpenDriver: (driverId: string) => void;
}) {
  const [profile, setProfile] = useState<ConstructorProfile | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    void getF1DbConstructor(constructorId)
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
  }, [constructorId]);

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
          label: "Constructors' titles",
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

  const latestSeason = profile?.seasons[0] ?? null;

  return (
    <div
      className="constructor-dialog-backdrop"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <section
        className="constructor-profile-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="constructor-profile-title"
      >
        <header className="constructor-dialog-topbar">
          <div className="constructor-dialog-context">
            <span>F1 HISTORICAL UNIVERSE</span>
            <ChevronRight size={13} />
            <strong>CONSTRUCTOR PROFILE</strong>
          </div>

          <button
            type="button"
            className="constructor-dialog-close"
            onClick={onClose}
            aria-label="Close constructor profile"
          >
            <X size={18} />
          </button>
        </header>

        {loading && (
          <div className="constructor-dialog-state" role="status">
            <LoaderCircle size={24} className="constructor-spinning" />
            <strong>Loading constructor profile</strong>
            <span>Reading historical championship and team records...</span>
          </div>
        )}

        {error && !loading && (
          <div className="constructor-dialog-state" role="alert">
            <ShieldCheck size={24} />
            <strong>Constructor profile unavailable</strong>
            <span>{error}</span>
          </div>
        )}

        {profile && !loading && (
          <div className="constructor-profile-content">
            <section className="constructor-profile-hero">
              <div className="constructor-profile-monogram">
                {profile.name.slice(0, 3).toUpperCase()}
              </div>

              <div className="constructor-profile-identity">
                <span className="constructor-profile-eyebrow">
                  CONSTRUCTOR CAREER ARCHIVE
                </span>

                <h2 id="constructor-profile-title">
                  {profile.fullName}
                </h2>

                <div className="constructor-profile-meta">
                  <span>{profile.country}</span>

                  {latestSeason && (
                    <>
                      <span className="constructor-meta-divider" />
                      <span>
                        Latest recorded season: {latestSeason.year}
                      </span>
                    </>
                  )}
                </div>
              </div>

              {profile.championshipWins > 0 && (
                <div className="constructor-champion-mark">
                  <Trophy size={15} />
                  <span>
                    {profile.championshipWins === 1
                      ? "WORLD CHAMPION"
                      : `${profile.championshipWins}× WORLD CHAMPION`}
                  </span>
                </div>
              )}
            </section>

            <section className="constructor-profile-facts">
              <div>
                <MapPin size={15} />
                <span>
                  <small>COUNTRY</small>
                  <strong>{profile.country}</strong>
                </span>
              </div>

              <div>
                <Trophy size={15} />
                <span>
                  <small>BEST CHAMPIONSHIP POSITION</small>
                  <strong>
                    {profile.bestChampionshipPosition
                      ? `P${profile.bestChampionshipPosition}`
                      : "Not recorded"}
                  </strong>
                </span>
              </div>

              <div>
                <Flag size={15} />
                <span>
                  <small>BEST RACE RESULT</small>
                  <strong>
                    {profile.bestRaceResult
                      ? `P${profile.bestRaceResult}`
                      : "Not recorded"}
                  </strong>
                </span>
              </div>
            </section>

            <section className="constructor-profile-statistics">
              {statistics.map((statistic) => {
                const Icon = statistic.icon;

                return (
                  <div
                    className="constructor-profile-stat"
                    key={statistic.label}
                  >
                    <span className="constructor-profile-stat-icon">
                      <Icon size={16} />
                    </span>

                    <strong>{statistic.value}</strong>
                    <small>{statistic.label}</small>
                  </div>
                );
              })}
            </section>

            <section className="constructor-profile-secondary-stats">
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
                <span>1–2 finishes</span>
                <strong>{formatNumber(profile.oneAndTwoFinishes)}</strong>
              </div>

              <div>
                <span>Sprint wins</span>
                <strong>{formatNumber(profile.sprintRaceWins)}</strong>
              </div>

              <div>
                <span>Podium races</span>
                <strong>{formatNumber(profile.podiumRaces)}</strong>
              </div>
            </section>

            {/* Constructor season performance */}

            <section className="constructor-section">
              <div className="constructor-section-heading">
                <div>
                  <span className="constructor-section-eyebrow">
                    CHAMPIONSHIP HISTORY
                  </span>
                  <h3>Season performance</h3>
                </div>

                <span className="constructor-section-count">
                  {profile.seasons.length} SEASONS
                </span>
              </div>

              {profile.seasons.length === 0 ? (
                <div className="constructor-empty-state">
                  No season-level constructor records are available.
                </div>
              ) : (
                <div className="constructor-table-wrap">
                  <table className="constructor-data-table">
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
                                className="constructor-season-champion"
                                title="Constructors' World Champion"
                              >
                                <Trophy size={12} />
                              </span>
                            )}
                          </td>

                          <td>
                            {positionLabel(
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

            {/* Driver line-ups */}

            <section className="constructor-section">
              <div className="constructor-section-heading">
                <div>
                  <span className="constructor-section-eyebrow">
                    DRIVER LINE-UPS
                  </span>
                  <h3>Drivers across the seasons</h3>
                  <p>Select a driver to open their career profile.</p>
                </div>

                <span className="constructor-section-count">
                  {profile.drivers.length} AFFILIATIONS
                </span>
              </div>

              {profile.drivers.length === 0 ? (
                <div className="constructor-empty-state">
                  No driver affiliations are recorded for this constructor.
                </div>
              ) : (
                <div className="constructor-table-wrap">
                  <table className="constructor-data-table">
                    <thead>
                      <tr>
                        <th>Season</th>
                        <th>Driver</th>
                        <th>Role</th>
                        <th>Rounds</th>
                      </tr>
                    </thead>

                    <tbody>
                      {profile.drivers.map((driver, index) => (
                        <tr
                          key={`${driver.year}-${driver.driverId}-${index}`}
                        >
                          <td>
                            <strong>{driver.year}</strong>
                          </td>

                          <td>
                            <button
                              type="button"
                              className="constructor-driver-link"
                              onClick={() => onOpenDriver(driver.driverId)}
                            >
                              <span className="constructor-driver-abbreviation">
                                {driver.abbreviation}
                              </span>
                              <span>{driver.driverFullName}</span>
                              <ChevronRight size={13} />
                            </button>
                          </td>

                          <td>{driver.role}</td>
                          <td>{driver.rounds ?? "—"}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>

            {/* Related constructors */}

            <section className="constructor-section">
              <div className="constructor-section-heading">
                <div>
                  <span className="constructor-section-eyebrow">
                    HISTORICAL IDENTITIES
                  </span>
                  <h3>Related constructors</h3>
                </div>

                <span className="constructor-section-count">
                  {profile.relatedConstructors.length} LINKS
                </span>
              </div>

              {profile.relatedConstructors.length === 0 ? (
                <div className="constructor-empty-state">
                  F1DB does not record linked constructor identities for this entry.
                </div>
              ) : (
                <div className="constructor-related-list">
                  {profile.relatedConstructors.map((related, index) => (
                    <div
                      className="constructor-related-row"
                      key={`${related.constructorId}-${related.yearFrom}-${index}`}
                    >
                      <span className="constructor-related-icon">
                        <Users size={15} />
                      </span>

                      <span className="constructor-related-copy">
                        <strong>{related.constructorName}</strong>
                        <small>{related.relationshipDirection}</small>
                      </span>

                      <span className="constructor-related-years">
                        {related.yearFrom}
                        {" – "}
                        {related.yearTo ?? "—"}
                      </span>
                    </div>
                  ))}
                </div>
              )}
            </section>

            <div className="constructor-profile-attribution">
              <ShieldCheck size={14} />
              <span>
                Historical constructor statistics, season results and
                affiliations from F1DB. Related identities reflect the
                chronology relationships recorded in the source.
              </span>
            </div>
          </div>
        )}
      </section>
    </div>
  );
}

// ============================================================
// CONSTRUCTOR DIRECTORY
// ============================================================

export default function F1ConstructorExplorer({
  onReturn,
  onOpenDriver,
  initialConstructorId = null
}: {
  onReturn: () => void;
  onOpenDriver: (driverId: string) => void;
  initialConstructorId?: string | null;
}) {
  const [filterOptions, setFilterOptions] =
    useState<ConstructorFilterOptions | null>(null);

  const [optionsLoading, setOptionsLoading] = useState(true);
  const [optionsError, setOptionsError] = useState<string | null>(null);

  const [pageData, setPageData] = useState<ConstructorPage | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [searchDraft, setSearchDraft] = useState("");
  const [search, setSearch] = useState("");
  const [countryId, setCountryId] = useState("");
  const [sortBy, setSortBy] =
    useState<ConstructorSortBy>("championships");
  const [page, setPage] = useState(1);
  const [reloadVersion, setReloadVersion] = useState(0);

  const [selectedConstructorId, setSelectedConstructorId] =
    useState<string | null>(initialConstructorId);

  const requestSequence = useRef(0);

  // Load country filters and archive totals once.
  useEffect(() => {
    let active = true;

    void getF1DbConstructorFilterOptions()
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

  // Dynamic search debounce.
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

  // Query the constructor directory.
  // Sequence checking prevents older responses replacing newer search results.
  useEffect(() => {
    let active = true;
    const sequence = ++requestSequence.current;

    const request: ConstructorListRequest = {
      search,
      countryId: countryId || undefined,
      sortBy,
      sortDirection: getSortDirection(sortBy),
      page,
      pageSize: PAGE_SIZE
    };

    void listF1DbConstructors(request)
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
  }, [search, countryId, sortBy, page, reloadVersion]);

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
    setCountryId("");
    setSortBy("championships");
    setPage(1);
    setLoading(true);
    setError(null);
    setReloadVersion((current) => current + 1);
  };

  const changeCountry = (value: string) => {
    requestSequence.current += 1;
    setLoading(true);
    setCountryId(value);
    setPage(1);
  };

  const changeSort = (value: ConstructorSortBy) => {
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

  const closeConstructor = () => {
    setSelectedConstructorId(null);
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

    const returnLabel = useExploreReturnLabel();

  return (
    <div className="page-content constructor-explorer-page">
      <div className="constructor-explorer-heading">
        <div className="constructor-explorer-heading-copy">
          <button
            type="button"
            className="constructor-back-link"
            onClick={onReturn}
          >
            <ArrowLeft size={14} />
            {returnLabel}
          </button>

          <div className="page-eyebrow">
            <span className="eyebrow-line" />
            THE ARCHIVE · CONSTRUCTOR HISTORY
          </div>

          <h1>
            The teams that
            <br />
            <span>built Formula 1.</span>
          </h1>

          <p>
            Explore constructors, championship campaigns and the drivers
            behind their history.
          </p>
        </div>

        <div className="constructor-source-badge">
          <span />
          <div>
            <strong>F1DB DATASET</strong>
            <small>
              {pageData?.sourceVersion ??
                filterOptions?.sourceVersion ??
                "LOCAL SNAPSHOT"}
            </small>
          </div>
        </div>
      </div>

      <section className="constructor-overview-strip">
        <div className="constructor-overview-intro">
          <span className="constructor-overview-icon">
            <Trophy size={17} />
          </span>

          <div>
            <strong>Constructor archive</strong>
            <span>Historical team performance</span>
          </div>
        </div>

        <div className="constructor-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.totalConstructors)
              : optionsLoading
                ? "—"
                : "Unavailable"}
          </strong>
          <span>CONSTRUCTORS</span>
        </div>

        <div className="constructor-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.championshipWinners)
              : "—"}
          </strong>
          <span>CHAMPIONS</span>
        </div>

        <div className="constructor-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.countries.length)
              : "—"}
          </strong>
          <span>COUNTRIES</span>
        </div>
      </section>

      {optionsError && (
        <div className="constructor-alert" role="alert">
          <ShieldCheck size={16} />
          <span>{optionsError}</span>
        </div>
      )}

      <section className="constructor-directory-panel">
        <div className="constructor-directory-heading">
          <div>
            <span className="constructor-section-eyebrow">
              EXPLORE THE PADDOCK
            </span>
            <h2>Constructor directory</h2>
            <p>
              Search teams, compare their records and open a constructor
              to explore its history.
            </p>
          </div>

          <span className="constructor-directory-count">
            {pageData
              ? `${formatNumber(pageData.totalCount)} MATCHING CONSTRUCTORS`
              : "LOCAL HISTORICAL DATA"}
          </span>
        </div>

        <div className="constructor-filter-toolbar">
          <label className="constructor-search-form">
            <Search size={17} />

            <input
              type="search"
              value={searchDraft}
              onChange={(event) => changeSearch(event.target.value)}
              placeholder="Search constructor, team or country..."
              aria-label="Search constructors"
            />

            {searchDraft && (
              <button
                type="button"
                onClick={clearSearch}
                aria-label="Clear constructor search"
              >
                <X size={14} />
              </button>
            )}

            {loading && (
              <LoaderCircle
                size={15}
                className="constructor-spinning"
                aria-label="Updating results"
              />
            )}
          </label>

          <label className="constructor-filter-control">
            <span>
              <Flag size={14} />
              COUNTRY
            </span>

            <select
              value={countryId}
              onChange={(event) => changeCountry(event.target.value)}
              disabled={optionsLoading || !filterOptions}
              aria-label="Filter by country"
            >
              <option value="">All countries</option>

              {filterOptions?.countries.map((country) => (
                <option value={country.id} key={country.id}>
                  {country.name} ({country.constructorCount})
                </option>
              ))}
            </select>
          </label>

          <label className="constructor-filter-control">
            <span>
              <SlidersHorizontal size={14} />
              SORT BY
            </span>

            <select
              value={sortBy}
              onChange={(event) => {
                changeSort(event.target.value as ConstructorSortBy);
              }}
              aria-label="Sort constructors"
            >
              {SORT_OPTIONS.map((option) => (
                <option value={option.value} key={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
        </div>

        {(search || countryId) && (
          <div className="constructor-active-filters">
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

            {countryId && (
              <button
                type="button"
                onClick={() => changeCountry("")}
              >
                {filterOptions?.countries.find(
                  (item) => item.id === countryId
                )?.name ?? "Country"}
                <X size={12} />
              </button>
            )}

            <button
              type="button"
              className="constructor-clear-filters"
              onClick={clearFilters}
            >
              Clear all
            </button>
          </div>
        )}

        <div className="constructor-directory-table">
          <div className="constructor-list-header">
            <span>CONSTRUCTOR</span>
            <span>CHAMPIONSHIPS</span>
            <span>WINS</span>
            <span>PODIUMS</span>
            <span>POLES</span>
            <span>POINTS</span>
            <span aria-hidden="true" />
          </div>

          {loading && (
            <div className="constructor-list-state" role="status">
              <LoaderCircle size={22} className="constructor-spinning" />
              <strong>Searching the constructor archive</strong>
              <span>Reading the local historical dataset...</span>
            </div>
          )}

          {error && !loading && (
            <div className="constructor-list-state" role="alert">
              <ShieldCheck size={24} />
              <strong>Unable to load the constructor archive</strong>
              <span>{error}</span>

              <button
                type="button"
                className="constructor-retry-button"
                onClick={retry}
              >
                Retry query
              </button>
            </div>
          )}

          {!loading && !error && pageData?.items.length === 0 && (
            <div className="constructor-list-state">
              <Search size={24} />
              <strong>No constructors found</strong>
              <span>
                Try another constructor name or remove one of the filters.
              </span>

              <button
                type="button"
                className="constructor-retry-button"
                onClick={clearFilters}
              >
                Clear search and filters
              </button>
            </div>
          )}

          {!loading && !error && pageData && pageData.items.length > 0 && (
            <div className="constructor-list-body">
              {pageData.items.map((constructor) => (
                <button
                  type="button"
                  className="constructor-list-row"
                  key={constructor.id}
                  onClick={() => setSelectedConstructorId(constructor.id)}
                  aria-label={`Open ${constructor.fullName} constructor profile`}
                >
                  <span className="constructor-list-identity">
                    <span className="constructor-list-mark">
                      {constructor.name.slice(0, 3).toUpperCase()}
                    </span>

                    <span className="constructor-list-name">
                      <strong>{constructor.fullName}</strong>

                      <small>
                        {constructor.country}
                        {constructor.latestSeason !== null &&
                          constructor.latestSeason !== undefined && (
                            <>
                              <span>·</span>
                              Latest recorded: {constructor.latestSeason}
                            </>
                          )}
                      </small>
                    </span>
                  </span>

                  <span className="constructor-list-metric constructor-list-titles">
                    {formatNumber(constructor.championshipWins)}
                  </span>

                  <span className="constructor-list-metric">
                    {formatNumber(constructor.raceWins)}
                  </span>

                  <span className="constructor-list-metric">
                    {formatNumber(constructor.podiums)}
                  </span>

                  <span className="constructor-list-metric">
                    {formatNumber(constructor.polePositions)}
                  </span>

                  <span className="constructor-list-points">
                    {formatPoints(constructor.points)}
                  </span>

                  <span className="constructor-list-open">
                    <ChevronRight size={17} />
                  </span>
                </button>
              ))}
            </div>
          )}
        </div>

        <footer className="constructor-directory-footer">
          <div>
            {pageData && pageData.totalCount > 0
              ? `Showing ${formatNumber(firstResult)}–${formatNumber(lastResult)} of ${formatNumber(pageData.totalCount)} constructors`
              : pageData
                ? "No matching constructors"
                : "Waiting for constructor records"}
          </div>

          <div className="constructor-pagination">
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

      <div className="constructor-explorer-footnote">
        <CheckCircle2 size={14} />
        <span>
          Read-only access · Original F1DB snapshot remains unchanged ·
          Historical constructor records reflect the installed dataset
        </span>
      </div>

      {selectedConstructorId && (
        <ConstructorProfileDialog
          key={selectedConstructorId}
          constructorId={selectedConstructorId}
          onClose={closeConstructor}
          onOpenDriver={onOpenDriver}
        />
      )}
    </div>
  );
}
