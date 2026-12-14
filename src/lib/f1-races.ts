
import { invoke } from "@tauri-apps/api/core";

import type {
  RaceSeasonCalendar,
  RaceSeasonIndex,
  RaceWeekendDetail
} from "../types/f1-races";

export function getF1RaceSeasons(): Promise<RaceSeasonIndex> {
  return invoke<RaceSeasonIndex>("get_f1_race_seasons");
}

export function getF1RaceSeason(year: number): Promise<RaceSeasonCalendar> {
  return invoke<RaceSeasonCalendar>("get_f1_race_season", {
    year
  });
}

export function getF1RaceDetail(raceId: number): Promise<RaceWeekendDetail> {
  return invoke<RaceWeekendDetail>("get_f1_race_detail", {
    raceId
  });
}
