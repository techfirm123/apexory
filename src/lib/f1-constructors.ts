
import { invoke } from "@tauri-apps/api/core";

import type {
  ConstructorFilterOptions,
  ConstructorListRequest,
  ConstructorPage,
  ConstructorProfile
} from "../types/f1-constructors";

export function listF1DbConstructors(
  request: ConstructorListRequest
): Promise<ConstructorPage> {
  return invoke<ConstructorPage>("list_f1db_constructors", {
    request
  });
}

export function getF1DbConstructorFilterOptions():
  Promise<ConstructorFilterOptions> {
  return invoke<ConstructorFilterOptions>(
    "get_f1db_constructor_filter_options"
  );
}

export function getF1DbConstructor(
  constructorId: string
): Promise<ConstructorProfile> {
  return invoke<ConstructorProfile>("get_f1db_constructor", {
    constructorId
  });
}
