
export interface DriverRaceHighlight {
  raceId: number;
  year: number;
  round: number;
  date: string;
  eventName: string;
  constructorId: string | null;
  constructorName: string | null;
  qualifyingPosition: number | null;
  gridPosition: number | null;
  finishPosition: number | null;
  positionsGained: number | null;
  racePoints: number | null;
}

export interface DriverCareerHighlightsCoverage {
  grandPrixEvents: number;
  eventsWithQualifyingPosition: number;
  eventsWithGridPosition: number;
  eventsWithNumericFinish: number;
  eventsWithPoints: number;
  eventsWithPositionsGained: number;
}

export interface DriverCareerHighlights {
  sourceVersion: string;
  driverId: string;
  coverage: DriverCareerHighlightsCoverage;
  greatestRecoveries: DriverRaceHighlight[];
  highestPointsHauls: DriverRaceHighlight[];
  bestRaceFinishes: DriverRaceHighlight[];
  bestQualifyingResults: DriverRaceHighlight[];
}
