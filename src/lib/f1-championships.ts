
import { invoke } from "@tauri-apps/api/core";

import type {
  ChampionshipSeasonData,
  ChampionshipSeasons
} from "../types/f1-championships";

export function getF1ChampionshipSeasons(): Promise<ChampionshipSeasons> {
  return invoke<ChampionshipSeasons>("get_f1_championship_seasons");
}

export function getF1ChampionshipSeason(
  year: number
): Promise<ChampionshipSeasonData> {
  return invoke<ChampionshipSeasonData>("get_f1_championship_season", {
    year
  });
}
