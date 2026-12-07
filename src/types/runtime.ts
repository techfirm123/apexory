
export interface RuntimeStatus {
  appVersion: string;
  databaseReady: boolean;
  schemaVersion: number;
  databaseSizeBytes: number;
  storageLocation: string;
}

export type RuntimeStatusState =
  | {
      status: "checking";
    }
  | {
      status: "ready";
      data: RuntimeStatus;
    }
  | {
      status: "error";
      message: string;
    };
