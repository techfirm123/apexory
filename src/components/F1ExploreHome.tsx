
import { useState } from "react";

import {
  ArrowRight,
  ArrowUpRight,
  CalendarDays,
  ChevronRight,
  Flag,
  History,
  MapPin,
  Trophy,
  Users
} from "lucide-react";

import F1HistoricalUniverse from "./F1HistoricalUniverse";
import F1ConstructorExplorer from "./F1ConstructorExplorer";
import F1ChampionshipExplorer from "./F1ChampionshipExplorer";
import F1CircuitExplorer from "./F1CircuitExplorer";
import F1CircuitProfile from "./F1CircuitProfile";
import F1RaceExplorerCircuitBridge from "./F1RaceExplorerCircuitBridge";

import {
  CircuitRaceNavigationProvider
} from "./F1CircuitNavigationContext";

import type { ChampionshipExplorerContext } from "./F1ChampionshipExplorer";
import type { RaceExplorerContext } from "../types/f1-races";

import "./f1-explore-home.css";
import "../f1-explore-navigation-context.css";
import "../f1-race-circuit-navigation.css";
import "../f1-explore-navigation-context.css";

type ExploreDestination =
  | "home"
  | "drivers"
  | "constructors"
  | "championships"
  | "races"
  | "circuits"
  | "circuit-race"
  | "circuit-profile";

type ExploreCategory = {
  id: ExploreDestination;
  title: string;
  description: string;
  eyebrow: string;
  icon: typeof Users;
  available: boolean;
};

const categories: ExploreCategory[] = [
  {
    id: "drivers",
    title: "Drivers",
    description: "Careers, rivalries, achievements and defining performances.",
    eyebrow: "THE PEOPLE",
    icon: Users,
    available: true
  },
  {
    id: "constructors",
    title: "Constructors",
    description: "Teams, engineering legacies and championship histories.",
    eyebrow: "THE TEAMS",
    icon: Trophy,
    available: true
  },
  {
    id: "championships",
    title: "Championships",
    description: "Title battles, season outcomes and the champions who shaped the sport.",
    eyebrow: "THE TITLES",
    icon: CalendarDays,
    available: true
  },
  {
    id: "races",
    title: "Races",
    description: "Grand Prix history, race weekends and defining moments.",
    eyebrow: "THE EVENTS",
    icon: Flag,
    available: true
  },
  {
    id: "circuits",
    title: "Circuits",
    description: "The venues, layouts and locations behind Formula 1 history.",
    eyebrow: "THE PLACES",
    icon: MapPin,
    available: true
  }
];

const initialRaceContext: RaceExplorerContext = {
  selectedYear: null,
  selectedRaceId: null,
  activeView: "race"
};

const initialChampionshipContext: ChampionshipExplorerContext = {
  selectedYear: null,
  activeView: "drivers"
};

export default function F1ExploreHome({
  onReturn
}: {
  onReturn: () => void;
}) {
  const [destination, setDestination] =
    useState<ExploreDestination>("home");

  const [returnDestination, setReturnDestination] =
    useState<ExploreDestination>("home");

  const [driverOpenedFromConstructor, setDriverOpenedFromConstructor] =
    useState(false);

  const [raceContext, setRaceContext] =
    useState<RaceExplorerContext>(initialRaceContext);

  const [championshipContext, setChampionshipContext] =
    useState<ChampionshipExplorerContext>(initialChampionshipContext);

  const [selectedDriverId, setSelectedDriverId] =
    useState<string | null>(null);

  const [selectedConstructorId, setSelectedConstructorId] =
    useState<string | null>(null);

  const [selectedCircuitId, setSelectedCircuitId] =
    useState<string | null>(null);

  const [circuitJourneyActive, setCircuitJourneyActive] =
    useState(false);

  const [circuitRaceJourneyActive, setCircuitRaceJourneyActive] =
    useState(false);

  const [circuitRaceReturnDestination, setCircuitRaceReturnDestination] =
    useState<"circuits" | "races">("circuits");

  function returnToExplore() {
    setDestination("home");
    setReturnDestination("home");
    setDriverOpenedFromConstructor(false);
    setSelectedDriverId(null);
    setSelectedConstructorId(null);
    setSelectedCircuitId(null);
    setCircuitJourneyActive(false);
    setCircuitRaceJourneyActive(false);
  }

  function leaveCircuitJourney() {
    setCircuitJourneyActive(false);
    setCircuitRaceJourneyActive(false);
    setSelectedCircuitId(null);
    setDestination("home");
    setReturnDestination("home");
    setSelectedDriverId(null);
    setSelectedConstructorId(null);
    setDriverOpenedFromConstructor(false);
  }

  function returnToOrigin() {
    setDestination(returnDestination);
    setSelectedDriverId(null);
    setSelectedConstructorId(null);
    setDriverOpenedFromConstructor(false);
  }

  function returnFromDriver() {
    if (driverOpenedFromConstructor) {
      setSelectedDriverId(null);
      setDriverOpenedFromConstructor(false);
      setDestination("constructors");
      return;
    }

    returnToOrigin();
  }

  function openDestination(nextDestination: ExploreDestination) {
    setSelectedDriverId(null);
    setSelectedConstructorId(null);
    setSelectedCircuitId(null);
    setDriverOpenedFromConstructor(false);

    if (nextDestination === "circuits") {
      setCircuitJourneyActive(true);
      setCircuitRaceJourneyActive(false);
    } else {
      setCircuitJourneyActive(false);
      setCircuitRaceJourneyActive(false);
    }

    setDestination(nextDestination);
  }

  function openCircuitRace(year: number, raceId: number) {
    setRaceContext({
      selectedYear: year,
      selectedRaceId: raceId,
      activeView: "race"
    });

    setCircuitRaceReturnDestination("circuits");
    setCircuitRaceJourneyActive(true);
    setDestination("circuit-race");
  }

  function openCircuitFromRace(circuitId: string) {
    if (!circuitJourneyActive) {
      setCircuitJourneyActive(true);
      setCircuitRaceJourneyActive(true);
      setCircuitRaceReturnDestination("races");
    }

    setSelectedCircuitId(circuitId);
    setDestination("circuit-profile");
  }

  function returnFromCircuitProfile() {
    setSelectedCircuitId(null);
    setDestination("circuit-race");
  }

  function returnFromCircuitRace() {
    if (circuitRaceReturnDestination === "races") {
      setCircuitJourneyActive(false);
      setCircuitRaceJourneyActive(false);
      setSelectedCircuitId(null);
      setDestination("races");
      return;
    }

    setDestination("circuits");
  }

  function openDriver(driverId: string) {
    if (destination === "constructors") {
      setDriverOpenedFromConstructor(true);
    } else {
      setReturnDestination(destination);
      setSelectedConstructorId(null);
      setDriverOpenedFromConstructor(false);
    }

    setSelectedDriverId(driverId);
    setDestination("drivers");
  }

  function openConstructor(constructorId: string) {
    setReturnDestination(destination);
    setSelectedConstructorId(constructorId);
    setSelectedDriverId(null);
    setDriverOpenedFromConstructor(false);
    setDestination("constructors");
  }

  const circuitNavigation = {
    onOpenRace: openCircuitRace,
    onOpenCircuit: openCircuitFromRace
  };

  if (circuitJourneyActive) {
    return (
      <CircuitRaceNavigationProvider value={circuitNavigation}>
        <div className="explore-navigation-shell">
          <div hidden={destination !== "circuits"}>
            <F1CircuitExplorer onReturn={leaveCircuitJourney} />
          </div>

          {circuitRaceJourneyActive && (
            <div hidden={destination !== "circuit-race"}>
              <F1RaceExplorerCircuitBridge
                key={`${raceContext.selectedYear ?? "auto"}-${raceContext.selectedRaceId ?? "none"}`}
                initialYear={raceContext.selectedYear}
                initialRaceId={raceContext.selectedRaceId}
                initialView={raceContext.activeView}
                onContextChange={setRaceContext}
                onReturn={returnFromCircuitRace}
                onOpenDriver={openDriver}
                onOpenConstructor={openConstructor}
                onOpenCircuit={openCircuitFromRace}
              />
            </div>
          )}

          {destination === "circuit-profile" && selectedCircuitId && (
            <F1CircuitProfile
              circuitId={selectedCircuitId}
              onBack={returnFromCircuitProfile}
            />
          )}

          {destination === "drivers" && (
            <F1HistoricalUniverse
              initialDriverId={selectedDriverId}
              onReturn={returnFromDriver}
            />
          )}

          {destination === "constructors" && (
            <F1ConstructorExplorer
              initialConstructorId={selectedConstructorId}
              onReturn={returnToOrigin}
              onOpenDriver={openDriver}
            />
          )}
        </div>
      </CircuitRaceNavigationProvider>
    );
  }

  if (destination === "drivers") {
    return (
      <F1HistoricalUniverse
        initialDriverId={selectedDriverId}
        onReturn={returnFromDriver}
      />
    );
  }

  if (destination === "constructors") {
    return (
      <div className="explore-standalone-entry">
        <F1ConstructorExplorer
          initialConstructorId={selectedConstructorId}
          onReturn={returnToOrigin}
          onOpenDriver={openDriver}
        />
      </div>
    );
  }

  if (destination === "championships") {
    return (
      <div className="explore-standalone-entry">
        <F1ChampionshipExplorer
          initialYear={championshipContext.selectedYear}
          initialView={championshipContext.activeView}
          onContextChange={setChampionshipContext}
          onReturn={returnToExplore}
          onOpenDriver={openDriver}
          onOpenConstructor={openConstructor}
        />
      </div>
    );
  }

  if (destination === "races") {
    return (
      <div className="explore-standalone-entry">
        <CircuitRaceNavigationProvider value={circuitNavigation}>
          <F1RaceExplorerCircuitBridge
            initialYear={raceContext.selectedYear}
            initialRaceId={raceContext.selectedRaceId}
            initialView={raceContext.activeView}
            onContextChange={setRaceContext}
            onReturn={returnToExplore}
            onOpenDriver={openDriver}
            onOpenConstructor={openConstructor}
            onOpenCircuit={openCircuitFromRace}
          />
        </CircuitRaceNavigationProvider>
      </div>
    );
  }

  return (
    <div className="page-content explore-home">
      <section className="explore-home-hero">
        <div className="explore-home-hero-copy">
          <button
            type="button"
            className="explore-back-link"
            onClick={onReturn}
          >
            <ArrowRight size={14} />
            DISCOVER
          </button>

          <div className="explore-home-eyebrow">
            <span />
            THE FORMULA 1 ARCHIVE
          </div>

          <h1>
            Follow the
            <br />
            <span>connections.</span>
          </h1>

          <p>
            Formula 1 is a story told through people, teams, places and
            moments. Choose a starting point and follow the history
            wherever it leads.
          </p>
        </div>

        <div className="explore-home-art" aria-hidden="true">
          <div className="explore-orbit explore-orbit-outer" />
          <div className="explore-orbit explore-orbit-middle" />
          <div className="explore-orbit explore-orbit-inner" />
          <div className="explore-orbit-core">
            <strong>F1</strong>
            <span>1950 — TODAY</span>
          </div>
          <span className="explore-orbit-label explore-orbit-label-one">
            PEOPLE
          </span>
          <span className="explore-orbit-label explore-orbit-label-two">
            RACING
          </span>
          <span className="explore-orbit-label explore-orbit-label-three">
            HISTORY
          </span>
        </div>

        <div className="explore-home-hero-foot">
          <span>ONE SPORT. MANY PERSPECTIVES.</span>
          <span>START WITH WHAT INTERESTS YOU.</span>
        </div>
      </section>

      <section
        className="explore-category-section"
        aria-labelledby="explore-category-title"
      >
        <div className="explore-section-heading">
          <div>
            <span className="explore-section-eyebrow">
              EXPLORE THE SPORT
            </span>
            <h2 id="explore-category-title">
              Where would you like to begin?
            </h2>
            <p>
              Every perspective reveals a different part of Formula 1.
            </p>
          </div>

          <span className="explore-section-index">
            01 / THE ARCHIVE
          </span>
        </div>

        <div className="explore-category-grid">
          {categories.map((category, index) => {
            const Icon = category.icon;

            return (
              <button
                type="button"
                className={`explore-category-card ${
                  category.available
                    ? "explore-category-card-available"
                    : "explore-category-card-disabled"
                }`}
                key={category.id}
                onClick={() => {
                  if (category.available) {
                    openDestination(category.id);
                  }
                }}
                disabled={!category.available}
                aria-label={
                  category.available
                    ? `Explore ${category.title}`
                    : `${category.title} explorer is not yet available`
                }
              >
                <div className="explore-category-topline">
                  <span>{String(index + 1).padStart(2, "0")}</span>
                  <ArrowUpRight size={16} />
                </div>

                <div className="explore-category-icon">
                  <Icon size={21} strokeWidth={1.6} />
                </div>

                <span className="explore-category-eyebrow">
                  {category.eyebrow}
                </span>

                <h3>{category.title}</h3>
                <p>{category.description}</p>

                <span className="explore-category-action">
                  {category.available
                    ? "OPEN EXPLORER"
                    : "COMING LATER"}
                  {category.available && <ChevronRight size={14} />}
                </span>
              </button>
            );
          })}
        </div>
      </section>

      <section className="explore-archive-entry">
        <div className="explore-archive-entry-art" aria-hidden="true">
          <div className="explore-archive-entry-ring" />
          <div className="explore-archive-entry-icon">
            <History size={34} strokeWidth={1.3} />
          </div>
        </div>

        <div className="explore-archive-entry-copy">
          <span className="explore-section-eyebrow">
            AVAILABLE EXPERIENCE
          </span>
          <h2>F1 Historical Universe</h2>
          <p>
            Open the historical driver archive and explore careers,
            achievements and the defining people in Formula 1.
          </p>

          <button
            type="button"
            className="explore-archive-entry-action"
            onClick={() => openDestination("drivers")}
          >
            ENTER THE DRIVER ARCHIVE
            <ArrowRight size={16} />
          </button>
        </div>

        <span className="explore-archive-entry-number">01</span>
      </section>

      <footer className="explore-home-footnote">
        <History size={15} />
        <span>
          Historical information is read from the locally installed F1DB
          dataset. Each available explorer uses its own historical records.
          Circuit directories, layout histories and profiles are being
          introduced as part of the circuit exploration experience.
        </span>
      </footer>
    </div>
  );
}
