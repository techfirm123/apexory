import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

import {
  AlertCircle,
  CheckCircle2,
  Database,
  Download,
  ExternalLink,
  LoaderCircle,
  RefreshCw,
  ShieldCheck
} from "lucide-react";

import {
  getF1LibraryStatus,
  getLatestF1DbRelease,
  installLatestF1Db
} from "../lib/f1-library";

import type {
  F1DbImportProgress,
  F1DbImportResult,
  F1DbRelease,
  F1LibraryStatus
} from "../types/f1-library";

import "../f1-db-release.css";

const IMPORT_PROGRESS_EVENT = "f1db-import-progress";

function formatBytes(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} bytes`;
  }

  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(1)} KB`;
  }

  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function formatDate(value: string): string {
  const date = new Date(value);

  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
    timeStyle: "short"
  }).format(date);
}

function getInstallationState(
  release: F1DbRelease,
  status: F1LibraryStatus | null,
  loading: boolean,
  statusError: string | null
): {
  label: string;
  detail: string;
  tone: "ready" | "warning" | "neutral";
} {
  if (loading) {
    return {
      label: "CHECKING LOCAL LIBRARY",
      detail: "Reading the installed dataset status.",
      tone: "neutral"
    };
  }

  if (
    statusError ||
    !status ||
    !status.databaseReady ||
    status.initializationError
  ) {
    return {
      label: "LOCAL LIBRARY UNAVAILABLE",
      detail:
        "The latest release was discovered, but the local library status could not be verified.",
      tone: "warning"
    };
  }

  const installedVersion = status.f1dbInstalledVersion;

  if (!installedVersion) {
    return {
      label: "NOT INSTALLED",
      detail:
        "No F1DB snapshot is currently registered in this local library.",
      tone: "neutral"
    };
  }

  if (installedVersion === release.version) {
    return {
      label: "UP TO DATE",
      detail: `Your local library uses ${installedVersion}.`,
      tone: "ready"
    };
  }

  return {
    label: "VERSION DIFFERENCE",
    detail: `Installed: ${installedVersion}. Latest: ${release.version}.`,
    tone: "warning"
  };
}

function getProgressLabel(progress: F1DbImportProgress): string {
  switch (progress.stage) {
    case "checking":
      return "Checking release";

    case "downloading":
      return "Downloading archive";

    case "verifying":
      return "Verifying archive";

    case "extracting":
      return "Extracting database";

    case "validating":
      return "Validating database";

    case "publishing":
      return "Publishing snapshot";

    case "registering":
      return "Registering dataset";

    case "completed":
      return "Installation complete";

    case "failed":
      return "Installation failed";

    default:
      return "Installing F1DB";
  }
}

export default function F1DbReleaseDiscovery() {
  const [libraryStatus, setLibraryStatus] =
    useState<F1LibraryStatus | null>(null);

  const [libraryLoading, setLibraryLoading] = useState(true);
  const [libraryError, setLibraryError] = useState<string | null>(null);

  const [release, setRelease] = useState<F1DbRelease | null>(null);
  const [checking, setChecking] = useState(false);
  const [lastCheckedAt, setLastCheckedAt] = useState<string | null>(null);
  const [releaseError, setReleaseError] = useState<string | null>(null);

  const [installing, setInstalling] = useState(false);
  const [installError, setInstallError] = useState<string | null>(null);
  const [installProgress, setInstallProgress] =
    useState<F1DbImportProgress | null>(null);
  const [installResult, setInstallResult] =
    useState<F1DbImportResult | null>(null);

  const refreshLibraryStatus = useCallback(async () => {
    setLibraryLoading(true);
    setLibraryError(null);

    try {
      setLibraryStatus(await getF1LibraryStatus());
    } catch (cause) {
      setLibraryError(
        cause instanceof Error ? cause.message : String(cause)
      );
    } finally {
      setLibraryLoading(false);
    }
  }, []);

  // Read local metadata only. This does not contact GitHub.
  useEffect(() => {
    let active = true;

    void getF1LibraryStatus()
      .then((result) => {
        if (active) {
          setLibraryStatus(result);
          setLibraryError(null);
        }
      })
      .catch((cause: unknown) => {
        if (active) {
          setLibraryError(
            cause instanceof Error ? cause.message : String(cause)
          );
        }
      })
      .finally(() => {
        if (active) {
          setLibraryLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, []);

  // External release discovery only occurs after explicit user action.
  const checkForLatestRelease = async () => {
    setChecking(true);
    setReleaseError(null);
    setInstallError(null);
    setInstallResult(null);
    setInstallProgress(null);

    try {
      const result = await getLatestF1DbRelease();

      setRelease(result);
      setLastCheckedAt(new Date().toISOString());

      await refreshLibraryStatus();
    } catch (cause) {
      setReleaseError(
        cause instanceof Error ? cause.message : String(cause)
      );
    } finally {
      setChecking(false);
    }
  };

  const installSelectedRelease = async () => {
    if (!release || installing || checking) {
      return;
    }

    setInstalling(true);
    setInstallError(null);
    setInstallResult(null);
    setInstallProgress(null);

    let unlisten: (() => void) | undefined;

    try {
      // Subscribe before invoking the command so the initial progress
      // events cannot be missed.
      unlisten = await listen<F1DbImportProgress>(
        IMPORT_PROGRESS_EVENT,
        (event) => {
          setInstallProgress(event.payload);
        }
      );

      const result = await installLatestF1Db(release.version);

      setInstallResult(result);

      await refreshLibraryStatus();
    } catch (cause) {
      setInstallError(
        cause instanceof Error ? cause.message : String(cause)
      );
    } finally {
      unlisten?.();
      setInstalling(false);
    }
  };

  const installationState = release
    ? getInstallationState(
        release,
        libraryStatus,
        libraryLoading,
        libraryError ?? libraryStatus?.initializationError ?? null
      )
    : null;

  const canInstall =
    Boolean(release) &&
    Boolean(libraryStatus?.databaseReady) &&
    !libraryLoading &&
    libraryStatus?.f1dbInstalledVersion !== release?.version;

  return (
    <section
      className="f1-release-discovery"
      aria-labelledby="f1-release-discovery-title"
    >
      <div className="f1-release-discovery-header">
        <div className="f1-release-discovery-icon" aria-hidden="true">
          <Database size={19} />
        </div>

        <div className="f1-release-discovery-heading">
          <span className="panel-eyebrow">DATA SOURCE MANAGEMENT</span>
          <h2 id="f1-release-discovery-title">F1DB release discovery</h2>
          <p>
            Check the official F1DB release and compare it with your local
            historical library.
          </p>
        </div>
      </div>

      <div className="f1-release-discovery-intro">
        <div>
          <span className="f1-release-eyebrow">UPSTREAM PROVIDER</span>
          <strong>F1DB · Historical Formula 1 data</strong>
          <p>
            Release metadata is retrieved by Apexory&apos;s native Rust
            service. Checking for updates does not download the database.
          </p>
        </div>

        <button
          type="button"
          className="secondary-action f1-release-check-button"
          onClick={() => void checkForLatestRelease()}
          disabled={checking || installing}
        >
          {checking ? (
            <LoaderCircle size={15} className="spinning-icon" />
          ) : (
            <RefreshCw size={15} />
          )}

          {checking ? "Checking release..." : "Check for latest release"}
        </button>
      </div>

      {(libraryError || libraryStatus?.initializationError) && (
        <div
          className="f1-release-message f1-release-message-warning"
          role="alert"
        >
          <AlertCircle size={16} />
          <span>
            Local F1 library:{" "}
            {libraryError ?? libraryStatus?.initializationError}
          </span>
        </div>
      )}

      {releaseError && (
        <div
          className="f1-release-message f1-release-message-error"
          role="alert"
        >
          <AlertCircle size={16} />
          <span>{releaseError}</span>
        </div>
      )}

      {installError && (
        <div
          className="f1-release-message f1-release-message-error"
          role="alert"
        >
          <AlertCircle size={16} />
          <span>{installError}</span>
        </div>
      )}

      {!release && !checking && !releaseError && (
        <div className="f1-release-empty" role="status">
          <span className="f1-release-empty-mark">
            <RefreshCw size={17} />
          </span>

          <div>
            <strong>Release not checked yet</strong>
            <p>
              Check when you&apos;re ready. Apexory will contact GitHub only
              after you select the button above.
            </p>
          </div>
        </div>
      )}

      {checking && (
        <div
          className="f1-release-loading"
          role="status"
          aria-live="polite"
        >
          <LoaderCircle size={18} className="spinning-icon" />
          <span>
            Retrieving the latest stable F1DB release and checksum manifest...
          </span>
        </div>
      )}

      {release && installationState && (
        <div className="f1-release-result">
          <div className="f1-release-result-heading">
            <div>
              <span className="f1-release-eyebrow">
                LATEST STABLE RELEASE
              </span>
              <h3>{release.version}</h3>
              <p>{release.releaseName}</p>
            </div>

            <span
              className={`f1-release-state f1-release-state-${installationState.tone}`}
            >
              <span />
              {installationState.label}
            </span>
          </div>

          <div className="f1-release-metrics">
            <div>
              <span>ARCHIVE SIZE</span>
              <strong>{formatBytes(release.archiveSizeBytes)}</strong>
            </div>

            <div>
              <span>PUBLISHED</span>
              <strong>{formatDate(release.publishedAt)}</strong>
            </div>

            <div>
              <span>LOCAL LIBRARY</span>
              <strong>
                {libraryLoading
                  ? "Checking..."
                  : libraryStatus?.f1dbInstalledVersion ?? "Not installed"}
              </strong>
            </div>
          </div>

          <div className="f1-release-installation-state">
            {installationState.tone === "ready" ? (
              <CheckCircle2 size={16} />
            ) : (
              <Database size={16} />
            )}

            <span>{installationState.detail}</span>
          </div>

          {canInstall && (
            <div
              style={{
                display: "flex",
                justifyContent: "flex-end",
                marginTop: 18
              }}
            >
              <button
                type="button"
                className="secondary-action f1-release-check-button"
                onClick={() => void installSelectedRelease()}
                disabled={installing || checking || !canInstall}
              >
                {installing ? (
                  <LoaderCircle size={15} className="spinning-icon" />
                ) : (
                  <Download size={15} />
                )}

                {installing
                  ? "Installing release..."
                  : `Install ${release.version}`}
              </button>
            </div>
          )}

          {installing && installProgress && (
            <div
              className="f1-release-loading"
              role="status"
              aria-live="polite"
              style={{ marginTop: 16 }}
            >
              <LoaderCircle size={18} className="spinning-icon" />

              <div style={{ display: "grid", gap: 5 }}>
                <strong>{getProgressLabel(installProgress)}</strong>
                <span>{installProgress.message}</span>

                {installProgress.stage === "downloading" && (
                  <span>
                    {formatBytes(installProgress.downloadedBytes)} /{" "}
                    {formatBytes(installProgress.totalBytes)}
                    {installProgress.percent !== null
                      ? ` · ${installProgress.percent}%`
                      : ""}
                  </span>
                )}
              </div>
            </div>
          )}

          {installResult && (
            <div
              className="f1-release-installation-state"
              role="status"
              style={{ marginTop: 16 }}
            >
              <CheckCircle2 size={16} />

              <span>
                {installResult.alreadyImported
                  ? `${installResult.sourceVersion} was already installed and passed local validation.`
                  : `${installResult.sourceVersion} installed successfully. ${installResult.recordCount.toLocaleString()} records validated.`}
              </span>
            </div>
          )}

          <div className="f1-release-checksum">
            <div className="f1-release-checksum-heading">
              <ShieldCheck size={15} />
              <strong>Published SHA-256 checksum</strong>
              <span>AVAILABLE</span>
            </div>

            <code>{release.archiveSha256}</code>

            <p>
              The checksum is published by F1DB and cross-checked against
              GitHub&apos;s asset digest when available. The archive bytes are
              verified again during installation.
            </p>
          </div>

          <div className="f1-release-result-footer">
            <a
              href={release.releaseUrl}
              target="_blank"
              rel="noreferrer"
              className="f1-release-source-link"
            >
              View official F1DB release
              <ExternalLink size={13} />
            </a>

            <span>
              {lastCheckedAt
                ? `Checked ${formatDate(lastCheckedAt)}`
                : "Not checked in this session"}
            </span>
          </div>
        </div>
      )}

      <div className="f1-release-discovery-footer">
        <span>
          CC BY 4.0 · F1DB attribution retained with imported datasets
        </span>

        <span>
          {libraryLoading
            ? "Reading local library..."
            : libraryStatus?.databaseReady
              ? `Library schema v${libraryStatus.schemaVersion}`
              : "Local library unavailable"}
        </span>
      </div>
    </section>
  );
}