import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ninjaSource = join(root, "decomps", "finalninja", "game", "scripts", "com", "nitrome", "engine");
const toxicSource = join(root, "decomps", "toxic2", "scripts", "__Packages", "com", "nitrome", "toxic");
const provenance = {};
function source(path) {
  const text = readFileSync(path, "utf8");
  provenance[path.slice(root.length + 1).replaceAll("\\", "/")] =
    createHash("sha256").update(text).digest("hex");
  return text;
}

function as3Class(path, name, fields = []) {
  let code = source(path)
    .replace(/^package[^{]*\{/, "")
    .replace(/\}\s*$/, "")
    .replace(/^\s*import [^;]+;/gm, "")
    .replace(/\b(?:public|private|protected|override|internal)\s+/g, "")
    .replace(/:\s*(?:[A-Za-z_][\w.]*|\*)/g, "")
    .replace(new RegExp(`function ${name}\\(`), "constructor(")
    .replace(/\bfunction (\w+)\(/g, "$1(")
    .replace(/^      (?:var|const) /gm, "      ")
    .replace(/\bstatic const /g, "static ");
  if (!code.includes(`class ${name} extends`)) {
    code = code.replace(`class ${name}`, `class ${name} extends Object`);
  }
  if (fields.length) {
    const implicit = new RegExp(`(?<![\\w.])(${fields.join("|")})\\b`, "g");
    code = code.split("\n").map((line) => {
      if (new RegExp(`^      (?:${fields.join("|")})[; =]`).test(line)) return line;
      return line.replace(implicit, "this.$1");
    }).join("\n");
  }
  return code;
}

const particleFields = ["x", "y", "ix", "iy"];
const ninjaContext = {};
vm.runInNewContext(
  `${as3Class(join(ninjaSource, "Dot.as"), "Dot", particleFields)}
${as3Class(join(ninjaSource, "Particle.as"), "Particle", particleFields)}
${as3Class(join(ninjaSource, "Rect.as"), "Rect")}
globalThis.Particle = Particle; globalThis.Rect = Rect;`,
  ninjaContext,
  { timeout: 1000 },
);
const particles = [
  { x: 10, y: 20, vx: 3, vy: -5, ax: 0, ay: 1.3, damping: 0.99 },
  { x: -40, y: 5, vx: -7.5, vy: 4, ax: 0.2, ay: 1.3, damping: 0.55 },
  { x: 0, y: 0, vx: 0, vy: 0, ax: 0, ay: 0, damping: 0.99 },
].map((input) => {
  const particle = new ninjaContext.Particle(input.x, input.y);
  particle.addVelocity(input.vx, input.vy);
  const frames = [];
  for (let frame = 0; frame < 20; frame++) {
    particle.verlet(input.ax, input.ay, input.damping);
    frames.push({ x: particle.x, y: particle.y, px: particle.px, py: particle.py, speed: particle.speed() });
  }
  return { input, frames };
});

const rectangles = [];
for (const rect of [[0, 0, 10, 10], [-12, 8, 24, 42], [5, 6, 1, 1]]) {
  const original = new ninjaContext.Rect(...rect);
  const centerX = rect[0] + rect[2] * 0.5;
  const centerY = rect[1] + rect[3] * 0.5;
  for (const [dx, dy] of [[0, 0], [1, 1], [-1, 1], [-1, -1], [1, -1], [0, 10], [-10, 0]]) {
    const point = [centerX + dx, centerY + dy];
    rectangles.push({
      rect, point,
      side: original.sideOf(...point),
      contains: original.contains(...point),
      circle: original.intersectsCircle(...point, 3),
    });
  }
}

const Global = {
  LEFT: 0, RIGHT: 1, START: 0, STAND: 1, DUCK: 2, WALK: 3,
  JUMP: 4, FALL: 5, WALL: 6, HIT: 7, DIE: 8, END: 9, BOMB_BASIC: 1,
};
const bombCode = source(join(toxicSource, "BasicBomb.as"))
  .replace("class com.nitrome.toxic.BasicBomb extends MovieClip", "class BasicBomb extends MovieClip")
  .replace(/^   var /gm, "   ")
  .replace("function BasicBomb()", "constructor()")
  .replace(/^   function /gm, "   ");
const toxicContext = { MovieClip: class {}, com: { nitrome: { toxic: { Global } } } };
vm.runInNewContext(`${bombCode}\nglobalThis.BasicBomb = BasicBomb;`, toxicContext, { timeout: 1000 });

const boundaries = { left: -8, right: 8, top: -8, bottom: 8 };
const worlds = {
  empty: () => false,
  floor: (_x, y) => y >= 64,
  ceiling: (_x, y) => y <= -32,
  right: (x) => x >= 64,
  left: (x) => x <= -32,
  conveyor: (_x, y) => y >= 64,
  ledge: (x, y) => y >= 64 && x < 40,
};
function bombCase(world, input, launch = null) {
  const bomb = new toxicContext.BasicBomb();
  bomb.left_boundary = { _x: boundaries.left };
  bomb.right_boundary = { _x: boundaries.right };
  bomb.top_boundary = { _y: boundaries.top };
  bomb.bottom_boundary = { _y: boundaries.bottom };
  const game = { getSceneryCollision: worlds[world] };
  // Bitmap overlap remains the collision backend's responsibility in Rust.
  bomb.checkConveyorBelts = function () {
    if (world === "conveyor" || (world === "ledge" && this._x < 40)) this.conveyor(3);
  };
  bomb.init(game, input.x, input.y, input.vx, input.vy);
  if (launch) {
    bomb.initPlayer(game, launch.x, launch.y, launch.direction, launch.state,
      launch.vx, launch.vy, launch.vertical);
  }
  const frames = [];
  for (let frame = 0; frame < 30; frame++) {
    bomb.main();
    frames.push({
      x: bomb._x, y: bomb._y, vx: bomb.vx, vy: bomb.vy,
      direction: bomb.dir ?? null, landed: bomb.landed,
      on_conveyor: bomb.on_conveyor, previous_conveyor: bomb.prev_conveyor,
    });
  }
  return { world, input, launch, frames };
}
const bombs = [
  bombCase("empty", { x: 0, y: 0, vx: 3, vy: -3 }),
  bombCase("floor", { x: 20, y: 20, vx: 2, vy: 0 }),
  bombCase("floor", { x: 20, y: 50, vx: 0, vy: 1 }),
  bombCase("ceiling", { x: 0, y: 0, vx: 0.1, vy: -9 }),
  bombCase("right", { x: 40, y: 0, vx: 10, vy: -2 }),
  bombCase("left", { x: -8, y: 0, vx: -10, vy: 1 }),
  bombCase("conveyor", { x: 20, y: 55, vx: 0, vy: 0 }),
  bombCase("ledge", { x: 20, y: 55, vx: 0, vy: 0 }),
];
for (const direction of [0, 1]) {
  for (const state of [Global.STAND, Global.DUCK, Global.WALK, Global.JUMP, Global.FALL]) {
    for (const vertical of [false, true]) {
      bombs.push(bombCase("empty", { x: 0, y: 0, vx: 0, vy: 0 }, {
        x: 10, y: 20, direction, state, vx: direction ? 7 : -7, vy: -6, vertical,
      }));
    }
  }
}
for (const [crate, data] of [["final-ninja", { particles, rectangles }], ["toxic2", { boundaries, bombs }]]) {
  const directory = join(root, "rust", crate, "tests", "fixtures");
  mkdirSync(directory, { recursive: true });
  writeFileSync(join(directory, "actionscript.json"), `${JSON.stringify({ provenance, ...data }, null, 2)}\n`);
}
console.log(`Generated source-reference traces: ${particles.length} particles, ${rectangles.length} rectangles, ${bombs.length} bombs.`);
