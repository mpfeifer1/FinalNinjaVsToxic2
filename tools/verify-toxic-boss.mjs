import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { decode } from "./compose-toxic-atlas.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const assets = path.join(root, "rust", "assets", "toxic2");
const manifest = JSON.parse(fs.readFileSync(path.join(assets, "boss1.json"), "utf8"));
const atlas = decode(path.join(assets, manifest.file));
const art = JSON.parse(fs.readFileSync(path.join(assets, "art.json"), "utf8"));
const standard = decode(path.join(assets, "atlas.png"));
const counts = {
  start_left: 1, start_right: 1, wait: 1, stage0_fall: 1, stage1: 365,
  crouch: 22, jump: 8, fall: 1, land: 16, walk_right: 30, walk_left: 30,
  minicrouch: 8, minijump: 7, minifall: 1, miniland: 16, jumpabout: 356,
  fire: 101, dead: 1, bullet_fire: 1, bullet_finished: 16,
};
assert.equal(manifest.sha256, createHash("sha256").update(fs.readFileSync(path.join(root, "games", "toxic2.swf"))).digest("hex"));
assert.deepEqual(Object.keys(manifest.animations).sort(), Object.keys(counts).map(name => `boss1_${name}`).sort());
let total = 0;
for (const [state, count] of Object.entries(counts)) {
  const animation = manifest.animations[`boss1_${state}`];
  assert.equal(animation.count, count, state);
  assert.equal(animation.frames.length, count, state);
  assert.equal(animation.poses.length, count, state);
  const lookup = art.animations[`boss1_${state}`];
  assert.ok(lookup, `${state}: standard Assets sprite lookup`);
  for (let i=0; i<count; i++) {
    const source = animation.frames[i], destination = art.images[`sprite/${lookup.id}/${i+1}`];
    assert.ok(destination, `${state}: standard Assets frame ${i+1}`);
    assert.deepEqual(destination.slice(2),source.slice(2), `${state}: dimensions and registration`);
    const [x,y,w,h] = destination;
    for (let row=0; row<h; row++) {
      assert.ok(standard.pixels.subarray(((y+row)*standard.width+x)*4,((y+row)*standard.width+x+w)*4).equals(
        atlas.pixels.subarray(((source[1]+row)*atlas.width+source[0])*4,((source[1]+row)*atlas.width+source[0]+w)*4)
      ), `${state}: standard lookup RGBA bytes`);
    }
  }
  for (const [x, y, w, h, ox, oy] of animation.frames) {
    assert.ok([x,y,w,h,ox,oy].every(Number.isFinite), state);
    assert.ok(x >= 0 && y >= 0 && x+w <= atlas.width && y+h <= atlas.height, state);
  }
  total += count;
}
const animation = state => manifest.animations[`boss1_${state}`];
const events = (state, name) => animation(state).events.filter(event => event.name === name).map(event => event.frame);
for (const state of ["stage1", "jumpabout"]) {
  assert.deepEqual(events(state, "triggerScreenShake"), [54,127,200,273,346]);
  assert.ok(new Set(animation(state).poses.map(pose => pose.body.join())).size > 100, `${state} must retain nested tween movement`);
  assert.ok(new Set(animation(state).frames.map(frame => frame.slice(4).join())).size > 100, `${state} must retain moving registration`);
}
assert.deepEqual(events("stage1", "checkNextStage"), [356]);
assert.deepEqual(events("jumpabout", "finishJumpAbout"), [356]);
assert.deepEqual(events("fire", "doShoot"), [9,45,81]);
assert.deepEqual(events("bullet_finished", "finishFire"), [16]);
assert.deepEqual(manifest.shots.offsets, [[-25,-96],[0,-88],[25,-96]]);
for (const [frame, offset] of [[1,0],[48,-224],[121,128],[194,-128],[267,224],[340,0]]) {
  assert.equal(animation("jumpabout").poses[frame-1].debris_x_offset, offset);
}
const dead = animation("dead").frames[0];
for (let y=dead[1]; y<dead[1]+dead[3]; y++) {
  for (let x=dead[0]; x<dead[0]+dead[2]; x++) assert.equal(atlas.pixels[(y*atlas.width+x)*4+3], 0);
}
if (process.argv[2]) {
  const work = path.resolve(process.argv[2]);
  const jobs = JSON.parse(fs.readFileSync(path.join(work, "jobs.json"), "utf8"));
  const directories = new Map(fs.readdirSync(path.join(work, "png")).map(name => [Number(name.match(/^DefineSprite_(\d+)/)?.[1]), name]));
  for (const job of jobs) {
    for (let frame=0; frame<job.ids.length; frame++) {
      const source = decode(path.join(work, "png", directories.get(job.ids[frame]), "1.png"));
      const [x,y,w,h] = manifest.animations[job.name].frames[frame];
      assert.equal(source.width, w); assert.equal(source.height, h);
      for (let row=0; row<h; row++) {
        assert.ok(source.pixels.subarray(row*w*4,(row+1)*w*4).equals(
          atlas.pixels.subarray(((y+row)*atlas.width+x)*4,((y+row)*atlas.width+x+w)*4)
        ), `${job.name} frame ${frame+1}: atlas must preserve unassociated RGBA bytes`);
      }
    }
  }
}
console.log(`Verified ${Object.keys(counts).length} boss/bullet states, ${total} frames, registration, events, debris offsets and ${atlas.width}x${atlas.height} atlas${process.argv[2] ? "; every source RGBA byte preserved" : ""}.`);
