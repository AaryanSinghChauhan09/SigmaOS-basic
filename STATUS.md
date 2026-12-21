# SigmaOS-basic — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-basic` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Classic-BASIC interpreter (lexer/parser/evaluator) and sigmaos-basic runner for SigmaOS
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-basic` · Version `0.1.0` · Kind `-basic` · Category `dos`
- **Declared Maturity:** `implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 23 tests passing (cargo test); clippy -D warnings clean; fmt clean
- **Next Milestone:** Tracked under `## What's next` below
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 6 source file(s), 1606 non-empty LOC, 0 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `thiserror`
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-basic.git` · Last Commit: `6f6d680 (2026-12-08) docs: changelog — record real implementation work` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `basic-interpreter`, `sigmaos-basic`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (0, 0 unresolved):**
- None declared (`depends_on = []`).

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Gaming, Emulation & Real-Time Simulation)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Proton / Wine & Lutris (isolated prefixes & runtime layers); RetroArch (libretro core abstraction & deterministic frames); Bevy ECS (data-oriented Entity-Component-System).

- Separate fixed-timestep simulation logic from variable-rate rendering and platform input backends.
- Isolate per-title runtime prefixes, save data, and shader caches cleanly under XDG directories.
- Avoid frame-time spikes by pre-allocating hot-path pools and streaming assets asynchronously.
- Include deterministic simulation tick and input-mapping regression tests.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Maintain `cargo test` / CI green status and keep `COMPONENT.toml` & `wiki/` synced with fleet changes.

### 4.2 Architecture & Feature Roadmap (Gaming, Emulation & Real-Time Simulation)

1. Decouple fixed-timestep simulation from rendering/input backends with isolated XDG runtime prefixes (Proton/RetroArch/Bevy pattern).
2. Pre-allocate hot-path pools and add deterministic tick/input-mapping regression tests.
3. Integrate controller auto-detection and shader-cache management with SigmaOS desktop services.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `implemented`
- **Test evidence:** 23 tests passing (cargo test); clippy -D warnings clean; fmt clean
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
