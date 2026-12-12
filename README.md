# KAGE

**Koryei's Advanced Game Engine**: an open-world game engine written in Rust, compiled to WebAssembly and rendered with WebGL 2, so it runs in a browser tab.

> **Status: a playable open-world proof (December 2026).** Drive a heavy supercar through a coastal city, crash it, and fly a helicopter over it. It is an early proof built in code, not a finished game, and it does not look like a studio-made title yet.

## What you can do in it

- **Drive** through downtown, up steep stepped streets (and jump the crests), across a suspension bridge and down a runway.
- **Crash.** The body dents, damage adds up, and lamp posts, hydrants, shop windows and benches give way.
- **Fly** the helicopter from the helipad. A private jet is parked at the airfield but cannot be flown yet.
- **Share the streets** with self-driving taxis and tech founders who have opinions.
- **Tune the handling** while you play.

## Controls

| Key | What it does |
| --- | --- |
| `W` `A` `S` `D` or arrows | Accelerate, steer, brake and reverse |
| `Space` | Handbrake (in the helicopter: climb) |
| `C` | Descend, in the helicopter |
| `E` | Get into or out of the helicopter, when stopped beside it |
| `R` | Reset at the nearest starting place |
| `T` or `F2` | Open the handling tuner |

Add `?at=hills`, `?at=bridge`, `?at=runway` or `?at=helipad` to the address to start there.

## What we are testing

A first proof, called Phase 1, that answers one question before anything else is built: *do the graphics and the driving feel good enough?* The aim is sunlit coastal lighting with physically based materials, and a car that feels heavy. If the proof passes, the next phase is a small satirical city. If not, we fix the engine first.

## How it is made

Most of the code is written by AI agents working through [Atrui](https://github.com/koryei/Atrui), an open-source swarm tool. Every change is checked by a command (compile, test or shader validation) before it is merged, and a person judges how it looks and drives. Expect rough edges. The honest limits are written down in [`PLAN.md`](PLAN.md).

## Repository map

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): models are in `packages/assets`, driving physics in `packages/physics`, and drawing in `packages/render`.

## Running it

You need [Rust](https://rustup.rs), [Trunk](https://trunkrs.dev) and a browser with WebGL 2 (Chrome is what we test).

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
cd packages/web && trunk serve --release
```

Then open the address it prints. `bash scripts/check.sh` runs the formatting, lint and test checks, and `scripts/playtest/run.sh <address>` drives the game in a hidden Chrome window and writes a review.

## Contributing and licence

KAGE is licensed under the [Apache License 2.0](LICENSE). Only free-to-use (CC0 or clearly licensed) assets belong here, and each keeps its own licence. See [`CLAUDE.md`](CLAUDE.md) for the project rules.
