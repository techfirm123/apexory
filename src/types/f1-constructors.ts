
export type ConstructorSortBy =
  | "name"
  | "championships"
  | "wins"
  | "podiums"
  | "points"
  | "poles"
  | "entries"
  | "fastest_laps";

export interface ConstructorListRequest {
  search?: string;
  countryId?: string;
  sortBy: ConstructorSortBy;
  sortDirection: "asc" | "desc";
  page: number;
  pageSize: number;
}

export interface ConstructorSummary {
  id: string;
  name: string;
  fullName: string;
  country: string;
  countryId: string;

  championshipWins: number;
  raceEntries: number;
  raceStarts: number;
  raceWins: number;
  oneAndTwoFinishes: number;
  raceLaps: number;
  podiums: number;
  podiumRaces: number;
  points: number;
  championshipPoints: number;
  polePositions: number;
  fastestLaps: number;
  sprintRaceStarts: number;
  sprintRaceWins: number;

  latestSeason: number | null;
  latestChampionshipPosition: number | null;
  latestChampionshipPositionText: string | null;
}

export interface ConstructorPage {
  sourceVersion: string;
  page: number;
  pageSize: number;
  totalCount: number;
  totalPages: number;
  items: ConstructorSummary[];
}

export interface ConstructorCountry {
  id: string;
  name: string;
  constructorCount: number;
}

export interface ConstructorFilterOptions {
  sourceVersion: string;
  totalConstructors: number;
  championshipWinners: number;
  countries: ConstructorCountry[];
}

export interface ConstructorSeason {
  year: number;
  championshipPosition: number | null;
  championshipPositionText: string | null;
  bestStartingGridPosition: number | null;
  bestRaceResult: number | null;
  bestSprintRaceResult: number | null;

  raceEntries: number;
  raceStarts: number;
  raceWins: number;
  oneAndTwoFinishes: number;
  raceLaps: number;
  podiums: number;
  podiumRaces: number;
  points: number;
  polePositions: number;
  fastestLaps: number;
  sprintRaceStarts: number;
  sprintRaceWins: number;
  championshipWon: boolean;
}

export interface ConstructorDriverAffiliation {
  year: number;
  driverId: string;
  driverName: string;
  driverFullName: string;
  abbreviation: string;
  permanentNumber: string | null;
  role: string;
  rounds: string | null;
}

export interface RelatedConstructor {
  constructorId: string;
  constructorName: string;
  yearFrom: number;
  yearTo: number | null;
  relationshipDirection: string;
}

export interface ConstructorProfile {
  id: string;
  name: string;
  fullName: string;
  country: string;

  bestChampionshipPosition: number | null;
  bestStartingGridPosition: number | null;
  bestRaceResult: number | null;
  bestSprintRaceResult: number | null;

  championshipWins: number;
  raceEntries: number;
  raceStarts: number;
  raceWins: number;
  oneAndTwoFinishes: number;
  raceLaps: number;
  podiums: number;
  podiumRaces: number;
  points: number;
  championshipPoints: number;
  polePositions: number;
  fastestLaps: number;
  sprintRaceStarts: number;
  sprintRaceWins: number;

  seasons: ConstructorSeason[];
  drivers: ConstructorDriverAffiliation[];
  relatedConstructors: RelatedConstructor[];
}
