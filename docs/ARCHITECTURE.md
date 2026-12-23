# Permanent Autumn: technical architecture

Status, progress and defects live in Workgraph (project `permanent-autumn`), not in this file.

## Crates and the direction of dependency

    pa_world  <- pa_sim <- pa_game -> pa_render -> pa_asset, pa_world
                              |-> pa_audio

| Crate | Owns | Must not know about |
|---|---|---|
| `pa_world` | Seeded region generation: heightfield, surfaces, placements (`asset id + transform`), colliders, navigation, encounter areas, objective sites. Level validation. | wgpu, files, time |
| `pa_sim` | The whole game as a pure fixed-step function: `Sim::step(&Input)`. Player, characters, enemies, bosses, items, effects, director, economy, run state, saves. | wgpu, files, wall clock, audio |
| `pa_asset` | GLB to runtime mesh/skeleton/clip conversion, `.pab` binary bundle, validation, provenance check. | wgpu, gameplay |
| `pa_render` | wgpu renderer. Consumes a `Level` and a `Scene` (plain data): instances, skinned poses, lights, particles, UI quads. | gameplay rules |
| `pa_audio` | Mixer, spatialisation, buses, concurrency. Consumes sound events. | gameplay rules |
| `pa_game` | Window, input mapping, menus, HUD, sim-to-scene presentation, profile storage, developer commands (`capture`, `simulate`, `validate`). | |

## Rules

1. **Simulation is deterministic.** 60 Hz fixed step. All randomness comes from `Rng` streams stored in the
   sim state. No `HashMap` iteration, no wall clock, no float-order dependence on threads. The same seed and input
   log give the same state hash.
2. **The sim never calls out.** It appends `SimEvent`s; presentation (particles, sound, HUD toasts, camera
   shake) is derived from events and state. Dropping every event leaves gameplay unchanged.
3. **Content is data plus composable effects.** Items are `ItemDef`s holding `Rule { trigger, condition, chance,
   action }` and stat modifiers with an explicit stacking law. There is no code keyed on pairs of items.
4. **Procs are bounded.** Every damage instance carries a `ProcChain` (depth, coefficient, mask of rules already
   fired in the chain). Effects go through a queue with a per-tick budget; leftovers carry into the next tick, so
   nothing recurses on the stack and nothing is silently lost.
5. **Entity populations have hard caps** (projectiles, allies, particles, fields). At the cap the oldest
   low-priority entity merges its remaining damage into the newest one.
6. **Rendering interpolates** between the last two sim states.

## Units and conventions

Metres, seconds, radians. Y up, right-handed, camera looks along -Z. Yaw 0 faces -Z, positive yaw turns left.
Models face +Z in GLB (Blender -Y) with their origin on the ground at the centre of the footprint.

## Frame

1. Cull and LOD-select on the CPU per cell and per instance, upload instance buffer.
2. Shadow cascades (4, 2048) with alpha-tested foliage.
3. Depth + normal + ink-id prepass (1x), then ambient occlusion at half resolution.
4. Main HDR pass, MSAA 4x with alpha-to-coverage: opaque, foliage, sky, water, transparent effects.
5. First-person pass: own projection and depth range, same lighting and shadow data.
6. Post: ink edges from depth/normal, bloom on emissive only, tone curve, grade, paper grain.
7. UI pass at output resolution.

MSAA with alpha-to-coverage is chosen over temporal antialiasing: the look is a crisp printed illustration, and it
keeps captures deterministic.

## Assets

`assets_src/blender/*.py` build GLBs headlessly into `assets/models`. Materials are named with a fixed vocabulary
(`foliage_red`, `wood_dark`, `stone_ivory`, ...); the renderer maps the name to a shading model and a painted detail
texture. Vertex colour RGB is a painted tint; vertex colour A is baked occlusion. `assets/provenance.json` records
every file, generated or acquired.

## Saves

`SaveFile { version, body }` in RON-compatible serde, written to a temporary file, checksummed and renamed; the
previous file is kept as `.bak`. The sim state itself derives `Serialize`, so a mid-run save is the state.
