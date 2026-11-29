import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";
import { inflateSync } from "node:zlib";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const relative = ["decomps", "finalninja", "game", "scripts", "com", "nitrome", "engine_specific", "Player.as"];
const source = readFileSync(join(root, ...relative), "utf8");
function method(name, sourceText = source) {
  const signature = new RegExp(`function ${name}\\(([^)]*)\\)\\s*(?::\\s*[\\w*]+\\s*)?\\{`).exec(sourceText);
  if (!signature) throw new Error(`Missing Player.${name}`);
  const start = signature.index + signature[0].length;
  let end = start, depth = 1;
  for (; end < sourceText.length && depth; end++) {
    if (sourceText[end] === "{") depth++;
    if (sourceText[end] === "}") depth--;
  }
  const parameters = signature[1].split(",").filter(Boolean).map(p => p.split(":")[0].trim());
  const body = sourceText.slice(start, end - 1).replace(/\b(var\s+\w+)\s*:\s*[\w.*]+/g, "$1");
  return { parameters, body };
}
const constants = Object.fromEntries([...source.matchAll(/static const (\w+):[\w*]+ = ([\d.]+);/g)]
  .map(([, name, value]) => [name, Number(value)]));
let pressed = new Set();
const Keyboard = { UP: 38, DOWN: 40, LEFT: 37, RIGHT: 39 };
const context = vm.createContext({
  ...constants, Keyboard,
  Key: { A: 65, D: 68, W: 87, S: 83, isDown: code => pressed.has(code) },
  NitromeGame: { sound_manager: { playSound() {} } },
  JumpMC: function () {},
});
function compile(name) {
  const { parameters, body } = method(name);
  // `with` supplies the implicit inherited Particle fields used by AS3.
  return vm.compileFunction(`with (this) { ${body} }`, parameters, { parsingContext: context });
}
const checkKeys = compile("checkKeys");
const verletX = compile("verletX");
const verletY = compile("verletY");
const scrolling = compile("scrolling");
const registrationCode = method("updateMC").body.match(/this\.mc\.[xy] = [^;]+;/g).slice(0, 2).join("\n");
const registration = vm.compileFunction(`with (this) { ${registrationCode} }`, [], { parsingContext: context });
const lineRelative = [...relative.slice(0, -2), "engine", "Line.as"];
const lineSource = readFileSync(join(root, ...lineRelative), "utf8");
const updateLine = vm.compileFunction(method("updateLine", lineSource).body, [], { parsingContext: context });
function keys(up, down = false) {
  pressed = new Set([...(up ? [Keyboard.UP] : []), ...(down ? [Keyboard.DOWN] : [])]);
}
function player(input) {
  const [x, y] = input.pos;
  const p = {
    ...constants, x, y, px: x, py: y, temp_x: 0, temp_y: 0,
    state: constants.SWINGING, dir: constants.RIGHT,
    collisions: input.flags, lockrope: true, swing_kick: 1.5,
    rope_speed: input.speed, total_rope_length: input.length,
    rope: [{ rest_len: input.length }], extend_rope_off_count: 0,
    walljump_left: false, walljump_right: false,
    wallslide_count: 0, wallslide_collisions: 0,
    jump_pressed: false, jump_frame_count: 0, jump_count: 0, falling: false,
    firing_state: constants.THROW, throw_count: 2, ouch: false, hurt: false,
    platform: null, anchor: { active: true, convertToStar() {} },
    g: { mouse_pressed: true, INACTIVE: 1, alert_state: 1 },
  };
  p.rope_end = { a: { x: input.pivot[0], y: input.pivot[1] }, b: p,
    len: Math.hypot(x - input.pivot[0], y - input.pivot[1]) };
  updateLine.call(p.rope_end);
  return p;
}
const controls = [
  { name: "climb_acceleration", pos: [372, 330], pivot: [383.8, 100], length: 400, speed: 3, flags: 2, up: true, ticks: 25 },
  { name: "near_short_end", pos: [372, 330], pivot: [383.8, 100], length: 103, speed: 5, flags: 2, up: true, ticks: 12 },
  { name: "exact_maximum_speed", pos: [372, 330], pivot: [383.8, 100], length: 400, speed: 10, flags: 2, up: true, ticks: 3 },
  { name: "right_wall_exit", pos: [372, 330], pivot: [383.8, 300], length: 32, speed: 3, flags: 2, up: true, ticks: 1 },
  { name: "left_wall_exit", pos: [460, 330], pivot: [448.2, 300], length: 32, speed: 7, flags: 8, up: true, ticks: 1 },
  { name: "head_blocked", pos: [372, 330], pivot: [383.8, 300], length: 32, speed: 7, flags: 3, up: true, ticks: 3 },
  { name: "short_rope_midair", pos: [372, 330], pivot: [383.8, 300], length: 32, speed: 7, flags: 0, up: true, ticks: 3 },
  { name: "blocked_climb", pos: [372, 330], pivot: [383.8, 100], length: 400, speed: 7, flags: 1, up: true, ticks: 3 },
  { name: "extend_acceleration", pos: [372, 330], pivot: [383.8, 100], length: 400, speed: 3, flags: 0, down: true, ticks: 25 },
  { name: "extend_limit_overshoot", pos: [372, 330], pivot: [383.8, 100], length: 795, speed: 9.2, flags: 0, down: true, ticks: 3 },
  { name: "extend_near_limit", pos: [372, 330], pivot: [383.8, 100], length: 696, speed: 7, flags: 0, down: true, ticks: 12 },
  { name: "ground_blocks_extend", pos: [372, 330], pivot: [383.8, 100], length: 400, speed: 7, flags: 4, down: true, ticks: 3 },
  { name: "wall_blocks_extend", pos: [396, 330], pivot: [383.8, 100], length: 400, speed: 7, flags: 2, down: true, ticks: 3 },
  { name: "rest_resets_speed", pos: [372, 330], pivot: [383.8, 100], length: 400, speed: 7, flags: 0, ticks: 3 },
].map(input => {
  const p = player(input), frames = [];
  for (let tick = 0; tick < input.ticks; tick++) {
    keys(input.up, input.down);
    checkKeys.call(p);
    frames.push({ length: p.total_rope_length, speed: p.rope_speed,
      jumped: p.state === constants.JUMPING, py: p.py,
      jump_count: p.jump_count, forced: p.jump_frame_count });
  }
  return { input, frames };
});
const jumps = [];
for (const side of ["right", "left"]) {
  for (const held of [1, 15]) {
    const input = {
      pos: [side === "right" ? 372 : 460, 330],
      pivot: [side === "right" ? 383.8 : 448.2, 300],
      flags: side === "right" ? 2 : 8, length: 32, speed: 3, held,
    };
    const p = player(input), frames = [];
    for (let tick = 0; tick < 15; tick++) {
      keys(tick < held);
      if (p.state === constants.JUMPING && p.py <= p.y) p.falling = true;
      checkKeys.call(p);
      verletX.call(p, constants.GRAVITY_X, constants.DAMPING_X);
      verletY.call(p, constants.GRAVITY_Y, constants.DAMPING_Y);
      frames.push({ x: p.x, y: p.y, px: p.px, py: p.py, attached: p.anchor !== null });
      p.collisions = 0;
    }
    jumps.push({ input, frames });
  }
}
keys(false);
const cameras = [
  { start: [0, 0], target: [300, 100] },
  { start: [100, 200], target: [112.5, 187.5] },
  { start: [3900, 1000], target: [0, 0] },
  { start: [4570, 1072], target: [4570, 1072] },
].map(input => {
  const p = { scroll_target_x: -input.target[0], scroll_target_y: -input.target[1],
    virtual_canvas_x: 0, g: { canvas: { x: -input.start[0], y: -input.start[1] },
      scroller: { width: 80, height: 23 }, width: 550, height: 400,
      back: { buildings_1: { x: 0 }, buildings_2: { x: 0 } } } };
  const frames = [];
  for (let tick = 0; tick < 40; tick++) {
    scrolling.call(p);
    frames.push([-p.g.canvas.x, -p.g.canvas.y]);
  }
  return { input, frames };
});
const registrations = [[1.01, 2.88], [1.89, 2.9], [-0.2, -4.32], [512.9, 200.91]]
  .map(pos => {
    const p = { x: pos[0], y: pos[1], mc: {} };
    registration.call(p);
    return { pos, expected: [p.mc.x, p.mc.y] };
  });
const spiderRelative = [...relative.slice(0, -1), "Spider.as"];
const spiderSource = readFileSync(join(root, ...spiderRelative), "utf8");
const spiderConstants = Object.fromEntries([...spiderSource.matchAll(/static const (\w+):[\w*]+ = ([\d.]+);/g)]
  .map(([, name, value]) => [name, Number(value)]));
const spiderContext = vm.createContext({
  ...spiderConstants,
  Node: function () {},
  Rect: function () {},
  HiddenInt: function () {},
  SpiderBallMC: function () { this.sprite = "SpiderBallMC"; },
});
const spiderConstructor = method("Spider", spiderSource);
const makeSpider = vm.compileFunction(
  `with (this) { ${spiderConstructor.body.replace("super(param2,param3,true);", "")} }`,
  spiderConstructor.parameters, { parsingContext: spiderContext });
const mines = ["RIGHT", "DOWN", "LEFT", "UP"].map((direction, nativeDirection) => {
  const children = [];
  const mc = { rotation: 0, addChildAt(child, index) { children.splice(index, 0, child); } };
  const p = { x: 32, y: 32, selectPatrolPath() {} };
  makeSpider.call(p, spiderConstants[direction], mc, { SCALE: 1 / 64, alert_state: 0, INACTIVE: 0, player: null });
  return { direction: nativeDirection, layers: [
    ...children.map(child => [child.sprite, mc.rotation + child.rotation]),
    ["SpiderMC", mc.rotation],
  ] };
});
function alphaObject(alpha) {
  const object = {};
  Object.defineProperty(object, "alpha", { get: () => alpha, set: value => { alpha = Math.max(0, Math.min(1, value)); } });
  return object;
}
const updateMC = method("updateMC").body;
const fadeStart = updateMC.indexOf("if(this.state == STEALTH)", updateMC.indexOf("this.stealth_mask.y"));
const fadeEnd = updateMC.indexOf("if(!this.ouch", fadeStart);
if (fadeStart < 0 || fadeEnd < 0) throw new Error("Missing original stealth alpha branches");
const fade = vm.compileFunction(`with (this) { ${updateMC.slice(fadeStart, fadeEnd)} }`, [], { parsingContext: context });
const stealthPlayer = { mc: { x: 0, y: 0 }, stealth_bitmap: alphaObject(1),
  stealth_outline: alphaObject(0), eye_glow: alphaObject(0) };
const stealth = [];
for (const [cloaked, ticks] of [[false, 80], [true, 15], [false, 60], [true, 15]]) {
  stealthPlayer.state = cloaked ? constants.STEALTH : constants.RUNNING;
  for (let tick = 0; tick < ticks; tick++) {
    fade.call(stealthPlayer);
    stealth.push({ cloaked, camouflage: stealthPlayer.stealth_bitmap.alpha,
      outline: stealthPlayer.stealth_outline.alpha, eyes: stealthPlayer.eye_glow.alpha });
  }
}
const stealthInputs = [
  { name: "hold_latches_until_down_released", inputs: [{ down: true }, { down: true, horizontal: 1 },
    { down: true, jump: true, mouse: true }, { down: true, alert: true }, {}, { down: true }, {}] },
  { name: "jump_has_priority", inputs: [{ down: true, jump: true }] },
  { name: "cannot_enter_during_alert", inputs: [{ down: true, alert: true }] },
  { name: "cannot_enter_while_firing", inputs: [{ down: true, mouse: true }] },
  { name: "cannot_enter_while_running", inputs: [{ down: true, horizontal: -1 }, { down: true, horizontal: 1 }] },
  { name: "cannot_enter_while_hurt", inputs: [{ down: true, hurt: true }] },
].map(input => {
  const p = player({ pos: [160, 619], pivot: [160, 0], flags: 4, speed: 3, length: 619 });
  p.state = constants.RUNNING;
  p.mc = { x: 160, y: 640 };
  p.anchor = null;
  p.throw_count = 1000;
  p.g.effect_holder = { addChild() {} };
  const frames = input.inputs.map(keys => {
    pressed = new Set([...(keys.down ? [Keyboard.DOWN] : []), ...(keys.jump ? [Keyboard.UP] : []),
      ...(keys.horizontal === -1 ? [Keyboard.LEFT] : []), ...(keys.horizontal === 1 ? [Keyboard.RIGHT] : [])]);
    p.g.mouse_pressed = !!keys.mouse;
    p.g.alert_state = keys.alert ? 0 : p.g.INACTIVE;
    p.hurt = !!keys.hurt;
    checkKeys.call(p);
    return { cloaked: p.state === constants.STEALTH };
  });
  return { input, frames };
});
const laserRelative = [...relative.slice(0, -1), "Laser.as"];
const laserSource = readFileSync(join(root, ...laserRelative), "utf8");
const laserContext = vm.createContext({});
const laserConstructor = method("Laser", laserSource);
const makeLaser = vm.compileFunction(`with (this) { ${laserConstructor.body.replace("super(param3,param4,false);", "")} }`,
  laserConstructor.parameters, { parsingContext: laserContext });
const laserMain = method("main", laserSource);
const tickLaser = vm.compileFunction(`with (this) { ${laserMain.body} }`, [], { parsingContext: laserContext });
const laserConstants = Object.fromEntries([...laserSource.matchAll(/const (\w+):[\w*]+ = ([\d.]+);/g)]
  .map(([, name, value]) => [name, Number(value)]));
const lasers = [...[0, 25, 49, 50, 75, 99].map(frame => ({ timed: true, frame })), { timed: false, frame: 0 }]
  .map(input => {
    const p = { ...laserConstants, mc: alphaObject(1), has_main: false };
    makeLaser.call(p, input.timed, {}, p.mc, { frame_count: input.frame });
    const frames = [];
    for (let tick = 0; tick < 125; tick++) {
      if (p.has_main) tickLaser.call(p);
      frames.push({ active: p.state === p.ACTIVE, alpha: p.mc.alpha });
    }
    return { input, frames };
  });
const swfRelative = ["decomps", "finalninja", "game.swf"];
const swf = readFileSync(join(root, ...swfRelative));
const swfBody = swf.toString("ascii", 0, 3) === "CWS" ? inflateSync(swf.subarray(8)) : swf.subarray(8);
function tags(data, start) {
  const result = [];
  for (let offset = start; offset + 2 <= data.length;) {
    const header = data.readUInt16LE(offset); offset += 2;
    let length = header & 63;
    if (length === 63) { length = data.readUInt32LE(offset); offset += 4; }
    result.push({ code: header >> 6, data: data.subarray(offset, offset + length) });
    offset += length;
    if ((header >> 6) === 0) break;
  }
  return result;
}
const sprites = new Map(tags(swfBody, Math.ceil((5 + 4 * (swfBody[0] >> 3)) / 8) + 4)
  .filter(tag => tag.code === 39).map(tag => [tag.data.readUInt16LE(0), tag.data]));
const symbolText = readFileSync(join(root, ...relative.slice(0, 3), "symbolClass", "symbols.csv"), "utf8");
const symbols = new Map([...symbolText.matchAll(/^(\d+);"([^"]+)"$/gm)].map(([, id, name]) => [name, Number(id)]));
const timelines = ["FinishMC", "BeamMC1", "BeamMC2", "BeamMC3", "BeamMC4"].map(name => {
  const sprite = sprites.get(symbols.get(name));
  if (!sprite) throw new Error(`Missing original ${name} timeline`);
  const children = tags(sprite, 4).filter(tag => tag.code === 26 && (tag.data[0] & 2))
    .map(tag => ({ id: tag.data.readUInt16LE(3), frames: sprites.get(tag.data.readUInt16LE(3)).readUInt16LE(2) }));
  return { name, children };
});
const swings = [];
for (const pos of [[320, 400], [480, 400], [400, 400], [320, 100], [400, 200]]) {
  for (const horizontal of [-1, 0, 1]) {
    for (const flags of [0, 1, 2, 4, 8]) {
      const input = { pos, pivot: [400, 200], length: 400, speed: 3, flags, horizontal };
      const p = player(input);
      p.px -= 2; p.py += 1;
      pressed = new Set(horizontal < 0 ? [Keyboard.LEFT] : horizontal > 0 ? [Keyboard.RIGHT] : []);
      checkKeys.call(p);
      swings.push({ input, px: p.px, py: p.py });
    }
  }
}
const flyingRelative = [...relative.slice(0, -1), "FlyingGun.as"];
const flyingSource = readFileSync(join(root, ...flyingRelative), "utf8");
const flyingConstants = Object.fromEntries([...flyingSource.matchAll(/static const (\w+):[\w*]+ = ([\d.]+);/g)]
  .map(([, name, value]) => [name, Number(value)]));
const flyingContext = vm.createContext({ ...flyingConstants,
  HitSparkMC: function () {}, NitromeGame: { sound_manager: { playSound() {} } } });
function flyingMethod(name) {
  const { parameters, body } = method(name, flyingSource);
  return vm.compileFunction(`with (this) { ${body} }`, parameters, { parsingContext: flyingContext });
}
const flyingVisual = flyingMethod("updateMC");
const flyingHit = flyingMethod("resolveWeaponCollision");
const flyingFire = flyingMethod("fire");
function flyingPlayer() {
  return { state: flyingConstants.MOVING, x: 400, y: 608, mc: {}, wobble: 0, cast: null,
    shield: alphaObject(1), health: 3, collision_rect: { sideOf: () => flyingConstants.UP },
    spawned: false, reward: { value: 70 }, kill() { this.killed = true; },
    g: { effect_holder: { addChild() {} }, addScore() {} } };
}
const flyingShields = [];
const flyer = flyingPlayer();
for (const [firing, ticks] of [[false, 20], [true, 10], [false, 20]]) {
  flyer.state = firing ? flyingConstants.FIRING : flyingConstants.MOVING;
  for (let tick = 0; tick < ticks; tick++) {
    flyingVisual.call(flyer);
    flyingShields.push({ firing, alpha: flyer.shield.alpha });
  }
}
const flyingHits = [false, true].map(firing => {
  const p = flyingPlayer();
  p.state = firing ? flyingConstants.FIRING : flyingConstants.MOVING;
  p.shield.alpha = 0.6;
  const frames = [];
  for (let tick = 0; tick < 3; tick++) {
    flyingHit.call(p, { x: 400, y: 608, px: 390 });
    frames.push({ health: p.health, shield: p.shield.alpha, killed: !!p.killed });
  }
  return { firing, frames };
});
const flyingFireCycles = [8, 25].map(foundTicks => {
  let bullets = 0, charged = false;
  const p = { state: flyingConstants.FIRING, previous_state: flyingConstants.MOVING,
    firing_count: 0, x: 400, y: 608, scan: { dx: 1, dy: 0 }, gun: { rotation: 0, gotoAndPlay() { charged = true; } },
    g: { createBullet() { bullets++; } } };
  const frames = [];
  for (let tick = 0; tick < 25; tick++) {
    charged = false;
    p.cast = { found: tick < foundTicks };
    if (p.state === flyingConstants.FIRING) flyingFire.call(p);
    frames.push({ firing: p.state === flyingConstants.FIRING, count: p.firing_count, bullets, charged });
  }
  return { foundTicks, frames };
});
const scannerRelative = [...relative.slice(0, -1), "TripWire.as"];
const scannerSource = readFileSync(join(root, ...scannerRelative), "utf8");
const scannerContext = vm.createContext({ TURN_SPEED: 1, WARM_UP_STEP: 0.02, TURNING: 2 });
function scannerMethod(name) {
  const { parameters, body } = method(name, scannerSource);
  return vm.compileFunction(`with (this) { ${body} }`, parameters, { parsingContext: scannerContext });
}
const scannerAngle = scannerMethod("getCurrentAngle");
const scannerMain = scannerMethod("main");
const scannerCases = [];
for (const id of [...Array.from({ length: 8 }, (_, i) => 346 + i), 391, 392, 393, 394]) {
  const base = (id >= 391 ? id - 391 : id - 346) % 4;
  for (const frame of [0, ...(id >= 350 ? [179, 180, 181, 359] : [])]) {
    const min = [180, 270, 0, 90][base];
    const p = { type: id >= 350 ? 2 : 1, other_way: id >= 391, strength: 0,
      min_angle: min, max_angle: min + 180, angle: base * 90 - 90, turn_step: 1,
      g: { frame_count: frame, INACTIVE: 1, ACTIVE: 2, alert_state: 1 },
      rotate() {}, updateMC() {} };
    if (p.type === 2) scannerAngle.call(p);
    const frames = [];
    for (let tick = 0; tick < (frame === 0 ? 400 : 3); tick++) {
      const alert = tick >= 60 && tick < 300;
      p.g.alert_state = alert ? 2 : 1;
      scannerMain.call(p);
      frames.push({ alert, angle: p.angle, strength: p.strength });
    }
    scannerCases.push({ id, frame, frames });
  }
}
const gameRelative = [...relative.slice(0, 4), "Game.as"];
const gameSource = readFileSync(join(root, ...gameRelative), "utf8");
const alertPanel = alphaObject(0);
alertPanel.alert_time = { text: "SAFE" };
let alarmSounds = 0;
const alertContext = vm.createContext({
  NitromeGame: { timeline: { alert_panel: alertPanel }, bonus: { stealth: { value: 1 } },
    sound_manager: { playSound() { alarmSounds++; } } },
  ColorTransform: function () { this.blueOffset = 0; this.greenOffset = 0; },
});
function alertMethod(name) {
  const { parameters, body } = method(name, gameSource);
  return vm.compileFunction(`with (this) { ${body} }`, parameters, { parsingContext: alertContext });
}
const triggerAlert = alertMethod("alert");
const updateAlert = alertMethod("updateAlertState");
const alarm = { ACTIVE: 2, INACTIVE: 1, alert_state: 1, ALERT_DELAY: 250,
  ALERT_COL_SPEED: 3, ALERT_COL_LIMIT: 100, SAFE_COL: 4485631, DANGER_COL: 16580718,
  alert_col_step: 3, alert_col: { blueOffset: 0, greenOffset: 0 }, alert_count: 0,
  canvas: { transform: {} }, encounters: [], j: 0, player: { rope: [] },
  standdown: alertMethod("standdown") };
const alerts = [];
for (let tick = 0; tick < 650; tick++) {
  const trigger = [0, 40, 100, 200, 300, 340, 500].includes(tick);
  if (trigger) triggerAlert.call(alarm);
  updateAlert.call(alarm);
  alerts.push({ trigger, ticks: alarm.alert_state === 2 ? alarm.alert_count : 0,
    alpha: alertPanel.alpha, offset: alarm.alert_col.blueOffset,
    text: alertPanel.alert_time.text, sounds: alarmSounds });
}
const tileRelative = [...relative.slice(0, -1), "TileMaker.as"];
const tileSource = readFileSync(join(root, ...tileRelative), "utf8");
const electricContext = vm.createContext({
  UP: 1, RIGHT: 2, DOWN: 4, LEFT: 8, IN_PLAY: 2,
  ElectricBlock: function () {},
  ElectricStraightMC: function () { Object.assign(this, { sprite: "ElectricStraightMC", x: 0, y: 0, rotation: 0, gotoAndPlay() {} }); },
  ElectricCornerMC: function () { Object.assign(this, { sprite: "ElectricCornerMC", x: 0, y: 0, rotation: 0, gotoAndPlay() {} }); },
  Block: function () { this.stacked = 0; this.stack = side => { this.stacked |= side; }; },
});
const isBlock = vm.compileFunction(method("isBlock", tileSource).body, ["param1"], { parsingContext: electricContext });
const generateElectric = vm.compileFunction(`with (this) { ${method("generateBlock", tileSource).body.replace(/\s+as\s+\w+/g, "")} }`,
  ["param1", "param2", "param3", "param4"], { parsingContext: electricContext });
const electrics = [];
for (let mask = 0; mask < 16; mask++) {
  const blocked = [0, 1, 2, 3].map(side => !!(mask & (1 << side)));
  const grid = [[0, blocked[0] ? 2 : 0, 0], [blocked[3] ? 2 : 0, 336, blocked[1] ? 2 : 0],
    [0, blocked[2] ? 2 : 0, 0]];
  const arcs = [];
  generateElectric.call({ g: { scale: 64, blocks_in_play: [[2, 2, 2], [2, 2, 2], [2, 2, 2]] },
    s: { width: 3, height: 3, map_array: grid }, isBlock },
    "electric", { addChild(child) { arcs.push({ sprite: child.sprite, x: child.x, y: child.y, rotation: child.rotation }); } }, 1, 1);
  electrics.push({ blocked, arcs });
}
const electricTimelines = Object.fromEntries(["ElectricStraightMC", "ElectricCornerMC"]
  .map(name => [name, sprites.get(symbols.get(name)).readUInt16LE(2)]));
function matrixAt(data, offset) {
  let bit = offset * 8;
  const unsigned = count => {
    let value = 0;
    for (let i = 0; i < count; i++, bit++) value = value * 2 + ((data[bit >> 3] >> (7 - (bit & 7))) & 1);
    return value;
  };
  const signed = count => {
    const value = unsigned(count);
    return count && value >= 2 ** (count - 1) ? value - 2 ** count : value;
  };
  if (unsigned(1)) { const count = unsigned(5); signed(count); signed(count); }
  if (unsigned(1)) { const count = unsigned(5); signed(count); signed(count); }
  const count = unsigned(5), x = signed(count) / 20, y = signed(count) / 20;
  return { x, y, end: Math.ceil(bit / 8) };
}
const spotlightTimelines = ["SpotMC1", "SpotMC2", "SpotMC3"].map((name, index) => {
  let spotDepth, position;
  const positions = [];
  for (const tag of tags(sprites.get(symbols.get(name)), 4)) {
    if (tag.code === 26) {
      const flags = tag.data[0], depth = tag.data.readUInt16LE(1);
      let offset = 3 + ((flags & 2) ? 2 : 0), matrix;
      if (flags & 4) { matrix = matrixAt(tag.data, offset); offset = matrix.end; }
      if (flags & 8 || flags & 16) throw new Error("Unexpected spotlight color/ratio placement");
      if (flags & 32 && tag.data.toString("utf8", offset, tag.data.indexOf(0, offset)) === "spot") spotDepth = depth;
      if (depth === spotDepth && matrix) position = [matrix.x, matrix.y];
    }
    if (tag.code === 1) {
      if (!position) throw new Error(`Missing ${name}.spot placement`);
      positions.push(position);
    }
  }
  if (positions.length !== sprites.get(symbols.get(name)).readUInt16LE(2)) throw new Error("Spotlight frame count mismatch");
  return { id: 372 + index, name, positions };
});
const spotRelative = [...relative.slice(0, -1), "Spot.as"];
const spotSource = readFileSync(join(root, ...spotRelative), "utf8");
const beamRelative = [...relative.slice(0, -1), "SpotBeam.as"];
const beamSource = readFileSync(join(root, ...beamRelative), "utf8");
const rectRelative = [...relative.slice(0, -2), "engine", "Rect.as"];
const rectSource = readFileSync(join(root, ...rectRelative), "utf8");
const spotContext = vm.createContext({ INACTIVE: 1, ACTIVE: 2, WARM_UP_STEP: 0.2, Player: { STEALTH: constants.STEALTH } });
function spotMethod(name, text = spotSource) {
  const { parameters, body } = method(name, text);
  return vm.compileFunction(`with (this) { ${body.replace(/\s+as\s+\w+/g, "")} }`, parameters, { parsingContext: spotContext });
}
const circleIntersects = spotMethod("intersectsCircle", rectSource);
const spotIntersects = spotMethod("intersects");
const spotResolve = spotMethod("resolvePlayerCollision");
const spotMain = spotMethod("main");
const beamMain = spotMethod("main", beamSource);
const spotTransitions = Object.fromEntries(["alert", "standdown"].map(name => [name, spotMethod(name)]));
const beamTransitions = Object.fromEntries(["alert", "standdown"].map(name => [name, spotMethod(name, beamSource)]));
const spotlightHits = [];
for (const timeline of spotlightTimelines) {
  const frame = 50, [x, y] = timeline.positions[frame % timeline.positions.length];
  for (const offset of [[0, 0], [41.9, 0], [42, 0], [-41, 0], [0, 50.9], [0, 51], [30, 40], [33, 43], [0, 90]]) {
    for (const alpha of [1, 0.8]) {
      for (const cloaked of [false, true]) {
        const origin = [384, 640], player = [origin[0] + 32 + x + offset[0], origin[1] + 32 + y + offset[1]];
        let alarm = false;
        const p = { mc: { x: origin[0] + 32, y: origin[1] + 32, spot: { x, y }, alpha }, g: { alert() { alarm = true; } } };
        const rect = { x: player[0] - 12, y: player[1] - 21, width: 24, height: 42, intersectsCircle: circleIntersects };
        if (spotIntersects.call(p, rect)) spotResolve.call(p, { state: cloaked ? constants.STEALTH : constants.RUNNING });
        spotlightHits.push({ id: timeline.id, origin, frame, player, alpha, cloaked, alarm });
      }
    }
  }
}
const lightBeam = { mc: alphaObject(0), state: 1, fade: false, has_main: true, active: true };
const lightSpot = { mc: alphaObject(1), state: 1, beam: lightBeam };
Object.assign(lightSpot.mc, { x: 416, y: 672, spot: { x: 0, y: 0 } });
const spotlightFades = [];
for (let frame = 0; frame < 80; frame++) {
  const alert = frame >= 15 && frame < 45;
  if (alert !== (lightSpot.state === 2)) {
    const transition = alert ? "alert" : "standdown";
    spotTransitions[transition].call(lightSpot);
    beamTransitions[transition].call(lightBeam);
  }
  const [x, y] = spotlightTimelines[0].positions[frame];
  Object.assign(lightSpot.mc.spot, { x, y });
  spotMain.call(lightSpot);
  if (lightBeam.has_main) beamMain.call(lightBeam);
  spotlightFades.push({ alert, alpha: lightSpot.mc.alpha, beamAlpha: lightBeam.mc.alpha,
    beam: [lightBeam.mc.x, lightBeam.mc.y] });
}
const output = { provenance: { source: relative.join("/"), sha256: createHash("sha256").update(source).digest("hex"),
  methods: ["checkKeys", "verletX", "verletY", "scrolling", "updateMC registration assignments"],
  scope: "Unmodified recovered method bodies with type annotations removed; display, keys, and audio stubbed. Not a Flash VM or whole-game equivalence proof." },
  controls, jumps, cameras, registrations,
  mineProvenance: { source: spiderRelative.join("/"), sha256: createHash("sha256").update(spiderSource).digest("hex"),
    method: "Spider constructor", adaptations: "Base Encounter initialization and patrol selection stubbed; original child creation, order, and rotation executed." },
  mines, stealth, stealthInputs, lasers,
  laserProvenance: { source: laserRelative.join("/"), sha256: createHash("sha256").update(laserSource).digest("hex"),
    methods: ["Laser constructor", "main"], adaptations: "Base Encounter initialization stubbed; Flash alpha clamping simulated." },
  timelineProvenance: { source: swfRelative.join("/"), sha256: createHash("sha256").update(swf).digest("hex"),
    scope: "DefineSprite frame counts and placed child IDs read directly from the original SWF tags." }, timelines,
  swings, lineProvenance: { source: lineRelative.join("/"), sha256: createHash("sha256").update(lineSource).digest("hex"), method: "updateLine" },
  flyingShields, flyingHits, flyingFireCycles, scannerCases, alerts, electrics, electricTimelines,
  spotlightTimelines, spotlightHits, spotlightFades,
  spotlightProvenance: {
    sources: [[spotRelative, spotSource], [beamRelative, beamSource], [rectRelative, rectSource]]
      .map(([path, text]) => ({ source: path.join("/"), sha256: createHash("sha256").update(text).digest("hex") })),
    methods: ["Spot.intersects", "Spot.resolvePlayerCollision", "Spot.main/alert/standdown",
      "SpotBeam.main/alert/standdown", "Rect.intersectsCircle"],
    scope: "Spot child translations decoded independently from original SWF MATRIX/ShowFrame tags; collision/fade code executed with display objects stubbed. Not Flash rasterization or frame-event ordering parity.",
  },
  scannerProvenance: { source: scannerRelative.join("/"), sha256: createHash("sha256").update(scannerSource).digest("hex"),
    methods: ["getCurrentAngle", "main"], scope: "Rotation, reverse phase, and strength; ray casts/display and viewport skipping are not compared." },
  alertProvenance: { source: gameRelative.join("/"), sha256: createHash("sha256").update(gameSource).digest("hex"),
    methods: ["alert", "updateAlertState", "standdown"], scope: "Original alpha clamping, countdown, retrigger gating, color offsets and alarm event; encounter callbacks stubbed." },
  electricProvenance: { source: tileRelative.join("/"), sha256: createHash("sha256").update(tileSource).digest("hex"),
    method: "generateBlock", scope: "All 16 neighbor masks; original edge/corner selection, placement and rotation. Random animation starting phases are not compared." },
  flyingProvenance: { source: flyingRelative.join("/"), sha256: createHash("sha256").update(flyingSource).digest("hex"),
    methods: ["updateMC", "resolveWeaponCollision", "fire"],
    scope: "Display/audio/score/collision-side callbacks stubbed; ray casting, patrol, and turning are not compared." } };
writeFileSync(join(root, "rust", "final-ninja", "tests", "fixtures", "motion.json"), `${JSON.stringify(output, null, 2)}\n`);
console.log(`Final Ninja source reference: ${controls.length} rope cases, ${jumps.length} jump traces, ${cameras.length} camera traces, ${mines.length} mine compositions, ${stealth.length} stealth fades, ${stealthInputs.length} stealth input cases, ${lasers.length} laser cycles, ${timelines.length} original SWF timelines, ${swings.length} swing inputs, flying shields/hits/firing cycles, ${scannerCases.length} sensor cases, ${alerts.length} alarm frames, ${electrics.length} electric edge layouts.`);
