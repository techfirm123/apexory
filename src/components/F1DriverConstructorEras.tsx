
import { useEffect, useMemo, useState } from "react";
import {
  CalendarDays,
  Flag,
  LoaderCircle,
  ShieldCheck,
  Users
} from "lucide-react";

import { getF1DbDriver } from "../lib/f1-drivers";

import type {
  DriverProfile,
  DriverTeamSeason
} from "../types/f1-drivers";

interface Props {
  driverId: string;
}

interface ConstructorEra {
  constructorId: string;
  constructorName: string;
  constructorFullName: string;
  role: string;
  startYear: number;
  endYear: number;
  seasons: DriverTeamSeason[];
}

function buildConstructorEras(
  history: DriverTeamSeason[]
): ConstructorEra[] {
  const grouped = new Map<string, DriverTeamSeason[]>();

  for (const affiliation of history) {
    const key = `${affiliation.constructorId}::${affiliation.role}`;
    const entries = grouped.get(key) ?? [];

    entries.push(affiliation);
    grouped.set(key, entries);
  }

  const eras: ConstructorEra[] = [];

  for (const entries of grouped.values()) {
    const ordered = [...entries].sort(
      (left, right) => left.year - right.year
    );

    let current: DriverTeamSeason[] = [];

    const flush = () => {
      if (current.length === 0) {
        return;
      }

      const first = current[0];
      const last = current[current.length - 1];

      eras.push({
        constructorId: first.constructorId,
        constructorName: first.constructorName,
        constructorFullName: first.constructorFullName,
        role: first.role,
        startYear: first.year,
        endYear: last.year,
        seasons: current
      });

      current = [];
    };

    for (const season of ordered) {
      const previous = current[current.length - 1];

      if (previous && season.year - previous.year > 1) {
        flush();
      }

      current.push(season);
    }

    flush();
  }

  return eras.sort(
    (left, right) =>
      right.endYear - left.endYear ||
      right.startYear - left.startYear ||
      left.constructorFullName.localeCompare(
        right.constructorFullName
      )
  );
}

function eraDuration(era: ConstructorEra): string {
  const count = era.seasons.length;

  return `${count} ${count === 1 ? "season" : "seasons"}`;
}

function eraYearLabel(era: ConstructorEra): string {
  if (era.startYear === era.endYear) {
    return String(era.startYear);
  }

  return `${era.startYear}–${era.endYear}`;
}

function roleLabel(role: string): string {
  switch (role) {
    case "Race driver":
      return "RACE DRIVER";
    case "Test driver":
      return "TEST DRIVER";
    case "Race & test":
      return "RACE & TEST";
    default:
      return role.toUpperCase();
  }
}

function ConstructorEraCard({
  era,
  index
}: {
  era: ConstructorEra;
  index: number;
}) {
  const latest = index === 0;

  return (
    <article
      className={[
        "di-constructor-era-card",
        latest ? "is-latest" : ""
      ]
        .filter(Boolean)
        .join(" ")}
    >
      <div className="di-constructor-era-card-heading">
        <div className="di-constructor-era-identity">
          <span className="di-constructor-era-symbol">
            <Flag size={17} />
          </span>

          <div>
            <h4>{era.constructorFullName}</h4>
            <span>{era.constructorName}</span>
          </div>
        </div>

        {latest && (
          <span className="di-constructor-current-tag">
            MOST RECENT
          </span>
        )}
      </div>

      <div className="di-constructor-era-summary">
        <div>
          <span className="di-constructor-detail-label">
            YEARS
          </span>
          <strong>{eraYearLabel(era)}</strong>
        </div>

        <div>
          <span className="di-constructor-detail-label">
            TENURE
          </span>
          <strong>{eraDuration(era)}</strong>
        </div>

        <div>
          <span className="di-constructor-detail-label">
            ROLE
          </span>
          <strong>{roleLabel(era.role)}</strong>
        </div>
      </div>

      <div className="di-constructor-era-seasons">
        <span className="di-constructor-detail-label">
          RECORDED SEASONS
        </span>

        <div className="di-constructor-season-list">
          {era.seasons.map((season) => (
            <div
              className="di-constructor-season"
              key={`${season.constructorId}-${season.year}-${season.role}`}
            >
              <strong>{season.year}</strong>

              {season.rounds && (
                <span>{season.rounds}</span>
              )}
            </div>
          ))}
        </div>
      </div>
    </article>
  );
}

export default function F1DriverConstructorEras({
  driverId
}: Props) {
  const [profile, setProfile] = useState<DriverProfile | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reload, setReload] = useState(0);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setProfile(null);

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
  }, [driverId, reload]);

  const eras = useMemo(
    () => buildConstructorEras(profile?.teamHistory ?? []),
    [profile]
  );

  const constructorCount = useMemo(
    () => new Set(eras.map((era) => era.constructorId)).size,
    [eras]
  );

  const raceSeasons = useMemo(
    () =>
      new Set(
        (profile?.teamHistory ?? [])
          .filter((entry) =>
            entry.role === "Race driver" ||
            entry.role === "Race & test"
          )
          .map((entry) => entry.year)
      ).size,
    [profile]
  );

  return (
    <section className="di-constructor-eras-section">
      <div className="di-constructor-eras-heading">
        <div>
          <span className="driver-section-eyebrow">
            DRIVER INTELLIGENCE
          </span>
          <h3>Constructor eras</h3>
          <p>
            The teams and competitive affiliations that shaped this
            driver's Formula 1 journey.
          </p>
        </div>

        {!loading && !error && eras.length > 0 && (
          <span className="di-constructor-era-count">
            {eras.length} {eras.length === 1 ? "ERA" : "ERAS"}
          </span>
        )}
      </div>

      {loading && (
        <div className="di-constructor-era-state" role="status">
          <LoaderCircle
            size={21}
            className="driver-spinning"
          />
          <strong>Tracing constructor history</strong>
          <span>
            Reviewing recorded team affiliations...
          </span>
        </div>
      )}

      {!loading && error && (
        <div
          className="di-constructor-era-state di-constructor-era-error"
          role="alert"
        >
          <ShieldCheck size={21} />
          <strong>Constructor history unavailable</strong>
          <span>{error}</span>

          <button
            type="button"
            onClick={() => setReload((value) => value + 1)}
          >
            Retry
          </button>
        </div>
      )}

      {!loading &&
        !error &&
        profile &&
        eras.length === 0 && (
          <div className="di-constructor-era-state">
            <Users size={21} />
            <strong>No constructor affiliations recorded</strong>
            <span>
              The installed F1DB snapshot contains no constructor
              affiliation records for this driver.
            </span>
          </div>
        )}

      {!loading && !error && profile && eras.length > 0 && (
        <>
          <div className="di-constructor-era-overview">
            <div>
              <span className="di-constructor-overview-icon">
                <Flag size={15} />
              </span>
              <strong>{constructorCount}</strong>
              <span>
                {constructorCount === 1
                  ? "CONSTRUCTOR"
                  : "CONSTRUCTORS"}
              </span>
            </div>

            <div>
              <span className="di-constructor-overview-icon">
                <CalendarDays size={15} />
              </span>
              <strong>{raceSeasons}</strong>
              <span>RACE SEASONS</span>
            </div>

            <div>
              <span className="di-constructor-overview-icon">
                <Users size={15} />
              </span>
              <strong>{profile.teamHistory.length}</strong>
              <span>AFFILIATION RECORDS</span>
            </div>
          </div>

          <div className="di-constructor-era-timeline">
            {eras.map((era, index) => (
              <ConstructorEraCard
                key={`${era.constructorId}-${era.role}-${era.startYear}`}
                era={era}
                index={index}
              />
            ))}
          </div>

          <div className="di-constructor-era-attribution">
            <ShieldCheck size={14} />
            <span>
              Source: F1DB. Eras are grouped from recorded
              season-constructor affiliations. Consecutive seasons
              are grouped by constructor and role. Gaps and
              separate returns remain distinct. Test-driver
              affiliations are not counted as race seasons.
            </span>
          </div>
        </>
      )}
    </section>
  );
}
