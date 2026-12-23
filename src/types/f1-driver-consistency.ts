export interface DriverConsistencyOutcome {
  classification: string;
  count: number;
}

export interface DriverSeasonConsistency {
  year: number;
  grandPrixEntries: number;
  identifiableStarts: number;
  classifiedFinishes: number;
  nonClassifiedStarts: number;
  entriesWithoutStartEvidence: number;
  pointsScoringEvents: number;
  totalPoints: number;
  recordedRetirements: number;
  classifiedFinishRate: number | null;
  pointsScoringRate: number | null;
}

export interface DriverConsistency {
  sourceVersion: string;
  driverId: string;
  coverage: {
    grandPrixEntries: number;
    entriesWithLapData: number;
    entriesWithRetirementReason: number;
    entriesWithoutStartEvidence: number;
    seasonsWithRaceResults: number;
    hasGrandPrixData: boolean;
    hasSprintData: boolean;
  };
  overall: {
    identifiableStarts: number;
    classifiedFinishes: number;
    nonClassifiedStarts: number;
    entriesWithoutStartEvidence: number;
    pointsScoringEvents: number;
    totalPoints: number;
    podiums: number;
    wins: number;
    recordedRetirements: number;
    classifiedFinishRate: number | null;
    pointsScoringRate: number | null;
  };
  seasons: DriverSeasonConsistency[];
  nonClassifiedOutcomes: DriverConsistencyOutcome[];
  retirementReasons: DriverConsistencyOutcome[];
  sprint: {
    sprintEntries: number;
    pointsScoringEvents: number;
    totalPoints: number;
  };
}