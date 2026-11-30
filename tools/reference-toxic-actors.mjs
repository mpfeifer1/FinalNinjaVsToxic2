import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const sourceRoot = join(root, "decomps", "toxic2", "scripts", "__Packages", "com", "nitrome", "toxic");
const provenance = {};
const Global = { LEFT: 0, RIGHT: 1, START: 0, STAND: 1, WALK: 3, FALL: 5, DUCK: 2, JUMP: 4 };
function original(name) {
  const file = join(sourceRoot, `${name}.as`);
  const source = readFileSync(file, "utf8");
  provenance[name] = createHash("sha256").update(source).digest("hex");
  const context = {
    MovieClip: class { gotoAndStop() {} },
    com: { nitrome: { toxic: { Global } } },
    _root: { sfx: { playSound() {} } },
  };
  const code = source
    .replace(`class com.nitrome.toxic.${name} extends MovieClip`, `class ${name} extends MovieClip`)
    .replace(/^   var /gm, "   ")
    .replace(`function ${name}()`, "constructor()")
    .replace(/^   function /gm, "   ");
  vm.runInNewContext(`${code}\nglobalThis.Original = ${name};`, context);
  return { Original: context.Original, context };
}
const collision = rectangles => (x, y) => rectangles.some(([rx, ry, w, h]) =>
  Math.floor(x) >= rx && Math.floor(x) < rx + w && Math.floor(y) >= ry && Math.floor(y) < ry + h);
const bots = [];
const { Original: Bot } = original("Bot");
for (const test of [
  { name: "drop-and-walk", start: [80, 110, 1], rectangles: [[0, 128, 300, 32]] },
  { name: "small-wall-probes", start: [80, 110, 1], rectangles: [[0, 128, 300, 32], [110, 110, 16, 18]] },
  { name: "walk-off-ledge", start: [80, 110, 0], rectangles: [[60, 128, 100, 32], [0, 192, 300, 32]] },
  { name: "spawn-beneath-low-ceiling", start: [80, 116, 1], rectangles: [[0, 128, 300, 32], [0, 92, 300, 16]] },
]) {
  const bot = new Bot();
  bot._x = test.start[0];
  bot._y = test.start[1];
  bot.wall_boundary_left = { _x: -8 };
  bot.wall_boundary_right = { _x: 8 };
  bot.game = { getSceneryCollision: collision(test.rectangles) };
  bot.checkConveyorBelts = () => {};
  bot.init(bot.game, "hive", test.start[2]);
  const frames = [];
  for (let frame = 0; frame < 100; frame++) {
    if (bot.state === Global.FALL) bot.doFall();
    else bot.doWalk();
    frames.push({ x: bot._x, y: bot._y, vx: bot.vx, vy: bot.vy, direction: bot.dir, falling: bot.state === Global.FALL });
  }
  bots.push({ ...test, frames });
}
const { Original: Player, context } = original("Player");
const support = [];
for (const test of [
  { name: "shallow-gap", start: [224, 288], rectangles: [[0, 288, 200, 32], [248, 288, 400, 32], [200, 300, 48, 20]] },
  { name: "shallow-corner", start: [205, 288], rectangles: [[0, 288, 200, 32], [280, 288, 300, 32], [200, 300, 80, 20]] },
  { name: "deep-ledge-outer-foot", start: [211, 288], rectangles: [[0, 288, 200, 64], [280, 288, 300, 64]] },
  { name: "deep-ledge-no-foot", start: [212, 288], rectangles: [[0, 288, 200, 64], [280, 288, 300, 64]] },
]) {
  const player = new Player();
  player._x = test.start[0];
  player._y = test.start[1];
  player.wall_boundary_left = { _x: -12 };
  player.wall_boundary_right = { _x: 12 };
  player.game = { getSceneryCollision: collision(test.rectangles) };
  player.state = Global.WALK;
  player.vx = 0;
  player.vy = 0;
  player.hit = false;
  player.checkWalls = v => v;
  Global.DIR_PRESSED = -1;
  Global.DOWN_PRESSED = false;
  Global.UP_PRESSED = false;
  player.doWalk();
  support.push({ ...test, x: player._x, y: player._y, falling: player.state === Global.FALL });
}
const walkers = [];
const { Original: WalkerBomb } = original("WalkerBomb");
for (const test of [
  { name: "placed-on-floor", start: [80, 128], launch: [1, 2, 0, 0], rectangles: [[0, 128, 300, 32]] },
  { name: "standing-throw", start: [80, 96], launch: [1, 1, 0, 0], rectangles: [[0, 128, 300, 32]] },
  { name: "inherited-velocity", start: [80, 96], launch: [0, 3, 6, 0], rectangles: [[0, 128, 300, 32]] },
  { name: "wall-turn", start: [80, 128], launch: [1, 2, 0, 0], rectangles: [[0, 128, 300, 32], [180, 80, 16, 48]] },
  { name: "walk-off-gap", start: [80, 128], launch: [1, 2, 0, 0], rectangles: [[0, 128, 100, 32], [0, 192, 300, 32]] },
  { name: "slope", start: [80, 128], launch: [1, 2, 0, 0], rectangles: [[0, 128, 300, 32], [120, 124, 80, 4]] },
  { name: "jump-narrow-overhang", start: [80, 128], launch: [1, 2, 0, 0], jump: 20, rectangles: [[0, 128, 500, 32], [120, 80, 6, 10]] },
  { name: "ignore-airborne-jump", start: [80, 96], launch: [1, 1, 0, 0], jump: 1, rectangles: [[0, 128, 500, 32]] },
]) {
  const bomb = new WalkerBomb();
  bomb.left_boundary = { _x: -9 }; bomb.right_boundary = { _x: 9 };
  bomb.top_boundary = { _y: -18 }; bomb.bottom_boundary = { _y: 0 };
  bomb.game = { getSceneryCollision: collision(test.rectangles) };
  bomb.checkConveyorBelts = () => {};
  bomb.initPlayer(bomb.game, ...test.start, ...test.launch, false);
  const frames = [];
  for (let frame = 0; frame < 120; frame++) {
    if (frame === test.jump) bomb.startJump();
    bomb.main();
    frames.push({ x: bomb._x, y: bomb._y, vx: bomb.vx, vy: bomb.vy, direction: bomb.dir, state: bomb.state });
  }
  walkers.push({ ...test, frames });
}
const bullets = [];
const { Original: BossBullet } = original("BossBullet");
for (const direction of [1, 2, 3]) {
  const rectangles = [[0, 128, 300, 32], [20, 64, 10, 64], [250, 64, 10, 64]];
  const bullet = new BossBullet();
  bullet._x = 140; bullet._y = 64;
  bullet.bottom_boundary = { _y: 7 };
  bullet.left_boundary = { _x: -7 }; bullet.right_boundary = { _x: 7 };
  bullet.init({ getSceneryCollision: collision(rectangles) }, direction);
  bullet.getOnScreen = () => true;
  Global.level_width = 768;
  const frames = [];
  for (let frame = 0; frame < 60; frame++) {
    bullet.main();
    frames.push({ x: bullet._x, y: bullet._y, vx: bullet.x_speed, vy: bullet.y_speed, finished: bullet.finished });
  }
  bullets.push({ direction, rectangles, frames });
}
const output = join(root, "rust", "toxic2", "tests", "fixtures", "actors-actionscript.json");
const drips = [];
const { Original: Drip, context: dripContext } = original("Drip");
dripContext.stop = () => {};
const dripCallbacks = {};
for (const [name, id, frame] of [["drip", 1322, 24], ["splash", 1345, 20]]) {
  const file = `decomps/toxic2/scripts/DefineSprite_${id}/frame_${frame}/DoAction.as`;
  const text = readFileSync(join(root, file), "utf8");
  provenance[file] = createHash("sha256").update(text).digest("hex");
  dripCallbacks[name] = vm.compileFunction(text, [], { parsingContext: vm.createContext(dripContext) });
}
for (const test of [
  { name: "grow-fall-splash-repeat", type: 1, rectangles: [[0, 224, 400, 32]] },
  { name: "second-emitter-short-fall", type: 2, rectangles: [[0, 160, 400, 32]] },
  { name: "third-emitter-thin-floor", type: 3, rectangles: [[0, 224, 400, 1]] },
  { name: "destroy-emitter-while-growing", type: 1, rectangles: [[0, 224, 400, 32]], explode: 10, hit: true },
  { name: "destroy-emitter-while-falling", type: 3, rectangles: [[0, 400, 400, 32]], explode: 30, hit: true },
  { name: "destroy-emitter-while-splashing", type: 1, rectangles: [[0, 224, 400, 32]], explode: 45, hit: true },
  { name: "drop-explosion-does-not-destroy-emitter", type: 2, rectangles: [[0, 224, 400, 32]], explode: 30, hit: false },
  { name: "no-floor-does-not-teleport-home", type: 1, rectangles: [] },
]) {
  let state = "drip", age = 0, removed = false;
  const drip = new Drip();
  drip._x = 32; drip._y = 64; drip.bottom_boundary = { _y: 33 };
  drip.gotoAndStop = label => { state = label; age = 0; };
  drip.removeMovieClip = () => { removed = true; };
  drip.getOnScreen = () => true;
  dripContext._root.game = { explosion_holder: { hitTest: () => test.hit } };
  drip.init({ getSceneryCollision: collision(test.rectangles), checkRobotList() {} }, test.type);
  const frames = [];
  for (let frame = 0; frame < 150; frame++) {
    if (!removed) {
      if (frame === test.explode) drip.doExplode();
      const before = state;
      drip.main();
      if (state === before && state !== "fall") {
        age++;
        if ((state === "drip" && age === 23) || (state === "splash" && age === 19)) {
          dripCallbacks[state].call({ _parent: drip });
        }
      }
    }
    frames.push({ x: drip._x, y: drip._y, state, age, finish: drip.finish_drip, removed });
  }
  drips.push({ ...test, frames });
}
writeFileSync(output, `${JSON.stringify({ provenance, bots, support, walkers, bullets, drips })}\n`);
console.log(`Generated original traces: ${bots.length} bots, ${support.length} support cases, ${walkers.length} crawlers, ${bullets.length} boss bullets, ${drips.length} drips.`);
