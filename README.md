
# Apexory

Personal Formula 1 Intelligence Centre.

Apexory is a local-first desktop application for Formula 1
exploration, research, analytics, strategy and simulation.

## Product direction

- Personal-first
- Desktop-first
- Local-first
- macOS initially
- Windows considered later
- Independently configurable installations

## Technology

- Tauri 2
- Rust
- React 19
- TypeScript
- Vite
- Tailwind CSS 4
- SQLite
- Lucide React

## Requirements

- Node.js 24
- pnpm 11
- Rust 1.100.1
- Xcode Command Line Tools
- macOS on Apple Silicon

## Install dependencies

```bash
pnpm install
```

## Run the desktop application

```bash
pnpm tauri dev
```

## Frontend type checking

```bash
pnpm typecheck
```

## Frontend production build

```bash
pnpm build
```

## Rust formatting

```bash
pnpm rust:fmt
```

## Rust tests

```bash
pnpm rust:test
```

## Rust linting

```bash
pnpm rust:clippy
```

## Build macOS application

```bash
pnpm tauri build
```

## Local database

The application stores its SQLite database in the
operating system's application support directory.

Database filename:

apexory.sqlite3

The frontend accesses native functionality through
typed Tauri commands.

React components must not access SQLite directly.

## Current milestone

APEXORY-001 — Desktop Foundation.

Implemented:

- Tauri desktop application shell
- React and TypeScript foundation
- Initial navigation
- Command palette
- Keyboard shortcuts
- Local runtime health check
- SQLite database initialization
- Initial schema migrations
- Application settings overview
- Basic automated Rust tests

## Not implemented yet

- F1 data integrations
- Championship information
- Telemetry processing
- Driver and constructor analytics
- Interactive circuits
- Strategy analysis
- Historical archive
- Local AI integration
- Cloud AI integration
- Simulation engine
- Team Principal career
- Workspace personalization
- Configuration import/export

These capabilities will be introduced through
separate, validated implementation milestones.

## Engineering principles

- Strong TypeScript typing
- Modular architecture
- Native integration through Rust
- Local-first data ownership
- Versioned database migrations
- Reliable persistence
- Automated testing
- Secure credential handling
- Performance-conscious rendering
- High-quality and intuitive UI/UX

## Product philosophy

Build for the joy of using it,
not for the obligation to ship it.
