
import { createContext, useContext } from "react";

export interface CircuitRaceNavigation {
  onOpenRace: (year: number, raceId: number) => void;
}

const CircuitRaceNavigationContext =
  createContext<CircuitRaceNavigation | null>(null);

export const CircuitRaceNavigationProvider =
  CircuitRaceNavigationContext.Provider;

export function useCircuitRaceNavigation() {
  return useContext(CircuitRaceNavigationContext);
}
