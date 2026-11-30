import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import { decode, encode } from "./compose-toxic-atlas.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const assets = path.join(root, "rust", "assets", "toxic2");
const artPath = path.join(assets, "art.json"), atlasPath = path.join(assets, "atlas.png");
const art = JSON.parse(fs.readFileSync(artPath, "utf8"));
const boss = JSON.parse(fs.readFileSync(path.join(assets, process.argv[2] ?? "boss1.json"), "utf8"));
for (const name of Object.keys(boss.animations)) {
  const previous = art.animations[name];
  if (!previous) continue;
  for (const key of Object.keys(art.images)) {
    if (key.startsWith(`sprite/${previous.id}/`)) delete art.images[key];
  }
  delete art.animations[name];
}
const header = fs.readFileSync(atlasPath).subarray(0,24);
const width = header.readUInt32BE(16), height = header.readUInt32BE(20);
const occupied = [...new Map(Object.values(art.images).map(rect => [rect.slice(0,4).join(),rect.slice(0,4)])).values()];
const originalRects = occupied.slice();
const usedIds = new Set(Object.values(art.animations).map(animation => animation.id));
const placements = new Map();
const rectangles = [...new Map(Object.values(boss.animations).flatMap(animation =>
  animation.frames.map(rect => [rect.slice(0,4).join(),rect.slice(0,4)])
)).entries()].sort((a,b) => b[1][3]-a[1][3] || b[1][2]-a[1][2]);
function place(w,h) {
  const ys = [...new Set([0,...occupied.map(rect => rect[1]+rect[3]+1)])].sort((a,b) => a-b);
  for (const y of ys) {
    if (y+h > height) break;
    const row = occupied.filter(rect => rect[1] < y+h+1 && rect[1]+rect[3]+1 > y).sort((a,b) => a[0]-b[0]);
    let x = 0;
    for (const rect of row) {
      if (x+w < rect[0]) break;
      x = Math.max(x,rect[0]+rect[2]+1);
    }
    if (x+w <= width) return [x,y,w,h];
  }
  throw new Error(`No unused ${w}x${h} region in existing ${width}x${height} atlas`);
}
for (const [key,rect] of rectangles) {
  const destination = place(rect[2],rect[3]);
  occupied.push(destination);
  placements.set(key,destination);
}
let id = 55000;
for (const [name,animation] of Object.entries(boss.animations)) {
  while (usedIds.has(id)) id++;
  art.animations[name] = { id, states: { default: id }, labels: {}, registration: {} };
  for (let frame=0; frame<animation.frames.length; frame++) {
    const rect = animation.frames[frame];
    art.images[`sprite/${id}/${frame+1}`] = [...placements.get(rect.slice(0,4).join()),...rect.slice(4)];
  }
  usedIds.add(id++);
}
const atlas = decode(atlasPath), source = decode(path.join(assets,boss.file));
function originalPixelHash() {
  const hash = createHash("sha256");
  for (const [x,y,w,h] of originalRects) {
    for (let row=0; row<h; row++) hash.update(atlas.pixels.subarray(((y+row)*width+x)*4,((y+row)*width+x+w)*4));
  }
  return hash.digest("hex");
}
const originalHash = originalPixelHash();
for (const [key,destination] of placements) {
  const rect = key.split(",").map(Number), [x,y,w,h] = destination;
  for (let row=0; row<h; row++) {
    source.pixels.copy(atlas.pixels,((y+row)*width+x)*4,
      ((rect[1]+row)*source.width+rect[0])*4,((rect[1]+row)*source.width+rect[0]+w)*4);
  }
}
assert.equal(originalPixelHash(),originalHash,"Existing registered artwork must remain byte-exact");
fs.writeFileSync(atlasPath,encode(atlas));
fs.writeFileSync(artPath,JSON.stringify(art)+"\n");
console.log(`Integrated ${Object.keys(boss.animations).length} original animations into standard art lookup; ${placements.size} unused regions, unchanged ${width}x${height} atlas.`);
