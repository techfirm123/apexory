export interface RaceIntelligence {
  sourceVersion: string;
  raceId: number;
  coverage: RaceIntelligenceCoverage;
  pitStops: PitStopEvent[];
  fastestLaps: FastestLapRecord[];
  raceMovement: RaceMovementRecord[];
}

export interface RaceIntelligenceCoverage {
  pitStopEvents: number;
  driversWithPitStops: number;
  fastestLapRecords: number;
  raceMovementRecords: number;
  hasPitStopData: boolean;
  hasFastestLapData: boolean;
  hasRaceMovementData: boolean;
}

export interface PitStopEvent {
  positionDisplayOrder: number;
  stopNumber: number | null;
  lap: number | null;
  time: string | null;
  timeMillis: number | null;

  driverNumber: string;
  driverId: string;
  driverName: string;
  abbreviation: string;

  constructorId: string;
  constructorName: string;
}

export interface FastestLapRecord {
  positionDisplayOrder: number;
  positionNumber: number | null;
  positionText: string;

  driverNumber: string;
  driverId: string;
  driverName: string;
  abbreviation: string;

  constructorId: string;
  constructorName: string;

  lap: number | null;
  time: string | null;
  timeMillis: number | null;
  gap: string | null;
  gapMillis: number | null;
  interval: string | null;
  intervalMillis: number | null;
}

export interface RaceMovementRecord {
  positionDisplayOrder: number;

  finishPositionNumber: number | null;
  finishPositionText: string;

  gridPositionNumber: number | null;
  gridPositionText: string | null;

  positionsGained: number | null;

  reportedPitStops: number | null;
  recordedPitStopCount: number;

  driverNumber: string;
  driverId: string;
  driverName: string;
  abbreviation: string;

  constructorId: string;
  constructorName: string;
}