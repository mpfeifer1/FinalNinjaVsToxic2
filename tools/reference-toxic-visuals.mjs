import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import vm from "node:vm";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const bytes = fs.readFileSync(path.join(root, "games", "toxic2.swf"));
const swf = bytes.toString("ascii", 0, 3) === "CWS" ? zlib.inflateSync(bytes.subarray(8)) : bytes.subarray(8);
class Bits {
  constructor(data, offset = 0) { this.data = data; this.bit = offset * 8; }
  unsigned(n) {
    let value = 0;
    for (let i = 0; i < n; i++, this.bit++) value = value * 2 + ((this.data[this.bit >> 3] >> (7 - (this.bit & 7))) & 1);
    return value;
  }
  signed(n) { const value = this.unsigned(n); return n && value >= 2 ** (n - 1) ? value - 2 ** n : value; }
  get offset() { return Math.ceil(this.bit / 8); }
}
function matrix(data, offset) {
  const b = new Bits(data, offset);
  let sx = 1, sy = 1, r0 = 0, r1 = 0;
  if (b.unsigned(1)) { const n = b.unsigned(5); sx = b.signed(n) / 65536; sy = b.signed(n) / 65536; }
  if (b.unsigned(1)) { const n = b.unsigned(5); r0 = b.signed(n) / 65536; r1 = b.signed(n) / 65536; }
  const n = b.unsigned(5), x = b.signed(n) / 20, y = b.signed(n) / 20;
  return { matrix: [sx, r0, r1, sy, x, y], end: b.offset };
}
function tags(data, start = 0) {
  const result = [];
  for (let at = start; at + 2 <= data.length;) {
    const header = data.readUInt16LE(at); at += 2;
    let size = header & 63;
    if (size === 63) { size = data.readUInt32LE(at); at += 4; }
    result.push({ code: header >> 6, data: data.subarray(at, at + size) });
    at += size;
    if (header >> 6 === 0) break;
  }
  return result;
}
const bounds = new Bits(swf), bits = bounds.unsigned(5);
for (let i = 0; i < 4; i++) bounds.signed(bits);
const rootTags = tags(swf, bounds.offset + 4);
const sprites = new Map(rootTags.filter(t => t.code === 39).map(t => [t.data.readUInt16LE(0), { count: t.data.readUInt16LE(2), tags: tags(t.data, 4) }]));
function labels(id) {
  const result = {}; let frame = 1;
  for (const tag of sprites.get(id).tags) {
    if (tag.code === 43) result[tag.data.toString("utf8").replace(/\0.*$/s, "")] = frame;
    if (tag.code === 1) frame++;
  }
  return result;
}
function display(timeline, wanted) {
  const live = new Map(); let frame = 1;
  for (const tag of timeline) {
    const d = tag.data;
    if (tag.code === 28) live.delete(d.readUInt16LE(0));
    if (tag.code === 26) {
      const flags = d[0], depth = d.readUInt16LE(1);
      let at = 3;
      const item = flags & 1 ? { ...live.get(depth) } : {};
      if (flags & 2) { item.id = d.readUInt16LE(at); at += 2; }
      if (flags & 4) { const m = matrix(d, at); item.matrix = m.matrix; at = m.end; }
      if (flags & 8) {
        const c = new Bits(d, at), add = c.unsigned(1), multiply = c.unsigned(1), n = c.unsigned(4);
        for (let i = 0; i < (add + multiply) * 4; i++) c.signed(n);
        at = c.offset;
      }
      if (flags & 16) at += 2;
      if (flags & 32) item.name = d.toString("utf8", at, d.indexOf(0, at));
      live.set(depth, item);
    }
    if (tag.code === 1 && frame++ === wanted) break;
  }
  return [...live.values()];
}
function method(file, name, context) {
  const source = fs.readFileSync(path.join(root, "decomps", "toxic2", "scripts", "__Packages", "com", "nitrome", "toxic", `${file}.as`), "utf8");
  const signature = source.match(new RegExp(`function ${name}\\(([^)]*)\\)\\s*\\{`));
  const start = signature.index + signature[0].length;
  let end = start, depth = 1;
  for (; depth; end++) { if (source[end] === "{") depth++; if (source[end] === "}") depth--; }
  return vm.runInNewContext(`(function(${signature[1]}){${source.slice(start, end - 1)}})`, context);
}
const health = { health_percent: 100, health_dec: 25, health_mask: {} };
const context = { _root: { game: { gameOver() {} } } };
for (const name of ["doDisplay", "loseHealth", "boostHealth", "loseAllHealth"]) health[name] = method("HealthPanel", name, context);
const healthTrace = [];
for (const action of ["doDisplay", "loseHealth", "loseHealth", "boostHealth", "loseAllHealth", "boostHealth", "boostHealth", "boostHealth", "boostHealth", "boostHealth"]) {
  health[action](); healthTrace.push({ action, percent: health.health_mask._xscale });
}
const pickupEvents = [];
const pickup = {
  collected: false, bomb_type: 3,
  gotoAndStop(state) { pickupEvents.push(["pickup", state]); },
  spawner: { gotoAndStop(state) { pickupEvents.push(["spawner", state]); } },
  game: { setBombType(type) { pickupEvents.push(["type", type]); } },
};
const pickupContext = { _root: { bomb_panel: { collectBomb(type) { pickupEvents.push(["hud", type]); } } } };
for (const name of ["doCollect", "finishCollect"]) pickup[name] = method("BombCollect", name, pickupContext);
pickup.doCollect(); pickup.doCollect(); pickup.finishCollect(); pickup.doCollect();
const font = rootTags.find(t => t.code === 75 && t.data.readUInt16LE(0) === 24).data;
const flags = font[2], n = 5 + font[4], glyphs = font.readUInt16LE(n), table = n + 2;
const width = flags & 8 ? 4 : 2;
const codeTable = table + (width === 4 ? font.readUInt32LE(table + glyphs * width) : font.readUInt16LE(table + glyphs * width));
const codeWidth = flags & 4 ? 2 : 1, advances = codeTable + glyphs * codeWidth + 6;
const numericAdvances = {};
for (let i = 0; i < glyphs; i++) {
  const code = codeWidth === 2 ? font.readUInt16LE(codeTable + i * 2) : font[codeTable + i];
  if (code >= 48 && code <= 57) numericAdvances[String.fromCharCode(code)] = font.readInt16LE(advances + i * 2) / 20480 * 8;
}
const gameSource = fs.readFileSync(path.join(root, "decomps", "toxic2", "scripts", "__Packages", "com", "nitrome", "toxic", "Game.as"), "utf8");
const doorFill = Number(gameSource.match(/function drawDoor[\s\S]*?fillRect\([^;]*?,(\d+)\);/)[1]);
const stationFill = Number(gameSource.match(/id >= 244 && id <= 246 \|\| id == 273[\s\S]*?fillRect\([^;]*?,(\d+)\);/)[1]);
const rgba = color => [(color >>> 16) & 255, (color >>> 8) & 255, color & 255, color >>> 24];
const fixture = {
  source: "Original toxic2.swf binary display lists, font metrics and executed recovered HealthPanel/BombCollect methods",
  sha256: createHash("sha256").update(bytes).digest("hex"),
  timelines: Object.fromEntries([2205, 2204, 2202, 2203, 1297, 1471, 1295, 1296, 471, 470, 928, 931, 934, 937].map(id => [id, { frames: sprites.get(id).count, labels: labels(id) }])),
  spiderLegs: display(sprites.get(2204).tags, 1).filter(d => d.name?.startsWith("leg")),
  hud: display(rootTags, 130).filter(d => ["bomb_panel", "health_panel", "powercell_panel", "boss_health_panel"].includes(d.name) || d.id === 1926),
  numericAdvances, healthTrace, pickupEvents,
  collisionFills: { door: rgba(doorFill), station: rgba(stationFill) },
};
const destination = path.join(root, "rust", "toxic2", "tests", "fixtures", "visuals-actionscript.json");
fs.writeFileSync(destination, JSON.stringify(fixture, null, 2) + "\n");
console.log(`Read original nested timelines/font metrics and executed HUD/pickup methods: ${destination}`);
