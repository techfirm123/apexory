
import { useEffect, useRef, useState } from "react";

import {
  ArrowLeft,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  Flag,
  LoaderCircle,
  MapPin,
  Search,
  ShieldCheck,
  SlidersHorizontal,
  X
} from "lucide-react";

import {
  getF1dbCircuitFilterOptions,
  listF1dbCircuits
} from "../lib/f1-circuits";

import type {
  CircuitFilterOptions,
  CircuitListRequest,
  CircuitPage,
  CircuitSummary
} from "../types/f1-circuits";

import F1CircuitProfile from "./F1CircuitProfile";

import "../f1-circuit-explorer.css";

const PAGE_SIZE = 25;
const SEARCH_DEBOUNCE_MS = 200;

type CircuitSortBy =
  | "name"
  | "races"
  | "length"
  | "turns"
  | "first_race"
  | "last_race";

const SORT_OPTIONS: {
  value: CircuitSortBy;
  label: string;
}[] = [
  { value: "races", label: "Most races held" },
  { value: "last_race", label: "Most recently raced" },
  { value: "first_race", label: "Earliest race history" },
  { value: "length", label: "Longest circuit" },
  { value: "turns", label: "Most turns" },
  { value: "name", label: "Name A–Z" }
];

function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 0
  }).format(value);
}

function formatLength(value: number): string {
  return `${value.toFixed(3)} km`;
}

function formatYearRange(
  firstYear: number | null,
  lastYear: number | null
): string {
  if (firstYear === null || lastYear === null) {
    return "No recorded races";
  }

  if (firstYear === lastYear) {
    return String(firstYear);
  }

  return `${firstYear} – ${lastYear}`;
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

function getSortDirection(
  sortBy: CircuitSortBy
): "asc" | "desc" {
  return sortBy === "name" || sortBy === "first_race"
    ? "asc"
    : "desc";
}

function CircuitTypeLabel({
  value
}: {
  value: string;
}) {
  return (
    <span className={`circuit-type-label circuit-type-${value.toLowerCase()}`}>
      <span />
      {formatCircuitType(value)}
    </span>
  );
}

function CircuitListRow({
  circuit,
  onSelect
}: {
  circuit: CircuitSummary;
  onSelect: (circuitId: string) => void;
}) {
  return (
    <button
      type="button"
      className="circuit-list-row circuit-list-row-selectable"
      onClick={() => onSelect(circuit.id)}
      aria-label={`Open ${circuit.fullName} profile`}
    >
      <span className="circuit-list-identity">
        <span className="circuit-list-mark">
          <Flag size={17} strokeWidth={1.6} />
        </span>

        <span className="circuit-list-name">
          <strong>{circuit.fullName}</strong>

          <small>
            <MapPin size={11} />
            {circuit.placeName}, {circuit.country}
          </small>

          {circuit.previousNames && (
            <small className="circuit-previous-names">
              Previously: {circuit.previousNames}
            </small>
          )}
        </span>
      </span>

      <span className="circuit-list-type">
        <CircuitTypeLabel value={circuit.circuitType} />
        <small>
          {circuit.direction === "UNKNOWN"
            ? "Direction not recorded"
            : `${circuit.direction.toLowerCase()} direction`}
        </small>
      </span>

      <span className="circuit-list-history">
        <strong>
          {formatYearRange(
            circuit.firstRaceYear,
            circuit.lastRaceYear
          )}
        </strong>
        <small>RACE HISTORY</small>
      </span>

      <span className="circuit-list-metric circuit-list-races">
        {formatNumber(circuit.totalRacesHeld)}
      </span>

      <span className="circuit-list-metric">
        {formatLength(circuit.length)}
      </span>

      <span className="circuit-list-metric">
        {formatNumber(circuit.turns)}
      </span>

      <span className="circuit-list-metric">
        {formatNumber(circuit.layoutCount)}
      </span>
    </button>
  );
}

export default function F1CircuitExplorer({
  onReturn
}: {
  onReturn: () => void;
}) {
  const [filterOptions, setFilterOptions] =
    useState<CircuitFilterOptions | null>(null);

  const [optionsLoading, setOptionsLoading] = useState(true);
  const [optionsError, setOptionsError] = useState<string | null>(null);

  const [pageData, setPageData] = useState<CircuitPage | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [searchDraft, setSearchDraft] = useState("");
  const [search, setSearch] = useState("");
  const [countryId, setCountryId] = useState("");
  const [circuitType, setCircuitType] = useState("");
  const [sortBy, setSortBy] = useState<CircuitSortBy>("races");
  const [page, setPage] = useState(1);
  const [reloadVersion, setReloadVersion] = useState(0);

  // Profile selection is kept in this component so the directory state
  // remains intact when the user returns from a circuit profile.
  const [selectedCircuitId, setSelectedCircuitId] =
    useState<string | null>(null);

  const requestSequence = useRef(0);

  // Load archive totals and available filters once.
  useEffect(() => {
    let active = true;

    void getF1dbCircuitFilterOptions()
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

  // Debounce search input before querying the local snapshot.
  useEffect(() => {
    const timeoutId = window.setTimeout(() => {
      const nextSearch = searchDraft.trim();

      if (nextSearch !== search) {
        setPage(1);
        setSearch(nextSearch);
      }
    }, SEARCH_DEBOUNCE_MS);

    return () => {
      window.clearTimeout(timeoutId);
    };
  }, [searchDraft, search]);

  // Query the circuit directory.
  // Sequence checks prevent an older response replacing newer results.
  useEffect(() => {
    let active = true;
    const sequence = ++requestSequence.current;

    const request: CircuitListRequest = {
      search,
      countryId: countryId || undefined,
      circuitType: circuitType || undefined,
      sortBy,
      sortDirection: getSortDirection(sortBy),
      page,
      pageSize: PAGE_SIZE
    };

    void listF1dbCircuits(request)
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
  }, [
    search,
    countryId,
    circuitType,
    sortBy,
    page,
    reloadVersion
  ]);

  const changeSearch = (value: string) => {
    setSearchDraft(value);

    if (value.trim() !== search || page !== 1) {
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
    setCircuitType("");
    setSortBy("races");
    setPage(1);
    setLoading(true);
    setError(null);
    setReloadVersion((current) => current + 1);
  };

  const changeCountry = (value: string) => {
    requestSequence.current += 1;
    setLoading(true);
    setError(null);
    setCountryId(value);
    setPage(1);
  };

  const changeCircuitType = (value: string) => {
    requestSequence.current += 1;
    setLoading(true);
    setError(null);
    setCircuitType(value);
    setPage(1);
  };

  const changeSort = (value: CircuitSortBy) => {
    requestSequence.current += 1;
    setLoading(true);
    setError(null);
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

  const firstResult = pageData && pageData.totalCount > 0
    ? (pageData.page - 1) * pageData.pageSize + 1
    : 0;

  const lastResult = pageData
    ? Math.min(
        pageData.page * pageData.pageSize,
        pageData.totalCount
      )
    : 0;

  const hasActiveFilters = Boolean(
    search || countryId || circuitType
  );

  const selectedCountry = filterOptions?.countries.find(
    (country) => country.id === countryId
  );

  const selectedType = filterOptions?.circuitTypes.find(
    (type) => type.id === circuitType
  );

  if (selectedCircuitId) {
    return (
      <F1CircuitProfile
        circuitId={selectedCircuitId}
        onBack={() => setSelectedCircuitId(null)}
      />
    );
  }

  return (
    <div className="page-content circuit-explorer-page">
      <div className="circuit-explorer-heading">
        <div className="circuit-explorer-heading-copy">
          <button
            type="button"
            className="circuit-back-link"
            onClick={onReturn}
          >
            <ArrowLeft size={14} />
            EXPLORE
          </button>

          <div className="page-eyebrow">
            <span className="eyebrow-line" />
            THE ARCHIVE · CIRCUIT HISTORY
          </div>

          <h1>
            The places that
            <br />
            <span>made racing history.</span>
          </h1>

          <p>
            Discover the circuits behind Formula 1. Explore their
            locations, changing layouts and the races that made them
            part of the sport's history.
          </p>
        </div>

        <div className="circuit-source-badge">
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

      <section className="circuit-overview-strip">
        <div className="circuit-overview-intro">
          <span className="circuit-overview-icon">
            <MapPin size={18} />
          </span>

          <div>
            <strong>Circuit archive</strong>
            <span>Formula 1 venues and locations</span>
          </div>
        </div>

        <div className="circuit-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.totalCircuits)
              : optionsLoading
                ? "—"
                : "Unavailable"}
          </strong>
          <span>CIRCUITS</span>
        </div>

        <div className="circuit-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.countries.length)
              : "—"}
          </strong>
          <span>COUNTRIES</span>
        </div>

        <div className="circuit-overview-stat">
          <strong>
            {filterOptions
              ? formatNumber(filterOptions.circuitTypes.length)
              : "—"}
          </strong>
          <span>CIRCUIT TYPES</span>
        </div>
      </section>

      {optionsError && (
        <div className="circuit-explorer-alert" role="alert">
          <ShieldCheck size={16} />
          <span>
            Circuit filter options could not be loaded: {optionsError}
          </span>
        </div>
      )}

      <section className="circuit-directory-panel">
        <div className="circuit-directory-heading">
          <div>
            <span className="circuit-section-eyebrow">
              EXPLORE THE VENUES
            </span>
            <h2>Circuit directory</h2>
            <p>
              Search circuits by name, former name, location or country.
              Filter the archive and compare their historical records.
            </p>
          </div>

          <span className="circuit-directory-count">
            {pageData
              ? `${formatNumber(pageData.totalCount)} MATCHING CIRCUITS`
              : "LOCAL HISTORICAL DATA"}
          </span>
        </div>

        <div className="circuit-filter-toolbar">
          <label className="circuit-search-form">
            <Search size={17} />

            <input
              type="search"
              value={searchDraft}
              onChange={(event) => changeSearch(event.target.value)}
              placeholder="Search circuit, former name, place or country..."
              aria-label="Search circuits"
            />

            {searchDraft && (
              <button
                type="button"
                onClick={clearSearch}
                aria-label="Clear circuit search"
              >
                <X size={14} />
              </button>
            )}

            {loading && (
              <LoaderCircle
                size={15}
                className="circuit-spinning"
                aria-label="Updating results"
              />
            )}
          </label>

          <label className="circuit-filter-control">
            <span>
              <MapPin size={14} />
              COUNTRY
            </span>

            <select
              value={countryId}
              onChange={(event) => changeCountry(event.target.value)}
              disabled={optionsLoading || !filterOptions}
              aria-label="Filter circuits by country"
            >
              <option value="">All countries</option>

              {filterOptions?.countries.map((country) => (
                <option value={country.id} key={country.id}>
                  {country.name} ({country.circuitCount})
                </option>
              ))}
            </select>
          </label>

          <label className="circuit-filter-control">
            <span>
              <Flag size={14} />
              CIRCUIT TYPE
            </span>

            <select
              value={circuitType}
              onChange={(event) => changeCircuitType(event.target.value)}
              disabled={optionsLoading || !filterOptions}
              aria-label="Filter by circuit type"
            >
              <option value="">All circuit types</option>

              {filterOptions?.circuitTypes.map((type) => (
                <option value={type.id} key={type.id}>
                  {formatCircuitType(type.id)} ({type.circuitCount})
                </option>
              ))}
            </select>
          </label>

          <label className="circuit-filter-control circuit-sort-control">
            <span>
              <SlidersHorizontal size={14} />
              SORT BY
            </span>

            <select
              value={sortBy}
              onChange={(event) => {
                changeSort(event.target.value as CircuitSortBy);
              }}
              aria-label="Sort circuits"
            >
              {SORT_OPTIONS.map((option) => (
                <option value={option.value} key={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
        </div>

        {hasActiveFilters && (
          <div className="circuit-active-filters">
            <span>ACTIVE FILTERS</span>

            {search && (
              <button
                type="button"
                onClick={() => {
                  requestSequence.current += 1;
                  setSearch("");
                  setSearchDraft("");
                  setPage(1);
                  setLoading(true);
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
                {selectedCountry?.name ?? "Country"}
                <X size={12} />
              </button>
            )}

            {circuitType && (
              <button
                type="button"
                onClick={() => changeCircuitType("")}
              >
                {formatCircuitType(selectedType?.id ?? circuitType)}
                <X size={12} />
              </button>
            )}

            <button
              type="button"
              className="circuit-clear-filters"
              onClick={clearFilters}
            >
              Clear all
            </button>
          </div>
        )}

        <div className="circuit-directory-table">
          <div className="circuit-list-header">
            <span>CIRCUIT</span>
            <span>TYPE</span>
            <span>RACE HISTORY</span>
            <span>RACES</span>
            <span>LENGTH</span>
            <span>TURNS</span>
            <span>LAYOUTS</span>
          </div>

          {loading && (
            <div className="circuit-list-state" role="status">
              <LoaderCircle size={23} className="circuit-spinning" />
              <strong>Exploring the circuit archive</strong>
              <span>
                Reading circuit records from the local F1DB snapshot...
              </span>
            </div>
          )}

          {error && !loading && (
            <div className="circuit-list-state circuit-list-error" role="alert">
              <ShieldCheck size={24} />
              <strong>Unable to load the circuit archive</strong>
              <span>{error}</span>

              <button
                type="button"
                className="circuit-retry-button"
                onClick={retry}
              >
                Retry query
              </button>
            </div>
          )}

          {!loading && !error && pageData?.items.length === 0 && (
            <div className="circuit-list-state">
              <Search size={24} />
              <strong>No circuits found</strong>
              <span>
                Try another circuit name or location, or remove one of
                the active filters.
              </span>

              <button
                type="button"
                className="circuit-retry-button"
                onClick={clearFilters}
              >
                Clear search and filters
              </button>
            </div>
          )}

          {!loading && !error && pageData && pageData.items.length > 0 && (
            <div className="circuit-list-body">
              {pageData.items.map((circuit) => (
                <CircuitListRow
                  circuit={circuit}
                  key={circuit.id}
                  onSelect={setSelectedCircuitId}
                />
              ))}
            </div>
          )}
        </div>

        <footer className="circuit-directory-footer">
          <div>
            {pageData && pageData.totalCount > 0
              ? `Showing ${formatNumber(firstResult)}–${formatNumber(lastResult)} of ${formatNumber(pageData.totalCount)} circuits`
              : pageData
                ? "No matching circuits"
                : "Waiting for circuit records"}
          </div>

          <div className="circuit-pagination">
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

      <div className="circuit-explorer-footnote">
        <CheckCircle2 size={14} />
        <span>
          Read-only access · Original F1DB snapshot remains unchanged ·
          Circuit statistics and historical records reflect the installed dataset
        </span>
      </div>
    </div>
  );
}
