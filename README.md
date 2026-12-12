# KAGE

**Koryei's Advanced Game Engine**: an open-world game engine written in Rust, compiled to WebAssembly and rendered with WebGPU (with WebGL 2 as a fallback where possible), so it runs in a browser tab.

> **Status: just started (December 2026).** There is nothing to play yet. This repository will grow in public.

## What we are building

A first proof, called Phase 1, that answers one question before anything else is built: *do the graphics and the driving feel good enough?*

- **Look:** sunlit coastal lighting in high dynamic range, physically based materials, soft shadows, ambient occlusion, wet-road reflections, a physical sky and filmic tone mapping.
- **Feel:** heavyweight vehicle physics at 128 steps per second, a long-travel suspension that dips under braking and rolls in corners, and drift-friendly tyres.
- **Vehicles:** a car, a hover-to-supersonic jet, and walking, with seamless switching between them.
- **Tools:** a handling panel and drag-and-drop loading of your own `.glb` models.

If the proof looks and feels right, the next phase is a small satirical city. If not, we fix the engine first.

## How it is made

Most of the code is written by AI agents working through [Atrui](https://github.com/koryei/Atrui), an open-source swarm tool. Every change is checked by a command (compile, test or shader validation) before it is merged, and a person judges how it looks and drives. Expect rough edges. The honest limits are written down in [`PLAN.md`](PLAN.md).

## Repository map (planned)

```
packages/core/      math, the fixed-timestep loop, input
packages/render/    the renderer, shaders and post-processing
packages/physics/   rigid bodies, the vehicle model, the flight model
packages/world/     the test map, terrain, sea, sky and props
packages/assets/    vehicles, missions, textures (data, not code)
packages/web/       the browser shell and debug panel
```

## Contributing and licence

KAGE is licensed under the [Apache License 2.0](LICENSE). Only free-to-use (CC0 or clearly licensed) assets belong here, and each keeps its own licence. See [`CLAUDE.md`](CLAUDE.md) for the project rules.
