import { createContext, useContext } from "react";

export type ExploreReturnLabel = "EXPLORE" | "F1 HISTORICAL UNIVERSE";

const ExploreReturnContext =
  createContext<ExploreReturnLabel>("F1 HISTORICAL UNIVERSE");

export const ExploreReturnProvider = ExploreReturnContext.Provider;

export function useExploreReturnLabel(): ExploreReturnLabel {
  return useContext(ExploreReturnContext);
}