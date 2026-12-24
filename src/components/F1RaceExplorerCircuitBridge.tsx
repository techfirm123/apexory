
import {
  useCallback,
  useEffect,
  useRef,
  useState
} from "react";
import { createPortal } from "react-dom";
import { ArrowUpRight } from "lucide-react";
import type { ComponentProps } from "react";

import F1RaceExplorer from "./F1RaceExplorer";
import { getF1RaceDetail } from "../lib/f1-races";
import type { RaceExplorerContext } from "../types/f1-races";

type F1RaceExplorerCircuitBridgeProps =
  ComponentProps<typeof F1RaceExplorer> & {
    onOpenCircuit: (circuitId: string) => void;
  };

export default function F1RaceExplorerCircuitBridge({
  onOpenCircuit,
  onContextChange,
  initialRaceId,
  ...raceExplorerProps
}: F1RaceExplorerCircuitBridgeProps) {
  const hostRef = useRef<HTMLDivElement | null>(null);

  const [target, setTarget] = useState<HTMLElement | null>(null);
  const [selectedRaceId, setSelectedRaceId] =
    useState<number | null>(initialRaceId);
  const [circuitId, setCircuitId] = useState<string | null>(null);
  const [circuitName, setCircuitName] = useState("");

  const handleContextChange = useCallback(
    (context: RaceExplorerContext) => {
      setSelectedRaceId(context.selectedRaceId);
      onContextChange(context);
    },
    [onContextChange]
  );

  useEffect(() => {
    setSelectedRaceId(initialRaceId);
  }, [initialRaceId]);

  useEffect(() => {
    let active = true;

    setCircuitId(null);
    setCircuitName("");

    if (selectedRaceId === null) {
      return () => {
        active = false;
      };
    }

    void getF1RaceDetail(selectedRaceId)
      .then((detail) => {
        if (!active) {
          return;
        }

        setCircuitId(detail.race.circuitId);
        setCircuitName(detail.race.circuitFullName);
      })
      .catch(() => {
        if (active) {
          setCircuitId(null);
          setCircuitName("");
        }
      });

    return () => {
      active = false;
    };
  }, [selectedRaceId]);

  useEffect(() => {
    const host = hostRef.current;

    if (!host) {
      return;
    }

    const findTarget = () => {
      const nextTarget = host.querySelector<HTMLElement>(
        ".race-track-stats-heading > div"
      );

      setTarget((current) =>
        current === nextTarget ? current : nextTarget
      );
    };

    findTarget();

    const observer = new MutationObserver(findTarget);

    observer.observe(host, {
      childList: true,
      subtree: true
    });

    return () => observer.disconnect();
  }, []);

  return (
    <div ref={hostRef}>
      <F1RaceExplorer
        {...raceExplorerProps}
        initialRaceId={initialRaceId}
        onContextChange={handleContextChange}
      />

      {target &&
        circuitId &&
        createPortal(
          <button
            type="button"
            className="race-circuit-profile-link"
            onClick={() => onOpenCircuit(circuitId)}
            aria-label={`Open ${circuitName} circuit profile`}
          >
            EXPLORE CIRCUIT PROFILE
            <ArrowUpRight size={13} />
          </button>,
          target
        )}
    </div>
  );
}
