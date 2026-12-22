# AGENTS.md — THE CUBE (Act I: The Ashen Belfry)

Guide for coding agents working in `ambermage-rs`.

## Game Identity & Lore Invariants
- **Protagonist:** **The Cube** — a glossy block of ice in jet-black sunglasses who speaks **strictly in the third person** (`"The Cube"` / never `" I "`, `"I "`, `"I'm"`). Enforced by unit tests across both tablets and `ASHTON_SCENES`.
  - **Voice origin:** Corruption of Ice Cube's announcer lines in *Call of Duty: Black Ops* (e.g., `"Enemy picture of a ... inbound"` callouts), devolved into an upward-inflected, lovable himbo who says `"um"` and `"yeah"` a lot, frequently ends sentences with `"yeah?"` / `"uh yeah"`, and is a genuine **trans ally** who doesn't care what gender anyone is—he just admittedly has some trouble telling by sight (`"Um, hey little boy or girl, are you a boy or a girl? The Cube can't really tell, uh yeah."`). Never write him as mean-spirited or mocking.
- **Dynamic:** The Cube is a delusional superfan of *Prank'd* (offbrand *Punk'd*) who always thinks he's being pranked and asks Ashton to come out. **Ashton** (an ash man who used to host *Prank'd*) just wants to be left alone and insists there are no cameras.
- **Act I Scope:** Focus on **introducing character and mechanics** in 10 distinct multi-screen rooms—not cramming a full RPG/economy into Act I.
- **Target Platform:** **Steam (desktop keyboard/mouse + DualSense/Xbox)**. Mobile touch controls in `web/index.html` are intentionally left as-is for now.

## Architecture & Source of Truth
- **`levels/act1.ldtk` is authoritative** for room layout, dimensions (`pxWid`/`pxHei`), world map placement (`worldX`/`worldY`), `biome` & `room_kind` metadata (`fieldInstances`), IntGrid tiles, and entity placements.
  - All 10 rooms must have **0 overlaps**, and every `DoorLink` must be **strictly orthogonal with an exact `32px` (2-tile) gap** (enforced in `crates/cube-engine/src/lib.rs`).
  - Desktop builds support live **F5** hot-reload from `levels/act1.ldtk`.
  - Debug builds (`#[cfg(debug_assertions)]`) include **F7 / Shift+F7** room cycling, **F8** Frost Spikes toggle, and **F10** hitbox/velocity/barrier overlay.
- **Module Layout:** `cube-engine` splits simulation into `game/{mod,persistence,menus,physics,combat,dialogue}.rs` and rendering into `render/{mod,map,menus}.rs`.
- **Room Identifiers:** Prefer stable `WorldRoom::key` + `CubeGame::room_by_key(&str)` over brittle `usize` room indices (`cur == 3`, `rooms[8]`).
- **Door System:** Rooms use `doors: Vec<DoorLink>` (supporting multiple exits per wall with independent `gate_flag`s and explicit `(target_room, spawn_x, spawn_y)`).
- **Dialogue:** Ashton encounters live in the declarative `ASHTON_SCENES` table in `crates/cube-engine/src/game/dialogue.rs`, keyed by `room_key` and `AshtonCond`.
- **Saves:** `cube-engine` has **zero external dependencies**. `MetaSave` defaults to extensible `cube3;` key=value saves with `named_flags: BTreeSet<String>` and remains backwards-compatible with legacy `cube2` CSV.
- **Soft-lock rule:** Both ends of `cooling_flue` (`R7 ↔ R8` and `R3 ↔ R8`) stay gated on `Some(1)` until **Kiln Warden** falls and unlocks **Frost Spikes**.

## Core Physics & Visual Rules
- **Controls (Face Diamond):** **Jump** (`Cross` / `A` / `Z`), **Slick** (`Square` / `X` / `Shift` — hold to freeze glossy and preserve momentum across slopes/floors/jumps), **Dash / Aimed Launch** (`Circle` / `B` / `R1` / `R2` / `X` — tap = Ice Tackle, hold = 360° Aimed Launch once `aim_launch` power is unlocked), **Frost Spikes** (`Triangle` / `Y` / `L1` / `L2` / `C`). Flowing out of a grounded Dash or jumping out of one (wavedash) preserves momentum.
- **Aim Preview Parity:** Live physics and `simulate_aim_preview` MUST share pure helpers:
  - `CubeGame::reflect_prism` (45° cyan crystalline Prisms, tiles `4`/`5`)
  - `CubeGame::compute_ice_kicker` (timber-and-brass ski-jump ramps, tiles `6`/`7` — run **before** `resolve_x` and clear ramp lip!)
  - `CubeGame::compute_bell_bounce` (momentum-preserving upward/forward vaults — avoid radial pinball knockback!)
- **Visual Readability:** Keep **Ice Kickers** warm timber/brass with gold chevrons, visually distinct from **cool cyan glassy 45° Prisms**. Doorways leading to a Cryo Font emit drifting cyan mist + a pulsing Font diamond emblem.

## Build, Test & Deploy
- **Engine tests (primary check):** `cargo test -p cube-engine --quiet`
  - Note: on headless Linux VMs without `libasound2-dev`, `cargo check --workspace` fails on `alsa-sys` in `cube-app`. That is an environment dependency, not a code error.
- **Web / GitHub Pages:** `.github/workflows/pages.yml` builds `cube-web` (`wasm32-unknown-unknown`), stages `web/cube_web.wasm` + `web/sfx/*.wav`, and deploys `web/` to the existing **`gh-pages`** branch (`build_type: legacy`) on pushes to `master` or `act1-redesign`. Bump `WASM_URL` query string in `web/index.html` when publishing notable web builds.
- **Do not commit** `target/`, `web/*.wasm`, or `web/sfx/` (all gitignored).
