// Execute recovered AS2 unchanged apart from class/property/function syntax.
// Collision pixels and Flash display-list/bitmap APIs are the explicit host seams.
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";
import { inflateSync } from "node:zlib";

const crate = dirname(fileURLToPath(import.meta.url));
const root = resolve(crate, "..", "..");
const assets = join(root, "rust", "assets", "toxic2");
const provenance = {};
provenance["games/toxic2.swf"] = createHash("sha256")
  .update(readFileSync(join(root, "games", "toxic2.swf"))).digest("hex");
function source(path) {
  const data = readFileSync(path);
  provenance[path.slice(root.length + 1).replaceAll("\\", "/")] =
    createHash("sha256").update(data).digest("hex");
  return data.toString("utf8");
}
function parseXml(text) {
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
const swf = parseXml(source(join(assets, "original", "timeline.xml")));
const symbols = new Map();
function walk(node) {
  if (node.attrs.type === "DefineSpriteTag") symbols.set(+node.attrs.spriteId, node);
  node.children.forEach(walk);
}
walk(swf);
function timeline(node, container) {
  const tags = node.children.find(n => n.tag === container).children;
  const display = new Map(), frames = [], labels = {};
  for (const tag of tags) {
    const a = tag.attrs;
    if (a.type === "FrameLabelTag") labels[a.name] = frames.length;
    if (a.type === "RemoveObject2Tag") display.delete(+a.depth);
    if (a.type === "PlaceObject2Tag") {
      let entry = display.get(+a.depth);
      if (!entry || a.placeFlagMove !== "true") entry = { name: "", id: 0, matrix: [0, 0, 1, 1] };
      else entry = structuredClone(entry);
      if (a.placeFlagHasName === "true") entry.name = a.name;
      if (a.placeFlagHasCharacter === "true") entry.id = +a.characterId;
      if (a.placeFlagHasMatrix === "true") {
        const m = tag.children.find(n => n.tag === "matrix").attrs;
        entry.matrix = [+m.translateX / 20, +m.translateY / 20,
          m.hasScale === "true" ? +m.scaleX : 1, m.hasScale === "true" ? +m.scaleY : 1];
      }
      display.set(+a.depth, entry);
    }
    if (a.type === "ShowFrameTag") frames.push(new Map(display));
  }
  return { frames, labels };
}
const timelines = new Map([...symbols].map(([id, n]) => [id, timeline(n, "subTags")]));
const rootTimeline = timeline(swf, "tags");
const gameplayDisplay = rootTimeline.frames[rootTimeline.labels.game];
const rootLayers = [...gameplayDisplay].filter(([, e]) => ["pipes", "big_pipes", "game"].includes(e.name))
  .map(([depth, e]) => ({ name: e.name, id: e.id, depth }));
class MovieClip {
  stop() {}
  play() {}
  gotoAndPlay(label) { this.playing_label = label; }
  hitTest() { return false; }
  gotoAndStop(label) {
    const t = timelines.get(this.symbol);
    const display = t.frames[t.labels[label]];
    if (!display) throw new Error(`Unknown source timeline label ${this.symbol}:${label}`);
    for (const e of display.values()) {
      if (!e.name) continue;
      const [x, y, sx, sy] = e.matrix;
      this[e.name] = { symbol: e.id, _x: x, _y: y, _xscale: sx * 100, _yscale: sy * 100,
        stop() {}, play() {},
        localToGlobal(point) { point.x = x + point.x * sx; point.y = y + point.y * sy; } };
    }
  }
}
const context = {
  MovieClip,
  com: { nitrome: { toxic: {} } },
  _root: { sfx: { playSound() {} }, pipes: {}, big_pipes: {},
    acid_holder: { acid_clip: {}, smoke_bubble_holder: {} } },
  _global: {},
};
const sourceTexts = {};
for (const name of ["Global", "Player", "BasicRobot", "Game", "TextDisplay", "TrigLookup", "ZapperRobot"]) {
  const path = join(root, "decomps", "toxic2", "scripts", "__Packages", "com", "nitrome", "toxic", `${name}.as`);
  sourceTexts[name] = source(path);
  const code = sourceTexts[name]
    .replace(`class com.nitrome.toxic.${name}`, `class ${name}`)
    .replace(/^   (static )?var /gm, "   $1")
    .replace(`function ${name}(`, "constructor(")
    .replace(/^   function /gm, "   ");
  vm.runInNewContext(`${code}\nglobalThis.${name}=${name};`, context, { timeout: 1000 });
  context.com.nitrome.toxic[name] = context[name];
}
const G = context.Global;
let heldKeys = new Set(), keyCode = 0;
context.Key = { isDown: code => heldKeys.has(code), getCode: () => keyCode };
const eventHandlers = ["onKeyDown", "onKeyUp"].map(name => {
  const body = sourceTexts.Game.match(new RegExp(`this\\.key_listener\\.${name} = function\\(\\)\\s*\\{([\\s\\S]*?)\\n      \\};`))[1];
  return `${name}:function(){${body}}`;
});
vm.runInNewContext(`globalThis.keyListener={${eventHandlers.join(",")}};`, context, { timeout: 1000 });
G.level_width = 768; G.level_height = 640;
const collision = rectangles => (x, y) => rectangles.some(([rx, ry, w, h]) =>
  Math.floor(x) >= rx && Math.floor(x) < rx + w && Math.floor(y) >= ry && Math.floor(y) < ry + h);
const robotCases = [
  { name: "embedded_spawn", rectangles: [[0, 304, 768, 336]], input: { x: 200, y: 320, facing: 1 }, count: 25 },
  { name: "fall_to_floor", rectangles: [[0, 320, 768, 320]], input: { x: 200, y: 200, facing: -1 }, count: 35 },
  { name: "climb_eight_pixel_slope", rectangles: [[0, 320, 220, 320], [220, 312, 548, 328]], input: { x: 200, y: 320, facing: 1 }, count: 32 },
  { name: "turn_at_ledge", rectangles: [[0, 320, 256, 320]], input: { x: 225, y: 320, facing: 1 }, count: 35 },
  { name: "turn_at_wall", rectangles: [[0, 320, 768, 320], [256, 240, 32, 80]], input: { x: 225, y: 320, facing: 1 }, count: 35 },
];
const snapshotRobot = r => ({ x: r._x, y: r._y, vx: r.vx, vy: r.vy,
  facing: r.dir === G.RIGHT ? 1 : -1, falling: r.state === G.FALL });
const robots = robotCases.map(c => {
  const r = new context.BasicRobot(); r.symbol = 428;
  r._x = c.input.x; r._y = c.input.y;
  r.init(c.input.facing > 0 ? G.RIGHT : G.LEFT, { getSceneryCollision: collision(c.rectangles) });
  const initial = snapshotRobot(r), frames = [];
  for (let i = 0; i < c.count; i++) { r.main(); frames.push(snapshotRobot(r)); }
  return { ...c, initial, frames };
});
const right = [[400, 0, 32, 560], [0, 560, 768, 80]];
const left = [[128, 0, 32, 560], [0, 560, 768, 80]];
const repeat = (n, horizontal, jump = false) => Array.from({ length: n }, () => ({ horizontal, jump }));
const playerCases = [
  { name: "right_attach_and_press_left_without_up", rectangles: right,
    input: { x: 386, y: 320, vx: 3, vy: 2, facing: 1, phase: "Fall" },
    inputs: [...repeat(8, 1), ...repeat(24, -1), ...repeat(20, 0)] },
  { name: "left_attach_and_press_right_without_up", rectangles: left,
    input: { x: 174, y: 320, vx: -3, vy: 2, facing: -1, phase: "Fall" },
    inputs: [...repeat(8, -1), ...repeat(24, 1), ...repeat(20, 0)] },
  { name: "right_release_after_five_frames", rectangles: right,
    input: { x: 386, y: 320, vx: 3, vy: 2, facing: 1, phase: "Fall" },
    inputs: [...repeat(4, 1), ...repeat(22, 0)] },
  { name: "left_release_after_five_frames", rectangles: left,
    input: { x: 174, y: 320, vx: -3, vy: 2, facing: -1, phase: "Fall" },
    inputs: [...repeat(4, -1), ...repeat(22, 0)] },
  { name: "rising_wall_attach_while_up_held", rectangles: right,
    input: { x: 386, y: 380, vx: 3, vy: -12, facing: 1, phase: "Jump" },
    inputs: [...repeat(8, 1, true), ...repeat(20, -1, true)] },
  { name: "ceiling_and_floor", rectangles: [[0, 208, 768, 16], [0, 400, 768, 240]],
    input: { x: 300, y: 280, vx: 2.5, vy: -12, facing: 1, phase: "Jump" },
    inputs: [...repeat(50, 0)] },
  { name: "edge_landing", rectangles: [[320, 400, 448, 240]],
    input: { x: 310, y: 385, vx: 2, vy: 4, facing: 1, phase: "Jump" },
    inputs: [...repeat(20, 1)] },
];
const phase = p => [G.STAND, G.WALK].includes(p.state) ? "Ground"
  : p.state === G.JUMP ? "Jump" : p.state === G.FALL ? "Fall" : "Wall";
const players = playerCases.map(c => {
  const p = new context.Player(); p.symbol = 2121;
  Object.assign(p, { _x: c.input.x, _y: c.input.y, vx: c.input.vx, vy: c.input.vy,
    dir: c.input.facing > 0 ? G.RIGHT : G.LEFT, state: G[c.input.phase.toUpperCase()],
    game: { getSceneryCollision: collision(c.rectangles), getWalkerBombs: () => false } });
  p.gotoAndStop(`stand_${G.dir_string[p.dir]}`);
  p.prev_dir = p.dir; p.prev_state = G.STAND;
  G.can_jump = true;
  G.UP_PRESSED = false; G.DOWN_PRESSED = false; G.LAST_DIR_PRESSED = G.LEFT;
  heldKeys = new Set();
  const keyGame = new context.Game();
  let last = c.input.facing;
  c.inputs = c.inputs.map(input => {
    if (input.horizontal) last = input.horizontal;
    const both = c.name.includes("without_up") && input.horizontal === -c.input.facing;
    return { ...input, left: both || input.horizontal < 0, right: both || input.horizontal > 0, last };
  });
  const frames = [];
  for (const input of c.inputs) {
    const previousKeys = heldKeys;
    heldKeys = new Set([...(input.left ? [37] : []), ...(input.right ? [39] : []), ...(input.jump ? [38] : [])]);
    for (const code of previousKeys) if (!heldKeys.has(code)) { keyCode = code; context.keyListener.onKeyUp(); }
    for (const code of heldKeys) if (!previousKeys.has(code)) { keyCode = code; context.keyListener.onKeyDown(); }
    keyGame.checkKeys();
    input.horizontal = G.DIR_PRESSED === G.LEFT ? -1 : G.DIR_PRESSED === G.RIGHT ? 1 : 0;
    input.last = G.LAST_DIR_PRESSED === G.LEFT ? -1 : 1;
    p.updateAnim();
    p.checkScreenBounds();
    if (p.state === G.JUMP) p.doJump();
    else if (p.state === G.FALL) p.doFall();
    else if (p.state === G.WALL) p.doWall();
    else throw new Error(`Unexpected state in ${c.name}`);
    frames.push({ x: p._x, y: p._y, vx: p.vx, vy: p.vy, phase: phase(p),
      facing: p.dir === G.RIGHT ? 1 : -1, wall_count: p.wall_count, fall_count: p.fall_count,
      can_jump: G.can_jump });
    if (phase(p) === "Ground") break;
  }
  return { ...c, inputs: c.inputs.slice(0, frames.length), frames };
});
const registrations = [];
for (const [name, id] of [["basic_robot", 428], ["player", 2121]]) {
  for (const label of Object.keys(timelines.get(id).labels)) {
    const clip = new MovieClip(); clip.symbol = id; clip.gotoAndStop(label);
    const a = clip.anim;
    registrations.push({ name, label, child: a.symbol,
      matrix: [a._x, a._y, a._xscale / 100, a._yscale / 100] });
  }
}
function svgBounds(path) {
  const svg = source(path);
  const width = +svg.match(/\bwidth="([\d.]+)px"/)[1];
  const height = +svg.match(/\bheight="([\d.]+)px"/)[1];
  const m = svg.match(/<g transform="matrix\([^,]+,[^,]+,[^,]+,[^,]+, ([^,]+), ([^)]+)\)/);
  return { origin: [-Number(m[1]), -Number(m[2])], size: [width, height] };
}
const backgrounds = rootLayers.filter(e => e.name !== "game").map(e =>
  ({ ...e, ...svgBounds(join(assets, "backgrounds", `${e.name}.svg`)) }));
const childBounds = svgBounds(join(assets, "original", "registration", "427.svg"));
const rasterPath = join(assets, "original", "registration", "427.png");
source(rasterPath);
const raster = readFileSync(rasterPath);
childBounds.size = [raster.readUInt32BE(16), raster.readUInt32BE(20)];
const robotGeometry = [false, true].map(flip => {
  const clip = new context.BasicRobot(); clip.symbol = 428;
  clip._x = 0; clip._y = 0;
  clip.init(flip ? G.LEFT : G.RIGHT, { getSceneryCollision: () => false });
  const [x, y] = childBounds.origin, [w, h] = childBounds.size;
  const points = [{ x, y }, { x: x + w, y: y + h }];
  points.forEach(p => clip.anim.localToGlobal(p));
  return { flip, bounds: [Math.min(...points.map(p => p.x)), Math.min(...points.map(p => p.y)),
    Math.abs(points[1].x - points[0].x), Math.abs(points[1].y - points[0].y)],
    flip_x: clip.anim._xscale < 0, flip_y: clip.anim._yscale < 0 };
});
const scrolls = [[80, 120], [600, 450], [2200, 1900]].map(([x, y]) => {
  const game = new context.Game();
  G.scroll_x_min = 550 - 2048; G.scroll_x_max = 0;
  G.scroll_y_min = 400 - 1600; G.scroll_y_max = 0;
  game.player = { _x: x, _y: y }; game.doScroll();
  return { width: 2048, height: 1600, player: [x, y], scroll: [game._x, game._y],
    pipes: [context._root.pipes._x, context._root.pipes._y],
    big_pipes: [context._root.big_pipes._x, context._root.big_pipes._y] };
});
const secretScrolls = [
  { name: "blocked_right_edge", number: 6, secret: false, positions: [[2000, 1100], [1860, 1280], [1861, 1279], [1861, 1281]] },
  { name: "reveal_and_return", number: 6, secret: false,
    positions: [[1860.01, 1280], ...Array.from({ length: 60 }, () => [1800, 1280]), [1700, 1000]] },
  { name: "held_passage_trigger", number: 6, secret: false, positions: Array.from({ length: 55 }, () => [1861, 1280]) },
  { name: "other_main_level", number: 1, secret: false, positions: [[1861, 1280]] },
  { name: "secret_six_has_no_restriction", number: 6, secret: true, positions: [[1861, 1280]] },
].map(c => {
  const xml = source(join(assets, `${c.secret ? "secret" : "level"}${String(c.number).padStart(2, "0")}.xml`));
  const width = +xml.match(/cols=['"](\d+)/)[1] * 32, height = +xml.match(/rows=['"](\d+)/)[1] * 32;
  G.scroll_x_min = 550 - width; G.scroll_x_max = 0;
  G.scroll_y_min = 400 - height; G.scroll_y_max = 0;
  const game = new context.Game(), player = new context.Player();
  game.player = player; player.game = game;
  if (c.number === 6 && !c.secret) game.adjustScroll(6);
  const frames = c.positions.map(trigger => {
    [player._x, player._y] = trigger;
    player.checkAdjustScroll();
    const focus = [width - 16, Math.min(1280, height - 32)];
    [player._x, player._y] = focus;
    game.doScroll();
    return { trigger, focus, scroll: [game._x, game._y] };
  });
  return { name: c.name, number: c.number, secret: c.secret, width, height, frames };
});
const rayBox = distance => {
  const t = context.TrigLookup;
  return [Math.round(700 + distance * t.cos_data[92]), Math.round(500 + distance * t.sin_data[92]), 1, 1];
};
const zapperCases = [
  { name: "full_sweep", count: 200, boxes: [] },
  { name: "zap_and_wait_cycles", count: 140, boxes: [[0, 0, 1600, 2000]] },
  { name: "offscreen_pauses_every_phase", count: 100, boxes: [[0, 0, 1600, 2000]],
    hidden: [2, 3, 4, 12, 13, 14, 33, 34, 35, 44, 45, 46] },
  { name: "maximum_range", count: 1, boxes: [rayBox(600)] },
  { name: "beyond_range", count: 1, boxes: [rayBox(605)] },
  { name: "nearest_bomb_before_list_order", count: 1, boxes: [rayBox(200), rayBox(100)] },
  { name: "level_boundary", count: 1, boxes: [[0, 550, 1600, 1450]], height: 540 },
].map(c => {
  const z = new context.ZapperRobot();
  z._x = 700; z._y = 500; z.zapper_clip = {};
  G.level_width = 1600; G.level_height = c.height ?? 2000;
  let visible = true, beam = null, hits = [];
  z.hitTest = () => visible;
  z.drawing_clip = { clear() { beam = null; }, lineStyle() {}, moveTo() {}, lineTo(x, y) { beam = [x, y]; } };
  z.init({
    getBombCollision: collision(c.boxes),
    zapBomb(x, y) { hits.push(c.boxes.findIndex(([bx, by, w, h]) => x >= bx && x < bx + w && y >= by && y < by + h)); },
  });
  const frames = [];
  for (let frame = 0; frame < c.count; frame++) {
    visible = !(c.hidden ?? []).includes(frame); hits = [];
    z.main();
    frames.push({ visible, angle: z.rot, direction: z.rot_dir, state: z.state, zap_count: z.zap_count,
      wait_count: z.wait_count, beam, hits });
  }
  return { name: c.name, boxes: c.boxes, size: [G.level_width, G.level_height], origin: [z._x, z._y], frames };
});
const zapperTrig = JSON.stringify(Array.from({ length: 161 }, (_, i) =>
  [context.TrigLookup.cos_data[i + 10], context.TrigLookup.sin_data[i + 10]])) + "\n";
const zapperTrigPath = join(assets, "zapper-trig.json");
if (process.argv.includes("--check")) {
  if (readFileSync(zapperTrigPath, "utf8") !== zapperTrig) throw Error("Original zapper trig data is stale");
} else writeFileSync(zapperTrigPath, zapperTrig);
const links = Object.fromEntries(source(join(assets, "original", "symbolClass", "symbols.csv"))
  .trim().split(/\r?\n/).map(line => { const [id, name] = line.split(";"); return [name.replaceAll('"', ""), +id]; }));
const imageFiles = readdirSync(join(assets, "original", "images"));
let bitmapName;
context.flash = { geom: {
  Rectangle: class { constructor(x, y, width, height) { Object.assign(this, { x, y, width, height }); } },
  Point: class { constructor(x, y) { Object.assign(this, { x, y }); } },
}, display: { BitmapData: { loadBitmap(name) {
  bitmapName = name;
  const file = imageFiles.find(f => f === `${links[name]}.png` || f.startsWith(`${links[name]}_`));
  const png = readFileSync(join(assets, "original", "images", file));
  return { width: png.readUInt32BE(16), height: png.readUInt32BE(20), dispose() {} };
} } } };
const backgroundTiles = [];
context._global.bg_bmp = { copyPixels(_bitmap, rect, point) {
  backgroundTiles.push({ name: bitmapName, row: 5, col: 7, position: [point.x, point.y], size: [rect.width, rect.height] });
} };
context._global.genesis_bmp = { fillRect() {} };
for (const id of [3, 204, 205, 206, 240]) new context.Game().paintBgTile(5, 7, id);
const gameDepth = rootLayers.find(e => e.name === "game").depth;
const glyphMetrics = Object.fromEntries(Object.entries(links).filter(([name]) => name.startsWith("char_")).map(([name, id]) => {
  const bounds = svgBounds(join(assets, "fonts", "source", `${name}.svg`));
  const marker = [...timelines.get(id).frames[0].values()].find(e => e.name === "kerning");
  return [name, { id, width: bounds.size[0], origin: bounds.origin, advance: marker ? marker.matrix[0] : bounds.size[0] }];
}));
class FontClip {
  children = [];
  _x = 0;
  _y = 0;
  removeMovieClip() {}
  createEmptyMovieClip(name) {
    const clip = new FontClip(); this.children.push(clip); this[name] = clip; return clip;
  }
  attachMovie(name, instance) {
    const metric = glyphMetrics[name];
    if (!metric) throw new Error(`Unknown original letter ${name}`);
    const glyph = { _x: 0, _y: 0, _width: metric.width, symbol: metric.id };
    if (metric.advance !== metric.width) glyph.kerning = { _x: metric.advance };
    this.children.push(glyph); this[instance] = glyph; return glyph;
  }
  get _width() {
    if (!this.children.length) return 0;
    return Math.max(...this.children.map(c => c._x + c._width)) - Math.min(...this.children.map(c => c._x));
  }
}
context.mx = { core: { UIComponent: class extends FontClip { init() {} draw() {} } } };
const toxicCode = source(join(root, "decomps", "toxic2", "scripts", "__Packages", "Toxic.as"))
  .replace(/^   (static )?var /gm, "   $1").replace("function Toxic()", "constructor()")
  .replace(/^   function /gm, "   ");
vm.runInNewContext(`${toxicCode}\nglobalThis.Toxic=Toxic;`, context, { timeout: 1000 });
const fontLayouts = [
  ["ZONE COMPLETE", -3, true], ["back to map", -3, true], ["secret zone", -3, true],
  ["hidden zone complete", -3, true], ["toxic 2", -3, false], ["hi!\nwhy?", 1, true], ["a b", -3, false],
].map(([text, tracking, centered]) => {
  const font = new context.Toxic();
  font.createEmptyMovieClip = FontClip.prototype.createEmptyMovieClip;
  font.boundingBox_mc = {};
  font.init(); font.base = new FontClip();
  font.__text = text; font.__tracking = tracking; font.__centered = centered;
  font.draw();
  const letters = [];
  for (let row = 0; row < font.letters.length; row++) for (const letter of font.letters[row]) {
    letters.push({ id: letter.symbol, x: letter._x + font.holder[row]._x, y: font.holder[row]._y });
  }
  return { text, tracking, centered, line_spacing: font.__line_spacing, letters };
});
const find = (node, predicate) => predicate(node) ? node : node.children.map(n => find(n, predicate)).find(Boolean);
const originalField = find(swf, n => n.attrs.type === "DefineEditTextTag" && n.attrs.characterID === "2290");
const originalFont = find(swf, n => n.attrs.type === "DefineFont3Tag" && n.attrs.fontID === originalField.attrs.fontId);
const fieldSize = +originalField.attrs.fontHeight / 20;
const bodyFont = { id: +originalField.attrs.fontId, size: fieldSize,
  line_height: (+originalFont.attrs.fontAscent + +originalFont.attrs.fontDescent + +originalFont.attrs.fontLeading) / 20480 * fieldSize,
  color: ["red", "green", "blue", "alpha"].map(c => +originalField.children.find(n => n.tag === "textColor").attrs[c]) };
source(join(assets, "fonts", "24_FFF Idea_8pt_st.ttf"));
const infoInput = "hello toxic\npress away!";
const display = new context.TextDisplay();
display.clip = { tf: { text: "" }, gotoAndStop() {}, head: { play() {}, gotoAndStop() {} } };
display.displayText(infoInput, 1);
const infoFrames = [];
for (let age = 0; age < 45; age++) {
  if (age === 14) display.startText();
  else if (age > 14 && display.onEnterFrame) display.onEnterFrame();
  infoFrames.push(display.clip.tf.text);
}
const transports = [false, true].map(secret => {
  const player = new context.Player(); player.symbol = 2121; player.dir = G.RIGHT;
  let event = null; const sounds = [];
  player.game = { levelComplete() { event = "main"; }, levelCompleteBonus() { event = "secret"; } };
  player.startTransport(secret);
  const id = player.anim.symbol, frames = [];
  context.transport = { _parent: player };
  context.stop = () => {};
  context._root.sfx.playSound = name => sounds.push(name);
  for (let frame = 1; frame <= timelines.get(id).frames.length; frame++) {
    if ([1, 4, 35].includes(frame)) {
      const action = source(join(root, "decomps", "toxic2", "scripts", "DefineSprite_2120", `frame_${frame}`, "DoAction.as"));
      vm.runInNewContext(`(function(){${action}}).call(transport);`, context, { timeout: 1000 });
    }
    frames.push({ frame, ready: event !== null, event, sounds: sounds.splice(0) });
  }
  return { secret, id, frames };
});
function pngRgba(path) {
  source(path);
  const png = readFileSync(path), chunks = [];
  let width, height, channels;
  for (let offset = 8; offset < png.length;) {
    const length = png.readUInt32BE(offset), type = png.toString("ascii", offset + 4, offset + 8);
    const data = png.subarray(offset + 8, offset + 8 + length);
    if (type === "IHDR") {
      width = data.readUInt32BE(0); height = data.readUInt32BE(4);
      if (data[8] !== 8 || ![2, 6].includes(data[9]) || data[12] !== 0) throw new Error("Unsupported reference PNG");
      channels = data[9] === 6 ? 4 : 3;
    }
    if (type === "IDAT") chunks.push(data);
    offset += length + 12;
  }
  const bytes = inflateSync(Buffer.concat(chunks)), stride = width * channels;
  const pixels = Buffer.alloc(height * stride);
  const paeth = (a, b, c) => {
    const p = a + b - c, da = Math.abs(p-a), db = Math.abs(p-b), dc = Math.abs(p-c);
    return da <= db && da <= dc ? a : db <= dc ? b : c;
  };
  for (let y = 0; y < height; y++) {
    const filter = bytes[y * (stride+1)];
    for (let x = 0; x < stride; x++) {
      const i = y * stride+x, a = x >= channels ? pixels[i-channels] : 0;
      const b = y ? pixels[i-stride] : 0, c = y && x >= channels ? pixels[i-stride-channels] : 0;
      const predictor = [0, a, b, Math.floor((a+b)/2), paeth(a,b,c)][filter];
      pixels[i] = (bytes[y*(stride+1)+x+1]+predictor)&255;
    }
  }
  return { width, height, pixel(x,y) {
    const i = (y*width+x)*channels;
    return [pixels[i],pixels[i+1],pixels[i+2],channels === 4 ? pixels[i+3] : 255];
  } };
}
const transportSymbol = transports[0].id;
const bodyShape = find(swf, n => n.attrs.shapeId === String(timelines.get(transportSymbol).frames[0].get(1).id));
const bodyFill = find(bodyShape, n => n.attrs.bitmapId && n.attrs.bitmapId !== "65535");
const bodyMatrix = bodyFill.children.find(n => n.tag === "bitmapMatrix").attrs;
const bodyPng = pngRgba(join(assets, "original", "images", `${bodyFill.attrs.bitmapId}.png`));
const framePng = pngRgba(join(assets, "original", "registration", `${transportSymbol}.png`));
const bodySamples = [];
for (let y = 0; y < bodyPng.height; y+=3) for (let x = 0; x < bodyPng.width; x+=3) {
  const pixel = bodyPng.pixel(x,y); if (pixel[3] === 255) bodySamples.push({x,y,pixel});
}
let transportOrigin;
for (let y = 0; y <= framePng.height-bodyPng.height && !transportOrigin; y++) {
  for (let x = 0; x <= framePng.width-bodyPng.width; x++) {
    if (bodySamples.every(s => framePng.pixel(x+s.x,y+s.y).every((v,i) => v === s.pixel[i]))) {
      transportOrigin = [+bodyMatrix.translateX/20-x, +bodyMatrix.translateY/20-y]; break;
    }
  }
}
if (!transportOrigin) throw new Error("Original transport pixels could not be registered");
const textDecoding = ["A &apos; B|next", "ONE||THREE", "NO BREAK"].map(input =>
  ({ input, output: new context.Game().checkText(input) }));
const clipMotion = id => timelines.get(id).frames.map(frame => {
  const clip = [...frame.values()].find(e => e.name === "clip"); return clip ? clip.matrix.slice(0, 2) : [0, 0];
});
const presentation = { glyphMetrics, fontLayouts, bodyFont, infoInput, infoFrames, transports,
  transportOrigin, textDecoding,
  pad_frames: Object.fromEntries(["levelend", "levelbonus"].map(name => {
    const t = timelines.get(links[name]); return [name, t.frames.length - t.labels.collect];
  })),
  popup_motion: clipMotion(2141), info_motion: clipMotion(2304),
  panels: Object.fromEntries(["level_complete", "level_complete_found_secret", "secret_level_complete", "game_complete"].map(name => {
    const timeline = timelines.get(2140), start = timeline.labels[name];
    const end = Math.min(...Object.values(timeline.labels).filter(n => n > start));
    return [name, end - start];
  })) };
const fixture = { provenance, robots, players, registrations, backgrounds, gameDepth, robotGeometry, scrolls, secretScrolls,
  zapperScope: "Actual ZapperRobot methods and original TrigLookup executed; viewport visibility and rectangular bomb geometry are host seams. Boxes are replenished each tick to exercise repeated cooldowns.",
  zapperCases, backgroundTiles, presentation };
const output = join(crate, "tests", "fixtures", "gameplay-actionscript.json");
const serialized = JSON.stringify(fixture, null, 2) + "\n";
if (process.argv.includes("--check")) {
  if (readFileSync(output, "utf8") !== serialized) throw new Error("ActionScript gameplay reference fixture is stale");
} else writeFileSync(output, serialized);
console.log(`Executed recovered AS2: ${robots.length} robot, ${players.length} player traces; ${registrations.length} registrations; ${secretScrolls.length} secret-camera and ${zapperCases.length} zapper traces; backgrounds; ${fontLayouts.length} Toxic font layouts; typewriter and both 35-frame transport callbacks.`);
