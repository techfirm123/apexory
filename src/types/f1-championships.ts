
export interface ChampionshipSeasons {
  sourceVersion: string;
  seasons: ChampionshipSeasonOption[];
}

export interface ChampionshipSeasonOption {
  year: number;
  raceCount: number;
  driverEntries: number;
  constructorEntries: number;
  driverChampionRecorded: boolean;
  constructorChampionRecorded: boolean;
}

export interface ChampionshipDriverStanding {
  positionDisplayOrder: number;
  positionNumber: number | null;
  positionText: string;

  driverId: string;
  driverName: string;
  driverFullName: string;
  abbreviation: string;
  permanentNumber: string | null;
  nationality: string | null;
  constructorNames: string | null;

  points: number;
  championshipWon: boolean;

  raceStarts: number;
  raceWins: number;
  podiums: number;
  polePositions: number;
  fastestLaps: number;
}

export interface ChampionshipConstructorStanding {
  positionDisplayOrder: number;
  positionNumber: number | null;
  positionText: string;

  constructorId: string;
  constructorName: string;
  constructorFullName: string;
  country: string | null;

  engineManufacturerId: string;
  engineManufacturerName: string | null;

  points: number;
  championshipWon: boolean;

  raceStarts: number;
  raceWins: number;
  podiums: number;
  polePositions: number;
  fastestLaps: number;
}

export interface ChampionshipSeasonData {
  sourceVersion: string;
  year: number;
  raceCount: number;
  driverStandings: ChampionshipDriverStanding[];
  constructorStandings: ChampionshipConstructorStanding[];
}
