
import { useEffect, useState } from "react";
import {
  Activity,
  Flag,
  Gauge,
  LoaderCircle,
  ShieldCheck,
  Sparkles,
  Trophy
} from "lucide-react";

import { getF1DbDriverCareerHighlights } from "../lib/f1-drivers";
import type {
  DriverCareerHighlights,
  DriverRaceHighlight
} from "../types/f1-driver-highlights";

import "../f1-driver-career-highlights.css";

interface Props {
  driverId: string;
}

function formatNumber(value: number): string {
  return new Intl.NumberFormat().format(value);
}

function formatPoints(value: number | null): string {
  if (value === null) return "—";

  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 2
  }).format(value);
}

function formatDate(value: string): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);

  if (!match) return value || "Date unavailable";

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

interface HighlightDefinition {
  key: keyof Pick<
    DriverCareerHighlights,
    | "greatestRecoveries"
    | "highestPointsHauls"
    | "bestRaceFinishes"
    | "bestQualifyingResults"
  >;
  title: string;
  eyebrow: string;
  description: string;
  icon: typeof Trophy;
  value: (event: DriverRaceHighlight) => string;
  detail: (event: DriverRaceHighlight) => string;
}

const definitions: HighlightDefinition[] = [
  {
    key: "greatestRecoveries",
    title: "Greatest recovery",
    eyebrow: "RACECRAFT",
    description: "Largest recorded improvement from starting grid to finish.",
    icon: Activity,
    value: (event) =>
      event.positionsGained === null
        ? "—"
        : `+${event.positionsGained}`,
    detail: (event) =>
      `Grid P${event.gridPosition} → Finish P${event.finishPosition}`
  },
  {
    key: "highestPointsHauls",
    title: "Highest points haul",
    eyebrow: "POINTS",
    description: "Most points scored in a single Grand Prix.",
    icon: Trophy,
    value: (event) => formatPoints(event.racePoints),
    detail: () => "Grand Prix points"
  },
  {
    key: "bestRaceFinishes",
    title: "Best race finish",
    eyebrow: "RACE RESULT",
    description: "Best recorded numeric Grand Prix finishing position.",
    icon: Flag,
    value: (event) =>
      event.finishPosition === null
        ? "—"
        : `P${event.finishPosition}`,
    detail: (event) =>
      event.gridPosition === null
        ? "Starting grid unavailable"
        : `Started P${event.gridPosition}`
  },
  {
    key: "bestQualifyingResults",
    title: "Best qualifying",
    eyebrow: "ONE-LAP PACE",
    description: "Best recorded numeric qualifying position.",
    icon: Gauge,
    value: (event) =>
      event.qualifyingPosition === null
        ? "—"
        : `P${event.qualifyingPosition}`,
    detail: () => "Qualifying classification"
  }
];

function HighlightEvent({
  event,
  value,
  detail
}: {
  event: DriverRaceHighlight;
  value: string;
  detail: string;
}) {
  return (
    <div className="di-highlight-event">
      <div className="di-highlight-event-main">
        <div>
          <strong>{event.eventName}</strong>
          <span>
            {event.year} · Round {event.round} · {formatDate(event.date)}
          </span>
        </div>

        <div className="di-highlight-value">
          <strong>{value}</strong>
          <span>{detail}</span>
        </div>
      </div>

      <div className="di-highlight-event-meta">
        <span>
          {event.constructorName ?? "Constructor unavailable"}
        </span>
        {event.racePoints !== null && (
          <span>{formatPoints(event.racePoints)} GP points</span>
        )}
      </div>
    </div>
  );
}

function HighlightCard({
  definition,
  events
}: {
  definition: HighlightDefinition;
  events: DriverRaceHighlight[];
}) {
  const Icon = definition.icon;

  return (
    <article className="di-highlight-card">
      <div className="di-highlight-card-heading">
        <div className="di-highlight-icon">
          <Icon size={19} />
        </div>
        <span>{definition.eyebrow}</span>
        <span className="di-highlight-count">
          {events.length} {events.length === 1 ? "RECORD" : "RECORDS"}
        </span>
      </div>

      <h4>{definition.title}</h4>
      <p className="di-highlight-description">
        {definition.description}
      </p>

      {events.length === 0 ? (
        <div className="di-highlight-empty">
          <span>No qualifying record available in this snapshot.</span>
        </div>
      ) : (
        <div className="di-highlight-events">
          {events.map((event) => (
            <HighlightEvent
              key={event.raceId}
              event={event}
              value={definition.value(event)}
              detail={definition.detail(event)}
            />
          ))}
        </div>
      )}
    </article>
  );
}

export default function F1DriverCareerHighlights({
  driverId
}: Props) {
  const [data, setData] = useState<DriverCareerHighlights | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reload, setReload] = useState(0);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setData(null);

    void getF1DbDriverCareerHighlights(driverId)
      .then((result) => {
        if (active) setData(result);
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

  return (
    <section className="di-career-highlights">
      <div className="di-career-highlights-heading">
        <div>
          <span className="driver-section-eyebrow">
            DRIVER INTELLIGENCE
          </span>
          <h3>
            <Sparkles size={19} />
            Career highlights
          </h3>
          <p>
            Standout performances across recorded Grand Prix history.
          </p>
        </div>

        {data && (
          <span className="di-highlight-source">
            F1DB {data.sourceVersion}
          </span>
        )}
      </div>

      {loading && (
        <div className="di-highlight-state" role="status">
          <LoaderCircle size={21} className="driver-spinning" />
          <strong>Discovering standout performances</strong>
          <span>Analysing recorded Grand Prix results...</span>
        </div>
      )}

      {!loading && error && (
        <div className="di-highlight-state di-highlight-error" role="alert">
          <ShieldCheck size={21} />
          <strong>Career highlights unavailable</strong>
          <span>{error}</span>
          <button
            type="button"
            onClick={() => setReload((value) => value + 1)}
          >
            Retry
          </button>
        </div>
      )}

      {!loading && !error && data && (
        <>
          <div className="di-highlight-coverage">
            <div>
              <span>GRAND PRIX EVENTS</span>
              <strong>{formatNumber(data.coverage.grandPrixEvents)}</strong>
            </div>
            <div>
              <span>QUALIFYING RECORDS</span>
              <strong>
                {formatNumber(data.coverage.eventsWithQualifyingPosition)}
              </strong>
            </div>
            <div>
              <span>NUMERIC FINISHES</span>
              <strong>
                {formatNumber(data.coverage.eventsWithNumericFinish)}
              </strong>
            </div>
            <div>
              <span>GRID RECORDS</span>
              <strong>
                {formatNumber(data.coverage.eventsWithGridPosition)}
              </strong>
            </div>
          </div>

          <div className="di-highlight-grid">
            {definitions.map((definition) => (
              <HighlightCard
                key={definition.key}
                definition={definition}
                events={data[definition.key]}
              />
            ))}
          </div>

          <div className="di-highlight-attribution">
            <ShieldCheck size={14} />
            <span>
              Source: F1DB {data.sourceVersion}. Grand Prix results only.
              Sprint results are excluded. Tied records are preserved.
              Missing and non-numeric positions are not treated as
              classified results.
            </span>
          </div>
        </>
      )}
    </section>
  );
}
