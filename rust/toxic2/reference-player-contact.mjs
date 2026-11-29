import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";
import { inflateSync } from "node:zlib";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const sourcePath = "decomps/toxic2/scripts/__Packages/com/nitrome/toxic/Player.as";
const globalPath = "decomps/toxic2/scripts/__Packages/com/nitrome/toxic/Global.as";
const source = readFileSync(join(root, sourcePath), "utf8");
const globals = readFileSync(join(root, globalPath), "utf8");
const Global = Object.fromEntries([...globals.matchAll(/static var (\w+) = (-?[\d.]+);/g)].map(([, key, value]) => [key, +value]));
const hitVy = +source.match(/var hit_vy = (-?[\d.]+);/)[1];
let hits = 0, sounds = 0;
const context = vm.createContext({
  com: { nitrome: { toxic: { Global } } }, _global: {},
  _root: {
    game: Object.fromEntries(["danger_holder", "explosion_holder", "laser_holder", "missile_holder", "player_holder", "acid_holder"].map(name => [name, name])),
    health_panel: { loseHealth() { hits++; } }, sfx: { playSound() { sounds++; } },
  },
  flash: {
    geom: { Matrix: function () { this.tx = 0; this.ty = 0; }, ColorTransform: function () {} },
    display: { BitmapData: function () {
      this.danger = false;
      this.draw = target => { this.danger ||= ["danger_holder", "explosion_holder", "laser_holder", "missile_holder"].includes(target); };
      this.getColorBoundsRect = () => ({ width: this.danger ? 1 : 0 });
      this.dispose = () => {};
    } },
  },
});
function method(name) {
  const signature = new RegExp(`function ${name}\\(([^)]*)\\)\\s*\\{`).exec(source);
  if (!signature) throw Error(`Missing Player.${name}`);
  const start = signature.index + signature[0].length;
  let end = start, depth = 1;
  while (depth) { if (source[end] === "{") depth++; if (source[end] === "}") depth--; end++; }
  return vm.compileFunction(source.slice(start, end - 1), signature[1].split(",").filter(Boolean), { parsingContext: context });
}
const startHit = method("startHit"), checkCollisions = method("checkCollisions");
const contact = [];
for (const state of ["STAND", "JUMP", "FALL", "WALL"]) {
  for (const cooldown of [0, 1, 59, 60]) {
    hits = 0; sounds = 0;
    const p = { _x: 300, _y: 400, state: Global[state], hit: false, hit_count: cooldown,
      hit_vy: hitVy, vy: 3, updateAnim() {}, startHit };
    checkCollisions.call(p);
    contact.push({ state, cooldown, damage: hits, sounds, vy: p.vy, phase: p.state === Global.JUMP ? "Jump" : state,
      resultingCooldown: p.hit_count });
  }
}
const swfPath = "games/toxic2.swf", swf = readFileSync(join(root, swfPath));
const body = swf.toString("ascii", 0, 3) === "CWS" ? inflateSync(swf.subarray(8)) : swf.subarray(8);
function tags(data, offset) {
  const result = [];
  while (offset + 2 <= data.length) {
    const header = data.readUInt16LE(offset); offset += 2;
    let length = header & 63;
    if (length === 63) { length = data.readUInt32LE(offset); offset += 4; }
    result.push({ code: header >> 6, data: data.subarray(offset, offset + length) });
    offset += length;
    if ((header >> 6) === 0) break;
  }
  return result;
}
const rootTags = tags(body, Math.ceil((5 + 4 * (body[0] >> 3)) / 8) + 4);
const sprites = new Map(rootTags.filter(t => t.code === 39).map(t => [t.data.readUInt16LE(0), t.data]));
const exports = new Map();
for (const tag of rootTags.filter(t => t.code === 56)) {
  let offset = 2;
  for (let i = 0; i < tag.data.readUInt16LE(0); i++) {
    const id = tag.data.readUInt16LE(offset); offset += 2;
    const end = tag.data.indexOf(0, offset);
    exports.set(tag.data.toString("utf8", offset, end), id);
    offset = end + 1;
  }
}
const fans = [186, 187].map(tile => {
  const seen = new Set(), timelines = [];
  function visit(id) {
    if (seen.has(id) || !sprites.has(id)) return;
    seen.add(id);
    const sprite = sprites.get(id), children = tags(sprite, 4);
    if (children.some(t => t.code === 4 || t.code === 70)) throw Error(`Unsupported fan placement in ${id}`);
    if (children.some(t => t.code === 12 || (t.code === 26 && (t.data[0] & 128)))
        || rootTags.some(t => t.code === 59 && t.data.readUInt16LE(0) === id)) {
      throw Error(`Fan ${tile} has actions: inspect before claiming it is decorative`);
    }
    timelines.push({ id, frames: sprite.readUInt16LE(2) });
    for (const t of children) if (t.code === 26 && (t.data[0] & 2)) visit(t.data.readUInt16LE(3));
  }
  const id = exports.get(`tile_${tile}`);
  if (!id) throw Error(`Missing original fan ${tile}`);
  visit(id);
  return { tile, timelines, playerLift: false };
});
const output = {
  provenance: [sourcePath, globalPath, swfPath].map(path => ({ path, sha256: createHash("sha256").update(readFileSync(join(root, path))).digest("hex") })),
  scope: "Actual Player.checkCollisions/startHit executed. Host bitmap overlap fixed to danger=true, acid=false; not pixel-overlap parity. Fan sprite trees independently audited for absence of actions/clip handlers/class initialization.",
  contact, fans,
};
const file = join(root, "rust", "toxic2", "tests", "fixtures", "player-contact-actionscript.json");
const json = `${JSON.stringify(output, null, 2)}\n`;
if (process.argv.includes("--check")) {
  if (readFileSync(file, "utf8") !== json) throw Error("Player-contact source reference is stale");
} else {
  writeFileSync(file, json);
}
console.log(`Executed original AS2: ${contact.length} contact/cooldown cases; both original fan sprite trees have no lift actions.`);
