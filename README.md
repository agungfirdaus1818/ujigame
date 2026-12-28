# WILD FRONTIER — Offline Island Survival (Rust + Bevy)

Milestone 1 prototype. Offline single-player; no online/multiplayer service is required.

## Current implemented gameplay
- Procedurally generated low-poly island, ocean, beach, hill, trees, rocks and berry bushes.
- Third-person player and follow camera.
- Keyboard controls for desktop and touch movement/camera/action zones for Android.
- Procedural limb-swing animation.
- Health, hunger and thirst survival values.
- Harvest wood, stone and berries.
- Craft campfire (3 wood + 2 stone) and build shelter (8 wood + 3 stone).
- Eat berries, drink water, manual save and 60-second autosave.
- Android save path uses the app-private internal files directory when the Bevy Android app handle is available.

## Controls
| Action | Keyboard | Touch |
|---|---|---|
| Move | WASD / arrows | Hold on left side |
| Rotate camera | — | Drag on right side |
| Harvest | E | Bottom-right action zone |
| Craft campfire | C | Bottom-right action zone |
| Build shelter | B | Bottom-right action zone |
| Eat | F | Bottom-right action zone |
| Drink | G | Bottom-right action zone |
| Save | F5 | Bottom-right action zone |

## Android build
The repository contains an Android NativeActivity shell and a GitHub Actions workflow at `.github/workflows/android-apk.yml`.

The workflow currently builds a **debug APK for ARM64 (arm64-v8a)** with:
- Android minSdk 26 (Android 8.0+)
- compileSdk / targetSdk 35
- Rust stable + `aarch64-linux-android`
- Android NDK 27.2.12479018
- Bevy 0.19 with `android-native-activity`

Push to `main` or manually run the **Android APK** workflow. The resulting artifact is named `wild-frontier-debug-apk`.

## Important compatibility and release notes
- The current APK is ARM64-only. It does not support 32-bit-only ARM devices or x86/x86_64 Android devices.
- A successful CI build verifies compilation and APK packaging, **not** successful launch or stable gameplay on a physical device.
- Android GPU/driver compatibility and runtime launch still require device testing. No claim is made that every Android model is supported.
- The workflow produces a debug APK, not a signed Play Store release.
- APK size is currently relatively large because the Bevy native library is bundled in the APK; size optimization is still pending.

## Prototype limitations
- Character movement animation is procedural limb swinging, not a skeletal rig.
- Touch controls are invisible screen zones rather than polished on-screen joystick/action buttons.
- There is no full collision/navigation system, build-placement preview, inventory screen, sound system or production asset pipeline yet.
- The island and character use procedural primitive meshes/materials.

This is an actively developed prototype. Validate every release candidate on physical Android devices before distribution.
