
import { invoke } from "@tauri-apps/api/core";

import type {
  DriverFilterOptions,
  DriverListRequest,
  DriverPage,
  DriverProfile
} from "../types/f1-drivers";

import type {
  DriverEventPerformance
} from "../types/f1-driver-performance";

export function listF1DbDrivers(
  request: DriverListRequest
): Promise<DriverPage> {
  return invoke<DriverPage>("list_f1db_drivers", {
    request
  });
}

export function getF1DbDriverFilterOptions(): Promise<DriverFilterOptions> {
  return invoke<DriverFilterOptions>("get_f1db_driver_filter_options");
}

export function getF1DbDriver(driverId: string): Promise<DriverProfile> {
  return invoke<DriverProfile>("get_f1db_driver", {
    driverId
  });
}

export function getF1DbDriverEventPerformance(
  driverId: string
): Promise<DriverEventPerformance> {
  return invoke<DriverEventPerformance>(
    "get_f1db_driver_event_performance",
    { driverId }
  );
}
