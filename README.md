# Rust Top-Down Open World Game

Android-first Rust game prototype using Bevy 0.18.1 and Avian 2D.

## Current Features

- Modern Bevy 0.18.1 component style with marker components and required components instead of old bundle-heavy spawning.
- Top-down camera follow and an infinite chunk-streamed procedural world.
- Staged infinite world generation with layered OpenSimplex noise, domain warping, world shape, climate, hydrology, biome, local area, ground, feature, structure, and enemy-spawner passes.
- Collidable world props and deep water: trees, pine trees, rocks, fallen logs, shrubs, reeds, flowers, cabins, ruins, standing stones, crystals, giant mushrooms, obelisks, pillars, watchtowers, market stalls, rivers, and lakes affect movement.
- Avian-backed player movement with move-and-slide collision against the world.
- Touch or mouse virtual joystick that appears at the press location only while moving.
- Combo gesture casting with fading trails, simple direction-tolerant primitives, and tap clusters.
- HUD overlay for health, mana, score, menu buttons, and an in-game spell book.
- Level 1 enemy wave plus dense deterministic enemy nests around the infinite world, with cleared nests respawning enemies while loaded.
- Four enemy types with distinct appearances and behaviours: Gloomlings, Skitters, Ember Brutes, and ranged Mire Wisps.
- Randomly placed NPCs with proximity dialog and quest-giving.
- Collectible relic shards and seeds scattered through the overworld and dungeon branches.
- Procedural dungeon gates in the overworld. Entering one moves the player into a less-open, trail-like dungeon with a start, end, side branches, treasure, enemy challenges, and a boss.
- Dungeon bosses use a learnable state machine: they taunt before major attacks, cycle through area slams, projectile barrages, and dash attacks, and show visual telegraphs before damage lands.
- Automatic weak magic shots in movement mode.
- The Aim HUD button toggles aim mode: the player stands still and mouse/touch aims stronger manual magic.
- Gesture spells spend mana from a fast-regenerating mana bar and can be test-cast even when no enemies are nearby.
- Varied gesture magic: beams, healing, haste, warding, burn fields, rapid-fire bursts, rockets, meteors, and a large singularity orb.
- Blood splats from `assets/blood-splatter.png` when enemies die.
- Lightweight in-house particle effects for spell casts, impacts, bursts, and deaths.

## Controls

- Press and drag: move with the floating joystick.
- Aim button: toggle aim mode.
- Aim mode: hold/click/touch to fire stronger directed magic.
- Use the Spells button to show gesture combos in-game.
- Mana regenerates quickly after gesture spells consume it.
- Walk into a dungeon gate to enter a dungeon.
- Walk into dungeon start/end portals to leave. The end portal unlocks after the boss is gone.
- Walk near NPCs to talk and acquire quests.
- Walk over collectibles to pick them up.

## Gestures And Spells

Primitive gestures are intentionally simple:

- Stroke: any clear straight drag, in any direction.
- 180: an out-and-back drag, accepted as up-down, down-up, left-right, or right-left.
- Circle: a closed loop, clockwise or counter-clockwise.
- Tap, Double Tap, Triple Tap: tap clusters.

Spells are cast from ordered primitive combos:

- Prism Beam: 180 -> Tap. Costs 14 mana.
- Fan Knives: Stroke -> Tap. Costs 18 mana.
- Mending Nova: Circle -> Tap. Costs 28 mana.
- Tri-Lance: Stroke -> Double Tap. Costs 34 mana.
- Storm Needler: Stroke -> 180. Costs 40 mana.
- Flame Wave: Circle -> Stroke. Costs 44 mana.
- Haste Glyph: Tap -> Double Tap. Costs 46 mana.
- Runic Ward: 180 -> Double Tap. Costs 50 mana.
- Twin Rockets: Double Tap -> Stroke. Costs 58 mana.
- Singularity Orb: Circle -> 180. Costs 70 mana.
- Meteor Bloom: Tap -> Double Tap -> Triple Tap. Costs 78 mana.

Single primitive strokes do not cast combat spells on their own; they feed the combo buffer. This
keeps the recognizer tolerant without letting one imperfect shape guess the wrong spell. For tap
combos, leave a short beat between tap clusters so `Tap -> Double Tap` is distinct from `Triple Tap`.

## World Generation

The world is generated deterministically from `WorldSeed`, so the same seed and tile coordinate always produce the same terrain. It streams chunks around the player and unloads distant chunks, which keeps the playable world unbounded without keeping every visited tile alive forever.

Generation is split into explicit stages:

- World shape builds broad elevation, ridges, ruggedness, and erosion from low-frequency noise.
- Climate layers add moisture, temperature, fertility, and a magic field for fantastical biome variants.
- Hydrology carves narrower river corridors and rarer lake basins so exploration stays walkable.
- Biome and local-area stages select ecosystems and subregions such as ancient groves, crystal fields, mushroom rings, moonwells, stone circles, sky shrines, obsidian crags, ruined villages, and ruined cities.
- Ground selection turns the staged data into walkable surfaces such as crystal moss, mushroom loam, frost grass, ash soil, ancient paving, shore sand, and water.
- Structure and feature placement uses deterministic local spacing checks so natural objects, ruins, settlements, and shrines stay varied without clumping.
- Enemy nests are generated deterministically by world sector, skipped near the starter area and on water, streamed around the player, and respawn new enemy groups after being cleared.
- Dungeon entrances, NPCs, and overworld collectibles are deterministic sector-based spawns.
- Dungeons use a separate procedural layout: a biased random-walk main trail plus short side branches, wall cells around the carved path, challenge points along the route, and treasure in branch cells.

## Run On Windows

```powershell
cargo run --bin game_desktop
```

## Build The Android Shared Library

Install the Android target and `cargo-ndk` first:

```powershell
rustup target add aarch64-linux-android
cargo install cargo-ndk
```

Then build the native library into the Android project:

```powershell
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build
```

Open `android/` in Android Studio and run the `app` module, or build with a local Gradle install:

```powershell
cd android
gradle assembleDebug
```

## Code Layout

- `src/actors`: player, enemies, NPCs, bosses, and shared steering behaviors.
- `src/game`: camera and physics orchestration.
- `src/input`: movement intent, virtual joystick, and player control mode.
- `src/gestures`: drag trails, tap gestures, recognizers, and gesture text.
- `src/combat`: spell mapping, projectiles, damage, and score updates.
- `src/effects`: blood splats and particle bursts.
- `src/hud`: decoupled HUD state, messages, and UI rendering.
- `src/items`: collectible spawning and pickup.
- `src/quests`: quest log and dialog state.
- `src/world`: infinite chunk streaming, procedural generation math, dungeons, biomes, water, and collidable natural/structure props.
