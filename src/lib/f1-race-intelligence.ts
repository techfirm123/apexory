import { invoke } from "@tauri-apps/api/core";

import type { RaceIntelligence } from "../types/f1-race-intelligence";

export function getF1RaceIntelligence(
  raceId: number
): Promise<RaceIntelligence> {
  return invoke<RaceIntelligence>("get_f1_race_intelligence", {
    raceId
  });
}