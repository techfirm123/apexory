
import {
  useCallback,
  useEffect,
  useMemo,
  useState
} from "react";

import {
  Activity,
  ArrowRight,
  BrainCircuit,
  ChevronRight,
  Database,
  Flag,
  FlaskConical,
  History,
  LayoutDashboard,
  LoaderCircle,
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
import DiscoveryHome from "./components/DiscoveryHome";
import type { RuntimeStatusState } from "./types/runtime";

// ============================================================
// EXPERIENCE DEFINITIONS
// ============================================================

const modules = [
  {
    id: "command-centre",
    title: "Discover",
    eyebrow: "DISCOVER THE SPORT",
    description: "Discover stories, eras and defining moments in Formula 1.",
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
    title: "Laboratory",
    eyebrow: "ANALYSIS & EXPERIMENTATION",
    description: "Investigate performance, compare drivers and explore race strategy.",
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
    title: "Explore",
    eyebrow: "THE F1 ARCHIVE",
    description: "Explore drivers, constructors, circuits and championships.",
    icon: History,
    stage: "Foundation"
  },
  {
    id: "ai-race-analyst",
    title: "Intelligence",
    eyebrow: "APEXORY INTELLIGENCE",
    description: "F1 research, explanations, analytics and simulation assistance.",
    icon: BrainCircuit,
    stage: "Planned"
  }
] as const;

type ModuleId = (typeof modules)[number]["id"];

type ActiveModule = ModuleId | "settings";

// User-facing navigation is intentionally separate from the
// internal capability/module definitions above.

const primaryExperienceIds: ModuleId[] = [
  "command-centre",
  "historical-universe",
  "race-centre",
  "driver-team-analytics",
  "ai-race-analyst"
];

const navigationGroups: {
  title: string;
  ids: ModuleId[];
}[] = [
  {
    title: "EXPERIENCES",
    ids: primaryExperienceIds
  }
];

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
// DISCOVERY HOME
// ============================================================

type RuntimeProps = {
  state: RuntimeStatusState;
  refresh: () => Promise<void>;
};

function CommandCentre({
  state,
  onNavigate
}: RuntimeProps & { onNavigate: (id: ModuleId) => void }) {
  return <DiscoveryHome state={state} onNavigate={onNavigate} />;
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
          This experience is
          <br />
          <span>being prepared.</span>
        </h2>
        <p>
          We are building this experience in complete, validated milestones.
          Its data, interactions and visualisations will arrive as their
          foundations are completed.
        </p>
        <button type="button" className="primary-action" onClick={onReturn}>
          Return to Discover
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

  const experienceModules = modules.filter((module) =>
    primaryExperienceIds.includes(module.id)
  );

  const filteredModules = useMemo(() => {
    const normalizedQuery = query.trim().toLowerCase();

    if (!normalizedQuery) {
      return experienceModules;
    }

    return experienceModules.filter((module) => (
      module.title.toLowerCase().includes(normalizedQuery) ||
      module.description.toLowerCase().includes(normalizedQuery) ||
      module.eyebrow.toLowerCase().includes(normalizedQuery)
    ));
  }, [experienceModules, query]);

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
            placeholder="Find an Apexory experience..."
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            aria-label="Search Apexory experiences"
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
            EXPERIENCES
            <span>{filteredModules.length} RESULTS</span>
          </div>

          {filteredModules.length === 0 ? (
            <div className="palette-empty">
              No matching Apexory experience was found.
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
          <span><kbd>↵</kbd> Select an experience</span>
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
    : activeModuleDefinition?.title ?? "Discover";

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

      if (modifierPressed && /^[1-5]$/.test(event.key)) {
        event.preventDefault();
        const selectedModuleId = primaryExperienceIds[Number(event.key) - 1];

        if (selectedModuleId) {
          navigate(selectedModuleId);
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
