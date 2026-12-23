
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

import type {
  DriverTeammateBattles
} from "../types/f1-driver-teammate-battles";

import type {
  DriverSeasonPerformance
} from "../types/f1-driver-season-performance";

import type {
  DriverCareerInsights
} from "../types/f1-driver-career-insights";

import type {
  DriverConsistency
} from "../types/f1-driver-consistency";

import type {
  DriverCareerHighlights
} from "../types/f1-driver-highlights";

export function listF1DbDrivers(
  request: DriverListRequest
): Promise<DriverPage> {
  return invoke<DriverPage>("list_f1db_drivers", { request });
}

export function getF1DbDriverFilterOptions(): Promise<DriverFilterOptions> {
  return invoke<DriverFilterOptions>("get_f1db_driver_filter_options");
}

export function getF1DbDriver(driverId: string): Promise<DriverProfile> {
  return invoke<DriverProfile>("get_f1db_driver", { driverId });
}

export function getF1DbDriverEventPerformance(
  driverId: string
): Promise<DriverEventPerformance> {
  return invoke<DriverEventPerformance>(
    "get_f1db_driver_event_performance",
    { driverId }
  );
}

export function getF1DbDriverTeammateBattles(
  driverId: string
): Promise<DriverTeammateBattles> {
  return invoke<DriverTeammateBattles>(
    "get_f1db_driver_teammate_battles",
    { driverId }
  );
}

export function getF1DbDriverSeasonPerformance(
  driverId: string
): Promise<DriverSeasonPerformance> {
  return invoke<DriverSeasonPerformance>(
    "get_f1db_driver_season_performance",
    { driverId }
  );
}

export function getF1DbDriverCareerInsights(
  driverId: string
): Promise<DriverCareerInsights> {
  return invoke<DriverCareerInsights>(
    "get_f1db_driver_career_insights",
    { driverId }
  );
}

export function getF1DbDriverConsistency(
  driverId: string
): Promise<DriverConsistency> {
  return invoke<DriverConsistency>(
    "get_f1db_driver_consistency",
    { driverId }
  );
}

export function getF1DbDriverCareerHighlights(
  driverId: string
): Promise<DriverCareerHighlights> {
  return invoke<DriverCareerHighlights>(
    "get_f1db_driver_career_highlights",
    { driverId }
  );
}
