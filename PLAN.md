# KAGE: Koryei's Advanced Game Engine, plan

Status: **an open-world proof is playable (December 2026).** Driving, crashing and helicopter flight work; walking and jet flight are built but not yet judged by a person, and the look has not passed the scorecard yet. This file is the public plan; it changes as we learn.

## 1. What we are making

A browser-playable, GTA-style open-world engine written in Rust and compiled to
WebAssembly, rendered with WebGL 2. The target look is "GTA 5 sunlit coastal
lighting"; the target feel is "GTA 4 weight".

The code is written by AI agents running inside Atrui (our own swarm tool).
The maintainer directs the work, sets the quality bar and tests the result.

**Phase 1 is a proof, not a game.** It answers one question before any money is
spent on story or missions: *do the graphics and the driving feel good enough?*
If the answer is no, we fix that before building anything else.

## 2. Honest expectations

- Phase 1 will look like a very good tech demo, not like GTA 5. GTA 5 was made
  by hundreds of artists over years. What we can reach is: correct physically
  based lighting, soft shadows, a believable sky and sea, and a car that feels
  heavy. That is what the scorecard in section 8 measures.
- AI agents cannot see the screen. They can compile, run unit tests and
  validate shaders, but they cannot judge "does this look good". **A
  person's eyes in Chrome are the visual gate.** Physics feel, by contrast, can be
  measured by automated tests (section 6).

## 3. Naming and layout (plain names, no "crates")

A Cargo workspace whose members live under `packages/`:

```
KAGE/
  Cargo.toml            workspace file (members = ["packages/*"])
  PLAN.md  CLAUDE.md  README.md  LICENSE
  SPEC/                 one short written spec per package (what Atrui agents read)
  packages/
    core/               math, fixed-timestep loop, input, ids, logging
    render/             WebGL 2 renderer (glow), GLSL shaders, post-processing
    physics/            rigid bodies, vehicle model, flight model
    world/              test map, terrain, sea, sky, time of day, props
    assets/             vehicles/, missions/, characters/, textures/ (data, not code)
    web/                browser shell: canvas, key bindings, debug panel, GLB drop
  .atrui/               Atrui's local working folder (not committed)
  swarm/                the ticket board and the project spec for Atrui
```

Package names are `kage-core`, `kage-render`, etc. (Cargo requires the prefix
to avoid clashing with other projects; folders stay plain.)

## 4. Technology choices (with reasons)

| Choice | Why |
|---|---|
| Rust to WebAssembly | One codebase for browser now and native later; fast. |
| `glow`, targeting WebGL 2 | WebGL 2 is the most widely supported and best-tested way to draw in a browser (desktop and phones). WebGPU can be added later behind the same renderer. Decision confirmed by the maintainer on 2026-12-12. |
| WGSL shaders, checked with `naga` in tests | Agents cannot see output, but they *can* run a shader validator. This catches most shader bugs without a GPU. |
| `rapier3d` for rigid bodies, our own vehicle code on top | Rapier is proven and compiles to WASM. The car's feel is our own tuning code, not a library default. |
| `trunk` + `wasm-bindgen` | Standard Rust-to-browser build. |
| Fixed 120 Hz physics step with an accumulator | Deterministic and testable. Rendering runs at display rate and interpolates. |
| Assets: CC0 only (ambientCG, Poly Haven, Kenney) plus our own generated content | Safe to publish. No ripped GTA assets, ever. |

## 5. Graphics target (Phase 1)

Rendered in HDR (16-bit float), then tone-mapped:

1. Cook-Torrance GGX PBR shading, with a clear-coat layer for car paint and metallic flakes.
2. Physical sky (atmospheric scattering) driving sun colour, ambient light and reflections. Time-of-day slider.
3. Three-cascade shadow maps with soft edges.
4. SSAO (ground-truth style).
5. Wet-road reflections (screen-space reflections, falling back to the sky).
6. Bloom, then ACES tone mapping.
7. Sea plane with sun glitter; coastal test map.

Performance budget: 60 fps on the Mac at 1080p. A quality switch (Low/High)
exists from day one so we can always see how it runs.

## 6. Physics target (Phase 1) and how we test "feel" without eyes

- 120 Hz fixed step.
- 1,650 kg supercar, four-wheel raycast suspension with long travel.
- Weight transfer: visible nose-dive when braking, squat on acceleration, body roll in corners.
- Tyre model with slip-based grip curves, so the car can drift and recover.
- Hover-to-supersonic VTOL jet (thrust vectoring, transition from hover to fast flight).
- Seamless switching between on-foot, car and jet.

Automated tests (agents can run these headless, no screen needed):

| Test | Passes when |
|---|---|
| Determinism | Same inputs produce identical state after 10 simulated seconds. |
| Braking dive | A 1 g brake from 100 km/h pitches the body nose-down by a set range (for example 1.5 to 4 degrees). |
| Corner roll | A steady 0.8 g turn rolls the body by a set range. |
| Drift | At speed, handbrake plus steering produces slip angle above 15 degrees, and releasing recovers. |
| Mass check | The body's mass reads 1,650 kg and the wheels' load adds up to it at rest. |
| Jet | Hover holds altitude within a tolerance; full throttle crosses the speed of sound at altitude. |

A person then confirms by driving it: the numbers say it is plausible, the driver says whether it feels right.

## 7. Controls (Mac-friendly, no function keys)

Function keys are awkward on a MacBook and are grabbed by macOS and Chrome, so
the game uses none. Avoid Cmd and Ctrl combos too, because Chrome and macOS
take them (Cmd+W, Cmd+T, Ctrl+Arrows).

Proposed layout (proposed, not final):

| Key | Action |
|---|---|
| W A S D | Move / throttle, steer |
| Space | Handbrake (car), jump (on foot) |
| Shift | Sprint / boost |
| F | Enter or leave a vehicle; press and hold to cycle walk, car, jet |
| Mouse | Look (click the canvas to capture it, Esc to release) |
| C | Cycle camera (chase, hood, orbit) |
| Tab | Open or close the handling and graphics panel (replaces "F2") |
| [ and ] | Move time of day |
| G | Toggle the drag-and-drop model panel |
| 1 / 2 / 3 | Quality low / medium / high |

## 8. Phase 1 scorecard (the go/no-go gate)

The maintainer scores these after driving in Chrome. Phase 2 starts only if every
item is at least 3 out of 5 and the average is at least 3.5.

1. Lighting and sky look sunlit and coastal.
2. Car paint and metal read as real materials.
3. Shadows are soft and stable (no shimmering).
4. Wet-road reflections look convincing.
5. The car feels heavy and believable (dive, roll, drift).
6. The jet transitions feel smooth.
7. Switching walk, car and jet is seamless.
8. 60 fps on the Mac at 1080p.

## 9. Work plan (waves)

Same method as Orchid: small tickets, each with a one-line pass/fail command
(`acceptance_cmd`), run by Atrui agents in isolated git worktrees.

| Wave | Goal | Pass command examples |
|---|---|---|
| 0. Setup | Toolchain, repo, Atrui configuration, one short written spec per package | `cargo --version`, `trunk --version` |
| 1. Skeleton | Workspace, browser shell, window and GPU init, fixed-step loop, input | `cargo check --workspace`, `cargo test -p kage-core` |
| 2. Rendering core | HDR target, PBR materials, sky, three-cascade shadows | `cargo test -p kage-render` (includes shader validation) |
| 3. Post-processing | SSAO, wet reflections, bloom, ACES | same, plus a render-graph order test |
| 4. Vehicle physics | Suspension, tyres, weight transfer, tuning panel | `cargo test -p kage-physics` (table in section 6) |
| 5. On foot and jet | Character controller, VTOL flight model, F-key switching | physics tests plus state-machine tests |
| 6. Tools and test map | Coastal test map, GLB drag-and-drop, colour picker | `cargo test -p kage-world -p kage-web` |
| Gate G1 | A person drives it in Chrome and fills in the scorecard | human |

Phase 2, only after G1 passes: the satirical tech-hustle city (working names
Bay Vareno or "San Francisco"-style; Incubator instead of Y Combinator, and so
on), missions, traffic and pedestrians, model-modding tools, audio.

## 10. Lessons from a reference demo (Afterlight)

On 2026-12-12 the developer Thomas Ricouard published *Afterlight*, a photorealistic browser demo built with GPT-6.3 Astra (thread: <https://x.com/Dimillian/status/2131676819099361417>). It is an inspiration, not something we copy: we read how it was made and take the ideas that fit KAGE.

What the thread says about how it was made:
- A custom engine. three.js supplied only base parts (camera, GPU buffers). A C++ path tracer baked multi-bounce diffuse global illumination; GLSL did material shading and the lighting model; the HDR and the volumetric lighting were custom.
- **Hybrid lighting.** The slow part (diffuse bounce light) is baked ahead of time into lightmaps and volumetric light probes. The fast part is real time: direct sunlight, soft filtered shadows from a cached shadow map, screen-space ambient occlusion, ray-marched light shafts, planar reflections for water and wet tiles, and HDR with automatic exposure.
- "Proper lighting and materials is 80% of a breathtaking picture."
- Assets: image-generated texture maps with wear, tears and noise added in code; all models built in code, with no modelling tool.
- It was one long (about three hours) agent session with a person steering for more detail, and the agent used browser captures to judge its own lighting. It runs on a phone, because it uses WebGL.

What we take from it:
1. **Bake the expensive light, compute the rest live.** For the test map, a Rust baker program (run offline) writes irradiance lightmaps and light probes for a few times of day. At run time the game adds direct sun, soft shadows, ambient occlusion, light shafts, wet-road and water reflections, and HDR exposure. This gets a much richer look than live-only effects at the same speed. A fully dynamic time of day would need re-baking or a cheaper fallback; for Phase 1 a handful of baked times of day with blending is enough.
2. **Put eyes in the loop.** Ticket-by-ticket agents cannot see the screen, which is the main weakness of our plan. We add a `shots` tool that renders fixed camera views to PNG files (a "camera tour"), so someone with vision can compare before and after for every lighting or material change. Those images can also be posted to the project's Discord feed so progress is visible at a glance.
3. **Make assets in code first.** Procedural models and procedural wear and grime on top of CC0 textures, instead of waiting for hand-made art.
4. **Allow longer, steered runs for the look.** Lighting and material work is where a few bigger runs with visual feedback beat many tiny blind tickets. Physics and tooling stay as small, testable tickets.
5. **WebGL 2 is the main target (confirmed).** It runs on almost every device, including phones; WebGPU can be added later. The Rust renderer talks to WebGL 2 through the `glow` library. This costs us compute shaders, so ambient occlusion and light shafts are written as ordinary fragment passes.

The maintainer confirmed WebGL 2 as the main target on 2026-12-12. The other ideas above are plans for Phase 1 and may change after the first test results.
