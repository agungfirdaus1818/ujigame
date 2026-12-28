# WILD FRONTIER — Offline Island Survival (Rust + Bevy)

Milestone 1 prototype. This project is **offline single-player only**; online/multiplayer code and server dependencies are intentionally excluded.

## Implemented in source
- Stylized low-poly island, ocean, beach, hill, trees, rocks, berry bushes.
- Third-person player and follow camera with right-side touch camera drag.
- Left-side virtual touch movement zone and keyboard controls for desktop.
- Simple procedural character parts with swinging arms/legs while moving.
- Survival health, hunger, and thirst.
- Harvest wood, stone, and berries; collect resources near the player.
- Craft campfire: 3 wood + 2 stone.
- Build a simple shelter: 8 wood + 3 stone.
- Eat berries and drink from a starting water supply.
- Save/load JSON progress and periodic autosave; F5/manual touch save.
- Touch action zones and keyboard shortcuts.

## Controls
| Action | Keyboard | Touch |
|---|---|---|
| Move | WASD / arrows | Hold/drag left half |
| Rotate camera | — | Drag right half |
| Harvest | E | Lower-right left zone |
| Craft campfire | C | Lower-right middle zone |
| Build shelter | B | Lower-right right zone |
| Eat berries | F | Right-side lower row left zone |
| Drink water | G | Right-side lower row middle zone |
| Save | F5 | Right-side lower row right zone |

## Run on desktop
Install Rust stable, then:

```sh
cargo run
```

## Android APK
An APK cannot be generated from this environment because Rust/Cargo, Android SDK/NDK, and Gradle are not installed here. To build on a configured Android development machine, install:
- Rust stable + `aarch64-linux-android` target
- Android Studio SDK + NDK
- JDK 21
- `cargo-ndk`

Then configure a Bevy Android application shell and native activity according to the current Bevy Android deployment guide. Build the native library with:

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -P 26 -o android/app/src/main/jniLibs build --release
```

The Android Gradle wrapper/activity shell and a signed APK are not included in this source archive. The Android packaging step still needs to be completed and tested on a machine with the Android toolchain.

## Save location
The game writes `wild_frontier_save.json` to the process working directory. On desktop this is normally the project/run directory. For a production Android build, wire this path to the app's private files directory before publishing; Android working-directory behavior may vary by shell/activity configuration.

## Known prototype limitations
- Character animation is procedural limb swinging, not a skeletal animation rig.
- Crafting/building are one-step local actions; no build-placement preview or dismantling yet.
- Touch controls are screen-coordinate zones and should be tuned against actual device resolution/orientation.
- World collision, terrain navigation, sound, inventory UI, and production hand-painted GLB assets remain future work.
- This is source code, not a tested APK. Compile and test on target devices before release.


CI workflow runs formatting and compile checks on pushes to `main`.
