// Independent oracle: execute recovered AS2; resolve stopped/nested SWF timelines.
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const crate = dirname(fileURLToPath(import.meta.url));
const root = resolve(crate, "..", "..");
const provenance = {};
function source(path) {
  const bytes = readFileSync(join(root, path));
  provenance[path.replaceAll("\\", "/")] = createHash("sha256").update(bytes).digest("hex");
  return bytes.toString("utf8");
}
source("games/toxic2.swf");
function xml(text) {
  const document = { children: [] }, stack = [document];
  for (const match of text.matchAll(/<([^>]+)>/g)) {
    const tag = match[1];
    if (tag.startsWith("?") || tag.startsWith("!")) continue;
    if (tag.startsWith("/")) { stack.pop(); continue; }
    const node = { tag: tag.match(/^[^\s/]+/)[0], attrs: {}, children: [] };
    for (const a of tag.matchAll(/([\w:]+)="([^"]*)"/g)) node.attrs[a[1]] = a[2];
    stack.at(-1).children.push(node);
    if (!tag.endsWith("/")) stack.push(node);
  }
  return document.children[0];
}
const swf = xml(source("rust/assets/toxic2/original/timeline.xml"));
const symbols = new Map(), shapes = new Map();
function visit(n) {
  if (n.attrs.type === "DefineSpriteTag") symbols.set(+n.attrs.spriteId, n);
  if (n.attrs.shapeId) shapes.set(+n.attrs.shapeId, n);
  n.children.forEach(visit);
}
visit(swf);
function timeline(id) {
  const display = new Map(), frames = [], labels = {}, actions = {};
  for (const n of symbols.get(id).children.find(n => n.tag === "subTags").children) {
    const a = n.attrs;
    if (a.type === "FrameLabelTag") labels[a.name] = frames.length;
    if (a.type === "DoActionTag") actions[frames.length + 1] = a.actionBytes;
    if (a.type === "RemoveObject2Tag") display.delete(+a.depth);
    if (a.type === "PlaceObject2Tag") {
      const e = a.placeFlagMove === "true" ? { ...display.get(+a.depth) } : {};
      if (a.characterId) e.id = +a.characterId;
      if (a.name) e.name = a.name;
      const matrix = n.children.find(n => n.tag === "matrix")?.attrs;
      if (matrix) e.origin = [+matrix.translateX / 20, +matrix.translateY / 20];
      display.set(+a.depth, e);
    }
    if (a.type === "ShowFrameTag") frames.push(new Map(display));
  }
  return { frames, labels, actions };
}
function descendants(n) { return [n, ...n.children.flatMap(descendants)]; }
function bitmap(shape) {
  const node = descendants(shapes.get(shape)).find(n => n.attrs.bitmapId && n.attrs.bitmapId !== "65535");
  const matrix = node.children.find(n => n.tag === "bitmapMatrix").attrs;
  return { id: +node.attrs.bitmapId, origin: [+matrix.translateX / 20, +matrix.translateY / 20],
    scale: matrix.hasScale === "true" ? [+matrix.scaleX / 20, +matrix.scaleY / 20] : [1, 1] };
}
const outer = timeline(1262), fuse = timeline(1261), selector = timeline(1260);
const robot = timeline(1273);
const selectorStates = Object.fromEntries(Object.entries(selector.labels).map(([state, frame]) => {
  const child = [...selector.frames[frame].values()][0];
  if (!child) return [state, []];
  return [state, symbols.has(child.id)
    ? timeline(child.id).frames.map(f => ({ shape: f.get(1).id, bitmap: bitmap(f.get(1).id) }))
    : [{ shape: child.id, bitmap: bitmap(child.id) }]];
}));
const context = { MovieClip: class {}, com: { nitrome: { toxic: {} } }, _root: { game: { object_holder: {} } } };
for (const name of ["Global", "DiggerBomb", "TrigLookup", "Laser", "ConveyorBelt"]) {
  const text = source(`decomps/toxic2/scripts/__Packages/com/nitrome/toxic/${name}.as`);
  const code = text.replace(`class com.nitrome.toxic.${name}`, `class ${name}`)
    .replace(/^   (static )?var /gm, "   $1").replace(`function ${name}(`, "constructor(")
    .replace(/^   function /gm, "   ");
  vm.runInNewContext(`${code}\nglobalThis.${name}=${name}`, context, { timeout: 1000 });
  context.com.nitrome.toxic[name] = context[name];
}
const action102 = source("decomps/toxic2/scripts/DefineSprite_1261/frame_102/DoAction.as");
for (const frame of Object.values(selector.labels)) {
  const path = `decomps/toxic2/scripts/DefineSprite_1260/frame_${frame + 1}/DoAction.as`;
  if (source(path).trim() !== "stop();") throw new Error("Unrecognized selector action");
}
source("decomps/toxic2/scripts/DefineSprite_1261/frame_103/DoAction.as");
const scenarios = [
  { name: "free-flight-not-automatic-direction-cycle", vx: 3, vy: -3, plane: "none", frames: 130 },
  { name: "right-attaches-after-flight", vx: 3, vy: -3, plane: "right", frames: 110 },
  { name: "left-attaches-after-flight", vx: -3, vy: -3, plane: "left", frames: 110 },
  { name: "ceiling-uses-up", vx: 0, vy: -6, plane: "up", frames: 110 },
  { name: "floor-uses-down", vx: 0, vy: 5, plane: "down", frames: 110 },
  { name: "crouch-starts-down-with-independent-fuse", vx: 0, vy: 0, plane: "none", placed: true, frames: 110 },
  { name: "corner-priority-left-before-down", vx: -5, vy: 5, plane: "corner", frames: 110 },
];
function collision(plane, x, y) {
  return plane === "right" ? x >= 25 : plane === "left" ? x <= -25
    : plane === "up" ? y <= -25 : plane === "down" ? y >= 25
    : plane === "corner" ? x <= -25 || y >= 25 : false;
}
const traces = scenarios.map(s => {
  const b = new context.DiggerBomb(), rows = [];
  let state = "normal", stateTick = 1, hidden = false, explosions = 0, explosionPosition = null;
  const game = {
    getSceneryCollision: (x, y) => collision(s.plane, x, y),
    updateBombName() {}, createExplosion(x, y) { explosions++; explosionPosition = [x, y]; },
  };
  const clip = {
    gotoAndStop(label) { if (label !== state) stateTick = tick; state = label; },
    clip: { stop() {}, play() {} },
  };
  b.anim = { clip, gotoAndStop(label) { hidden = label === "hidden"; } };
  b.left_boundary = { _x: -8.5 }; b.right_boundary = { _x: 8.5 };
  b.top_boundary = { _y: -8.5 }; b.bottom_boundary = { _y: 8.5 };
  b.hitTest = () => false; b._name = "reference";
  b.init(game, 0, 0, s.vx, s.vy);
  let tick = 1;
  if (s.placed) {
    b.initPlayer(game, 0, 0, context.Global.RIGHT, context.Global.DUCK, 0, 0, false);
  }
  for (; tick <= s.frames; tick++) {
    b.main();
    if (tick === 102) {
      Function("stop", action102).call({ _parent: b }, () => {});
    }
    const shell = selectorStates[state][(tick - stateTick) % selectorStates[state].length];
    const overlay = fuse.frames[Math.min(tick - 1, 101)].get(3);
    rows.push({
      tick, x: b._x, y: b._y, vx: b.vx, vy: b.vy, state,
      blink: tick - stateTick, hidden, explosions, explosion_position: explosionPosition,
      shell: shell?.shape, fuse: overlay?.id,
    });
  }
  return { ...s, rows };
});
context._root.screen_test = { hitTest: () => true };
context._root.game._x = 0;
context._root.game._y = 0;
context.Global.level_width = 1024;
context.Global.level_height = 768;
const lasers = Array.from({ length: 12 }, (_, i) => {
  const id = 211 + i, laser = new context.Laser();
  const game = { deg_count: 0, getSceneryCollision: () => false,
    getRobotCollision: () => false, getBombCollision: () => false };
  const strokes = [];
  laser._x = 200; laser._y = 200;
  laser.laser_head = {}; laser.spark_clip = {};
  laser.drawing_clip = { clear() { strokes.length = 0; },
    lineStyle(width, color) { strokes.push({ width, color }); }, moveTo() {}, lineTo() {} };
  laser.init(game, id, { getPathLength: () => 0 });
  return { id, rows: [0, 1, 45, 91, 359].map(frame => {
    game.deg_count = frame;
    laser.main();
    return { frame, rotation: laser.laser_head._rotation, strokes: structuredClone(strokes) };
  }) };
});
const conveyors = [959,977,995,997,999,1001].map((id, i) => {
  const entry = [...timeline(id).frames[0].values()].find(e => e.name === "anim");
  return { name: `conveyor_${231+i}`, origin: entry.origin,
    frames: timeline(entry.id).frames.map(f => ({ shape: f.get(1).id, bitmap: bitmap(f.get(1).id) })) };
});
const data = {
  provenance, outer: [...outer.frames[0].values()],
  fuse_actions: fuse.actions, selector_labels: selector.labels,
  selector_states: selectorStates,
  fuse: fuse.frames.slice(0, 102).map(f => ({ shape: f.get(3).id, bitmap: bitmap(f.get(3).id) })),
  robot: robot.frames.map(f => ({ shape: f.get(1).id, bitmap: bitmap(f.get(1).id) })),
  traces, conveyors, lasers,
  laser_head: { shape: 1626, bitmap: bitmap(1626) },
  laser_spark: timeline(581).frames.map(f => ({ shape: f.get(1).id, bitmap: bitmap(f.get(1).id) })),
};
const output = JSON.stringify(data, null, 2) + "\n";
const path = join(crate, "tests", "fixtures", "digger-actionscript.json");
if (process.argv.includes("--check")) {
  if (readFileSync(path, "utf8") !== output) throw new Error("Digger source fixture is stale");
  console.log("Digger AS2/SWF fixture is current (7 traces, stopped selector, nested blink/fuse, robot loop).");
} else {
  writeFileSync(path, output);
  console.log(`Wrote ${path}`);
}
