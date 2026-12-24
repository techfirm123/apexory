
import { invoke } from "@tauri-apps/api/core";

import type {
  CircuitFilterOptions,
  CircuitListRequest,
  CircuitPage,
  CircuitProfile
} from "../types/f1-circuits";

export function listF1dbCircuits(
  request: CircuitListRequest = {}
): Promise<CircuitPage> {
  return invoke<CircuitPage>("list_f1db_circuits", {
    request
  });
}

export function getF1dbCircuitFilterOptions(): Promise<CircuitFilterOptions> {
  return invoke<CircuitFilterOptions>(
    "get_f1db_circuit_filter_options"
  );
}

export function getF1dbCircuit(
  circuitId: string
): Promise<CircuitProfile> {
  return invoke<CircuitProfile>("get_f1db_circuit", {
    circuitId
  });
}
