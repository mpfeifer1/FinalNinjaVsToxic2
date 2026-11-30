import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";
import { inflateSync } from "node:zlib";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const scripts = join(root, "decomps", "toxic2", "scripts");
const bytes = readFileSync(join(root, "games", "toxic2.swf"));
const swf = bytes.toString("ascii", 0, 3) === "CWS" ? inflateSync(bytes.subarray(8)) : bytes.subarray(8);
class Bits {
  constructor(data, offset = 0) { this.data = data; this.bit = offset * 8; }
  unsigned(n) {
    let value = 0;
    for (let i = 0; i < n; i++, this.bit++) value = value * 2 + ((this.data[this.bit >> 3] >> (7 - (this.bit & 7))) & 1);
    return value;
  }
  signed(n) { const v = this.unsigned(n); return n && v >= 2 ** (n - 1) ? v - 2 ** n : v; }
  get offset() { return Math.ceil(this.bit / 8); }
}
function matrix(data, offset) {
  const b = new Bits(data, offset);
  if (b.unsigned(1)) { const n = b.unsigned(5); b.signed(n); b.signed(n); }
  if (b.unsigned(1)) { const n = b.unsigned(5); b.signed(n); b.signed(n); }
  const n = b.unsigned(5), x = b.signed(n) / 20, y = b.signed(n) / 20;
  return { x, y, end: b.offset };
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
const header = new Bits(swf), n = header.unsigned(5);
for (let i = 0; i < 4; i++) header.signed(n);
const sprites = new Map(tags(swf, header.offset + 4).filter(t => t.code === 39).map(t => {
  const id = t.data.readUInt16LE(0), frames = [], labels = {}, display = new Map();
  let frame = 1;
  for (const tag of tags(t.data, 4)) {
    const d = tag.data;
    if (tag.code === 43) labels[d.toString("utf8").replace(/\0.*$/s, "")] = frame;
    if (tag.code === 28) display.delete(d.readUInt16LE(0));
    if (tag.code === 26) {
      const flags = d[0], depth = d.readUInt16LE(1);
      let at = 3;
      const item = flags & 1 ? { ...display.get(depth) } : { birth: frame };
      if (flags & 2) { item.id = d.readUInt16LE(at); item.birth = frame; at += 2; }
      if (flags & 4) { const m = matrix(d, at); item.x = m.x; item.y = m.y; at = m.end; }
      if (flags & 8) {
        const c = new Bits(d, at), add = c.unsigned(1), multiply = c.unsigned(1), bits = c.unsigned(4);
        for (let i = 0; i < (add + multiply) * 4; i++) c.signed(bits);
        at = c.offset;
      }
      if (flags & 16) at += 2;
      if (flags & 32) item.name = d.toString("utf8", at, d.indexOf(0, at));
      display.set(depth, item);
    }
    if (tag.code === 1) { frames.push(new Map(display)); frame++; }
  }
  return [id, { frames, labels }];
}));
const actions = new Map(), provenance = {};
function source(file) {
  const text = readFileSync(file, "utf8");
  provenance[file.slice(root.length + 1).replaceAll("\\", "/")] = createHash("sha256").update(text).digest("hex");
  return text;
}
let context;
class Clip {
  constructor(id = 638, parent = null) {
    this.id = id;
    this._parent = parent;
    this.children = new Map();
    this._currentframe = 0;
    this.playing = true;
    this._x = this._y = 0;
    this.transform = { colorTransform: {} };
    if (sprites.has(id)) this.go(1);
  }
  go(frame) {
    if (frame === this._currentframe) return;
    this._currentframe = frame;
    const display = sprites.get(this.id).frames[frame - 1];
    const previous = this.children, live = new Map();
    for (const [depth, item] of display) {
      const old = previous.get(depth);
      const child = old && old.id === item.id && old.birth === item.birth ? old : new Clip(item.id, this);
      child.birth = item.birth;
      child._x = item.x ?? 0; child._y = item.y ?? 0;
      if (item.name) this[item.name] = child;
      live.set(depth, child);
    }
    this.children = live;
    const key = `${this.id}/${frame}`;
    if (!actions.has(key)) {
      const file = join(scripts, `DefineSprite_${this.id}`, `frame_${frame}`, "DoAction.as");
      actions.set(key, existsSync(file) ? source(file) : "");
    }
    const action = actions.get(key);
    if (action) {
      context.current = this;
      context.stop = () => this.stop();
      context.play = () => this.play();
      vm.runInContext(`(function(){${action}}).call(current)`, context);
    }
  }
  gotoAndStop(frame) {
    this.playing = false;
    const target = typeof frame === "string" ? sprites.get(this.id).labels[frame] : frame;
    if (target !== undefined) this.go(target);
  }
  stop() { this.playing = false; }
  play() { this.playing = true; }
  collect(result = new Set()) {
    result.add(this);
    for (const child of this.children.values()) child.collect(result);
    return result;
  }
  advance(eligible) {
    const previous = new Set(this.children.values());
    if (this.playing && sprites.has(this.id)) this.go(this._currentframe % sprites.get(this.id).frames.length + 1);
    for (const child of this.children.values()) {
      if (previous.has(child) && eligible.has(child)) child.advance(eligible);
    }
  }
  removeMovieClip() { this.removed = true; }
}
const sourceFile = join(scripts, "__Packages", "com", "nitrome", "toxic", "FirstBoss.as");
context = vm.createContext({
  MovieClip: Clip,
  random: () => 0,
  com: { nitrome: { toxic: { Global: { LEFT: 0, RIGHT: 1 } } } },
  flash: { geom: { ColorTransform: class {} } },
});
const code = source(sourceFile)
  .replace("class com.nitrome.toxic.FirstBoss extends MovieClip", "class FirstBoss extends MovieClip")
  .replace(/^   var \w+;\r?$/gm, "")
  .replace(/^   var /gm, "   ")
  .replace("function FirstBoss()", "constructor()")
  .replace(/^   function /gm, "   ");
const events = [];
context._root = {
  cutscene: { gotoAndPlay(label) { events.push(["cutscene", label]); } },
  sfx: { playSound(name) { events.push(["sound", name]); } },
  boss_health_panel: { displayHealth() {}, setActive() {} },
};
vm.runInContext(`${code}\nglobalThis.Boss = FirstBoss;`, context);
const art = JSON.parse(readFileSync(join(root, "rust", "assets", "toxic2", "art.json")));
function visual(boss) {
  if (boss.state === boss.DEAD) return ["boss1_dead", 0];
  if (boss.stage === 0) return [`boss1_start_${boss.dir ? "right" : "left"}`, 0];
  if (boss.stage === 1) return ["boss1_stage1", boss.stage_clip._currentframe - 1];
  const label = Object.entries(sprites.get(637).labels).find(([, frame]) => frame === boss.stage_clip._currentframe)?.[0];
  const animation = [...boss.stage_clip.children.values()]
    .find(child => (sprites.get(child.id)?.frames.length ?? 0) > 1);
  return [`boss1_${label}`, animation?._currentframe - 1 || 0];
}
function visible(boss) {
  const [name, age] = visual(boss), animation = art.animations[name];
  if (!animation) throw new Error(`Missing exported ${name}`);
  const id = animation.states.default ?? animation.id;
  const keys = Object.keys(art.images).filter(key => key.startsWith(`sprite/${id}/`));
  const r = art.images[`sprite/${id}/${age % keys.length + 1}`];
  if (!r) throw new Error(`Missing ${name} frame ${age}`);
  return boss._x + r[4] + r[2] >= 600 && boss._x + r[4] <= 1150
    && boss._y + r[5] + r[3] >= 272 && boss._y + r[5] <= 672;
}
const boss = new context.Boss();
boss._x = 880; boss._y = 192;
const player = {
  _x: 780, _y: 672, paused: false,
  quickPause() { this.paused = true; },
  finishQuickPause() { this.paused = false; },
};
boss.init({
  getSceneryCollision: (_x, y) => y >= 672,
  nextDoor: side => events.push(["close", side]),
  openDoor: side => events.push(["open", side]),
  startScreenShake() {},
  adjustScroll: side => events.push(["camera", side]),
  smoothScroll: () => events.push(["release"]),
  fireBossBullet: (x, y, dir) => events.push(["shot", x, y, dir]),
  createExplosion() {},
  createDebris() {},
});
boss.setPlayer(player);
boss.getOnScreen = () => visible(boss);
const frames = [];
let killFrame;
let thirdJumpAbout = false;
for (let frame = 0; frame < 4800 && !boss.removed; frame++) {
  events.length = 0;
  player._x = boss.state === boss.DEAD ? (frame - killFrame > 30 ? 1030 : 780)
    : boss.stage >= 2 ? (frame % 400 < 200 ? 610 : 1140) : 780;
  const hit = frame % 130 === 120 && boss.stage > 0 && boss.state !== boss.DEAD
    && ((boss.stage === 1 && boss.hits > 6) || (boss.stage === 2 && boss.hits > 3) || (boss.stage === 3 && thirdJumpAbout));
  const eligible = boss.collect();
  boss.main();
  boss.advance(eligible);
  thirdJumpAbout ||= boss.stage === 3 && boss.state === boss.JUMPABOUT;
  if (hit) boss.doExplode();
  if (boss.state === boss.DEAD && killFrame === undefined) killFrame = frame;
  frames.push({
    player: [player._x, player._y], hit,
    x: boss._x, y: boss._y, vy: boss.vy, direction: boss.dir,
    stage: boss.stage, state: boss.state, next_stage: boss.next_stage,
    wait: boss.wait_count, health: boss.hits, paused: player.paused,
    removed: boss.removed ?? false, visual: visual(boss), events: [...events],
  });
}
if (!boss.removed || !frames.some(f => f.stage === 3)) throw new Error("Source fight did not finish");
writeFileSync(join(root, "rust", "toxic2", "tests", "fixtures", "boss-actionscript.json"),
  `${JSON.stringify({ provenance, screen: [600, 272, 550, 400], floor: 672, frames })}\n`);
console.log(`Generated ${frames.length} original boss frames through all phases and the exit sequence.`);
