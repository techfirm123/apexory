import { invoke } from "@tauri-apps/api/core";

import type {
  F1DbImportResult,
  F1DbRelease,
  F1LibraryStatus
} from "../types/f1-library";

export function getF1LibraryStatus(): Promise<F1LibraryStatus> {
  return invoke<F1LibraryStatus>("get_f1_library_status");
}

export function getLatestF1DbRelease(): Promise<F1DbRelease> {
  return invoke<F1DbRelease>("get_latest_f1db_release");
}

export function installLatestF1Db(
  releaseVersion: string
): Promise<F1DbImportResult> {
  return invoke<F1DbImportResult>("import_f1db", {
    releaseVersion
  });
}

/**
 * Retained for the older, currently unmounted F1LibraryPanel.
 * With no version supplied, Rust resolves and installs the latest stable release.
 */
export function importF1Db(): Promise<F1DbImportResult> {
  return invoke<F1DbImportResult>("import_f1db", {
    releaseVersion: null
  });
}