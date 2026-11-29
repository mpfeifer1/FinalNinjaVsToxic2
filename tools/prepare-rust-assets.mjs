import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const assets = join(root, "rust", "assets");
const ninja = join(assets, "finalninja");
const toxic = join(assets, "toxic2");
mkdirSync(ninja, { recursive: true });
mkdirSync(toxic, { recursive: true });

const binary = join(root, "decomps", "finalninja", "game", "binaryData");
const files = readdirSync(binary);
for (let level = 1; level <= 20; level++) {
  const matches = files.filter((name) => name.endsWith(`.Levels_Level${level}.bin`));
  if (matches.length !== 1) throw new Error(`Missing or ambiguous Final Ninja level ${level}`);
  copyFileSync(join(binary, matches[0]), join(ninja, `level${String(level).padStart(2, "0")}.xml`));
}

function decodeLiteral(literal) {
  // FFDec uses JavaScript-compatible strings, with escaped apostrophes as well.
  return JSON.parse(`"${literal.replace(/\\'/g, "'")}"`);
}

const frame = readFileSync(
  join(root, "decomps", "toxic2", "scripts", "frame_2", "DoAction.as"),
  "utf8",
);
const levels = new Map(
  [...frame.matchAll(/_root\.level_data\["([^"]+)"\]\s*=\s*"((?:\\.|[^"\\])*)";/g)]
    .map((match) => [match[1], decodeLiteral(match[2])]),
);
const index = [];
for (let secret = 0; secret <= 1; secret++) {
  for (let level = 1; level <= 20; level++) {
    const key = `${createHash("md5").update(`juicy_${level}_${secret}`).digest("hex")}.xml`;
    const xml = levels.get(key);
    if (xml === undefined) {
      if (!secret) throw new Error(`Missing Toxic 2 level ${level}`);
      continue;
    }
    const filename = `${secret ? "secret" : "level"}${String(level).padStart(2, "0")}.xml`;
    writeFileSync(join(toxic, filename), xml);
    index.push({ level, secret: Boolean(secret), filename, original: key });
    levels.delete(key);
  }
}
if (index.length !== 30 || levels.size !== 0) throw new Error("Unmapped Toxic 2 levels");
writeFileSync(join(toxic, "index.json"), `${JSON.stringify(index, null, 2)}\n`);
console.log(`Prepared 20 Final Ninja levels and ${index.length} Toxic 2 levels.`);
