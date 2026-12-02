import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';

const output = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', 'rust', 'assets', 'crossover');
const sources = ['locomotion', 'mobility', 'actions', 'reactions'];
const names = ['idle', 'run', 'jump', 'fall', 'wall-slide', 'wall-jump', 'swing', 'climb',
  'shuriken', 'bomb', 'stealth-enter', 'stealth', 'hurt', 'death', 'land', 'victory'];
const size = 64, width = size * 8, height = size * names.length;
const atlas = Buffer.alloc(width * height * 4);

export function decode(file) {
  const png = fs.readFileSync(file);
  const width = png.readUInt32BE(16), height = png.readUInt32BE(20);
  const channels = png[25] === 6 ? 4 : 3;
  assert.equal(png[24], 8);
  assert.ok([2, 6].includes(png[25]));
  assert.equal(png[28], 0);
  const chunks = [];
  for (let at = 8; at < png.length;) {
    const n = png.readUInt32BE(at), tag = png.toString('ascii', at + 4, at + 8);
    if (tag === 'IDAT') chunks.push(png.subarray(at + 8, at + 8 + n));
    at += n + 12;
  }
  const raw = zlib.inflateSync(Buffer.concat(chunks));
  const stride = width * channels, pixels = Buffer.alloc(height * stride);
  const paeth = (a, b, c) => {
    const p = a + b - c, x = Math.abs(p - a), y = Math.abs(p - b), z = Math.abs(p - c);
    return x <= y && x <= z ? a : y <= z ? b : c;
  };
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    for (let x = 0; x < stride; x++) {
      const i = y * stride + x;
      const a = x >= channels ? pixels[i - channels] : 0;
      const b = y ? pixels[i - stride] : 0;
      const c = y && x >= channels ? pixels[i - stride - channels] : 0;
      pixels[i] = raw[y * (stride + 1) + x + 1]
        + [0, a, b, Math.floor((a + b) / 2), paeth(a, b, c)][filter];
    }
  }
  const keyed = pixels[0] > 180 && pixels[2] > 180 && pixels[1] < 80;
  return { width, height, channels, pixels, keyed };
}

function cutout(image, col, row) {
  const w = image.width / 8, h = image.height / 4;
  assert.ok(Number.isInteger(w) && Number.isInteger(h));
  const mask = new Uint8Array(w * h), rgb = Buffer.alloc(w * h * 3);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const source = ((row * h + y) * image.width + col * w + x) * image.channels;
    const i = y * w + x;
    const [r, g, b] = image.pixels.subarray(source, source + 3);
    rgb.set([r, g, b], i * 3);
    const magenta = r > 100 && b > 100 && g < r * 0.6 && g < b * 0.6;
    const olive = !image.keyed && r > b && g > b + 2 && g < 170;
    mask[i] = Number(!magenta && !olive);
  }
  const closed = new Uint8Array(mask.length);
  for (let y = 1; y < h - 1; y++) for (let x = 1; x < w - 1; x++) {
    const i = y * w + x;
    closed[i] = Number(mask[i] || (mask[i - 1] && mask[i + 1]) || (mask[i - w] && mask[i + w]));
  }
  const visited = new Uint8Array(mask.length);
  let largest = [];
  for (let start = 0; start < mask.length; start++) {
    if (!closed[start] || visited[start]) continue;
    const queue = [start];
    visited[start] = 1;
    for (let at = 0; at < queue.length; at++) {
      const i = queue[at], x = i % w, y = Math.floor(i / w);
      for (const n of [x ? i - 1 : -1, x + 1 < w ? i + 1 : -1, y ? i - w : -1, y + 1 < h ? i + w : -1]) {
        if (n >= 0 && closed[n] && !visited[n]) { visited[n] = 1; queue.push(n); }
      }
    }
    if (queue.length > largest.length) largest = queue;
  }
  assert.ok(largest.length > 2000, `Empty or fragmented sprite: ${sources[row]} ${col}`);
  const alpha = new Uint8Array(mask.length);
  for (const i of largest) alpha[i] = 1;
  const exterior = new Uint8Array(mask.length), queue = [];
  for (let i = 0; i < mask.length; i++) {
    const x = i % w, y = Math.floor(i / w);
    if ((x === 0 || y === 0 || x === w - 1 || y === h - 1) && !alpha[i]) {
      exterior[i] = 1; queue.push(i);
    }
  }
  for (let at = 0; at < queue.length; at++) {
    const i = queue[at], x = i % w, y = Math.floor(i / w);
    for (const n of [x ? i - 1 : -1, x + 1 < w ? i + 1 : -1, y ? i - w : -1, y + 1 < h ? i + w : -1]) {
      if (n >= 0 && !alpha[n] && !exterior[n]) { exterior[n] = 1; queue.push(n); }
    }
  }
  let bottom = 0;
  for (let i = 0; i < alpha.length; i++) {
    if (!exterior[i]) { alpha[i] = 1; bottom = Math.max(bottom, Math.floor(i / w)); }
  }
  return { w, h, rgb, alpha, bottom };
}

for (let sheet = 0; sheet < sources.length; sheet++) {
  const image = decode(path.join(output, 'reactor-shadow', `${sources[sheet]}.png`));
  for (let row = 0; row < 4; row++) for (let col = 0; col < 8; col++) {
    const sprite = cutout(image, col, row);
    const scale = 52 / 224, atlasRow = sheet * 4 + row;
    let cell = Buffer.alloc(size * size * 4);
    for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
      const sx = Math.floor((x - 32) / scale + sprite.w / 2);
      const sy = Math.floor((y - 59) / scale + sprite.bottom);
      if (sx < 0 || sy < 0 || sx >= sprite.w || sy >= sprite.h) continue;
      const source = sy * sprite.w + sx;
      if (!sprite.alpha[source]) continue;
      const target = (y * size + x) * 4;
      sprite.rgb.copy(cell, target, source * 3, source * 3 + 3);
      cell[target + 3] = 255;
    }
    if (atlasRow === 1 && col >= 4) {
      const stride = Buffer.from(cell);
      cell.fill(0, 36 * size * 4);
      for (let y = 36; y < size; y++) for (let x = 0; x < size; x++) {
        const mirrored = 78 - x;
        if (mirrored >= 0 && mirrored < size) {
          stride.copy(cell, (y * size + mirrored) * 4, (y * size + x) * 4, (y * size + x + 1) * 4);
        }
      }
    }
    for (let y = 0; y < size; y++) {
      cell.copy(atlas, ((atlasRow * size + y) * width + col * size) * 4, y * size * 4, (y + 1) * size * 4);
    }
  }
}

export function writePng(file, pixels, w, h) {
  const crc = bytes => {
    let n = 0xffffffff;
    for (const b of bytes) {
      n ^= b;
      for (let k = 0; k < 8; k++) n = (n >>> 1) ^ ((n & 1) ? 0xedb88320 : 0);
    }
    return (n ^ 0xffffffff) >>> 0;
  };
  const chunk = (tag, data) => {
    const type = Buffer.from(tag), b = Buffer.alloc(data.length + 12);
    b.writeUInt32BE(data.length); type.copy(b, 4); data.copy(b, 8);
    b.writeUInt32BE(crc(Buffer.concat([type, data])), data.length + 8);
    return b;
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(w); header.writeUInt32BE(h, 4); header[8] = 8; header[9] = 6;
  const rows = [];
  for (let y = 0; y < h; y++) rows.push(Buffer.from([0]), pixels.subarray(y * w * 4, (y + 1) * w * 4));
  fs.writeFileSync(file, Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', header), chunk('IDAT', zlib.deflateSync(Buffer.concat(rows))), chunk('IEND', Buffer.alloc(0)),
  ]));
}

writePng(path.join(output, 'fusion.png'), atlas, width, height);
fs.writeFileSync(path.join(output, 'reactor-shadow', 'animations.json'), JSON.stringify({
  character: 'Reactor Shadow', frame: [size, size], feet: [32, 60],
  columns: 8, rows: names, source: 'User-approved Reactor Shadow concept and generated animation sheets',
}, null, 2) + '\n');
console.log(`Reactor Shadow: ${names.length} animation rows, 128 transparent frames, ${width}x${height}.`);
