# Toxic 2 native implementation

Run `rust\target\release\toxic2.exe` from the repository root. Assets are resolved
beside the executable under `assets\toxic2`, then from the development asset tree.
`TOXIC2_ASSETS` overrides that location. Saves use
`%LOCALAPPDATA%\Toxic2Native\save.json`.

Arrows/WASD move, jump and crouch. Hold toward a wall to grab it; press the
opposite direction to wall-jump (no Jump key required). When both horizontal
directions are held, the last pressed direction wins, as in the original.
Space throws a bomb; crouch+Space places one or remotely detonates runners.
P/Escape pauses, R restarts, M mutes and F11 toggles fullscreen.

## Executable source references

From the repository root:

```powershell
node rust\toxic2\reference-gameplay.mjs
node rust\toxic2\reference-gameplay.mjs --check
```

The helper mechanically translates and executes the recovered AS2 classes,
including the actual Game key-event handlers, checkKeys, Player airborne
methods, BasicRobot methods, and Game scrolling/background bitmap-copy methods.
It never reads the Rust implementation or `art.json`. The fixture records input,
frame-by-frame output, and SHA-256 provenance for AS2 and original timeline/art
evidence. Rust integration tests compare production game/controller/render
geometry functions to these outputs.

Coverage is deliberately focused: five robot spawn/fall/slope/ledge/wall traces,
seven airborne wall-grab/release/press-away/ceiling/landing traces, both held-key
priorities, 26 player/robot display registrations, both root gameplay background
symbols and their raster registration, and ordinary camera/parallax/bitmap-copy
cases. Collision pixels, display-list transforms and bitmap APIs are explicit
host seams, not a Flash emulator. Raster bounds include FFDec's outward pixel
rounding; they do not assert subpixel vector rasterization parity.

The presentation references additionally execute the original `Toxic.draw`
sprite-font component, `TextDisplay` typewriter, `Game.checkText`, and normal/
secret `Player.startTransport` with the original frame 1/4/35 actions. Tests
compare seven glyph layouts, FFF Idea 8px settings, original panel motion,
35-frame completion/callback/sound timing, and input freezing. Warp registration
is independently recovered by matching original bitmap pixels inside FFDec's
exported frame, rather than assuming SVG and PNG morph bounds coincide.

Re-extract registration/background and completion/font assets, then refresh
the independent source fixture:

```powershell
.\rust\toxic2\repair-assets.ps1 -Tools <portable-flash-tools-directory>
.\rust\toxic2\restore-presentation.ps1 -Tools <portable-flash-tools-directory>
node rust\toxic2\reference-gameplay.mjs
node rust\toxic2\reference-gameplay.mjs --check
```

From `rust`, run `cargo test -p toxic2` and
`cargo clippy -p toxic2 --all-targets -- -D warnings`.

## Digger timelines

The digger bomb is not a single animation strip. Original symbol 1262 contains
the 102-frame fuse (1261), a **stopped** direction selector (1260), and independent
16-frame directional blink clips (1250/1253/1256/1259). Free flight stays on
`normal`; placement selects `down`; collision selects `left/right/up/down` using
the original wall-probe priority. Selecting a direction restarts only its child,
not the fuse. Frame 102 calls `doExplode`; both layers stay hidden throughout all
five drilling pulses. Pausing freezes these clocks with the simulation.
The digger robot's original 10-frame loop uses its own lifetime, not world time.

FFDec's ordinary parent-frame export cannot model the stopped selector. This
helper exports the child timelines and fuse as separate layers, preserving all
existing atlas entries, presentation metadata, and the untouched original SWF/XML:

```powershell
.\rust\toxic2\restore-digger.ps1 -Tools <portable-flash-tools-directory>
node rust\toxic2\reference-digger.mjs
node rust\toxic2\reference-digger.mjs --check
```

`reference-digger.mjs` reads only recovered AS2 and original SWF/XML, never Rust
or generated art metadata. It executes seven 110-tick traces (flight, four wall
directions, crouched placement, corner priority) and the original frame-102
callback (the free-flight trace continues to tick 130, through a drilling pulse
without a selected wall direction). Regressions compare native attachment/velocity/clock state and every
visible shell/fuse/robot frame against the original bitmap pixels and registration.
The normal source-fixture check and the digger fixture check are independent.

The same restoration helper also exports all six original 8-frame conveyor
children, with their `(16,16)` outer registration, instead of drawing static
collision tiles. Rightward belts use the original reversed frame order. Lasers
now render the original rotating head and 6-frame endpoint spark, with their
original three beam widths/colors, rather than placeholder circles. The source
fixture executes `Laser.init/main/drawLine` for all 12 orientation/rotation IDs;
tests compare the rotation, line styles, all conveyor/spark bitmap frames, and
the laser head's original negative bitmap matrix. Laser movement, ray collision,
damage, and conveyor physics are deliberately unchanged by this presentation fix.

## Bounded native validation

```powershell
.\rust\target\release\toxic2.exe --self-test
.\rust\target\release\toxic2.exe --level 1 --smoke-test 2 --smoke-focus-first-enemy --screenshot rust\toxic2\captures\first-enemy.png
.\rust\target\release\toxic2.exe --level 6 --smoke-test 180 --smoke-wall-jump --screenshot rust\toxic2\captures\wall-jump.png
.\rust\target\release\toxic2.exe --level 1 --smoke-test 10 --smoke-scene completion --screenshot rust\toxic2\captures\completion-warp-10.png
.\rust\target\release\toxic2.exe --level 1 --smoke-test 25 --smoke-scene completion --screenshot rust\toxic2\captures\completion-warp-25.png
.\rust\target\release\toxic2.exe --level 1 --smoke-test 70 --smoke-scene completion --screenshot rust\toxic2\captures\completion-panel.png
.\rust\target\release\toxic2.exe --level 1 --smoke-test 150 --smoke-scene info --screenshot rust\toxic2\captures\original-font-info.png
.\rust\target\release\toxic2.exe --smoke-test 8 --smoke-scene diggers --screenshot rust\toxic2\captures\diggers-8.png
.\rust\target\release\toxic2.exe --smoke-test 24 --smoke-scene diggers --screenshot rust\toxic2\captures\diggers-24.png
.\rust\target\release\toxic2.exe --smoke-test 104 --smoke-scene diggers --screenshot rust\toxic2\captures\diggers-hidden.png
.\rust\target\release\toxic2.exe --level 3 --smoke-test 8 --smoke-scene conveyors --screenshot rust\toxic2\captures\conveyors-8.png
.\rust\target\release\toxic2.exe --level 3 --smoke-test 12 --smoke-scene conveyors --screenshot rust\toxic2\captures\conveyors-12.png
.\rust\target\release\toxic2.exe --level 3 --smoke-test 8 --smoke-scene moving-laser --screenshot rust\toxic2\captures\moving-laser-8.png
.\rust\target\release\toxic2.exe --level 3 --smoke-test 32 --smoke-scene moving-laser --screenshot rust\toxic2\captures\moving-laser-32.png
```

Screenshots capture only this game's framebuffer. The enemy flag changes only
the smoke-test camera. Wall-jump smoke presses away on the first wall grab,
exits three frames after the resulting jump, and fails if the frame bound is
reached without one. Create the screenshot directory before running.
Presentation smoke scenes only position the player at the original exit or
information object; ordinary collection/update code drives their animations.
Completion now plays the original warp and sounds before the original animated
completion panel, with original custom Toxic headings/buttons and FFF body text.
The digger smoke scene is a diagnostic arena, not an original level: five bombs
use normal collision/update/render paths to exercise normal/left/right/up/down,
alongside the original robot. It asserts the selected directions at exit.
Conveyor/laser smoke scenes only position the player/camera near the real level-3
objects; ordinary simulation drives the captures.

## Remaining parity limits

This is not whole-game AS2 parity. Ground movement/ordinary jump launch timing,
non-basic enemies and bosses, bitmap-overlap combat/hazards, acid/effect
choreography, other nested animation timing/rotations, and boss/level-6 camera-lock
transitions still differ. The objective audit proves exit/secret/bomb-station/
boss-door lifecycle logic across all maps, not a fully played route through
every map. Audio uses original samples but does not reproduce the Flash mixer.
Both boss maps also have a headless off-screen lethal-hit regression: doors
unlock on the damage tick and exit/save progression needs no rendering callback.
The full ending cinematic is not restored. Native completion freezes the world,
whereas the source continues updating it during transport. Information overlap/
display lifetime and Flash TextField wrapping/rasterization are not exact parity;
the original font, size, colors, explicit line breaks, three-line bounds and
typewriter timing are preserved.
