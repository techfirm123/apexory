export interface F1LibraryStatus {
  databaseReady: boolean;
  schemaVersion: number;
  databaseSizeBytes: number;
  databasePath: string;
  storageLocation: string;

  registeredSourceCount: number;
  enabledSourceCount: number;

  datasetCount: number;
  importRunCount: number;
  successfulImportCount: number;
  lastSuccessfulImportAt: string | null;

  f1dbInstalledVersion: string | null;
  f1dbSnapshotPath: string | null;
  f1dbRecordCount: number | null;
  f1dbSnapshotSha256: string | null;
  f1dbImportedAt: string | null;

  initializationError: string | null;
}

export interface F1DbImportResult {
  datasetId: string;
  sourceVersion: string;
  snapshotPath: string;
  snapshotSha256: string;
  archiveSha256: string;
  fileSizeBytes: number;
  recordCount: number;
  importRunId: number | null;
  alreadyImported: boolean;
}

export interface F1DbRelease {
  sourceId: string;
  version: string;
  releaseName: string;
  publishedAt: string;
  releaseUrl: string;
  archiveName: string;
  archiveUrl: string;
  archiveSizeBytes: number;
  archiveSha256: string;
}

export interface F1DbImportProgress {
  version: string;
  stage: string;
  percent: number | null;
  downloadedBytes: number;
  totalBytes: number;
  message: string;
}