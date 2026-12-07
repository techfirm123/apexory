
import {
  useCallback,
  useEffect,
  useState
} from "react";

import { getRuntimeStatus } from "../lib/runtime";

import type {
  RuntimeStatusState
} from "../types/runtime";

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  return String(error);
}

export function useRuntimeStatus() {
  const [state, setState] = useState<RuntimeStatusState>({
    status: "checking"
  });

  const refresh = useCallback(async () => {
    setState({
      status: "checking"
    });

    try {
      const result = await getRuntimeStatus();

      setState({
        status: "ready",
        data: result
      });
    } catch (error) {
      setState({
        status: "error",
        message: getErrorMessage(error)
      });
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return {
    state,
    refresh
  };
}
