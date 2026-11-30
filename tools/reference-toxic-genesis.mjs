import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const provenance = {};
function source(path) {
  const bytes = readFileSync(join(root, path));
  provenance[path] = createHash("sha256").update(bytes).digest("hex");
  return bytes.toString("utf8");
}
const original = source("decomps/toxic2/scripts/__Packages/com/nitrome/toxic/Game.as");
const level = source("rust/assets/toxic2/level15.xml");
const cols = +level.match(/cols='(\d+)'/)[1];
const rows = +level.match(/rows='(\d+)'/)[1];
const background = level.match(/<bg>(.*?)<\/bg>/)[1].split(",").map(Number);
const grid = background.flatMap((id, i) => id === 240 ? [i] : []);
const center = grid.find(i => [-1, 0, 1].every(dy => [-1, 0, 1].every(dx => background[i + dy * cols + dx] === 240)));
const x = center % cols * 32 + 16, y = Math.floor(center / cols) * 32 + 16;
const context = vm.createContext({ _global: {}, _root: {}, com: { nitrome: { toxic: {} } } });
const globals = source("decomps/toxic2/scripts/__Packages/com/nitrome/toxic/Global.as")
  .replace("class com.nitrome.toxic.Global", "class Global")
  .replace(/^   (static )?var /gm, "   $1").replace("function Global(", "constructor(");
vm.runInContext(`${globals}\ncom.nitrome.toxic.Global=Global`, context);
function method(name) {
  const sig = new RegExp(`function ${name}\\(([^)]*)\\)\\s*\\{`).exec(original);
  const start = sig.index + sig[0].length;
  let end = start, depth = 1;
  while (depth) { if (original[end] === "{") depth++; if (original[end] === "}") depth--; end++; }
  return vm.compileFunction(original.slice(start, end - 1), sig[1].split(",").map(s => s.trim()).filter(Boolean), { parsingContext: context });
}
let writes = [];
class Bitmap {
  constructor(name) { this.name = name; }
  static loadBitmap(name) { return new Bitmap(name); }
  getPixel32() { return 0; }
  threshold() {}
  dispose() {}
  copyPixels(bitmap, rect, dest, mask, maskPoint, merge) {
    if (this.name === "solid") writes.push({ bitmap: bitmap.name, rect, dest, mask: mask.name, maskPoint, merge });
  }
}
context.flash = {
  display: { BitmapData: Bitmap },
  geom: {
    Rectangle: class { constructor(x, y, width, height) { Object.assign(this, { x, y, width, height }); } },
    Point: class { constructor(x, y) { Object.assign(this, { x, y }); } },
  },
};
const traces = [];
const offsets = [];
for (const [kind, symbol, growthFrame] of [[1, 1373, 13], [2, 1398, 15], [3, 1421, 15], [4, 1444, 15], [100, 1468, 15]]) {
  let attachment;
  const game = {
    genesis: true, genesis_list: [],
    startCreateGround: method("startCreateGround"), createGround: method("createGround"),
    cutHole: method("cutHole"), startScreenShake() {}, removeBomb() {}, removeRobot() {},
    bomb_holder: { bomb: { getFinishedExplode: () => false } },
    explosion_holder: { getNextHighestDepth: () => 1, attachMovie(...args) { attachment = args[3]; }, bomb: { init() {} } },
  };
  method("createExplosion").call(game, x, y + 10, "bomb", kind, 0);
  offsets.push({ kind, bomb: [x, y + 10], explosion: [attachment._x, attachment._y] });
  context._root.game = game;
  Object.assign(context._global, {
    ground_bmp: new Bitmap("ground"), solid_bmp: new Bitmap("solid"), genesis_bmp: new Bitmap("genesis"),
  });
  const folder = `decomps/toxic2/scripts/DefineSprite_${symbol}_explosion${kind}`;
  const cut = vm.compileFunction(source(`${folder}/frame_5/DoAction.as`), [], { parsingContext: context });
  const grow = vm.compileFunction(source(`${folder}/frame_${growthFrame}/DoAction.as`), [], { parsingContext: context });
  const explosion = { _x: x, _y: y, cutHole: () => game.cutHole(x, y, "bomb") };
  const frames = [];
  for (let age = 1; age <= 32; age++) {
    writes = [];
    game.createGround();
    if (age === 5) cut.call(explosion);
    if (age === growthFrame) grow.call(explosion);
    frames.push({ age, writes, pending: game.genesis_list.length });
  }
  traces.push({ kind, x, y, frames });
}
const images = readdirSync(join(root, "decomps/toxic2/images"));
const bitmaps = Object.fromEntries(["transparent_hole", ...Array.from({ length: 14 }, (_, i) => `ground_grow_${i + 1}`)]
  .map(name => {
    const file = `decomps/toxic2/images/${images.find(file => file.endsWith(`_${name}.png`))}`;
    if (!existsSync(join(root, file))) throw Error(`Missing original bitmap ${name}`);
    source(file);
    return [name, file];
  }));
const output = `${JSON.stringify({ provenance, cols, rows, grid, offsets, traces, bitmaps }, null, 2)}\n`;
const destination = join(root, "rust/toxic2/tests/fixtures/genesis-actionscript.json");
if (process.argv.includes("--check")) {
  if (readFileSync(destination, "utf8") !== output) throw Error("Stale genesis source reference");
} else writeFileSync(destination, output);
console.log("Executed original explosion offsets, frame callbacks, masked genesis stamps, and all 14 growth frames.");
