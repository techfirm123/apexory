
import { ChevronRight, ShieldCheck, Trophy } from "lucide-react";

import type {
  DriverSeason,
  DriverTeamSeason
} from "../types/f1-drivers";

interface Props {
  teamHistory: DriverTeamSeason[];
  seasons: DriverSeason[];
  onOpenConstructor: (constructorId: string) => void;
}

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

function getPositionLabel(
  position: number | null,
  positionText: string | null
): string {
  if (positionText) {
    return positionText;
  }

  return position ? `P${position}` : "—";
}

function TeamHistory({
  affiliations,
  onOpenConstructor
}: {
  affiliations: DriverTeamSeason[];
  onOpenConstructor: (constructorId: string) => void;
}) {
  return (
    <section className="driver-season-section">
      <div className="driver-season-heading">
        <div>
          <span className="driver-section-eyebrow">
            CONSTRUCTOR AFFILIATIONS
          </span>
          <h3>Team history</h3>
        </div>

        <span className="driver-season-count">
          {affiliations.length} AFFILIATIONS
        </span>
      </div>

      {affiliations.length === 0 ? (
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
              {affiliations.map((affiliation, index) => (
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
  );
}

function SeasonRecord({
  seasons
}: {
  seasons: DriverSeason[];
}) {
  return (
    <section className="driver-season-section">
      <div className="driver-season-heading">
        <div>
          <span className="driver-section-eyebrow">
            CAREER TIMELINE
          </span>
          <h3>Season record</h3>
        </div>

        <span className="driver-season-count">
          {seasons.length} SEASONS
        </span>
      </div>

      {seasons.length === 0 ? (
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
              {seasons.map((season) => (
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
  );
}

export default function F1DriverCareerArchive({
  teamHistory,
  seasons,
  onOpenConstructor
}: Props) {
  return (
    <section className="di-career-archive">
      <div className="di-section-heading">
        <div>
          <span className="driver-section-eyebrow">
            HISTORICAL RECORD
          </span>
          <h3>Career archive</h3>
          <p>
            Constructor affiliations and season-by-season championship
            records.
          </p>
        </div>
      </div>

      <TeamHistory
        affiliations={teamHistory}
        onOpenConstructor={onOpenConstructor}
      />

      <SeasonRecord seasons={seasons} />

      <div className="driver-profile-attribution">
        <ShieldCheck size={14} />
        <span>
          Historical statistics and constructor affiliations from F1DB.
          Team entries represent recorded season affiliations, not a
          claim about a driver's current team.
        </span>
      </div>
    </section>
  );
}
