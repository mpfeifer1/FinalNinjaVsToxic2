import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';
import './prepare-reactor-shadow.mjs';
import './prepare-reactor-sanctum.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', 'rust', 'assets');
const output = path.join(root, 'crossover');
fs.mkdirSync(output, { recursive: true });

function pcm(file) {
  const b = fs.readFileSync(file);
  let channels, rate, bits, data;
  for (let at = 12; at + 8 <= b.length;) {
    const tag = b.toString('ascii', at, at + 4);
    const size = b.readUInt32LE(at + 4);
    if (tag === 'fmt ') {
      if (b.readUInt16LE(at + 8) !== 1) throw new Error('Expected PCM');
      channels = b.readUInt16LE(at + 10);
      rate = b.readUInt32LE(at + 12);
      bits = b.readUInt16LE(at + 22);
    }
    if (tag === 'data') data = b.subarray(at + 8, at + 8 + size);
    at += 8 + size + size % 2;
  }
  if (!data || bits !== 16 || channels !== 1) throw new Error(`Unsupported source: ${file}`);
  const samples = new Float32Array(data.length / 2);
  for (let i = 0; i < samples.length; i++) samples[i] = data.readInt16LE(i * 2) / 32768;
  return { samples, rate };
}

function beatRate(source) {
  const hop = Math.round(source.rate / 100);
  const envelope = [];
  for (let i = 0; i < Math.min(source.samples.length, source.rate * 45); i += hop) {
    let power = 0;
    for (let j = i; j < i + hop && j < source.samples.length; j++) power += source.samples[j] ** 2;
    envelope.push(Math.sqrt(power / hop));
  }
  const onset = envelope.map((n, i) => Math.max(0, n - (envelope[i - 1] ?? n)));
  let best = 120, strength = -Infinity;
  for (let bpm = 90; bpm <= 160; bpm++) {
    const lag = 6000 / bpm;
    let correlation = 0;
    for (let i = Math.ceil(lag * 2); i < onset.length; i++) {
      correlation += onset[i] * (onset[Math.round(i - lag)] + onset[Math.round(i - lag * 2)] * 0.5);
    }
    if (correlation > strength) { best = bpm; strength = correlation; }
  }
  return best;
}

const ninja = pcm(path.join(root, 'finalninja', 'sounds', '1971_GameMusic.wav'));
const toxic = pcm(path.join(root, 'toxic2', 'original', 'sounds', '2665_game_music.wav'));
const ninjaBpm = beatRate(ninja), toxicBpm = beatRate(toxic);
const sampleRate = 22050;

function sample(source, seconds) {
  const at = ((seconds * source.rate) % source.samples.length + source.samples.length) % source.samples.length;
  const i = Math.floor(at), f = at - i;
  return source.samples[i] * (1 - f) + source.samples[(i + 1) % source.samples.length] * f;
}

function score(name, bars, bpm, intensity) {
  const secondsPerBeat = 60 / bpm;
  const length = Math.round(bars * 4 * secondsPerBeat * sampleRate);
  const b = Buffer.alloc(44 + length * 2);
  b.write('RIFF', 0); b.writeUInt32LE(b.length - 8, 4); b.write('WAVEfmt ', 8);
  b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22);
  b.writeUInt32LE(sampleRate, 24); b.writeUInt32LE(sampleRate * 2, 28);
  b.writeUInt16LE(2, 32); b.writeUInt16LE(16, 34); b.write('data', 36);
  b.writeUInt32LE(length * 2, 40);
  let seed = 0x13572468, lowN = 0, lowT = 0, lastN = 0, lastT = 0;
  for (let i = 0; i < length; i++) {
    const t = i / sampleRate, beat = t / secondsPerBeat, bar = Math.floor(beat / 4);
    const phrase = Math.floor(bar / 2), localBeat = beat % 8;
    const leadNinja = Math.floor(bar / 4) % 2 === 0;
    // Two-bar melodic quotations are reordered, with the other game's bass/texture underneath.
    const n = sample(ninja, (8 + (phrase % 4) * 8 + localBeat) * 60 / ninjaBpm);
    const x = sample(toxic, (16 + ((phrase + 1) % 4) * 8 + localBeat) * 60 / toxicBpm);
    lowN += (n - lowN) * 0.035; lowT += (x - lowT) * 0.035;
    const highN = n - lastN * 0.65, highT = x - lastT * 0.65;
    lastN = n; lastT = x;
    const phraseEdge = Math.min(1, localBeat * 35, (8 - localBeat) * 35);
    let mix = (leadNinja ? highN * 0.8 + lowT * 0.7 : highT * 0.8 + lowN * 0.7) * phraseEdge;
    const phase = beat % 1;
    const kickTime = phase * secondsPerBeat;
    const kick = Math.sin(2 * Math.PI * (48 * kickTime + 1.8 * (1 - Math.exp(-kickTime * 35))))
      * Math.exp(-kickTime * 20);
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    const noise = seed / 0x80000000 - 1;
    const hatTime = (beat * 2 % 1) * secondsPerBeat / 2;
    const snare = Math.floor(beat) % 2 ? noise * Math.exp(-kickTime * 25) * 0.13 : 0;
    const hats = noise * Math.exp(-hatTime * 100) * 0.06;
    const bassNote = [38, 38, 41, 36][Math.floor(bar / 2) % 4];
    const frequency = 440 * 2 ** ((bassNote - 69) / 12);
    const bass = Math.sin(t * frequency * Math.PI * 2) * Math.exp(-phase * 5) * 0.12;
    mix += (kick * 0.24 + snare + hats + bass) * intensity;
    const edge = Math.min(1, t / 0.015, (length / sampleRate - t) / 0.015);
    b.writeInt16LE(Math.round(Math.tanh(mix * 1.45) * edge * 28000), 44 + i * 2);
  }
  fs.writeFileSync(path.join(output, name), b);
}

score('fusion.wav', 32, 112, 1);
score('title.wav', 8, 100, 0.55);
score('chimera.wav', 16, 136, 1.35);

function canvas(width, height) {
  const pixels = Buffer.alloc(width * height * 4);
  const set = (x, y, color) => {
    x = Math.round(x); y = Math.round(y);
    if (x >= 0 && y >= 0 && x < width && y < height) {
      const i = (y * width + x) * 4;
      pixels[i] = color[0]; pixels[i + 1] = color[1]; pixels[i + 2] = color[2];
      pixels[i + 3] = color[3] ?? 255;
    }
  };
  const rect = (x, y, w, h, color) => {
    for (let yy = y; yy < y + h; yy++) for (let xx = x; xx < x + w; xx++) set(xx, yy, color);
  };
  return { width, height, pixels, set, rect };
}

function png(name, c) {
  function crc(bytes) {
    let n = 0xffffffff;
    for (const byte of bytes) {
      n ^= byte;
      for (let k = 0; k < 8; k++) n = (n >>> 1) ^ ((n & 1) ? 0xedb88320 : 0);
    }
    return (n ^ 0xffffffff) >>> 0;
  }
  function chunk(name, data) {
    const type = Buffer.from(name), b = Buffer.alloc(data.length + 12);
    b.writeUInt32BE(data.length); type.copy(b, 4); data.copy(b, 8);
    b.writeUInt32BE(crc(Buffer.concat([type, data])), data.length + 8);
    return b;
  }
  const header = Buffer.alloc(13);
  header.writeUInt32BE(c.width); header.writeUInt32BE(c.height, 4); header[8] = 8; header[9] = 6;
  const rows = [];
  for (let y = 0; y < c.height; y++) rows.push(Buffer.from([0]), c.pixels.subarray(y * c.width * 4, (y + 1) * c.width * 4));
  fs.writeFileSync(path.join(output, name), Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', header), chunk('IDAT', zlib.deflateSync(Buffer.concat(rows))), chunk('IEND', Buffer.alloc(0)),
  ]));
}

const cyan = [56, 221, 239], green = [155, 237, 72], gold = [255, 190, 64];
const boss = canvas(112, 112);
for (let y = 0; y < 112; y++) for (let x = 0; x < 112; x++) {
  const r = Math.hypot(x - 55.5, y - 55.5), a = Math.atan2(y - 55.5, x - 55.5);
  if (r < 49 && r > 39) boss.set(x, y, Math.sin(a * 12) > 0 ? cyan : [31, 67, 87]);
  if (r <= 35) boss.set(x, y, [28, 46, 53]);
  if (r <= 26) boss.set(x, y, green);
  if (r <= 17) boss.set(x, y, [12, 26, 28]);
  if (r <= 9) boss.set(x, y, gold);
}
boss.rect(0, 48, 23, 16, [42, 66, 76]); boss.rect(89, 48, 23, 16, [42, 66, 76]);
boss.rect(0, 52, 16, 7, cyan); boss.rect(96, 52, 16, 7, green);
png('chimera.png', boss);

fs.writeFileSync(path.join(output, 'arrangement.json'), JSON.stringify({
  title: 'Shadow / Isotope',
  method: 'Reordered two-bar PCM quotations, alternating lead, complementary filtered bass/texture, original synthesized drums and sub-bass.',
  sources: ['Final Ninja / GameMusic', 'Toxic 2 / game_music'],
  detectedSourceBpm: { ninja: ninjaBpm, toxic: toxicBpm },
  tracks: { 'title.wav': { bpm: 100, bars: 8 }, 'fusion.wav': { bpm: 112, bars: 32 }, 'chimera.wav': { bpm: 136, bars: 16 } },
}, null, 2) + '\n');
console.log(`Crossover art and three arrangements generated. Source tempo estimates: Ninja ${ninjaBpm}, Toxic ${toxicBpm} BPM.`);
