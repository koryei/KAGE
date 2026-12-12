# KAGE

**Koryei's Advanced Game Engine**: an open-world game engine written in Rust, compiled to WebAssembly and rendered with WebGL 2, so it runs in a browser tab.

> **Status: an early driving build (December 2026).** You can drive one car around one street. It looks and feels far from the target.

## What we are building

A first proof, called Phase 1, that answers one question before anything else is built: *do the graphics and the driving feel good enough?*

- **Look:** sunlit coastal lighting in high dynamic range, physically based materials, soft shadows, ambient occlusion, wet-road reflections, a physical sky and filmic tone mapping.
- **Feel:** heavyweight vehicle physics at 128 steps per second, a long-travel suspension that dips under braking and rolls in corners, and drift-friendly tyres.
- **Vehicles:** a car, a hover-to-supersonic jet, and walking, with seamless switching between them.
- **Tools:** a handling panel and drag-and-drop loading of your own `.glb` models.

If the proof looks and feels right, the next phase is a small satirical city. If not, we fix the engine first.

## How it is made

Most of the code is written by AI agents working through [Atrui](https://github.com/koryei/Atrui), an open-source swarm tool. Every change is checked by a command (compile, test or shader validation) before it is merged, and a person judges how it looks and drives. Expect rough edges. The honest limits are written down in [`PLAN.md`](PLAN.md).

## Repository map

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): models are in `packages/assets`, driving physics in `packages/physics`, and drawing in `packages/render`.

## Running it

```sh
cd packages/web && trunk serve
```

## Contributing and licence

KAGE is licensed under the [Apache License 2.0](LICENSE). Only free-to-use (CC0 or clearly licensed) assets belong here, and each keeps its own licence. See [`CLAUDE.md`](CLAUDE.md) for the project rules.
