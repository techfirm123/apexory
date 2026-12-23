
import {
  ArrowRight,
  ArrowUpRight,
  BrainCircuit,
  CheckCircle2,
  Clock3,
  Compass,
  Database,
  History,
  LockKeyhole
} from "lucide-react";

import type { RuntimeStatusState } from "../types/runtime";

type DiscoveryHomeProps = {
  state: RuntimeStatusState;
  onNavigate: (id: "historical-universe" | "ai-race-analyst") => void;
};

function WorkspaceStatus({ state }: { state: RuntimeStatusState }) {
  const checking = state.status === "checking";
  const ready = state.status === "ready" && state.data.databaseReady;
  const failed = state.status === "error";

  const label = checking
    ? "Checking local workspace"
    : failed
      ? "Workspace unavailable"
      : ready
        ? "Local workspace ready"
        : "Database unavailable";

  return (
    <div className="discovery-status" role="status" aria-live="polite">
      <span
        className={`discovery-status-indicator ${
          ready ? "is-ready" : failed ? "is-error" : "is-checking"
        }`}
      />
      <span>{label}</span>
    </div>
  );
}

export default function DiscoveryHome({
  state,
  onNavigate
}: DiscoveryHomeProps) {
  const databaseReady = state.status === "ready" && state.data.databaseReady;

  return (
    <div className="page-content discovery-page">
      <section className="discovery-hero">
        <div className="discovery-hero-copy">
          <div className="discovery-eyebrow">
            <span />
            YOUR PERSONAL FORMULA 1 UNIVERSE
          </div>

          <h1>
            Every era.
            <br />
            Every story.
            <br />
            <span>One connected sport.</span>
          </h1>

          <p>
            Discover the people, teams, races and moments that have shaped
            Formula 1. Follow the connections and explore the sport at your
            own pace.
          </p>

          <button
            type="button"
            className="discovery-primary-action"
            onClick={() => onNavigate("historical-universe")}
          >
            Enter the Historical Universe
            <ArrowRight size={17} />
          </button>
        </div>

        <div className="discovery-hero-art" aria-hidden="true">
          <div className="discovery-hero-orbit discovery-hero-orbit-one" />
          <div className="discovery-hero-orbit discovery-hero-orbit-two" />
          <div className="discovery-hero-orbit discovery-hero-orbit-three" />

          <div className="discovery-hero-core">
            <span>F1</span>
            <small>1950 — TODAY</small>
          </div>

          <div className="discovery-hero-coordinate discovery-coordinate-one">
            <span>01</span>
            <small>PEOPLE</small>
          </div>

          <div className="discovery-hero-coordinate discovery-coordinate-two">
            <span>02</span>
            <small>RACING</small>
          </div>

          <div className="discovery-hero-coordinate discovery-coordinate-three">
            <span>03</span>
            <small>HISTORY</small>
          </div>
        </div>

        <div className="discovery-hero-foot">
          <span>THE SPORT IS MORE THAN THE RESULTS</span>
          <span>EXPLORE WITHOUT LIMITS</span>
        </div>
      </section>

      <section className="discovery-archive" aria-labelledby="archive-title">
        <div className="discovery-section-heading">
          <div>
            <span className="discovery-section-eyebrow">THE ARCHIVE</span>
            <h2 id="archive-title">Begin anywhere in history.</h2>
            <p>
              Explore the existing historical collection and move between
              the people and events that define the sport.
            </p>
          </div>

          <div className="discovery-archive-index" aria-hidden="true">
            <History size={19} />
            <span>01 / EXPLORE</span>
          </div>
        </div>

        <button
          type="button"
          className="discovery-archive-card"
          onClick={() => onNavigate("historical-universe")}
        >
          <div className="discovery-archive-art" aria-hidden="true">
            <div className="discovery-archive-art-ring discovery-archive-ring-one" />
            <div className="discovery-archive-art-ring discovery-archive-ring-two" />
            <div className="discovery-archive-art-mark">
              <History size={35} strokeWidth={1.2} />
            </div>
            <span className="discovery-archive-art-caption">THE ARCHIVE</span>
          </div>

          <div className="discovery-archive-copy">
            <span className="discovery-card-eyebrow">AVAILABLE EXPERIENCE</span>
            <strong>F1 Historical Universe</strong>
            <p>
              Explore driver careers, constructors, championships and race
              history through the existing archive experience.
            </p>

            <span className="discovery-archive-link">
              OPEN HISTORICAL UNIVERSE
              <ArrowUpRight size={15} />
            </span>
          </div>

          <div className="discovery-archive-card-index" aria-hidden="true">
            01
          </div>
        </button>
      </section>

      <section className="discovery-future" aria-labelledby="future-title">
        <div className="discovery-section-heading">
          <div>
            <span className="discovery-section-eyebrow">THE ROAD AHEAD</span>
            <h2 id="future-title">More ways to understand the sport.</h2>
            <p>
              Apexory will grow into a connected environment for research,
              analysis and experimentation.
            </p>
          </div>

          <span className="discovery-future-label">
            <Clock3 size={13} />
            IN DEVELOPMENT
          </span>
        </div>

        <div className="discovery-future-grid">
          <article className="discovery-future-card">
            <div className="discovery-future-icon">
              <Compass size={20} />
            </div>
            <span className="discovery-card-eyebrow">RACE EXPERIENCE</span>
            <h3>Race Centre</h3>
            <p>
              Follow race weekends, circuits, sessions and race progression.
            </p>
            <span className="discovery-future-state">PLANNED EXPERIENCE</span>
          </article>

          <article className="discovery-future-card">
            <div className="discovery-future-icon">
              <Database size={20} />
            </div>
            <span className="discovery-card-eyebrow">PERFORMANCE LAB</span>
            <h3>Analytics & Strategy</h3>
            <p>
              Investigate performance, compare drivers and experiment with
              race strategy.
            </p>
            <span className="discovery-future-state">PLANNED EXPERIENCE</span>
          </article>

          <button
            type="button"
            className="discovery-future-card discovery-intelligence-card"
            onClick={() => onNavigate("ai-race-analyst")}
          >
            <div className="discovery-future-icon">
              <BrainCircuit size={20} />
            </div>
            <span className="discovery-card-eyebrow">APEXORY INTELLIGENCE</span>
            <h3>Your F1 research companion.</h3>
            <p>
              Explore concepts, investigate questions and build deeper
              understanding of Formula 1.
            </p>
            <span className="discovery-future-state">
              EXPLORE PREVIEW
              <ArrowUpRight size={13} />
            </span>
          </button>
        </div>
      </section>

      <section className="discovery-workspace">
        <div className="discovery-workspace-icon">
          <LockKeyhole size={19} />
        </div>

        <div className="discovery-workspace-copy">
          <span className="discovery-section-eyebrow">YOUR WORKSPACE, YOURS</span>
          <h3>Local by design.</h3>
          <p>
            Your Apexory workspace lives on your device. Data sources and AI
            providers will be introduced deliberately, with their status
            clearly communicated.
          </p>
        </div>

        <div className="discovery-workspace-status">
          <WorkspaceStatus state={state} />
          {databaseReady && (
            <span className="discovery-workspace-detail">
              <CheckCircle2 size={13} />
              SQLite database ready
            </span>
          )}
        </div>
      </section>

      <footer className="discovery-footer">
        <span>APEXORY — INTELLIGENCE IN MOTION</span>
        <span>BUILT FOR THE LOVE OF FORMULA 1</span>
      </footer>
    </div>
  );
}
