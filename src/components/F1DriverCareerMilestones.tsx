
import { useEffect, useState } from "react";
import {
  Award,
  CalendarDays,
  CheckCircle2,
  Flag,
  LoaderCircle,
  Medal,
  ShieldCheck,
  Sparkles,
  Trophy
} from "lucide-react";

import { getF1DbDriverCareerInsights } from "../lib/f1-drivers";

import type {
  DriverCareerInsights,
  DriverCareerMilestone
} from "../types/f1-driver-career-insights";

interface Props {
  driverId: string;
}

const MILESTONE_ICONS: Record<
  string,
  typeof Flag
> = {
  first_grand_prix_entry: Flag,
  first_points: Sparkles,
  first_podium: Medal,
  first_win: Award,
  first_pole: Flag,
  first_championship: Trophy
};

function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 2
  }).format(value);
}

function formatDate(value: string | null): string | null {
  if (!value) {
    return null;
  }

  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);

  if (!match) {
    return value;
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

function MilestoneDetails({
  milestone
}: {
  milestone: DriverCareerMilestone;
}) {
  const date = formatDate(milestone.date);

  return (
    <div className="di-career-milestone-details">
      <div className="di-career-milestone-event">
        <span className="di-career-detail-label">
          {milestone.kind === "first_championship"
            ? "CHAMPIONSHIP SEASON"
            : "GRAND PRIX"}
        </span>

        <strong>
          {milestone.eventName ?? `${milestone.year} season`}
        </strong>

        <span>
          {[
            date,
            milestone.round !== null
              ? `Round ${milestone.round}`
              : null
          ]
            .filter(Boolean)
            .join(" · ") || "Season record"}
        </span>
      </div>

      <div className="di-career-milestone-result">
        <span className="di-career-detail-label">RESULT</span>
        <strong>
          {milestone.result
            ? milestone.kind === "first_championship"
              ? `Position ${milestone.result}`
              : `P${milestone.result}`
            : "Recorded"}
        </strong>
      </div>

      {milestone.points !== null && (
        <div className="di-career-milestone-points">
          <span className="di-career-detail-label">POINTS</span>
          <strong>{formatNumber(milestone.points)}</strong>
        </div>
      )}

      {milestone.constructorName && (
        <div className="di-career-milestone-team">
          <span className="di-career-detail-label">CONSTRUCTOR</span>
          <strong>{milestone.constructorName}</strong>
        </div>
      )}
    </div>
  );
}

function MilestoneCard({
  milestone,
  index,
  total
}: {
  milestone: DriverCareerMilestone;
  index: number;
  total: number;
}) {
  const Icon = MILESTONE_ICONS[milestone.kind] ?? CheckCircle2;

  const isChampionship =
    milestone.kind === "first_championship";

  return (
    <article
      className={[
        "di-career-milestone",
        isChampionship ? "di-career-milestone-champion" : ""
      ]
        .filter(Boolean)
        .join(" ")}
    >
      <div className="di-career-milestone-rail">
        <span className="di-career-milestone-node">
          <Icon size={16} />
        </span>

        {index < total - 1 && (
          <span className="di-career-milestone-line" />
        )}
      </div>

      <div className="di-career-milestone-card">
        <div className="di-career-milestone-card-top">
          <div>
            <span className="di-career-milestone-year">
              {milestone.year}
            </span>

            <h4>{milestone.label}</h4>
          </div>

          {isChampionship && (
            <span className="di-career-champion-tag">
              <Trophy size={11} />
              WORLD TITLE
            </span>
          )}
        </div>

        <MilestoneDetails milestone={milestone} />
      </div>
    </article>
  );
}

export default function F1DriverCareerMilestones({
  driverId
}: Props) {
  const [data, setData] = useState<DriverCareerInsights | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reload, setReload] = useState(0);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setData(null);

    void getF1DbDriverCareerInsights(driverId)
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
        if (active) {
          setLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [driverId, reload]);

  return (
    <section className="di-career-section">
      <div className="di-career-heading">
        <div>
          <span className="driver-section-eyebrow">
            DRIVER INTELLIGENCE
          </span>
          <h3>Career milestones</h3>
          <p>
            The defining firsts and championship achievements recorded
            throughout this driver's Formula 1 career.
          </p>
        </div>

        {data && data.milestones.length > 0 && (
          <span className="di-career-count">
            {data.milestones.length} MILESTONES
          </span>
        )}
      </div>

      {loading && (
        <div className="di-career-state" role="status">
          <LoaderCircle
            size={21}
            className="driver-spinning"
          />
          <strong>Tracing career milestones</strong>
          <span>
            Reviewing race results and championship records...
          </span>
        </div>
      )}

      {!loading && error && (
        <div
          className="di-career-state di-career-state-error"
          role="alert"
        >
          <ShieldCheck size={21} />
          <strong>Career milestones unavailable</strong>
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
        data &&
        data.milestones.length === 0 && (
          <div className="di-career-state">
            <CalendarDays size={21} />
            <strong>No career milestones recorded</strong>
            <span>
              The installed F1DB snapshot does not contain enough
              qualifying milestone records for this driver.
            </span>
          </div>
        )}

      {!loading &&
        !error &&
        data &&
        data.milestones.length > 0 && (
          <>
            <div className="di-career-timeline">
              {data.milestones.map((milestone, index) => (
                <MilestoneCard
                  key={milestone.kind}
                  milestone={milestone}
                  index={index}
                  total={data.milestones.length}
                />
              ))}
            </div>

            <div className="di-career-attribution">
              <ShieldCheck size={14} />
              <span>
                Source: F1DB {data.sourceVersion}. Milestones are
                derived from recorded Grand Prix results, sprint
                points and official Drivers' Championship standings.
                Missing milestones are not inferred.
              </span>
            </div>
          </>
        )}
    </section>
  );
}
