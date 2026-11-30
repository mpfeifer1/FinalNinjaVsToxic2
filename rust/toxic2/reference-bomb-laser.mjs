import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const provenance = {};
function source(path) {
  const bytes = readFileSync(join(root, path));
  provenance[path] = createHash("sha256").update(bytes).digest("hex");
  return bytes.toString("utf8");
}
const context = { MovieClip: class {}, com: { nitrome: { toxic: {} } }, _root: {} };
for (const name of ["Global", "PlatformBomb", "TrigLookup", "Laser", "FirstInfoPoint"]) {
  const text = source(`decomps/toxic2/scripts/__Packages/com/nitrome/toxic/${name}.as`);
  const code = text.replace(`class com.nitrome.toxic.${name}`, `class ${name}`)
    .replace(/^   (static )?var /gm, "   $1").replace(`function ${name}(`, "constructor(")
    .replace(/^   function /gm, "   ");
  vm.runInNewContext(`${code}\nglobalThis.${name}=${name}`, context, { timeout: 1000 });
  context.com.nitrome.toxic[name] = context[name];
}
const xml = source("rust/assets/toxic2/original/timeline.xml");
function attrs(text) {
  return Object.fromEntries([...text.matchAll(/(\w+)="([^"]*)"/g)].map(([, k, v]) => [k, v]));
}
function sprite(id) {
  const text = xml.match(new RegExp(`<item type="DefineSpriteTag"[^>]*spriteId="${id}"[^>]*>([\\s\\S]*?)</subTags>`))?.[1];
  if (!text) throw Error(`Missing original sprite ${id}`);
  return [...text.matchAll(/<item\b([^>]*?)(?:\/>|>([\s\S]*?)<\/item>)/g)]
    .map(([, a, content = ""]) => ({ ...attrs(a), matrix: attrs(content.match(/<matrix ([^>]*)/)?.[1] ?? "") }));
}
const display = new Map(), markers = {};
let label;
for (const tag of sprite(2121)) {
  if (tag.type === "FrameLabelTag") label = tag.name;
  if (tag.type === "RemoveObject2Tag") display.delete(tag.depth);
  if (tag.type === "PlaceObject2Tag") {
    const node = tag.placeFlagMove === "true" ? { ...display.get(tag.depth) } : {};
    if (tag.name) node.name = tag.name;
    if (tag.matrix.translateX !== undefined) node.offset = [+tag.matrix.translateX / 20, +tag.matrix.translateY / 20];
    display.set(tag.depth, node);
  }
  if (tag.type === "ShowFrameTag" && label && !markers[label]) {
    markers[label] = Object.fromEntries([...display.values()].filter(n => n.name?.endsWith("_start_pos")).map(n => [n.name, n.offset]));
  }
}
const art = JSON.parse(readFileSync(join(root, "rust/assets/toxic2/art.json")));
const boundaries = Object.fromEntries(sprite(art.links.platform_bomb)
  .filter(t => t.name?.endsWith("_boundary"))
  .map(t => [t.name.split("_")[0], +t.matrix[t.name.startsWith("left") || t.name.startsWith("right") ? "translateX" : "translateY"] / 20]));
const collision = (world, x, y) => world === "floor" ? y >= 240 : world === "right" ? x >= 350 : false;
const platform = [];
for (const state of ["STAND", "DUCK", "WALK", "JUMP", "FALL"]) {
  for (const dir of ["LEFT", "RIGHT"]) {
    for (const world of ["empty", "floor", "right"]) {
      for (const vertical of [false, true]) {
        const b = new context.PlatformBomb();
        Object.assign(b, Object.fromEntries(Object.entries(boundaries).map(([k, v]) => [`${k}_boundary`, k === "left" || k === "right" ? { _x: v } : { _y: v }])));
        const offset = markers[`${state.toLowerCase()}_${dir.toLowerCase()}`].platform_start_pos;
        const game = { getSceneryCollision: (x, y) => collision(world, x, y), drawPlatformBomb() {} };
        b.vx = 0;
        b.initPlayer(game, 320 + offset[0], 208 + offset[1], context.Global[dir], context.Global[state], dir === "LEFT" ? -8 : 8, state === "JUMP" ? -8 : 8, vertical);
        const frames = [];
        for (let tick = 0; tick < 7; tick++) {
          b.main();
          frames.push({ x: b._x, y: b._y, vx: b.vx ?? 0, vy: b.vy, moving: b.can_move });
        }
        platform.push({ state, dir, world, vertical, offset, frames });
      }
    }
  }
}
const laser = [];
for (const id of [211, 215, 219, 220, 221, 222]) {
  for (const frame of [0, 17, 89, 180, 359]) {
    for (const blocker of ["terrain", "robot", "bomb", "none"]) {
      const b = new context.Laser();
      const blocks = (x, y) => x >= 500 || y >= 330 || x <= 100 || y <= 50;
      const game = { deg_count: frame,
        getSceneryCollision: (x, y) => blocker === "terrain" && blocks(x, y),
        getRobotCollision: (x, y) => blocker === "robot" && blocks(x, y),
        getBombCollision: (x, y) => blocker === "bomb" && blocks(x, y) };
      context.Global.level_width = 1200;
      context.Global.level_height = 900;
      b._x = 320; b._y = 160;
      b.getOnScreen = () => true;
      b.spark_clip = {}; b.laser_head = {};
      b.drawLine = (x, y) => { b.endpoint = [b._x + x, b._y + y]; };
      b.init(game, id, { getPathLength: () => 0 });
      b.main();
      laser.push({ id, frame, blocker, degrees: b.deg, endpoint: b.endpoint });
    }
  }
}
const trig = context.TrigLookup.cos_data.map((cos, i) => [cos, context.TrigLookup.sin_data[i]]);
const terminal = [];
context._root.text_display = { displayText() {}, hideText() {} };
for (const operations of [
  ["doCollect", "endCollect"],
  ["hack", "doCollect", "endCollect"],
  ["doCollect", "hack", "doCollect", "endCollect"],
]) {
  let opened = 0;
  const info = new context.FirstInfoPoint();
  info.gotoAndStop = () => {};
  info.init("FIRST TERMINAL", { openDoor: () => { opened++; } });
  const frames = [];
  for (const operation of operations) {
    info[operation]();
    frames.push({ operation, opened });
  }
  terminal.push(frames);
}
const files = [
  ["rust/toxic2/tests/fixtures/bomb-laser-actionscript.json", { provenance, boundaries, markers, platform, laser, terminal }],
  ["rust/assets/toxic2/laser-trig.json", trig],
];
for (const [path, value] of files) {
  const text = `${JSON.stringify(value)}\n`, file = join(root, path);
  if (process.argv.includes("--check")) {
    if (readFileSync(file, "utf8") !== text) throw Error(`Stale source fixture: ${path}`);
  } else writeFileSync(file, text);
}
console.log(`Executed original AS2: ${platform.length} platform launches, ${laser.length} laser obstructions; extracted player markers and collision boundaries.`);
