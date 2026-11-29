Recovered ActionScript and assets
================================

Generated from the original SWFs in ..\games using JPEXS Free Flash
Decompiler (FFDec) 26.6.0 and a Java 21 runtime.

finalninja\wrapper\
  The original outer SWF's ActionScript 3 loader and embedded payload.
  Its obfuscated identifiers and control flow are retained.

finalninja\game.swf
  The inner game SWF recovered from the loader's embedded binary.
  Following wrapper\scripts\Main.as, subtract each byte's index modulo
  the payload length, wrap to a byte, and zlib-decompress the result.
  The original downloaded SWF is not modified.

finalninja\game\
  The actual Final Ninja game: 598 ActionScript 3 source files.
  FFDec's automatic deobfuscation and expression simplification are
  enabled to remove control-flow traps from the recovered source.

toxic2\
  Toxic 2: 950 ActionScript 2 source files, including frame scripts,
  MovieClip event handlers, game classes, and bundled library classes.

Each export includes scripts and the available images, shapes,
morphshapes, sounds, fonts, binary data, symbol mappings, and text.
Decompilation does not reconstruct the author's original project.
Original SWFs retain the authoritative timeline and display-list data.

Reproduce from the repository root in PowerShell:

  $env:JAVA_EXE = 'C:\path\to\java.exe'
  $env:FFDEC_JAR = 'C:\path\to\ffdec.jar'
  node .\tools\decompile.mjs

Node.js is required for the extraction script. FFDec and Java are external
tools, not vendored into this repository.

FFDec: https://github.com/jindrapetrik/jpexs-decompiler
The recovered game code and assets belong to their original owners.
