
export interface DriverEventPerformanceCoverage {
  totalEvents: number;
  eventsWithQualifying: number;
  eventsWithRaceResult: number;
  eventsWithGridPosition: number;
  hasQualifyingData: boolean;
  hasRaceResultData: boolean;
  hasGridPositionData: boolean;
}

export interface DriverEventPerformanceRecord {
  raceId: number;
  year: number;
  round: number;
  date: string;
  officialName: string;

  constructorId: string | null;
  constructorName: string | null;

  qualifyingPositionNumber: number | null;
  qualifyingPositionText: string | null;
  qualifyingTime: string | null;
  qualifyingQ1: string | null;
  qualifyingQ2: string | null;
  qualifyingQ3: string | null;
  qualifyingLaps: number | null;

  gridPositionNumber: number | null;
  gridPositionText: string | null;

  finishPositionNumber: number | null;
  finishPositionText: string | null;
  raceLaps: number | null;
  raceTime: string | null;
  racePoints: number | null;
  positionsGained: number | null;
  retirementReason: string | null;
}

export interface DriverEventPerformance {
  sourceVersion: string;
  driverId: string;
  coverage: DriverEventPerformanceCoverage;
  events: DriverEventPerformanceRecord[];
}
