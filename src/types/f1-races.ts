
export type RaceResultView = "race" | "qualifying" | "sprint";

export interface RaceExplorerContext {
  selectedYear: number | null;
  selectedRaceId: number | null;
  activeView: RaceResultView;
}

export interface RaceSeasonIndex {
  sourceVersion: string;
  seasons: RaceSeasonOption[];
}

export interface RaceSeasonOption {
  year: number;
  raceCount: number;
  completedRaceCount: number;
  sprintRaceCount: number;
}

export interface RaceSeasonCalendar {
  sourceVersion: string;
  year: number;
  races: RaceSummary[];
}

export interface RaceSummary {
  id: number;
  year: number;
  round: number;
  date: string;

  officialName: string;

  grandPrixId: string;
  grandPrixName: string;
  grandPrixFullName: string;
  grandPrixCountry: string | null;

  circuitId: string;
  circuitName: string;
  circuitFullName: string;
  placeName: string;
  circuitCountry: string | null;

  circuitType: string;
  direction: string;
  courseLength: number;
  turns: number;
  laps: number;
  distance: number;

  driversChampionshipDecider: boolean;
  constructorsChampionshipDecider: boolean;

  hasResults: boolean;
  resultCount: number;

  hasQualifying: boolean;
  qualifyingResultCount: number;

  hasSprint: boolean;
  sprintResultCount: number;

  winnerDriverId: string | null;
  winnerName: string | null;
  winnerConstructorId: string | null;
  winnerConstructorName: string | null;
}

export interface RaceWeekendDetail {
  sourceVersion: string;
  race: RaceSummary;
  raceResults: RaceResultEntry[];
  qualifyingResults: QualifyingResultEntry[];
  sprintResults: SprintResultEntry[];
}

export interface RaceResultEntry {
  positionDisplayOrder: number;
  positionNumber: number | null;
  positionText: string;

  driverNumber: string;
  driverId: string;
  driverName: string;
  abbreviation: string;

  constructorId: string;
  constructorName: string;

  laps: number | null;
  time: string | null;
  timePenalty: string | null;
  gap: string | null;
  gapLaps: number | null;
  points: number | null;

  gridPositionNumber: number | null;
  gridPositionText: string | null;
  positionsGained: number | null;
  pitStops: number | null;

  fastestLap: boolean;
  polePosition: boolean;
  driverOfTheDay: boolean;
  grandSlam: boolean;

  reasonRetired: string | null;
  sharedCar: boolean;
}

export interface QualifyingResultEntry {
  sessionType: string;

  positionDisplayOrder: number;
  positionNumber: number | null;
  positionText: string;

  driverNumber: string;
  driverId: string;
  driverName: string;
  abbreviation: string;

  constructorId: string;
  constructorName: string;

  time: string | null;
  q1: string | null;
  q2: string | null;
  q3: string | null;
  gap: string | null;
  laps: number | null;
}

export interface SprintResultEntry {
  positionDisplayOrder: number;
  positionNumber: number | null;
  positionText: string;

  driverNumber: string;
  driverId: string;
  driverName: string;
  abbreviation: string;

  constructorId: string;
  constructorName: string;

  laps: number | null;
  time: string | null;
  gap: string | null;
  gapLaps: number | null;
  points: number | null;

  gridPositionNumber: number | null;
  gridPositionText: string | null;
  positionsGained: number | null;
  reasonRetired: string | null;
}
