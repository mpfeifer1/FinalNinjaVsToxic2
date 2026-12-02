Playable native Rust games
=========================

Target: Windows desktop. No Flash installation, SWF player, ActionScript
interpreter, browser, or emulator is used by these executables.

Play
----

From the repository root, double-click:

  Play-FinalNinjaVsToxic2.cmd
  Play-FinalNinja.cmd
  Play-Toxic2.cmd

Or run dist\FinalNinjaVsToxic2.exe, dist\FinalNinja.exe or dist\Toxic2.exe.
Keep dist\assets beside the executables when moving them to another folder.
The executables resolve packaged assets relative to their own location.

Final Ninja vs Toxic 2
---------------------

The new crossover is a third executable, not a launcher for the original
games. It offers 60 immediately selectable singleplayer missions:
20 original Ninja maps, 20 original Toxic maps, 10 Toxic secret maps and
10 new fusion missions. Choose Final Ninja, Toxic or Reactor Shadow, the Fusion
operative on any mission. Every campaign and arena uses the same 30 Hz
crossover player controller, collision, slope stepping, variable-height jumps,
wall jumps, rope wrapping, shuriken and Toxic bomb simulation. Original level
adapters retain enemies, hazards, objectives and boss scripts, but neither
original player controller runs inside the crossover. The standalone games
keep their original behavior.

Ninja has non-explosive shuriken, grappling/climbing/swinging, wall jumps and
cloak. Only Reactor Shadow's stars explode. Both ninjas' stars collect ordinary
powerups, including toxic containers and medpacks; only Reactor Shadow's stars
collect bomb types. Final Ninja maps have animated Toxic 2 Platform bomb
emitters recessed one emitter block into their floors, with no other bomb
emitters. Their animated pickups remain accessible without blocking the path.
Wall-stuck Ninja stars retain the same original shuriken artwork as flying stars.
Toxic has four bomb types and wall jumps. Platform bombs create the same
temporary pixel-sized footholds in every map, including in mid-jump, so he
can build routes without a hook; diggers destroy cracked fusion cover.
Reactor Shadow uses the selected charcoal ninja design: a lime scarf,
segmented silver armor and an oversized radioactive chest emblem. Its
128-frame atlas covers idle, running, jumping, falling, wall sliding,
wall jumping, swinging, climbing, shuriken, bomb placement, stealth entry
and exit, crouched stealth, damage, death, landing and victory.
All bomb-capable operatives use Toxic 2's original bomb placement and bomb
simulation, with the same posture-dependent launches and fuse behavior
regardless of the source of the map.
Basic bombs are unlimited; special bombs consume ammo and revert to Basic.
Player health, damage immunity, knockback, camera behavior and timing are
shared as well. Saved best times migrate to the common clock without changing
their duration.

Player HUDs follow the selected character in every campaign: Final Ninja's
original blue health/score/alert artwork, Toxic 2's original green health,
bomb and cell panels, or a combination of both for Reactor Shadow.
Original gauge segments support partial fills to accurately show the shared
four-point solo and six-point versus health without changing gameplay.
Versus stacks the two original HUDs so they remain separate and readable.
Flying gun sentries, including Final Ninja level 7's bots, rotate their guns
and laser sights together at the original three degrees per tick during turns.

The new campaign combines city guards/scanners/lasers and factory drones,
acid and breakable cover. Gather three fusion cells before entering each
portal. Mission 10 adds the CHIMERA engine: attack its green vulnerable core,
avoid the telegraphed volleys, then collect the cells and exit. It fires
spread shots below half health. Service ledges give every mission a
non-grappling route; a physics-driven test checks objective reachability.
This geometry check excludes enemy damage and is not a full playthrough.

  WASD or arrows: move; Up/W: jump; Down/S: crouch or cloak
  Ninja/Fusion: tap left mouse for shuriken; hold left mouse to grapple
  Mouse aims; J also fires the primary weapon; hold K also grapples
  Up/down while attached: reel rope; release the hook button to let go
  Toxic/Fusion Space: use the equipped bomb exactly as original Toxic 2 does
  Toxic/Fusion Down + Space: remotely detonate deployed runner bombs
  Fusion right mouse: unused (the random impact throw has been removed)
  Ninja Space: alternate jump; Ninja right mouse: alternate grapple
  Keyboard K hooks upward in your facing direction; J fires horizontally
  Toxic left click/J/E: also throw; Q: cycle Basic / Platform / Digger / Runner
  Toxic Down + primary: remotely detonate runner bombs
  Fusion's bomb type changes at pickups, not with Q; empty specials become Basic
  Ninja's Platform emitters and Fusion's B1-B4 supplies equip/refill five charges
  P or Escape: pause/resume; R: restart
  M: mute/unmute; F11: fullscreen
  F3: show/hide FPS (also available on the main menu; preference is saved)
  Menus: mouse, or Tab/Up/Down and Enter/Space; Escape goes back

Local versus has five full-view arenas with fixed characters: P1 Ninja, P2 Toxic.
Ninja uses the mouse just as in singleplayer. Both players have six health; the last
survivor wins. At three minutes, remaining health decides; equal health or
a simultaneous knockout is a draw. Explosions can damage their owner.

  P1: WASD; P2: arrows
  Ninja: tap left mouse for stars; hold left mouse to grapple; mouse aims
  W/S reels Ninja's rope
  Toxic: Space places bombs; Down + Space remotely detonates runners
  J/K remain alternate Ninja star/hook controls; Q changes Toxic's bomb type
  Space does not trigger Ninja's singleplayer alternate jump in versus.
  Bombs use the same facing/posture-dependent launch as singleplayer.
  Every arena has the original Toxic 2 Basic, Platform, Digger and Runner
  emitters. Toxic collects/refills five bombs by approaching an emitter;
  its original collection animation must finish before it can refill again.
  Ninja cannot consume these pickups.
  Toxic's selected bomb type and ammunition use the original bomb HUD panel.

The approved concept and generated animation sources are preserved in
assets\crossover\reactor-shadow. tools\prepare-reactor-shadow.mjs removes
backgrounds and reproducibly aligns the frames in fusion.png.
tools\prepare-crossover-assets.mjs runs that processor and also generates
CHIMERA art and invokes tools\prepare-reactor-sanctum.mjs for the selected
Reactor Sanctum background. The concept and generated pixel-art source are
preserved in assets\crossover\reactor-sanctum; the reproducible 550x400,
128-color result is used in all menus, ten fusion missions and five arenas.
The same dependency-free script
builds three custom PCM music arrangements: title (100 BPM), missions
(112 BPM), and boss (136 BPM). They reorder two-bar melodic quotations from
both source game scores, alternating the lead over the other game's filtered
instrumentation, with a new synthesized drum/sub-bass part. See
assets\crossover\arrangement.json. They are arrangements of the original
music, not claims of newly composed source melodies.

Save: %APPDATA%\FinalNinjaVsToxic2\crossover.json
Records mission best times, versus wins, audio and FPS preference separately
from either original game's saves.

Final Ninja
-----------

20 original levels; native 25 Hz player movement, variable-height jumps,
wall jumps/sliding, shuriken, grappling/climbing/swinging and corner wrapping,
cloak, cash/health pickups, exits, guards, spiders, flying guns, snipers,
turrets, electric blocks, timed lasers, scanners/alerts, security gates,
enemy spawners, both boss stages, original art/audio, local progression,
level selection, practice mode, pause, restart, and sound/fullscreen toggles.

  WASD or arrows: move; up jumps, down cloaks while grounded
  Space: alternate jump
  Mouse: aim; tap left button to throw, hold to grapple
  Up/down while attached: shorten/extend the rope
  Climb to a wall hook with headroom: automatically jump off
  While swinging, press toward the anchor to pump; running acceleration
  is not applied on the rope
  Hold Down to stay cloaked; release Down before moving or firing
  Release mouse: detach
  P or Escape: pause/resume
  R: restart; M: mute/unmute; F11: fullscreen

Practice mode exposes all stages without requiring earlier clears.
Completed runs update unlocks and personal-best scores/cash.
Save: %APPDATA%\FinalNinjaVsToxic2\final-ninja.json

Toxic 2
-------

20 original main levels and 10 original secret levels, original art/audio,
native movement, four bomb types, destructible scenery, enemies/hazards,
boss encounters, menus, pause/restart, and local progression/save.

  WASD or arrows: move/jump/crouch
  Hold toward a wall to grab; press away to wall-jump
  If both horizontal keys are held, the last pressed direction wins
  Space: throw bombs
  Crouch + Space: detonate a deployed runner bomb
  P: pause; R: restart; M: mute/unmute; F11: fullscreen

Save: %LOCALAPPDATA%\Toxic2Native\save.json

Differences and verification scope
---------------------------------

These are playable native reimplementations, not fidelity-complete
instruction-for-instruction ports. Enemy/boss choreography, some collision
details, and other timeline-driven animation and
effects differ from Flash. Some story cutscenes and online account/scoreboard
integrations are not reproduced. Full playthroughs of every stage have not
been verified; loading and simulating a map is not proof of solvability.

The original SWFs and recovered ActionScript remain available separately
in ..\games and ..\decomps for comparison and further fidelity work.

Build and checks
----------------

Install stable Rust and the Windows C++ build tools (the standard MSVC
toolchain), then run from the repository root:

  powershell -File .\tools\build-windows.ps1

The script checks formatting, tests, and Clippy; builds all three release
executables; and packages them with their required assets in rust\dist.
Generated binaries/build outputs are ignored by Git.

Alternatively, from this rust directory:

  cargo run --release -p final-ninja-vs-toxic2
  cargo run --release -p final-ninja
  cargo run --release -p toxic2
  cargo test --workspace --locked
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked -- -D warnings

Cargo.lock pins the dependencies. GNU builds can also use MinGW.
The private portable rust-lld environment used during development needed
the imm32 import library and a flattened shcore archive; normal MSVC builds
do not use that workaround.

Bounded/headless checks of built executables:

  .\dist\FinalNinjaVsToxic2.exe --self-test
  .\dist\FinalNinjaVsToxic2.exe --campaign fusion --level 10 --character fusion --smoke-test 120
  .\dist\FinalNinjaVsToxic2.exe --campaign arena --level 5 --smoke-test 120
  .\dist\FinalNinjaVsToxic2.exe --scene splash --smoke-test 10 --screenshot splash.png
  .\dist\FinalNinja.exe --self-test
  .\dist\Toxic2.exe --self-test
  .\dist\FinalNinja.exe --level 10 --smoke-test 120
  .\dist\FinalNinja.exe --level 1 --smoke-test 120 --smoke-stealth
  .\dist\FinalNinja.exe --level 1 --smoke-test 180 --smoke-alert
  .\dist\Toxic2.exe --level 20 --smoke-test 120
  .\dist\Toxic2.exe --level 20 --secret --smoke-test 120

Gameplay tests cover movement/landing, variable jumps, rope attachment,
climbing/wrapping/release, projectile collision, cash/health collection,
cloak/scanners, guard vulnerability, boss completion, death/restart,
security gates/spawners, and save replacement. Source-reference fixtures
also compare original numerical particle, rectangle, and bomb behavior.

Final Ninja motion regressions additionally execute the recovered Player
methods to generate reference traces: 14 rope-control cases, four wall-hook
jump trajectories (left/right, tapped/held jump), four camera-easing traces,
and sprite registration. Native comparisons use a 1e-10 numerical tolerance.
Blue mines also compare body/leg layering and all four cardinal rotations
against the recovered Spider constructor; the body remains upright while
the legs rotate. Both original sprite components are rendered.
Camera/player presentation shares the fixed-step clock and interpolates
together; rendering at 30, 60, or 144 Hz leaves the physics unchanged.
An integration test climbs all the way to each wall hook and checks the
automatic upward exit, plus blocked-head and short-midair-rope exceptions.
Additional comparisons cover 75 swing input/contact cases, 170 stealth
fade frames, six stealth input sequences, seven 125-tick laser cycles,
flying shield fades, shielded/vulnerable damage, and firing/charge timing.
The exit's 14-frame child and each laser's independently looping beam
and emitter layers are checked against IDs/frame counts read directly
from the original SWF, including distinct exported animation images.
Level 6 tests load its actual foreground sensors, cross a beam, and
verify that mines spawn; stealth suppresses detection. Both Ninja bosses
also complete while remaining outside the player's view.
All twenty maps are audited for enemies in solid cells and dormant spawn
payloads. The original level-3 mine embedded in a wall now moves out using
the original cell-to-cell movement instead of remaining stuck.
Forty-four sensor cases compare all four fixed directions, both turning
phases, sweep reversals, and alert warm-up/cool-down against TripWire.as.
Rotating emitters follow their beams at one degree per 25 Hz tick.
The alarm comparison covers 650 frames of original sound-event gating,
panel fade, countdown, SAFE transition, and pulsing green/blue color offsets.
Repeated detection does not reset an active countdown. The native renderer
applies the original color offsets to the game world, not the HUD.
Electrical blocks attach the original 26-frame green arcs/corners only
to exposed edges; all sixteen adjacency patterns match TileMaker.as.
Their initial animation phases are deterministic rather than Flash-random.
Ninja menus use original title/level-map/help/popup/credits/ending artwork,
fonts, button stops and timeline clocks. All six animated help pages and
the original 766-frame ending are available. Menu time is independent of
gameplay and display rate. Native dynamic-font rasterization can differ
slightly. Achievement bonuses now track their original gameplay
conditions and appear in level results instead of remaining zero. See
final-ninja\MENUS.txt for screen coverage and offline behavior.
Spotlights follow the original 200-frame horizontal/vertical paths and draw
their following light trails with Lighten blending. Alarm detection uses
the moving 30-pixel light circle, not the decorative trail; cloak and
partially faded lights suppress detection. Comparisons cover all 401 poses,
108 collision cases, 80 fade frames, and actual level-8 spotlight crossings.

Toxic 2 comparisons execute the recovered AS2 robot, airborne movement,
key-event, camera/background, sprite-font, typewriter, and transport methods.
They cover robot floor/ledge/slope/wall traces, wall-grab/press-away jumps,
both held-key priorities, original background/raster registration, and
off-screen boss death, door unlocking, and exit progression.
Completion now plays the original 35-frame warp-out and sounds before
the original animated results panel. Headings/buttons use the original
Toxic glyphs; HUD/information text uses the original FFF 8px fonts,
colors, explicit line breaks and typewriter timing.
The ending cinematic is not restored; the native world freezes during
transport. Flash TextField wrapping/rasterization and information display
lifetime are not exact. See toxic2\README.md for the full comparison scope.
Decorative fans no longer apply an invented continuous lift. Their original
SWF sprite trees contain no lift actions; actual level-1/4 vent locations
and their left edges are checked against otherwise identical terrain.
Damage now enters the original jumping state instead of retaining falling
or wall movement. Sixteen contact/cooldown cases execute Player.as methods;
a level-6 spider contact regression also checks ceilings and repeated hits.
Digger bombs now select the original directional drilling sprites with
independent blink/fuse clocks, hidden underground frames, and registered
blast art. Six conveyor loops and rotating laser heads/sparks are restored.
Comparisons cover 707 pre-explosion snapshots, 240 lifecycle ticks, 231
original bitmap/frame layers, and 60 laser-head rotation cases. Drilling
still uses generic circular cuts rather than the original directional
80x46/46x80 masks and edge cleanup; laser collision details still differ.
Level 6 keeps the rightmost 192 pixels hidden until the original passage
trigger is reached (x > 1860, feet y = 1280), then releases the camera at
four pixels per tick. Source traces cover threshold boundaries, returning
after a reveal, and the absence of this restriction in secret/other maps.
An actual-map regression bombs the wall, then walks through the opening.
Bomb zappers scan in two-degree steps from -80 to +80, sample up to
600 pixels, draw the original pink zap for ten ticks, then wait thirty.
They pause off-screen and explode bombs instead of silently deleting them.
The source comparison covers 444 frames; actual original sprite pixels
drive native bomb hits, including digger activation rather than removal.
Toxic menus now use original title/map/help/options/pause/results artwork,
fonts, animation and stopped button states. Main and secret zones share
the original map. Online scores remain offline; final Continue returns to
the map rather than replaying the ending cinematic. Native confirmations
reuse original artwork rather than nonexistent original confirmation clips.
Platform bombs now use the original player-timeline launch markers, wide
collision boundaries, launch velocities and five-tick freeze. Airborne
platform bombs deploy below the player's feet rather than at hand height.
Ordinary lasers use the original two-pass sampling and trigonometry and
stop on opaque robot/bomb pixels, including animated spider arms. Normal
laser beams do not detonate bombs; that remains the bomb zapper's behavior.
Settled basic bombs additionally recheck their support so destroyed floors
cannot leave them floating. This deliberately fixes the original Flash
zero-velocity shortcut rather than preserving that defect.
Tutorial gates now follow the first terminal's hack/read trigger and open
in eleven-tick segments instead of disappearing after an unrelated blast.
Boss gates retain their opening/closing clips after collision transitions.
Bomb stations record collection time and finish the original 35-tick
collection/recharge animation before allowing another refill.

These are focused source-method comparisons, not proof that the entire
Rust games run EXACTLY like Flash. The reference harness removes type
annotations and stubs display/audio/input in Node; it does not execute
the original Flash VM. Camera-target selection and the differences listed
above remain outside the verified parity scope.
Stealth reproduces body fading, overlay-blended outlines, and eye glow;
it does not reproduce Flash's cached, previous-frame masked screen grab.
Ninja also restores the original parallax sky/building layers and traffic,
death explosion/sound, wall-slide effects and HUD/tutorial/boss panels.
Decoration overhangs remain visible when their tile origin is off-screen.
Original glass placement is preserved in levels 11, 12, 14, 15 and 19;
glass has not been invented for maps that did not contain it.

Reproduce maps, reference fixtures, and rendering assets
------------------------------------------------------

From the repository root:

  node .\tools\prepare-crossover-assets.mjs
  node .\tools\prepare-rust-assets.mjs
  node .\tools\reference-fixtures.mjs
  node .\tools\reference-ninja-motion.mjs
  node .\rust\toxic2\reference-gameplay.mjs
  node .\rust\toxic2\reference-gameplay.mjs --check
  node .\rust\toxic2\reference-player-contact.mjs --check
  node .\rust\toxic2\reference-digger.mjs --check
  node .\rust\toxic2\reference-bomb-laser.mjs --check

The game-specific export helpers in ..\tools use FFDec and Java to export
the original sprites/audio; see their parameters and ..\decomps\README.txt.
Ninja menu assets are regenerated separately with
tools\export-ninja-ui.ps1 -JavaExe <java.exe> -FfdecJar <ffdec.jar>.
Toxic 2 registration/background/font/transport regeneration commands are
listed in toxic2\README.md (repair-assets.ps1 and restore-presentation.ps1).
Its digger/conveyor/laser art is regenerated with
rust\toxic2\restore-digger.ps1 -Tools <portable-tools-directory>.
The build/run commands above do not require Java or FFDec.

Game code and data remain the property of their original owners.
