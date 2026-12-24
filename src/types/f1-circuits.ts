
export interface CircuitListRequest {
  search?: string;
  countryId?: string;
  circuitType?: string;
  sortBy?: string;
  sortDirection?: "asc" | "desc";
  page?: number;
  pageSize?: number;
}

export interface CircuitSummary {
  id: string;
  name: string;
  fullName: string;
  previousNames: string | null;

  circuitType: string;
  direction: string;

  placeName: string;
  country: string;
  countryId: string;

  latitude: number;
  longitude: number;
  length: number;
  turns: number;

  totalRacesHeld: number;
  layoutCount: number;
  firstRaceYear: number | null;
  lastRaceYear: number | null;
}

export interface CircuitPage {
  sourceVersion: string;
  page: number;
  pageSize: number;
  totalCount: number;
  totalPages: number;
  items: CircuitSummary[];
}

export interface CircuitCountry {
  id: string;
  name: string;
  circuitCount: number;
}

export interface CircuitTypeOption {
  id: string;
  circuitCount: number;
}

export interface CircuitFilterOptions {
  sourceVersion: string;
  totalCircuits: number;
  countries: CircuitCountry[];
  circuitTypes: CircuitTypeOption[];
}

export interface CircuitLayoutSummary {
  id: string;
  effective: boolean;
  length: number;
  turns: number;
  raceCount: number;
  firstRaceYear: number | null;
  lastRaceYear: number | null;
}

export interface CircuitGrandPrixHistory {
  grandPrixId: string;
  grandPrixName: string;
  grandPrixFullName: string;
  raceCount: number;
  firstYear: number;
  lastYear: number;
  firstRaceDate: string;
  lastRaceDate: string;
}

export interface CircuitRaceHistory {
  id: number;
  year: number;
  round: number;
  date: string;

  grandPrixId: string;
  grandPrixName: string;
  grandPrixFullName: string;

  officialName: string;
  circuitLayoutId: string;

  courseLength: number;
  turns: number;
  laps: number;
  distance: number;
}

export interface CircuitProfile {
  sourceVersion: string;
  circuit: CircuitSummary;
  layouts: CircuitLayoutSummary[];
  grandPrixHistory: CircuitGrandPrixHistory[];
  raceHistory: CircuitRaceHistory[];
}
