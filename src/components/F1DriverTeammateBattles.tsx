
import { useEffect, useState } from "react";
import {
  Activity,
  CheckCircle2,
  LoaderCircle,
  ShieldCheck,
  Users
} from "lucide-react";

import { getF1DbDriverTeammateBattles } from "../lib/f1-drivers";

import type {
  DriverTeammateBattles,
  TeammateBattle
} from "../types/f1-driver-teammate-battles";

import "../f1-driver-teammate-battles.css";

interface Props {
  driverId: string;
}

function formatNumber(value: number): string {
  return new Intl.NumberFormat().format(value);
}

function BattleMetric({
  label,
  wins,
  losses,
  ties,
  events
}: {
  label: string;
  wins: number;
  losses: number;
  ties: number;
  events: number;
}) {
  const winWidth = events > 0 ? (wins / events) * 100 : 0;
  const tieWidth = events > 0 ? (ties / events) * 100 : 0;
  const lossWidth = events > 0 ? (losses / events) * 100 : 0;

  return (
    <div className="di-teammate-metric">
      <div className="di-teammate-metric-heading">
        <span>{label}</span>
        <small>{formatNumber(events)} comparable</small>
      </div>

      {events === 0 ? (
        <p className="di-teammate-no-data">
          No comparable records
        </p>
      ) : (
        <>
          <div className="di-teammate-score">
            <div className="di-teammate-score-item is-win">
              <strong>{formatNumber(wins)}</strong>
              <span>Wins</span>
            </div>

            <div className="di-teammate-score-item is-tie">
              <strong>{formatNumber(ties)}</strong>
              <span>Ties</span>
            </div>

            <div className="di-teammate-score-item is-loss">
              <strong>{formatNumber(losses)}</strong>
              <span>Losses</span>
            </div>
          </div>

          <div
            className="di-teammate-bar"
            role="img"
            aria-label={`${wins} wins, ${ties} ties, ${losses} losses`}
          >
            <span
              className="di-teammate-bar-win"
              style={{ width: `${winWidth}%` }}
            />
            <span
              className="di-teammate-bar-tie"
              style={{ width: `${tieWidth}%` }}
            />
            <span
              className="di-teammate-bar-loss"
              style={{ width: `${lossWidth}%` }}
            />
          </div>
        </>
      )}
    </div>
  );
}

function BattleCard({
  battle
}: {
  battle: TeammateBattle;
}) {
  return (
    <article className="di-teammate-card">
      <div className="di-teammate-card-heading">
        <div className="di-teammate-identity">
          <span className="di-teammate-constructor">
            {battle.constructorName}
          </span>
          <h4>{battle.opponentDriverName}</h4>
        </div>

        <span className="di-teammate-icon" aria-hidden="true">
          <Users size={18} />
        </span>
      </div>

      <div className="di-teammate-metrics">
        <BattleMetric
          label="QUALIFYING"
          wins={battle.qualifyingWins}
          losses={battle.qualifyingLosses}
          ties={battle.qualifyingTies}
          events={battle.qualifyingEvents}
        />

        <BattleMetric
          label="RACE"
          wins={battle.raceWins}
          losses={battle.raceLosses}
          ties={battle.raceTies}
          events={battle.raceEvents}
        />
      </div>
    </article>
  );
}

export default function F1DriverTeammateBattles({
  driverId
}: Props) {
  const [data, setData] = useState<DriverTeammateBattles | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reload, setReload] = useState(0);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setData(null);

    void getF1DbDriverTeammateBattles(driverId)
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
    <section className="di-teammate-section">
      <div className="di-teammate-section-heading">
        <div className="di-teammate-heading-copy">
          <span className="driver-section-eyebrow">
            DRIVER INTELLIGENCE
          </span>
          <h3>Teammate battles</h3>
          <p>
            Head-to-head qualifying and race results against recorded
            teammates, grouped by constructor.
          </p>
        </div>

        <span className="di-teammate-heading-icon" aria-hidden="true">
          <Activity size={21} />
        </span>
      </div>

      {loading && (
        <div className="di-teammate-state" role="status">
          <LoaderCircle size={22} className="driver-spinning" />
          <strong>Comparing teammate records</strong>
          <span>Checking shared constructor and event results...</span>
        </div>
      )}

      {!loading && error && (
        <div className="di-teammate-state is-error" role="alert">
          <ShieldCheck size={22} />
          <strong>Teammate comparisons unavailable</strong>
          <span>{error}</span>
          <button
            type="button"
            onClick={() => setReload((value) => value + 1)}
          >
            Retry
          </button>
        </div>
      )}

      {!loading && !error && data && data.battles.length === 0 && (
        <div className="di-teammate-state">
          <Users size={22} />
          <strong>No comparable teammate records</strong>
          <span>
            The installed dataset contains no same-constructor event
            results with numeric positions for this driver.
          </span>
        </div>
      )}

      {!loading && !error && data && data.battles.length > 0 && (
        <>
          <div className="di-teammate-summary">
            <div>
              <strong>{formatNumber(data.battles.length)}</strong>
              <span>TEAMMATE COMPARISONS</span>
            </div>
            <div>
              <strong>
                {formatNumber(
                  new Set(data.battles.map((battle) => battle.constructorId)).size
                )}
              </strong>
              <span>CONSTRUCTOR AFFILIATIONS</span>
            </div>
          </div>

          <div className="di-teammate-grid">
            {data.battles.map((battle) => (
              <BattleCard
                key={`${battle.constructorId}-${battle.opponentDriverId}`}
                battle={battle}
              />
            ))}
          </div>
        </>
      )}

      <div className="di-teammate-attribution">
        <CheckCircle2 size={14} />
        <span>
          Source: F1DB {data?.sourceVersion ?? "local snapshot"}.
          Comparisons use same-event, same-constructor records with
          numeric positions. Qualifying and race comparisons are
          calculated independently. Missing and unranked results
          are excluded.
        </span>
      </div>
    </section>
  );
}
