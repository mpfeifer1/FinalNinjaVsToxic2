import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { decode, encode } from "./compose-toxic-atlas.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const assets = path.join(root, "rust", "assets", "toxic2");
const work = path.resolve(process.argv[2]);
const jobs = JSON.parse(fs.readFileSync(path.join(work, "jobs.json"), "utf8"));
function directories(format) {
  return new Map(fs.readdirSync(path.join(work, format)).map(name => [Number(name.match(/^DefineSprite_(\d+)(?:_|$)/)?.[1]), name]));
}
const png = directories("png"), svg = directories("svg");
const manifest = {
  source: "games/toxic2.swf",
  sha256: createHash("sha256").update(fs.readFileSync(path.join(root, "games", "toxic2.swf"))).digest("hex"),
  file: "boss1.png", fps: 30,
  frame_schema: ["atlas_x","atlas_y","width","height","registration_x","registration_y"],
  pose_schema: {
    body: "Outer hopping body registration, boss-local pixels; [0,0] for non-scripted states",
    bounds: "Current vector display-list AABB [left,top,width,height], boss-local pixels",
    target: "Center of display-list bounds, boss-local pixels (not an original weak point)",
    debris_x_offset: "Original persistent jumpabout callback value; explosion uses boss.x + this value, boss.y",
  },
  indexing: "frames/poses use zero-based array indices; events.frame and source labels use one-based Flash frames",
  stage1: { source_id: 618, count: 365, check_next_stage_frame: 356, note: "Absent a pending stage transition at356, the original continues through365 before wrapping." },
  jumpabout: { source_id: 630, count: 356, source_timeline_count: 365, finish_frame: 356 },
  shots: { frames: [9,45,81], offsets: [[-25,-96],[0,-88],[25,-96]], directions: [1,2,3] },
  bullet: { source_id: 548, boundaries: { left: [-7,0], right: [7,0], bottom: [0,7] }, finish_frame: 16 },
  animations: {},
};
const width = 4096;
let left = 0, top = 0, rowHeight = 0;
const packed = new Map(), images = new Map(), placements = [];
for (const job of jobs) {
  if (!job.count || job.ids.length !== job.count) throw new Error(`Missing frames: ${job.name}`);
  const frames = [];
  for (let i=0; i<job.ids.length; i++) {
    const id = job.ids[i];
    if (!packed.has(id)) {
      const file = path.join(work, "png", png.get(id), "1.png");
      const vector = fs.readFileSync(path.join(work, "svg", svg.get(id), "1.svg"), "utf8");
      const matrix = vector.match(/<g transform="matrix\(([^)]+)\)"/)?.[1].split(",").map(Number);
      if (!matrix) throw new Error(`Missing registration: ${job.name}/${i}`);
      const origin = [-matrix[4], -matrix[5]];
      const element = vector.match(/<svg\b[^>]*>/)[0];
      const vectorWidth = Number(element.match(/\bwidth="([^"]+)px"/)[1]);
      const vectorHeight = Number(element.match(/\bheight="([^"]+)px"/)[1]);
      const hash = createHash("sha256").update(fs.readFileSync(file)).digest("hex");
      if (!images.has(hash)) {
        const image = decode(file);
        if (image.width > width) throw new Error(`Boss sprite too wide: ${job.name}`);
        if (left+image.width >= width) { left=0; top+=rowHeight+1; rowHeight=0; }
        images.set(hash, [left,top,image.width,image.height]);
        placements.push({ image, x: left, y: top });
        left += image.width+1; rowHeight = Math.max(rowHeight,image.height);
      }
      packed.set(id, { rect: [...images.get(hash),...origin], bounds: [...origin,vectorWidth,vectorHeight] });
    }
    const { rect, bounds } = packed.get(id);
    frames.push(rect);
    const pose = job.poses[i];
    pose.bounds = job.name === "boss1_dead" ? [0,0,0,0] : bounds;
    pose.target = [pose.bounds[0]+pose.bounds[2]/2,pose.bounds[1]+pose.bounds[3]/2];
  }
  manifest.animations[job.name] = {
    count: job.count, frames, poses: job.poses, events: job.events, loop: job.loop,
    source_id: job.source_id, root_frame: job.root_frame, state_frame: job.state_frame,
  };
}
let height = 1;
while (height < top+rowHeight) height *= 2;
if (height > 16384) throw new Error(`Boss atlas too tall: ${height}`);
const atlas = { width, height, pixels: Buffer.alloc(width*height*4) };
for (const { image, x, y } of placements) {
  for (let row=0; row<image.height; row++) {
    image.pixels.copy(atlas.pixels, ((y+row)*width+x)*4, row*image.width*4, (row+1)*image.width*4);
  }
}
fs.writeFileSync(path.join(assets, "boss1.png"), encode(atlas));
fs.writeFileSync(path.join(assets, "boss1.json"), JSON.stringify(manifest)+"\n");
console.log(`Packed ${jobs.length} original boss/bullet animations, ${images.size} unique PNGs in ${width}x${height} atlas.`);
