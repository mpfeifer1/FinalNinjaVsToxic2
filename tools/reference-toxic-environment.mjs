import { createHash } from "node:crypto";
import { readFileSync, writeFileSync, existsSync } from "node:fs";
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
function attrs(text) {
  return Object.fromEntries([...text.matchAll(/(\w+)="([^"]*)"/g)].map(([, k, v]) => [k, v]));
}
const xml = source("rust/assets/toxic2/original/timeline.xml");
function sprite(id) {
  const match = xml.match(new RegExp(`<item type="DefineSpriteTag"([^>]*spriteId="${id}"[^>]*)>([\\s\\S]*?)</subTags>`));
  if (!match) throw Error(`Missing original sprite ${id}`);
  return {
    count: +attrs(match[1]).frameCount,
    tags: [...match[2].matchAll(/<item\b([^>]*?)(?:\/>|>([\s\S]*?)<\/item>)/g)]
      .map(([, a, content = ""]) => ({ ...attrs(a), matrix: attrs(content.match(/<matrix ([^>]*)/)?.[1] ?? "") })),
  };
}
const context = { MovieClip: class {}, com: { nitrome: { toxic: {} } }, _root: {} };
for (const name of ["Global", "Acid", "CollapsingPlatform"]) {
  const text = source(`decomps/toxic2/scripts/__Packages/com/nitrome/toxic/${name}.as`);
  const code = text.replace(`class com.nitrome.toxic.${name}`, `class ${name}`)
    .replace(/^   (static )?var /gm, "   $1").replace(`function ${name}(`, "constructor(")
    .replace(/^   function /gm, "   ");
  vm.runInNewContext(`${code}\nglobalThis.${name}=${name}`, context, { timeout: 1000 });
  context.com.nitrome.toxic[name] = context[name];
}
const gameSource = source("decomps/toxic2/scripts/__Packages/com/nitrome/toxic/Game.as");
function method(text, name) {
  const sig = new RegExp(`function ${name}\\(([^)]*)\\)\\s*\\{`).exec(text);
  const start = sig.index + sig[0].length;
  let end = start, depth = 1;
  while (depth) { if (text[end] === "{") depth++; if (text[end] === "}") depth--; end++; }
  return vm.compileFunction(text.slice(start, end - 1), sig[1].split(",").filter(Boolean), { parsingContext: vm.createContext(context) });
}
const doScroll = method(gameSource, "doScroll");
const pools = [];
for (const [width, height] of [[2304, 384], [2880, 992], [800, 640]]) {
  for (const [x, y] of [[48, 220], [900, 550], [width - 100, height - 90]]) {
    Object.assign(context.Global, {
      level_width: width, level_height: height, scroll_x_min: 550 - width,
      scroll_x_max: 0, scroll_y_min: 400 - height, scroll_y_max: 0,
    });
    const acid = new context.Acid();
    acid.acid_clip = {}; acid.smoke_bubble_holder = {}; acid.wall_overlay = {};
    acid.init();
    context._root.acid_holder = acid;
    context._root.pipes = {}; context._root.big_pipes = {};
    const game = { player: { _x: x, _y: y }, scroll_x_min_diff: 0, scroll_x_max_diff: 0 };
    doScroll.call(game);
    pools.push({
      width, height, player: [x, y], scroll: [game.scroll_x, game.scroll_y],
      surface: [acid.acid_clip._x, acid.acid_clip._y + acid._y],
      wall: [0, acid.wall_overlay._y + acid._y, acid.wall_overlay._width],
      atmosphere: [acid.smoke_bubble_holder._x, acid.smoke_bubble_holder._y + acid._y],
    });
  }
}
let stage = 0, removed = false;
const platform = new context.CollapsingPlatform();
platform._x = 160; platform._y = 224;
platform.gotoAndStop = () => {};
platform.removeMovieClip = () => { removed = true; };
platform.init({ drawCollapsePlatform: n => { stage = n; }, removeObject() {} });
platform.setPlayer({ _y: 224 });
platform.doCollect();
const collapse = [];
for (let frame = 1; frame <= sprite(925).count; frame++) {
  const file = `decomps/toxic2/scripts/DefineSprite_925/frame_${frame}/DoAction.as`;
  if (existsSync(join(root, file))) {
    vm.compileFunction(source(file)).call({ _parent: platform });
  }
  collapse.push({ age: frame - 1, stage, removed });
}
const contacts = [];
for (const feet of [223, 224, 225]) {
  const p = new context.CollapsingPlatform();
  p._y = 224;
  let starts = 0;
  p.gotoAndStop = () => { starts++; };
  p.setPlayer({ _y: feet });
  p.doCollect(); p.doCollect();
  contacts.push({ feet, starts });
}
const environmentIds = {
  acid_surface_left: 81, acid_surface_right: 94, acid_flow_left: 2610, acid_flow_right: 2625,
  acid_splash: 2227, acid_bubbles: 168, acid_smoke: 217, acid_wall: 67, acid_fill: 2634,
};
const tiles = Object.fromEntries([
  [201, 2632], [202, 2633], [203, 2634], [255, 2631], [256, 2630], [257, 2629],
  [258, 2628], [268, 2611], [269, 2612], [270, 2626], [271, 2627],
].map(([tile, id]) => {
  const tags = sprite(id).tags;
  const frame1 = tags.slice(0, tags.findIndex(t => t.type === "ShowFrameTag"));
  const layers = frame1.filter(t => t.type === "PlaceObject2Tag").map(t => {
    const part = +t.characterId;
    const name = Object.entries(environmentIds).find(([, v]) => v === part)?.[0]
      ?? (part === 70 ? "acid_surface_left" : part === 83 ? "acid_surface_right" : part === 68 ? "acid_fill" : null);
    if (!name) throw Error(`Unknown acid component ${part}`);
    return { name, x: +(t.matrix.translateX ?? 0) / 20, y: +(t.matrix.translateY ?? 0) / 20,
      sx: +(t.matrix.scaleX ?? 1), sy: +(t.matrix.scaleY ?? 1) };
  });
  return [tile, layers];
}));
const fixture = { provenance, pools, collapse, contacts, tiles,
  animations: Object.fromEntries(Object.entries(environmentIds).map(([name, id]) => [name, { source_id: id, count: sprite(id).count }])) };
const destination = join(root, "rust/toxic2/tests/fixtures/environment-actionscript.json");
const text = `${JSON.stringify(fixture, null, 2)}\n`;
if (process.argv.includes("--check")) {
  if (readFileSync(destination, "utf8") !== text) throw Error("Stale original environment reference");
} else writeFileSync(destination, text);
console.log("Executed original acid positioning, camera and collapse timeline; audited nested sludge components.");
