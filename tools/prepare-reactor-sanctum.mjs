import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { decode, writePng } from './prepare-reactor-shadow.mjs';

const output = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', 'rust', 'assets', 'crossover');
const source = decode(path.join(output, 'reactor-sanctum', 'pixel-source.png'));
const width = 550, height = 400;
assert.ok(Math.abs(source.width / source.height - width / height) < 0.01);
const pixels = Buffer.alloc(width * height * 4);
const histogram = new Map();
for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
  const sx = Math.floor((x + 0.5) * source.width / width);
  const sy = Math.floor((y + 0.5) * source.height / height);
  const at = (sy * source.width + sx) * source.channels;
  const rgb = [...source.pixels.subarray(at, at + 3)].map(n => Math.min(31, Math.round(n / 8)));
  const key = rgb[0] << 10 | rgb[1] << 5 | rgb[2];
  const color = histogram.get(key) ?? { rgb, count: 0 };
  color.count++;
  histogram.set(key, color);
  pixels.set(rgb.map(n => n * 8), (y * width + x) * 4);
  pixels[(y * width + x) * 4 + 3] = 255;
}
const describe = colors => {
  const ranges = [0, 1, 2].map(c => Math.max(...colors.map(p => p.rgb[c])) - Math.min(...colors.map(p => p.rgb[c])));
  const axis = ranges.indexOf(Math.max(...ranges));
  return { colors, axis, weight: colors.reduce((n, p) => n + p.count, 0), range: ranges[axis] };
};
const boxes = [describe([...histogram.values()])];
while (boxes.length < 128) {
  boxes.sort((a, b) => b.range * Math.sqrt(b.weight) - a.range * Math.sqrt(a.weight));
  const box = boxes.shift();
  if (box.colors.length < 2) { boxes.unshift(box); break; }
  box.colors.sort((a, b) => a.rgb[box.axis] - b.rgb[box.axis]);
  let weight = 0, split = 1;
  for (; split < box.colors.length; split++) {
    weight += box.colors[split - 1].count;
    if (weight >= box.weight / 2) break;
  }
  split = Math.min(split, box.colors.length - 1);
  boxes.push(describe(box.colors.slice(0, split)), describe(box.colors.slice(split)));
}
const palette = boxes.map(box => [0, 1, 2].map(c =>
  Math.round(box.colors.reduce((n, p) => n + p.rgb[c] * 8 * p.count, 0) / box.weight)));
const mapped = new Map();
for (let i = 0; i < pixels.length; i += 4) {
  const key = pixels.readUInt32LE(i);
  if (!mapped.has(key)) {
    const distance = color => color.reduce((n, v, c) => n + (v - pixels[i + c]) ** 2, 0);
    mapped.set(key, palette.reduce((best, color) => distance(color) < distance(best) ? color : best));
  }
  pixels.set(mapped.get(key), i);
}
writePng(path.join(output, 'splash.png'), pixels, width, height);
fs.writeFileSync(path.join(output, 'reactor-sanctum', 'environment.json'), JSON.stringify({
  name: 'Reactor Sanctum', source: 'User-selected environment concept, generated pixel-art conversion',
  resolution: [width, height], colors: palette.length, scaling: 'Nearest-neighbor',
  use: 'All menus, ten crossover missions, five versus arenas',
}, null, 2) + '\n');
console.log(`Reactor Sanctum: ${width}x${height}, ${palette.length} colors.`);
