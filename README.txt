FinalNinjaVsToxic2
=================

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
Then double-click Play-FinalNinja.cmd or Play-Toxic2.cmd to launch them.
They use native Rust gameplay/rendering, not a Flash player or emulator.
These reimplementations are playable, but not fidelity-complete copies.
See rust\README.txt for controls, build instructions, and differences.

Windows downloads and releases
-----------------------------

Download FinalNinjaVsToxic2-windows-x64.zip from this repository's GitHub
Releases page. Extract the entire ZIP, then run FinalNinja.exe or Toxic2.exe.
Keep the included assets folder beside both executables.

The Windows release workflow checks formatting, tests and Clippy, builds both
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
