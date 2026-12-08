export type DriverSortBy =
  | "name"
  | "wins"
  | "podiums"
  | "points"
  | "championships"
  | "poles"
  | "starts"
  | "fastest_laps";

export interface DriverListRequest {
  search?: string;
  nationalityId?: string;
  sortBy: DriverSortBy;
  sortDirection: "asc" | "desc";
  page: number;
  pageSize: number;
}

export interface DriverSummary {
  id: string;
  name: string;
  fullName: string;
  abbreviation: string;
  permanentNumber: string | null;
  dateOfBirth: string;
  nationality: string;
  nationalityId: string;

  championshipWins: number;
  raceStarts: number;
  raceWins: number;
  podiums: number;
  points: number;
  polePositions: number;
  fastestLaps: number;

  latestTeamNames: string | null;
  latestTeamSeason: number | null;
}

export interface DriverPage {
  sourceVersion: string;
  page: number;
  pageSize: number;
  totalCount: number;
  totalPages: number;
  items: DriverSummary[];
}

export interface DriverNationality {
  id: string;
  name: string;
  driverCount: number;
}

export interface DriverFilterOptions {
  sourceVersion: string;
  totalDrivers: number;
  championshipWinners: number;
  nationalities: DriverNationality[];
}

export interface DriverSeason {
  year: number;
  championshipPosition: number | null;
  championshipPositionText: string | null;
  raceEntries: number;
  raceStarts: number;
  raceWins: number;
  podiums: number;
  points: number;
  polePositions: number;
  fastestLaps: number;
  championshipWon: boolean;
}

export interface DriverTeamSeason {
  year: number;
  constructorId: string;
  constructorName: string;
  constructorFullName: string;
  role: string;
  rounds: string | null;
}

export interface DriverProfile {
  id: string;
  name: string;
  firstName: string;
  lastName: string;
  fullName: string;
  abbreviation: string;
  permanentNumber: string | null;
  gender: string;
  dateOfBirth: string;
  dateOfDeath: string | null;
  placeOfBirth: string;
  birthCountry: string | null;
  nationality: string | null;
  secondNationality: string | null;

  bestChampionshipPosition: number | null;
  bestStartingGridPosition: number | null;
  bestRaceResult: number | null;
  bestSprintRaceResult: number | null;

  championshipWins: number;
  raceEntries: number;
  raceStarts: number;
  raceWins: number;
  raceLaps: number;
  podiums: number;
  points: number;
  championshipPoints: number;
  polePositions: number;
  fastestLaps: number;
  sprintRaceStarts: number;
  sprintRaceWins: number;
  driverOfTheDay: number;
  grandSlams: number;

  seasons: DriverSeason[];
  teamHistory: DriverTeamSeason[];
}