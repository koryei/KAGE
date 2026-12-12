# Where everything goes

KAGE is split into packages, each with one job. If you are adding something,
find its place here first. This applies to people and to AI agents.

```
packages/
  core/      shared maths, meshes and the game clock
  assets/    every model, sorted by what it is
    src/vehicles/      cars (one folder per car, one file per part)
    src/aircraft/      the helicopter and the private jet
    src/buildings.rs   buildings
    src/vegetation/    trees and plants
    src/people.rs      pedestrians
    src/props.rs       street furniture that can be knocked over, and its debris
    src/street.rs      older fixed street furniture
    src/shared.rs      colours and small helpers the models share
  world/     the map: where each model goes and which parts are solid
    src/map/           ground shape, landmarks, traffic and walking routes
    src/life/          what traffic and pedestrians do and say
  physics/   how things move
    src/vehicle/       suspension, tyres, drivetrain, collision, driver input
  render/    how things are drawn
    shaders/           the programs that run on the graphics card
    src/               the Rust that feeds them
  web/       the browser page, keyboard, camera and dashboard
docs/        design notes (look and feel, this map)
scripts/     checks and the automated playtest
```

## Rules

- A model never decides where it sits; `world` does.
- `physics` never draws, and `render` never moves anything.
- Name a file after the thing in it (`tyres.rs`, not `utils.rs`).
- One subject per file, about 300 lines at most.
- Files that are downloaded rather than written as code (textures, sounds, 3D
  models) go in a top-level `assets/` folder, sorted the same way, with each
  one's licence recorded. There are none yet.
