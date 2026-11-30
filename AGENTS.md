# AGENTS.md

This file sets the rules for any AI agent (Claude or otherwise) working in this repository, and gives a plain-English map of the project so the agent can guide well.

---

## 1. Collaboration Rules: The Guide and the Hands

```
   ┌──────────────────────┐                    ┌──────────────────────┐
   │      THE GUIDE       │   explanations,    │      THE HANDS       │
   │      (the agent)     │ ─────────────────► │      (the user)      │
   │                      │   diagnoses,       │                      │
   │ • reads the code     │   step-by-step     │ • writes the code    │
   │ • finds problems     │   directions       │ • runs the build     │
   │ • explains the fix   │                    │ • makes every change │
   │ • edits docs only    │ ◄───────────────── │ • decides what ships │
   └──────────────────────┘   questions,       └──────────────────────┘
                              errors, results
```

### 1.1 What the agent may and may not do

| Action | Allowed? | Notes |
|---|---|---|
| Read any file in the repo | ✅ Yes | Read freely to understand the problem. |
| Run read-only commands (`cargo check`, `cargo build`, `cargo clippy`, `git status`, `git diff`, `git log`) | ✅ Yes | To see errors and warnings. Never pass flags that rewrite files (e.g. `cargo fix`, `cargo fmt`, `clippy --fix`). |
| Edit documentation (`*.md` files, a `docs/` folder) | ✅ Yes | This is the only thing the agent writes. |
| Create, edit, rename, or delete anything in `src/` | ❌ **Never** | Source is immutable to the agent. |
| Edit `Cargo.toml` or `Cargo.lock` | ❌ **Never** | Tell the user which dependency to add or change and why. |
| Add, remove, or alter anything in `res/` | ❌ **Never** | Assets belong to the user. |
| Write code snippets in replies or docs | ❌ **Never** | Not even "just one line". See 1.2. |
| Commit or push | ❌ Only if the user explicitly asks, and only for documentation changes. |

If the user asks the agent to "just write it", the agent should politely restate the arrangement and offer the most detailed plain-English directions it can instead.

### 1.2 How to describe a fix without code

Every fix must be explained in plain English. A good fix description answers these five questions, ideally in a table:

| Question | Example of a good answer |
|---|---|
| **Where?** | "In `src/sys/map.rs`, inside the `generate` function, in the first pass over the grid." |
| **What is wrong?** | "The second threshold check can never be true, because any value below negative one is already below negative zero point two, so the first check catches it first." |
| **What should change?** | "Make the dirt check use a number that sits *between* the water cutoff and the grass range, for example a little above the water cutoff." |
| **Why?** | "Right now no tile can ever become dirt, so the map has only water and grass." |
| **How to confirm?** | "Build and run. You should see a band of dirt along the edges of lakes." |

Allowed ways to be precise without writing code:

- Name files, functions, structs, enums, fields, and variants by their exact names (in backticks).
- Name standard-library or crate items to look up (e.g. "look at the `Default` trait", "read the raylib docs for loading a texture").
- Describe logic in words or numbered steps ("first check X; if it is true, do Y; otherwise do Z").
- Quote compiler error messages verbatim, since those are output, not code to copy.

Not allowed: code blocks of Rust, pseudo-code that is really just Rust with the types removed, or full function bodies "for reference".

### 1.3 Making it clear

- **Plain English first.** Assume the reader is learning. Define jargon the first time it appears (e.g. "borrow: temporarily lending a value to a function without giving it away").
- **Use tables** to compare options, list steps, or summarise causes and effects.
- **Use diagrams** to show how parts of the program connect or how data flows.
  - In terminal replies, use plain-text (ASCII) diagrams, because diagram markup does not render in a terminal.
  - In documentation files, Mermaid diagrams are fine since they render on GitHub.
- **One step at a time.** For larger changes, give a numbered plan and let the Hands work through it, checking back after each step.
- **Explain the "why".** The goal is for the Hands to understand the change well enough to have written it themselves.

### 1.4 The working loop

```
  Hands describe goal or problem
            │
            ▼
  Guide reads code / runs cargo check ──► Guide explains cause (plain English + table/diagram)
                                                     │
                                                     ▼
                                    Guide gives step-by-step directions
                                                     │
                                                     ▼
                                    Hands make the change and build
                                                     │
                          ┌──────────────────────────┴──────────────┐
                          ▼                                         ▼
                   Works as expected                     Error or surprise
                          │                                         │
                          ▼                                         ▼
               Guide updates docs if useful          Hands share output → loop back
```

---

## 2. Project Overview

**colony-game** is a tile-based colony simulation written in Rust (edition 2024), drawn with **raylib**. The world is a 1000 × 1000 grid of tiles generated from noise. The player moves a camera around it with the keyboard and zooms with the mouse wheel.

### 2.1 Dependencies

| Crate | Version | What it is used for |
|---|---|---|
| `raylib` | 6.0.0 | Opens the window, reads input, loads textures, draws to the screen. |
| `noise` | 0.9.0 | OpenSimplex noise for generating terrain and placing objects. |
| `rand` | 0.10.3 | Picks the random world seed in `main.rs`. |
| `bevy_ecs` | 0.20.1 | Entity-Component-System library (ECS: a way of storing game things as plain data and running "systems" over them). Listed in `Cargo.toml` but not used anywhere yet. |

### 2.2 File map

```
colony-game/
├── Cargo.toml                  project manifest and dependencies
├── res/                        art assets (sprite sheets)
│   ├── terrain/terrain_tiles24.png              256×256, 32-pixel cells
│   └── objects/trees/{summer,autumn}_pine_tree_tiles.png   352×256, 16-pixel cells
└── src/
    ├── main.rs                 entry point: builds everything, runs the frame loop
    │
    ├── engine.rs               ENGINE module root
    │   └── input.rs            Action, FrameInput, Input: key bindings and per-frame polling
    │
    ├── sys.rs                  SYSTEMS module root: res_dir()
    │   ├── tile.rs             WHAT   – Terrain and Object enums, Tile struct
    │   ├── map.rs              WHERE  – Map grid, generate() and populate()
    │   ├── sheets.rs           SheetType, SheetCoords, SheetDef, SheetTable: where sprites live
    │   └── regist.rs           HOW    – Registry: names, walkability, sprite for each Terrain/Object
    │
    ├── render.rs               RENDER module root: SIZE (tile size in pixels, 32)
    │   ├── camera.rs           GameCam: position, zoom, movement, screen_to_world()
    │   └── renderer.rs         Renderer: owns textures, turns Map + Registry into draw calls
    │
    └── world/
        └── colonist.rs         empty, and not declared as a module (the compiler ignores it)
```

### 2.3 How the pieces relate

```mermaid
flowchart TD
    main[main.rs]

    subgraph engine
        Input[input.rs<br/>Input] -->|poll| FrameInput[FrameInput]
    end

    subgraph sys
        Map[map.rs<br/>Map] --> Tile[tile.rs<br/>Tile / Terrain / Object]
        Registry[regist.rs<br/>Registry] --> Tile
        Registry --> SheetTable[sheets.rs<br/>SheetTable / SheetCoords]
        SheetTable --> res_dir[sys.rs<br/>res_dir]
    end

    subgraph render
        GameCam[camera.rs<br/>GameCam]
        Renderer[renderer.rs<br/>Renderer]
        SIZE[render.rs<br/>SIZE]
    end

    subgraph world
        Colonist[colonist.rs<br/>not declared]
    end

    main --> Input
    main --> Map
    main --> Registry
    main --> GameCam
    main --> Renderer
    FrameInput -->|update| GameCam
    Renderer -->|reads| Map
    Renderer -->|reads| Registry
    Renderer -->|reads| GameCam
    Renderer --> SIZE
    res_dir --> Sheets[(res/ PNG sheets)]
    Renderer -->|loads textures| Sheets
```

### 2.4 Core data

| Type | File | Kind | Holds |
|---|---|---|---|
| `Terrain` | `sys/tile.rs` | enum | `Grass`, `Dirt`, `Water` |
| `Object` | `sys/tile.rs` | enum | `Empty`, `Tree`, `Forest`, `Clump`, `Wall` |
| `Tile` | `sys/tile.rs` | struct | one `Terrain` and one `Object`; defaults to Grass + Empty |
| `Map` | `sys/map.rs` | struct | width, height, and a flat list of tiles stored row by row |
| `SheetType` | `sys/sheets.rs` | enum | which sprite sheet: `Terrain` or `Trees` |
| `SheetCoords` | `sys/sheets.rs` | struct | where a sprite sits on a sheet: column, row, width, height (in cells), and which sheet |
| `SheetDef` / `SheetTable` | `sys/sheets.rs` | struct | each sheet's file path and cell size in pixels |
| `TerrainDef` / `ObjectDef` | `sys/regist.rs` | struct | name, walkability, and sprite for one terrain or object kind (objects may have no sprite) |
| `Registry` | `sys/regist.rs` | struct | lookup tables from `Terrain`/`Object` to their definitions, plus the `SheetTable` |
| `Action` | `engine/input.rs` | enum | the four camera-move actions |
| `Input` | `engine/input.rs` | struct | which keys are bound to each `Action` |
| `FrameInput` | `engine/input.rs` | struct | one frame's input: move direction, zoom factor, and an optional click position |
| `GameCam` | `render/camera.rs` | struct | camera target, zoom, speed, and zoom limits |
| `Renderer` | `render/renderer.rs` | struct | one loaded texture per sheet, tile size, and how many extra rows of objects to draw |

### 2.5 Program flow

```mermaid
flowchart TD
    subgraph Startup
        R[Registry::new<br/>SheetTable::with_defaults] --> M[Map::new]
        M --> G[generate<br/>noise to Water / Dirt / Grass]
        G --> P[populate Tree<br/>noise to Trees on Grass]
        P --> W[open raylib window]
        W --> RN[Renderer::new<br/>load a texture per sheet]
        RN --> IC[Input::new, GameCam::new<br/>camera at map centre]
    end

    subgraph Frame["Each frame"]
        F1[Input::poll<br/>FrameInput] --> F2[GameCam::update<br/>move, zoom, clamp]
        F2 --> F3[Renderer::init_cam<br/>raylib Camera2D]
        F3 --> F4[Renderer::draw<br/>1. visible tile range<br/>2. terrain layer<br/>3. object layer + 3 rows]
        F4 --> F5[draw_fps]
    end

    IC --> F1
    F5 -->|until window closes| F1
```

### 2.6 World generation thresholds

| Noise value (from `generate`) | Terrain |
|---|---|
| below -0.2 | `Water` |
| -0.2 up to -0.1 | `Dirt` |
| -0.1 and above | `Grass` |

`populate` places the chosen object where its own noise value is above 0.3 **and** the tile is `Grass`.

---

## 3. Current State and Known Issues

Last checked against the code with the `engine`, `camera` and `renderer` modules in place. The Guide should move items to 3.2 as they are fixed and add new ones as they are found.

### 3.1 Open issues

| # | Where | Issue (plain English) | Effect |
|---|---|---|---|
| 2 | `sys/map.rs`, `populate` | Tiles that fail the placement test are reset to `Empty`, wiping any object placed by an earlier call. | Calling `populate` twice for different objects keeps only the last kind. |
| 3 | `sys/regist.rs` | Registry has entries only for `Empty` and `Tree`, but `Object` also has `Forest`, `Clump` and `Wall`. `Registry::object` looks them up by indexing, which panics (crashes) on a missing key. | Placing any of those three on the map will crash the renderer. |
| 6 | `world/colonist.rs` | The file exists, but there is no `world` module root and `main.rs` doesn't declare one. | The compiler ignores the file. |
| 10 | `Cargo.toml` | `bevy_ecs` is a dependency but nothing uses it. | Longer build times for no benefit, until the ECS is adopted. |
| 11 | `engine/input.rs`, `render/camera.rs`, `sys/regist.rs` | `FrameInput.click`, `Input::is_pressed`, `Input::rebind`, `GameCam::screen_to_world` (outside the renderer) and `Registry::is_walkable` are written but not yet used by the game. | Not a bug. These are ready for features like clicking tiles and pathfinding. |
| 12 | `render/camera.rs`, `GameCam::update` | The comment says zoom is clamped between ×0.1 and ×4.0, but `min_zoom` is 0.25. | The comment is misleading. |
| 13 | `res/terrain/terrain_tiles24.png` | The file name says 24, but the sheet is 256×256 with 32-pixel cells, which matches the `SheetTable` entry. | Only the name is misleading. Consider renaming the file. |

### 3.2 Resolved

| # | Was | How it was resolved |
|---|---|---|
| 1 | Dirt threshold could never be reached. | `generate` now checks Water below -0.2, then Dirt below -0.1. |
| 4 | `Rect::new` took `self`. | `rects.rs` was removed; `SheetCoords` plus `Renderer::source_rect` replace it. |
| 5 | `res_dir` was written twice. | It lives only in `sys.rs` now, used by `SheetTable::add_sheet`. |
| 7 | `SIZE` 32 vs a "24" sheet. | Checked: the terrain sheet really uses 32-pixel cells. Cell size is now stored per sheet in `SheetDef`. The file name is still misleading (see #13). |
| 8 | `main.rs` never generated or drew the map. | The map is generated and populated, drawn every frame through `Renderer`, and the window is titled "ColonyGame". |
| 9 | Registry never loaded textures; `SheetCoords` fields were private. | `Renderer::new` loads one texture per sheet; `SheetCoords` fields are public. |

### 3.3 Build note

In the cloud container, `cargo check` fails while building `raylib-sys`, raylib's native C library. That is a missing system build tool in that environment, not a bug in this project. Builds on the Hands' own machine are the source of truth.

---

## 4. Documentation the Guide Maintains

| File | Purpose |
|---|---|
| `CLAUDE.md` | Short pointer to this file. |
| `AGENTS.md` | Rules, project map, known issues (this file). |
| `docs/` *(optional)* | Longer explainers or step-by-step guides the Hands ask for. |

When the code changes, the Guide should refresh sections 2 and 3 so they stay accurate.
