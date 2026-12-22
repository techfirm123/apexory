
export interface DriverCareerMilestone {
  kind: string;
  label: string;
  year: number;
  date: string | null;
  round: number | null;
  raceId: number | null;
  eventName: string | null;
  constructorId: string | null;
  constructorName: string | null;
  result: string | null;
  points: number | null;
}

export interface DriverCareerInsights {
  sourceVersion: string;
  driverId: string;
  milestones: DriverCareerMilestone[];
}
