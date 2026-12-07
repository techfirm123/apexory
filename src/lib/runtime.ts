
import { invoke } from "@tauri-apps/api/core";

import type { RuntimeStatus } from "../types/runtime";

export async function getRuntimeStatus(): Promise<RuntimeStatus> {
  return invoke<RuntimeStatus>("get_runtime_status");
}
