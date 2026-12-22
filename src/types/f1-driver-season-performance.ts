
export interface DriverSeasonPerformanceCoverage {
  totalSeasons: number;
  seasonsWithQualifying: number;
  seasonsWithRaceResults: number;
  seasonsWithGridPositions: number;
  seasonsWithConstructorData: number;
}

export interface DriverConstructorSeasonPerformance {
  constructorId: string;
  constructorName: string;
  qualifyingEvents: number;
  raceResultEvents: number;
  gridPositionEvents: number;
  averageQualifyingPosition: number | null;
  averageGridPosition: number | null;
  averageFinishPosition: number | null;
  averagePositionsGained: number | null;
  raceWins: number;
  podiums: number;
  points: number;
}

export interface DriverSeasonPerformanceRecord {
  year: number;
  championshipPosition: number | null;
  championshipPositionText: string | null;
  championshipWon: boolean;
  raceEntries: number;
  raceStarts: number;
  raceWins: number;
  podiums: number;
  points: number;
  polePositions: number;
  fastestLaps: number;
  qualifyingEvents: number;
  raceResultEvents: number;
  gridPositionEvents: number;
  averageQualifyingPosition: number | null;
  averageGridPosition: number | null;
  averageFinishPosition: number | null;
  averagePositionsGained: number | null;
  constructors: DriverConstructorSeasonPerformance[];
}

export interface DriverSeasonPerformance {
  sourceVersion: string;
  driverId: string;
  coverage: DriverSeasonPerformanceCoverage;
  seasons: DriverSeasonPerformanceRecord[];
}
