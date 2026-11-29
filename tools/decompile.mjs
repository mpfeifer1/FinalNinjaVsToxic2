import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const java = process.env.JAVA_EXE ?? "java";
const ffdec = process.env.FFDEC_JAR;
if (!ffdec || !existsSync(ffdec)) {
  throw new Error("Set FFDEC_JAR to ffdec.jar; optionally set JAVA_EXE to java.exe.");
}

function exportGame(input, output, cleanControlFlow = false) {
  mkdirSync(output, { recursive: true });
  const result = spawnSync(
    java,
    [
      "-Xmx2g",
      "-Djava.awt.headless=true",
      "-jar",
      ffdec,
      "-config",
      `autoDeobfuscate=${cleanControlFlow},simplifyExpressions=${cleanControlFlow}`,
      "-onerror",
      "abort",
      "-timeout",
      "120",
      "-exportTimeout",
      "900",
      "-export",
      "script,image,shape,morphshape,sound,font,binaryData,symbolClass,text",
      output,
      input,
    ],
    { stdio: "inherit" },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`FFDec failed for ${input}: ${result.status}`);
}

function checkSwf(bytes) {
  if (bytes.length < 8) throw new Error("Truncated SWF header");
  const signature = bytes.toString("ascii", 0, 3);
  const size = bytes.readUInt32LE(4);
  const unpacked = signature === "CWS" ? inflateSync(bytes.subarray(8)) : bytes.subarray(8);
  if (!["CWS", "FWS"].includes(signature) || unpacked.length + 8 !== size) {
    throw new Error("Invalid SWF signature or uncompressed length");
  }
}

const ninja = join(root, "decomps", "finalninja");
const wrapper = join(ninja, "wrapper");
const payload = join(ninja, "game.swf");
exportGame(join(root, "games", "finalninja.swf"), wrapper);

// Main.as subtracts the byte index, inflates the result, then loads that SWF.
const embedded = readdirSync(join(wrapper, "binaryData")).filter((name) => name.endsWith(".bin"));
if (embedded.length !== 1) throw new Error("Expected one Final Ninja loader payload");
const encoded = readFileSync(join(wrapper, "binaryData", embedded[0]));
const decoded = Buffer.alloc(encoded.length);
for (let index = 0; index < decoded.length; index++) {
  decoded[index] = (encoded[index] - (index % encoded.length)) & 0xff;
}
const game = inflateSync(decoded);
checkSwf(game);
writeFileSync(payload, game);
exportGame(payload, join(ninja, "game"), true);
exportGame(join(root, "games", "toxic2.swf"), join(root, "decomps", "toxic2"));
