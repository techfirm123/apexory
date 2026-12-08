
import {
  useCallback,
  useEffect,
  useMemo,
  useState
} from "react";

import type { ReactNode } from "react";

import {
  Activity,
  ArrowRight,
  ArrowUpRight,
  BrainCircuit,
  CheckCircle2,
  ChevronRight,
  CircleAlert,
  Database,
  Flag,
  FlaskConical,
  Gauge,
  HardDrive,
  History,
  LayoutDashboard,
  LoaderCircle,
  LockKeyhole,
  PanelLeftClose,
  PanelLeftOpen,
  RefreshCw,
  Search,
  Settings2,
  Sparkles,
  Trophy,
  Users,
  X
} from "lucide-react";

import { useRuntimeStatus } from "./hooks/use-runtime-status";
import F1DbReleaseDiscovery from "./components/F1DbReleaseDiscovery";
import F1HistoricalUniverse from "./components/F1HistoricalUniverse";
import type { RuntimeStatusState } from "./types/runtime";

// ============================================================
// MODULE DEFINITIONS
// ============================================================

const modules = [
  {
    id: "command-centre",
    title: "Command Centre",
    eyebrow: "YOUR WORKSPACE",
    description: "Your personal overview of Formula 1.",
    icon: LayoutDashboard,
    stage: "Foundation"
  },
  {
    id: "race-intelligence",
    title: "Race Intelligence",
    eyebrow: "RACE ANALYSIS",
    description: "Sessions, laps, telemetry and historical race analysis.",
    icon: Activity,
    stage: "Planned"
  },
  {
    id: "driver-team-analytics",
    title: "Driver & Team Analytics",
    eyebrow: "PERFORMANCE LAB",
    description: "Driver performance, constructor trends and comparisons.",
    icon: Users,
    stage: "Planned"
  },
  {
    id: "race-centre",
    title: "Race Centre",
    eyebrow: "RACE EXPERIENCE",
    description: "Circuits, race progression, events and pit-stop timelines.",
    icon: Flag,
    stage: "Planned"
  },
  {
    id: "strategy-lab",
    title: "Strategy Lab",
    eyebrow: "EXPERIMENTATION",
    description: "Tyre strategies, pit windows and simulation experiments.",
    icon: FlaskConical,
    stage: "Planned"
  },
  {
    id: "team-principal",
    title: "Team Principal",
    eyebrow: "SIMULATION UNIVERSE",
    description: "Build a constructor, develop a car and manage a team.",
    icon: Trophy,
    stage: "Planned"
  },
  {
    id: "historical-universe",
    title: "F1 Historical Universe",
    eyebrow: "THE ARCHIVE",
    description: "Explore drivers, constructors, circuits and championships.",
    icon: History,
    stage: "Planned"
  },
  {
    id: "ai-race-analyst",
    title: "AI Race Analyst",
    eyebrow: "APEXORY INTELLIGENCE",
    description: "F1 research, explanations, analytics and simulation assistance.",
    icon: BrainCircuit,
    stage: "Planned"
  }
] as const;

type ModuleId = (typeof modules)[number]["id"];

type ActiveModule = ModuleId | "settings";

const navigationGroups: {
  title: string;
  ids: ModuleId[];
}[] = [
  {
    title: "WORKSPACE",
    ids: [
      "command-centre",
      "race-intelligence",
      "driver-team-analytics",
      "race-centre"
    ]
  },
  {
    title: "EXPERIMENT",
    ids: [
      "strategy-lab",
      "team-principal"
    ]
  },
  {
    title: "EXPLORE",
    ids: ["historical-universe"]
  },
  {
    title: "INTELLIGENCE",
    ids: ["ai-race-analyst"]
  }
];

const universeNodes = [
  {
    moduleId: "race-intelligence",
    category: "ANALYSE",
    title: "Race Intelligence",
    detail: "Laps · pace · telemetry",
    position: "top-left",
    icon: Activity
  },
  {
    moduleId: "driver-team-analytics",
    category: "COMPARE",
    title: "Drivers & teams",
    detail: "Performance · trends",
    position: "top-right",
    icon: Users
  },
  {
    moduleId: "race-centre",
    category: "FOLLOW",
    title: "Race Centre",
    detail: "Events · circuits",
    position: "middle-left",
    icon: Flag
  },
  {
    moduleId: "historical-universe",
    category: "DISCOVER",
    title: "F1 history",
    detail: "Seasons · milestones",
    position: "middle-right",
    icon: History
  },
  {
    moduleId: "strategy-lab",
    category: "EXPERIMENT",
    title: "Strategy Lab",
    detail: "Tyres · pit windows",
    position: "bottom-left",
    icon: FlaskConical
  },
  {
    moduleId: "team-principal",
    category: "CREATE",
    title: "Team Principal",
    detail: "Build · develop · race",
    position: "bottom-right",
    icon: Trophy
  }
] as const;

const investigationPrompts = [
  {
    moduleId: "race-intelligence",
    eyebrow: "RACE ANALYSIS",
    title: "What changed the race pace?",
    description: "Trace the story through sessions, laps and telemetry.",
    icon: Activity
  },
  {
    moduleId: "driver-team-analytics",
    eyebrow: "PERFORMANCE",
    title: "Where is a driver finding time?",
    description: "Explore pace, consistency and team comparisons.",
    icon: Users
  },
  {
    moduleId: "strategy-lab",
    eyebrow: "RACE STRATEGY",
    title: "How could a different stop change the race?",
    description: "Experiment with tyre choices and pit windows.",
    icon: FlaskConical
  },
  {
    moduleId: "historical-universe",
    eyebrow: "F1 HISTORY",
    title: "How has the sport evolved?",
    description: "Explore eras, circuits, constructors and milestones.",
    icon: History
  }
] as const;

// ============================================================
// SHARED UTILITIES
// ============================================================

function formatBytes(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} bytes`;
  }

  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(1)} KB`;
  }

  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function runtimeSummary(state: RuntimeStatusState): string {
  if (state.status === "checking") {
    return "Checking local services";
  }

  if (state.status === "error") {
    return "Runtime unavailable";
  }

  return state.data.databaseReady
    ? "Local workspace ready"
    : "Database unavailable";
}

// ============================================================
// SHARED UI COMPONENTS
// ============================================================

type StatusTone = "success" | "warning" | "neutral";

function StatusIndicator({
  tone = "neutral"
}: {
  tone?: StatusTone;
}) {
  return (
    <span
      className={`status-indicator status-indicator-${tone}`}
      aria-hidden="true"
    />
  );
}

function Brand() {
  return (
    <div className="brand-lockup">
      <div className="brand-symbol" aria-hidden="true">
        A<span>.</span>
      </div>

      <div className="brand-wordmark">
        <strong>APEXORY</strong>
        <span>INTELLIGENCE IN MOTION</span>
      </div>
    </div>
  );
}

// ============================================================
// SIDEBAR
// ============================================================

type SidebarProps = {
  collapsed: boolean;
  activeModule: ActiveModule;
  onNavigate: (id: ModuleId) => void;
  onToggleCollapse: () => void;
  onOpenSettings: () => void;
};

function Sidebar({
  collapsed,
  activeModule,
  onNavigate,
  onToggleCollapse,
  onOpenSettings
}: SidebarProps) {
  return (
    <aside
      className={`sidebar ${collapsed ? "sidebar-collapsed" : ""}`}
      aria-label="Application sidebar"
    >
      <div className="sidebar-brand">
        <Brand />
      </div>

      <div className="sidebar-workspace">
        <div className="workspace-label">
          {!collapsed && <span>PERSONAL WORKSPACE</span>}
          <span className="workspace-live-dot" />
        </div>
      </div>

      <nav
        className="sidebar-navigation"
        aria-label="Application navigation"
      >
        {navigationGroups.map((group) => (
          <div className="navigation-group" key={group.title}>
            {!collapsed && (
              <div className="navigation-group-label">
                {group.title}
              </div>
            )}

            {group.ids.map((id) => {
              const item = modules.find((module) => module.id === id);

              if (!item) {
                return null;
              }

              const Icon = item.icon;
              const active = activeModule === item.id;

              return (
                <button
                  key={item.id}
                  type="button"
                  className={`navigation-item ${active ? "navigation-item-active" : ""}`}
                  onClick={() => onNavigate(item.id)}
                  title={collapsed ? item.title : undefined}
                  aria-current={active ? "page" : undefined}
                >
                  <Icon size={17} strokeWidth={1.8} />

                  {!collapsed && (
                    <>
                      <span className="navigation-item-label">
                        {item.title}
                      </span>

                      {active && <span className="navigation-active-marker" />}
                    </>
                  )}
                </button>
              );
            })}
          </div>
        ))}
      </nav>

      <div className="sidebar-bottom">
        <button
          type="button"
          className={`navigation-item settings-navigation ${activeModule === "settings" ? "navigation-item-active" : ""}`}
          onClick={onOpenSettings}
          title={collapsed ? "Application Settings" : undefined}
          aria-current={activeModule === "settings" ? "page" : undefined}
        >
          <Settings2 size={17} strokeWidth={1.8} />
          {!collapsed && (
            <span className="navigation-item-label">
              Application Settings
            </span>
          )}
        </button>

        <button
          type="button"
          className="collapse-button"
          onClick={onToggleCollapse}
          title={collapsed ? "Expand sidebar" : "Collapse sidebar"}
          aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"}
          aria-expanded={!collapsed}
        >
          {collapsed ? (
            <PanelLeftOpen size={17} />
          ) : (
            <PanelLeftClose size={17} />
          )}
          {!collapsed && <span>Collapse sidebar</span>}
        </button>

        {!collapsed && (
          <div className="sidebar-version">
            <span>APEXORY DESKTOP</span>
            <span>VERSION 0.1.0</span>
          </div>
        )}
      </div>
    </aside>
  );
}

// ============================================================
// TOP BAR
// ============================================================

function RuntimeStatusPill({
  state
}: {
  state: RuntimeStatusState;
}) {
  const tone: StatusTone =
    state.status === "ready"
      ? "success"
      : state.status === "error"
        ? "warning"
        : "neutral";

  return (
    <div className="runtime-pill" role="status" aria-live="polite">
      {state.status === "checking" ? (
        <LoaderCircle size={13} className="spinning-icon" />
      ) : (
        <StatusIndicator tone={tone} />
      )}
      <span>{runtimeSummary(state)}</span>
    </div>
  );
}

type TopbarProps = {
  title: string;
  runtimeState: RuntimeStatusState;
  onOpenSearch: () => void;
  onRefresh: () => void;
  onOpenSettings: () => void;
};

function Topbar({
  title,
  runtimeState,
  onOpenSearch,
  onRefresh,
  onOpenSettings
}: TopbarProps) {
  return (
    <header className="topbar">
      <div className="topbar-context">
        <span className="topbar-context-root">APEXORY</span>
        <ChevronRight size={14} />
        <strong>{title}</strong>
      </div>

      <div className="topbar-actions">
        <RuntimeStatusPill state={runtimeState} />

        <button
          type="button"
          className="topbar-icon-button"
          onClick={onRefresh}
          title="Refresh runtime status"
          aria-label="Refresh runtime status"
        >
          <RefreshCw size={15} />
        </button>

        <button
          type="button"
          className="topbar-icon-button"
          onClick={onOpenSearch}
          title="Open command palette"
          aria-label="Open command palette"
        >
          <Search size={16} />
        </button>

        <button
          type="button"
          className="topbar-icon-button"
          onClick={onOpenSettings}
          title="Application settings"
          aria-label="Application settings"
        >
          <Settings2 size={16} />
        </button>

        <div className="profile-avatar" aria-label="Local workspace">
          A
        </div>
      </div>
    </header>
  );
}

// ============================================================
// RUNTIME HEALTH
// ============================================================

function RuntimeRow({
  icon,
  label,
  value,
  detail,
  tone
}: {
  icon: ReactNode;
  label: string;
  value: string;
  detail: string;
  tone: StatusTone;
}) {
  return (
    <div className="runtime-row">
      <div className="runtime-row-icon">{icon}</div>
      <div className="runtime-row-copy">
        <strong>{label}</strong>
        <span>{detail}</span>
      </div>
      <div className={`runtime-row-value runtime-value-${tone}`}>
        <StatusIndicator tone={tone} />
        <span>{value}</span>
      </div>
    </div>
  );
}

type RuntimeProps = {
  state: RuntimeStatusState;
  refresh: () => Promise<void>;
};

function RuntimePanel({
  state,
  refresh
}: RuntimeProps) {
  const checking = state.status === "checking";
  const ready = state.status === "ready";
  const failed = state.status === "error";

  return (
    <section className="runtime-panel" aria-labelledby="workspace-health-title">
      <div className="panel-header">
        <div>
          <span className="panel-eyebrow">SYSTEM OVERVIEW</span>
          <h2 id="workspace-health-title">Workspace health</h2>
        </div>

        <button
          type="button"
          className="subtle-icon-button"
          onClick={() => void refresh()}
          title="Refresh workspace health"
          aria-label="Refresh workspace health"
        >
          <RefreshCw
            size={15}
            className={checking ? "spinning-icon" : ""}
          />
        </button>
      </div>

      <RuntimeRow
        icon={<Gauge size={16} />}
        label="Desktop runtime"
        detail="Native application environment"
        value={ready ? "Connected" : checking ? "Checking" : "Unavailable"}
        tone={ready ? "success" : failed ? "warning" : "neutral"}
      />

      <RuntimeRow
        icon={<Database size={16} />}
        label="Local database"
        detail={ready ? `Schema version ${state.data.schemaVersion}` : "SQLite workspace"}
        value={ready ? "Ready" : checking ? "Checking" : "Unavailable"}
        tone={ready ? "success" : failed ? "warning" : "neutral"}
      />

      <RuntimeRow
        icon={<HardDrive size={16} />}
        label="F1 data library"
        detail="Historical data has not been imported"
        value="Not imported"
        tone="neutral"
      />

      <RuntimeRow
        icon={<BrainCircuit size={16} />}
        label="AI provider"
        detail="Local or cloud model not configured"
        value="Not configured"
        tone="neutral"
      />

      {failed && (
        <div className="runtime-error" role="alert">
          <CircleAlert size={15} />
          <span>{state.message}</span>
        </div>
      )}

      {ready && (
        <div className="database-footnote">
          <span>LOCAL DATABASE SIZE</span>
          <strong>{formatBytes(state.data.databaseSizeBytes)}</strong>
        </div>
      )}
    </section>
  );
}

// ============================================================
// COMMAND CENTRE — CONNECTED F1 EXPLORATION WORKSPACE
// ============================================================

type CommandCentreProps = RuntimeProps & {
  onNavigate: (id: ModuleId) => void;
};

function CommandCentre({
  state,
  refresh,
  onNavigate
}: CommandCentreProps) {
  return (
    <div className="page-content command-centre-page">
      <section className="command-intro">
        <div className="command-intro-copy">
          <div className="page-eyebrow">
            <span className="eyebrow-line" />
            YOUR PERSONAL F1 WORKSPACE
          </div>

          <h1>
            The sport, <span>connected.</span>
          </h1>

          <p>
            Move between racing, engineering, performance and history.
            Follow your curiosity and explore Formula 1 from every angle.
          </p>
        </div>

        <div className="command-intro-meta">
          <span className="command-local-dot" />
          <span>LOCAL-FIRST WORKSPACE</span>
        </div>
      </section>

      <div className="command-overview-grid">
        <section className="universe-panel" aria-labelledby="universe-title">
          <div className="universe-panel-heading">
            <div>
              <span className="panel-eyebrow">EXPLORE THE SPORT</span>
              <h2 id="universe-title">One sport. Many connected stories.</h2>
              <p>Select a domain to open its dedicated workspace.</p>
            </div>

            <span className="universe-panel-tag">
              <span />
              INTERACTIVE MAP
            </span>
          </div>

          <div className="universe-map" role="group" aria-label="Interactive map of Formula 1 exploration areas">
            <svg
              className="universe-connectors"
              viewBox="0 0 1000 365"
              preserveAspectRatio="none"
              aria-hidden="true"
            >
              <defs>
                <linearGradient id="universe-line" x1="0" y1="0" x2="1" y2="1">
                  <stop offset="0%" stopColor="#c8ef69" stopOpacity="0.1" />
                  <stop offset="50%" stopColor="#c8ef69" stopOpacity="0.48" />
                  <stop offset="100%" stopColor="#8ebd91" stopOpacity="0.12" />
                </linearGradient>
              </defs>
              <g fill="none" stroke="url(#universe-line)" strokeWidth="1.5" strokeDasharray="5 8">
                <path d="M500 182 L220 52" />
                <path d="M500 182 L780 52" />
                <path d="M500 182 L125 182" />
                <path d="M500 182 L875 182" />
                <path d="M500 182 L220 313" />
                <path d="M500 182 L780 313" />
              </g>
              <g fill="#c8ef69">
                <circle cx="500" cy="182" r="4" />
                <circle cx="220" cy="52" r="3" />
                <circle cx="780" cy="52" r="3" />
                <circle cx="125" cy="182" r="3" />
                <circle cx="875" cy="182" r="3" />
                <circle cx="220" cy="313" r="3" />
                <circle cx="780" cy="313" r="3" />
              </g>
            </svg>

            <div className="universe-core" aria-hidden="true">
              <div className="universe-core-orbit universe-core-orbit-one" />
              <div className="universe-core-orbit universe-core-orbit-two" />
              <div className="universe-core-mark">F1</div>
              <span>THE SPORT</span>
            </div>

            {universeNodes.map((node) => {
              const Icon = node.icon;

              return (
                <button
                  key={node.moduleId}
                  type="button"
                  className={`universe-node universe-node-${node.position}`}
                  onClick={() => onNavigate(node.moduleId)}
                  aria-label={`Open ${node.title}: ${node.detail}`}
                >
                  <span className="universe-node-icon">
                    <Icon size={17} strokeWidth={1.8} />
                  </span>
                  <span className="universe-node-copy">
                    <span className="universe-node-category">{node.category}</span>
                    <strong>{node.title}</strong>
                    <small>{node.detail}</small>
                  </span>
                  <ArrowUpRight className="universe-node-arrow" size={14} />
                </button>
              );
            })}
          </div>

          <div className="universe-panel-footer">
            <span>Choose a lens. Follow the connections.</span>
            <span>06 EXPLORATION DOMAINS</span>
          </div>
        </section>

        <aside className="command-side-column">
          <RuntimePanel state={state} refresh={refresh} />

          <section className="local-first-card">
            <div className="local-first-card-icon">
              <LockKeyhole size={18} />
            </div>
            <div className="local-first-card-copy">
              <span className="panel-eyebrow">YOUR WORKSPACE, YOURS</span>
              <h3>Local by design.</h3>
              <p>
                Your Apexory workspace lives on your device. F1 data sources
                and AI providers will be added deliberately, with their status
                made clear.
              </p>
            </div>
            <span className="local-first-card-mark" aria-hidden="true">
              <CheckCircle2 size={15} />
            </span>
          </section>
        </aside>
      </div>

      <section className="investigation-section" aria-labelledby="investigation-title">
        <div className="investigation-heading">
          <div>
            <span className="panel-eyebrow">FOLLOW YOUR CURIOSITY</span>
            <h2 id="investigation-title">Start with a question.</h2>
            <p>Choose a direction. Apexory will give each investigation its own workspace.</p>
          </div>
          <span className="investigation-heading-note">YOUR NEXT DISCOVERY</span>
        </div>

        <div className="investigation-grid">
          {investigationPrompts.map((prompt, index) => {
            const Icon = prompt.icon;

            return (
              <button
                type="button"
                className="investigation-card"
                key={prompt.moduleId}
                onClick={() => onNavigate(prompt.moduleId)}
              >
                <span className="investigation-card-top">
                  <span className="investigation-card-icon">
                    <Icon size={18} strokeWidth={1.8} />
                  </span>
                  <span className="investigation-card-index">
                    {String(index + 1).padStart(2, "0")}
                  </span>
                </span>

                <span className="investigation-card-copy">
                  <span className="investigation-card-eyebrow">{prompt.eyebrow}</span>
                  <strong>{prompt.title}</strong>
                  <small>{prompt.description}</small>
                </span>

                <span className="investigation-card-action">
                  OPEN WORKSPACE
                  <ArrowUpRight size={14} />
                </span>
              </button>
            );
          })}
        </div>
      </section>

      <section className="analyst-entry-card">
        <div className="analyst-entry-visual" aria-hidden="true">
          <div className="analyst-entry-orbit analyst-entry-orbit-one" />
          <div className="analyst-entry-orbit analyst-entry-orbit-two" />
          <div className="analyst-entry-visual-core">
            <BrainCircuit size={23} />
          </div>
        </div>

        <div className="analyst-entry-copy">
          <span className="panel-eyebrow">APEXORY INTELLIGENCE</span>
          <h2>Bring a question to the pit wall.</h2>
          <p>
            The AI Race Analyst will become your research companion for F1
            concepts, race analysis and strategy exploration. Provider setup
            is not yet configured.
          </p>
        </div>

        <button
          type="button"
          className="secondary-action analyst-entry-action"
          onClick={() => onNavigate("ai-race-analyst")}
        >
          Explore AI Race Analyst
          <ArrowRight size={15} />
        </button>
      </section>

      <div className="command-data-note">
        <Database size={15} />
        <p>
          <strong>Data integrity matters.</strong> Championship figures,
          schedules, results and telemetry will appear only when a supported
          source has been connected and its data imported. No live or historical
          figures are being simulated in this workspace.
        </p>
        <span>AWAITING F1 DATA</span>
      </div>
    </div>
  );
}

// ============================================================
// MODULE LANDING
// ============================================================

function ModuleView({
  module,
  onReturn
}: {
  module: (typeof modules)[number];
  onReturn: () => void;
}) {
    if (module.id === "historical-universe") {
    return <F1HistoricalUniverse onReturn={onReturn} />;
  }

  const Icon = module.icon;


  return (
    <div className="page-content module-view">
      <div className="page-heading">
        <div>
          <div className="page-eyebrow">
            <span className="eyebrow-line" />
            {module.eyebrow}
          </div>
          <h1>{module.title}</h1>
          <p>{module.description}</p>
        </div>

        <span className="module-development-badge">
          <span />
          IN DEVELOPMENT
        </span>
      </div>

      <section className="module-coming-panel">
        <div className="coming-icon">
          <Icon size={34} strokeWidth={1.5} />
        </div>
        <span className="coming-eyebrow">THE APEXORY EXPERIENCE</span>
        <h2>
          This workspace is
          <br />
          <span>being prepared.</span>
        </h2>
        <p>
          We are building this experience in complete, validated milestones.
          Its data, interactions and visualisations will arrive as their
          foundations are completed.
        </p>
        <button type="button" className="primary-action" onClick={onReturn}>
          Return to Command Centre
          <ArrowRight size={16} />
        </button>
      </section>
    </div>
  );
}

// ============================================================
// APPLICATION SETTINGS
// ============================================================

function SettingsView({
  state,
  refresh
}: RuntimeProps) {
  const ready = state.status === "ready";

  return (
    <div className="page-content">
      <div className="page-heading">
        <div>
          <div className="page-eyebrow">
            <span className="eyebrow-line" />
            PREFERENCES & CONFIGURATION
          </div>
          <h1>
            Application
            <br />
            <span>settings.</span>
          </h1>
          <p>Your local application environment and configuration information.</p>
        </div>
      </div>

      <section className="settings-panel">
        <div className="settings-panel-heading">
          <div className="module-icon">
            <Database size={19} />
          </div>
          <div>
            <h2>Local workspace</h2>
            <p>Application persistence and storage</p>
          </div>
        </div>

        <div className="settings-detail">
          <span>Application version</span>
          <strong>{ready ? state.data.appVersion : "Unavailable"}</strong>
        </div>
        <div className="settings-detail">
          <span>Database engine</span>
          <strong>SQLite</strong>
        </div>
        <div className="settings-detail">
          <span>Database status</span>
          <strong>
            {ready && state.data.databaseReady ? "Ready" : "Checking / Unavailable"}
          </strong>
        </div>
        <div className="settings-detail">
          <span>Schema version</span>
          <strong>{ready ? state.data.schemaVersion : "—"}</strong>
        </div>
        <div className="settings-detail">
          <span>Database size</span>
          <strong>{ready ? formatBytes(state.data.databaseSizeBytes) : "—"}</strong>
        </div>
        <div className="settings-detail">
          <span>Storage location</span>
          <strong>{ready ? state.data.storageLocation : "—"}</strong>
        </div>

        <button
          type="button"
          className="secondary-action"
          onClick={() => void refresh()}
        >
          <RefreshCw size={15} />
          Refresh runtime information
        </button>
      </section>

      <F1DbReleaseDiscovery />

      <div className="settings-note">
        <Sparkles size={17} />
        <p>
          Appearance, workspace customisation, data-source configuration, AI
          provider settings and profile management will be introduced in
          subsequent milestones.
        </p>
      </div>
    </div>
  );
}

// ============================================================
// COMMAND PALETTE
// ============================================================

type CommandPaletteProps = {
  onClose: () => void;
  onSelect: (id: ModuleId) => void;
};

function CommandPalette({
  onClose,
  onSelect
}: CommandPaletteProps) {
  const [query, setQuery] = useState("");

  const filteredModules = useMemo(() => {
    const normalizedQuery = query.trim().toLowerCase();

    if (!normalizedQuery) {
      return modules;
    }

    return modules.filter((module) => (
      module.title.toLowerCase().includes(normalizedQuery) ||
      module.description.toLowerCase().includes(normalizedQuery) ||
      module.eyebrow.toLowerCase().includes(normalizedQuery)
    ));
  }, [query]);

  return (
    <div
      className="palette-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <section
        className="command-palette"
        role="dialog"
        aria-modal="true"
        aria-label="Apexory command palette"
      >
        <div className="palette-search">
          <Search size={18} />
          <input
            autoFocus
            type="text"
            placeholder="Find a workspace or experience..."
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            aria-label="Search application modules"
          />
          <button
            type="button"
            onClick={onClose}
            className="palette-close"
            aria-label="Close command palette"
          >
            <X size={17} />
          </button>
        </div>

        <div className="palette-results">
          <div className="palette-results-heading">
            WORKSPACES
            <span>{filteredModules.length} RESULTS</span>
          </div>

          {filteredModules.length === 0 ? (
            <div className="palette-empty">
              No matching Apexory workspace was found.
            </div>
          ) : (
            filteredModules.map((module) => {
              const Icon = module.icon;

              return (
                <button
                  type="button"
                  className="palette-result"
                  key={module.id}
                  onClick={() => onSelect(module.id)}
                >
                  <div className="palette-result-icon">
                    <Icon size={17} />
                  </div>
                  <div className="palette-result-copy">
                    <strong>{module.title}</strong>
                    <span>{module.eyebrow}</span>
                  </div>
                  <ChevronRight size={16} />
                </button>
              );
            })
          )}
        </div>

        <div className="palette-footer">
          <span><kbd>↵</kbd> Select a workspace</span>
          <span><kbd>ESC</kbd> Close</span>
        </div>
      </section>
    </div>
  );
}

// ============================================================
// APPLICATION STATUS BAR
// ============================================================

function ApplicationStatusBar({
  state
}: {
  state: RuntimeStatusState;
}) {
  const ready = state.status === "ready" && state.data.databaseReady;

  return (
    <footer className="application-status-bar">
      <div className="status-bar-left">
        <span className="status-bar-item">
          <StatusIndicator tone={ready ? "success" : "neutral"} />
          LOCAL WORKSPACE
        </span>
        <span className="status-bar-divider" />
        <span className="status-bar-item">
          <Database size={12} />
          {ready ? "SQLITE READY" : "CHECKING STORAGE"}
        </span>
      </div>

      <div className="status-bar-right">
        <span>APEXORY DESKTOP</span>
        <span>V0.1.0</span>
      </div>
    </footer>
  );
}

// ============================================================
// ROOT APPLICATION
// ============================================================

export default function App() {
  const [activeModule, setActiveModule] = useState<ActiveModule>("command-centre");
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [commandPaletteOpen, setCommandPaletteOpen] = useState(false);

  const {
    state: runtimeState,
    refresh
  } = useRuntimeStatus();

  const activeModuleDefinition = modules.find(
    (module) => module.id === activeModule
  );

  const pageTitle = activeModule === "settings"
    ? "Application Settings"
    : activeModuleDefinition?.title ?? "Command Centre";

  const navigate = useCallback((id: ModuleId) => {
    setActiveModule(id);
    setCommandPaletteOpen(false);
  }, []);

  const openSettings = useCallback(() => {
    setActiveModule("settings");
    setCommandPaletteOpen(false);
  }, []);

  useEffect(() => {
    function handleKeyboardShortcut(event: KeyboardEvent) {
      const modifierPressed = event.metaKey || event.ctrlKey;

      if (modifierPressed && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setCommandPaletteOpen(true);
        return;
      }

      if (modifierPressed && event.key === ",") {
        event.preventDefault();
        openSettings();
        return;
      }

      if (modifierPressed && /^[1-8]$/.test(event.key)) {
        event.preventDefault();
        const selectedModule = modules[Number(event.key) - 1];

        if (selectedModule) {
          navigate(selectedModule.id);
        }

        return;
      }

      if (event.key === "Escape") {
        setCommandPaletteOpen(false);
      }
    }

    window.addEventListener("keydown", handleKeyboardShortcut);
    return () => window.removeEventListener("keydown", handleKeyboardShortcut);
  }, [navigate, openSettings]);

  return (
    <div className={`app-shell ${sidebarCollapsed ? "app-shell-collapsed" : ""}`}>
      <Sidebar
        collapsed={sidebarCollapsed}
        activeModule={activeModule}
        onNavigate={navigate}
        onToggleCollapse={() => setSidebarCollapsed((current) => !current)}
        onOpenSettings={openSettings}
      />

      <div className="application-main">
        <Topbar
          title={pageTitle}
          onOpenSearch={() => setCommandPaletteOpen(true)}
          onRefresh={() => void refresh()}
          onOpenSettings={openSettings}
          runtimeState={runtimeState}
        />

        <main className="main-viewport">
          {activeModule === "settings" ? (
            <SettingsView state={runtimeState} refresh={refresh} />
          ) : activeModule === "command-centre" ? (
            <CommandCentre
              state={runtimeState}
              refresh={refresh}
              onNavigate={navigate}
            />
          ) : activeModuleDefinition ? (
            <ModuleView
              module={activeModuleDefinition}
              onReturn={() => navigate("command-centre")}
            />
          ) : null}
        </main>

        <ApplicationStatusBar state={runtimeState} />
      </div>

      {commandPaletteOpen && (
        <CommandPalette
          onClose={() => setCommandPaletteOpen(false)}
          onSelect={navigate}
        />
      )}
    </div>
  );
}
