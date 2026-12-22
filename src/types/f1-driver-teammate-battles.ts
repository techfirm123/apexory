export interface TeammateBattle {
  constructorId: string;
  constructorName: string;
  opponentDriverId: string;
  opponentDriverName: string;

  qualifyingWins: number;
  qualifyingLosses: number;
  qualifyingTies: number;
  qualifyingEvents: number;

  raceWins: number;
  raceLosses: number;
  raceTies: number;
  raceEvents: number;
}

export interface DriverTeammateBattles {
  sourceVersion: string;
  driverId: string;
  battles: TeammateBattle[];
}