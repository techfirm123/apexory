
import {
  useCallback,
  useEffect,
  useState
} from "react";

import {
  AlertCircle,
  CheckCircle2,
  Database,
  Download,
  ExternalLink,
  FileCheck2,
  LoaderCircle,
  RefreshCw,
  ShieldCheck
} from "lucide-react";

import {
  getF1LibraryStatus,
  importF1Db
} from "../lib/f1-library";

import type {
  F1LibraryStatus
} from "../types/f1-library";

function formatTimestamp(value: string | null): string {
  if (!value) {
    return "Not available";
  }

  const date = new Date(value);

  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
    timeStyle: "short"
  }).format(date);
}

export default function F1LibraryPanel() {
  const [status, setStatus] = useState<F1LibraryStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [importing, setImporting] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const refreshStatus = useCallback(async () => {
    setRefreshing(true);
    setError(null);

    try {
      setStatus(await getF1LibraryStatus());
    } catch (cause) {
      setError(
        cause instanceof Error ? cause.message : String(cause)
      );
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  }, []);

  useEffect(() => {
    void refreshStatus();
  }, [refreshStatus]);

  const imported =
    status?.f1dbInstalledVersion === "v2026.23.0" &&
    Boolean(status.f1dbSnapshotPath);

  const handleImport = async () => {
    setImporting(true);
    setError(null);
    setNotice(null);
    setConfirming(false);

    try {
      const result = await importF1Db();
      setStatus(await getF1LibraryStatus());

      setNotice(
        result.alreadyImported
          ? "This F1DB release is already installed and passed its integrity checks."
          : `F1DB ${result.sourceVersion} imported successfully.`
      );
    } catch (cause) {
      setError(
        cause instanceof Error ? cause.message : String(cause)
      );

      try {
        setStatus(await getF1LibraryStatus());
      } catch {
        // Keep the original import error visible.
      }
    } finally {
      setImporting(false);
    }
  };

  return (
    <section
      className="f1-library-panel"
      aria-labelledby="f1-library-title"
    >
      <div className="f1-library-heading">
        <div className="f1-library-heading-icon">
          <Database size={19} />
        </div>

        <div className="f1-library-heading-copy">
          <span className="panel-eyebrow">
            HISTORICAL DATA FOUNDATION
          </span>
          <h2 id="f1-library-title">F1 data library</h2>
          <p>
            Manage the local historical Formula 1 dataset used by Apexory.
          </p>
        </div>

        <button
          type="button"
          className="subtle-icon-button"
          onClick={() => void refreshStatus()}
          disabled={refreshing || importing}
          title="Refresh F1 library status"
          aria-label="Refresh F1 library status"
        >
          <RefreshCw
            size={15}
            className={refreshing ? "spinning-icon" : ""}
          />
        </button>
      </div>

      {loading ? (
        <div className="f1-library-loading">
          <LoaderCircle size={18} className="spinning-icon" />
          <span>Checking local F1 library...</span>
        </div>
      ) : (
        <>
          {status?.initializationError && (
            <div className="f1-library-error" role="alert">
              <AlertCircle size={16} />
              <span>{status.initializationError}</span>
            </div>
          )}

          <div className="f1-library-release">
            <div className="f1-library-release-top">
              <div>
                <span className="f1-library-release-eyebrow">
                  SELECTED HISTORICAL RELEASE
                </span>
                <strong>F1DB v2026.23.0</strong>
                <small>Published December 6, 2026</small>
              </div>

              <span
                className={`f1-library-state ${
                  imported ? "f1-library-state-ready" : ""
                }`}
              >
                <span />
                {imported ? "INSTALLED" : "NOT IMPORTED"}
              </span>
            </div>

            <div className="f1-library-release-meta">
              <span>
                <ShieldCheck size={14} />
                CC BY 4.0
              </span>
              <span>
                <FileCheck2 size={14} />
                SHA-256 verified
              </span>
              <span>
                <Database size={14} />
                SQLite snapshot
              </span>
            </div>

            <p className="f1-library-attribution">
              Formula 1 data sourced from F1DB and licensed under
              Creative Commons Attribution 4.0 International.
              Apexory stores the source attribution with the dataset.
            </p>

            <a
              className="f1-library-source-link"
              href="https://github.com/f1db/f1db/releases/tag/v2026.23.0"
              target="_blank"
              rel="noreferrer"
            >
              View official release
              <ExternalLink size={13} />
            </a>
          </div>

          {imported && status && (
            <div className="f1-library-installed">
              <div className="f1-library-installed-heading">
                <CheckCircle2 size={17} />
                <strong>Historical database installed</strong>
              </div>

              <div className="f1-library-metrics">
                <div>
                  <span>DATABASE VERSION</span>
                  <strong>{status.f1dbInstalledVersion}</strong>
                </div>
                <div>
                  <span>RECORDS ACROSS TABLES</span>
                  <strong>
                    {status.f1dbRecordCount?.toLocaleString() ?? "—"}
                  </strong>
                </div>
                <div>
                  <span>SUCCESSFUL IMPORTS</span>
                  <strong>{status.successfulImportCount}</strong>
                </div>
              </div>

              <div className="f1-library-detail">
                <span>Imported</span>
                <strong>{formatTimestamp(status.f1dbImportedAt)}</strong>
              </div>

              <div className="f1-library-path">
                <span>READ-ONLY SNAPSHOT LOCATION</span>
                <code>{status.f1dbSnapshotPath}</code>
              </div>

              {status.f1dbSnapshotSha256 && (
                <div className="f1-library-path">
                  <span>SNAPSHOT SHA-256</span>
                  <code>{status.f1dbSnapshotSha256}</code>
                </div>
              )}
            </div>
          )}

          {!imported && (
            <div className="f1-library-import-action">
              <div className="f1-library-import-copy">
                <strong>Import the historical F1 database</strong>
                <p>
                  Apexory will download the pinned release, verify its
                  checksum, validate the SQLite database and retain it
                  as a versioned read-only snapshot.
                </p>
              </div>

              {!confirming ? (
                <button
                  type="button"
                  className="primary-action"
                  onClick={() => setConfirming(true)}
                  disabled={!status?.databaseReady || importing}
                >
                  <Download size={15} />
                  Import F1DB
                  <span>v2026.23.0</span>
                </button>
              ) : (
                <div className="f1-library-confirm">
                  <strong>Confirm historical data import?</strong>
                  <p>
                    This downloads the approximately 16 MB release
                    archive from GitHub. The extracted database remains
                    local. Attribution will be retained under CC BY 4.0.
                  </p>

                  <div className="f1-library-confirm-actions">
                    <button
                      type="button"
                      className="secondary-action"
                      onClick={() => setConfirming(false)}
                      disabled={importing}
                    >
                      Cancel
                    </button>

                    <button
                      type="button"
                      className="primary-action"
                      onClick={() => void handleImport()}
                      disabled={importing}
                    >
                      {importing ? (
                        <>
                          <LoaderCircle
                            size={15}
                            className="spinning-icon"
                          />
                          Importing...
                        </>
                      ) : (
                        <>
                          <Download size={15} />
                          Confirm import
                        </>
                      )}
                    </button>
                  </div>
                </div>
              )}
            </div>
          )}

          {error && (
            <div className="f1-library-error" role="alert">
              <AlertCircle size={16} />
              <span>{error}</span>
            </div>
          )}

          {notice && (
            <div className="f1-library-success" role="status">
              <CheckCircle2 size={16} />
              <span>{notice}</span>
            </div>
          )}

          <div className="f1-library-footer">
            <span>{status?.registeredSourceCount ?? 0} registered sources</span>
            <span>{status?.datasetCount ?? 0} imported datasets</span>
            <span>{status?.importRunCount ?? 0} import runs</span>
          </div>
        </>
      )}
    </section>
  );
}
