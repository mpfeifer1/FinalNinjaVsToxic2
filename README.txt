FinalNinjaVsToxic2
=================

Play the crossover
------------------

Double-click Play-FinalNinjaVsToxic2.cmd after building, or launch
rust\dist\FinalNinjaVsToxic2.exe. The original standalone games remain available.

The crossover has the approved Reactor Sanctum pixel-art menus and mission
background, the Reactor Shadow Fusion ninja with
128 animation frames and a giant radioactive chest emblem, rearranged
soundtracks using both games' melodic phrases and instrumentation, all 20
Final Ninja maps, all 20 main and 10 secret Toxic 2 maps, ten new fusion
missions with a new CHIMERA boss, and five local two-player versus arenas.
Versus preserves Ninja's stars and rope and Toxic's original bombs. Every
arena has Toxic 2 emitters for Basic, Platform, Digger and Runner bombs.
All three singleplayer characters and all missions are available immediately.
All campaigns and versus share one 30 Hz crossover engine for player movement,
collision, ropes, projectiles and bombs. The standalone games are unchanged.
FPS is displayed by default; F3 or the main-menu setting toggles it and saves
the preference. See rust\README.txt for controls and details.

Original Nitrome Flash game files downloaded on 2026-11-28.
The games and their assets belong to Nitrome; no ownership is claimed.

Final Ninja
  File: games\finalninja.swf
  Page: http://www.nitrome.com/games/finalninja/?game=finalninja
  Download: http://www.nitrome.com/games/finalninja/finalninja.swf
  Size: 2438909 bytes
  SHA256: 268da0737d679a98f620d769afb0b763aff0e98825c3d63d1973daac0a7c5ebf

Toxic 2
  File: games\toxic2.swf
  Page: http://www.nitrome.com/games/finalninja/?game=toxic2
  Download: http://www.nitrome.com/games/toxic2/toxic2.swf
  Size: 2235855 bytes
  SHA256: 6e6ea06d598b7cf5067dc351bc4ad6413273692d06359dffbb37c4d81d77cd97

Both original files have valid compressed SWF headers and decompress to
their declared lengths. They are preserved unchanged.

Recovered ActionScript and original assets are in decomps\.
Native Rust source is in rust\. Build playable Windows executables with:
  powershell -File .\tools\build-windows.ps1
Builds are generated in rust\dist\ and are not committed to Git.
Then double-click Play-FinalNinjaVsToxic2.cmd, Play-FinalNinja.cmd or
Play-Toxic2.cmd to launch them.
They use native Rust gameplay/rendering, not a Flash player or emulator.
These reimplementations are playable, but not fidelity-complete copies.
See rust\README.txt for controls, build instructions, and differences.

Windows downloads and releases
-----------------------------

Download FinalNinjaVsToxic2-windows-x64.zip from this repository's GitHub
Releases page. Extract the entire ZIP, then run FinalNinjaVsToxic2.exe,
FinalNinja.exe or Toxic2.exe. Keep assets beside all executables.

The Windows release workflow checks formatting, tests and Clippy, builds all
games, and runs their packaged self-tests before publishing the ZIP as a
GitHub Release asset. Executables stay out of Git history.

After committing and pushing the workflow and desired source changes, publish
a version by pushing a tag:

  git tag v0.1.0
  git push origin v0.1.0

Tags beginning with v trigger publication. Actions > Windows release > Run
workflow can also build an existing version tag. The tag must contain the
build files; automatic tag runs also require the workflow in that tagged
commit. Rerunning the workflow replaces that release's ZIP.
The workflow uses GitHub's automatic token; no additional secret is needed.

Modern browsers do not run Flash natively. Open the SWFs with a compatible
standalone Flash player or an emulator such as Ruffle. Compatibility and
any original site restrictions still depend on the game and player.
