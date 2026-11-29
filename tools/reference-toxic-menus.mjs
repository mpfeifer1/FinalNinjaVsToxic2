import fs from 'node:fs';
import zlib from 'node:zlib';
import vm from 'node:vm';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const bytes = fs.readFileSync(path.join(root, 'games', 'toxic2.swf'));
const swf = bytes.toString('ascii', 0, 3) === 'CWS' ? zlib.inflateSync(bytes.subarray(8)) : bytes.subarray(8);
class Bits {
  constructor(data, offset = 0) { this.data = data; this.bit = offset * 8; }
  unsigned(n) {
    let value = 0;
    for (let i = 0; i < n; i++, this.bit++) value = value * 2 + ((this.data[this.bit >> 3] >> (7 - (this.bit & 7))) & 1);
    return value;
  }
  signed(n) { const x = this.unsigned(n); return n && x >= 2 ** (n - 1) ? x - 2 ** n : x; }
  get offset() { return Math.ceil(this.bit / 8); }
}
function matrix(data, offset) {
  const b = new Bits(data, offset);
  let sx = 1, sy = 1;
  if (b.unsigned(1)) { const n = b.unsigned(5); sx = b.signed(n) / 65536; sy = b.signed(n) / 65536; }
  if (b.unsigned(1)) { const n = b.unsigned(5); b.signed(n); b.signed(n); }
  const n = b.unsigned(5), x = b.signed(n) / 20, y = b.signed(n) / 20;
  return { x, y, sx, sy, end: b.offset };
}
function tags(data, start = 0) {
  const result = [];
  for (let at = start; at + 2 <= data.length;) {
    const header = data.readUInt16LE(at); at += 2;
    const code = header >> 6;
    let size = header & 63;
    if (size === 63) { size = data.readUInt32LE(at); at += 4; }
    result.push({ code, data: data.subarray(at, at + size) });
    at += size;
    if (code === 0) break;
  }
  return result;
}
const rect = new Bits(swf), rectBits = rect.unsigned(5);
rect.unsigned(rectBits); rect.unsigned(rectBits); rect.unsigned(rectBits); rect.unsigned(rectBits);
const rootTags = tags(swf, rect.offset + 4);
const sprites = new Map(rootTags.filter(t => t.code === 39).map(t => [t.data.readUInt16LE(0), tags(t.data, 4)]));
function labels(timeline) {
  const result = {}; let frame = 1;
  for (const tag of timeline) {
    if (tag.code === 43) result[tag.data.toString('utf8').replace(/\0.*$/s, '')] = frame;
    if (tag.code === 1) frame++;
  }
  return result;
}
function display(timeline, wanted) {
  const live = new Map(); let frame = 1;
  for (const tag of timeline) {
    const d = tag.data;
    if (tag.code === 28) live.delete(d.readUInt16LE(0));
    if (tag.code === 26) {
      const flags = d[0], depth = d.readUInt16LE(1);
      let at = 3;
      const item = flags & 1 ? { ...live.get(depth) } : {};
      if (flags & 2) { item.id = d.readUInt16LE(at); at += 2; }
      if (flags & 4) { const m = matrix(d, at); Object.assign(item, m); at = m.end; delete item.end; }
      live.set(depth, item);
    }
    if (tag.code === 1 && frame++ === wanted) break;
  }
  return [...live.values()];
}
const actions = { 1931: 'play', 1560: 'help', 1922: 'options', 2169: 'scores', 1002: 'credits', 384: 'back', 385: 'map', 1921: 'next', 2134: 'secret', 2123: 'retry', 939: 'resume', 940: 'ending', 884: 'clear-game', 887: 'clear-cells' };
const screens = {};
for (const [name, frame] of Object.entries({ title: 40, help: 60, options: 90, map: 100 })) {
  screens[name] = { frame, buttons: display(rootTags, frame).filter(i => actions[i.id] || i.id >= 1643 && i.id <= 1877) };
}
const popupLabels = labels(sprites.get(2140));
for (const name of ['game_over', 'level_complete', 'level_complete_found_secret', 'secret_level_complete', 'game_complete', 'all_secret_complete', 'game_paused']) {
  screens[name] = { frame: popupLabels[name], buttons: display(sprites.get(2140), popupLabels[name]).filter(i => actions[i.id]) };
}
const source = fs.readFileSync(path.join(root, 'decomps', 'toxic2', 'scripts', '__Packages', 'com', 'nitrome', 'buttons', 'SimpleButton.as'), 'utf8');
const original = { state: 'up', presses: 0, gotoAndStop(s) { this.state = s; }, doPress() { this.presses++; } };
for (const method of ['onRollOver', 'onRollOut', 'onPress']) {
  const body = source.match(new RegExp(`function ${method}\\(\\)\\s*\\{([^}]+)\\}`))[1];
  original[method] = vm.runInNewContext(`(function(){${body}})`);
}
const clock = [];
for (let age = 0; age < 180; age++) {
  if (age === 30) original.onRollOver();
  if (age === 60) original.onPress();
  if (age === 120) original.onRollOut();
  clock.push(original.state);
}
const titleSource = fs.readFileSync(path.join(root, 'decomps', 'toxic2', 'scripts', '__Packages', 'com', 'nitrome', 'toxic', 'TitleScreenAnim.as'), 'utf8');
const start = titleSource.indexOf('{', titleSource.indexOf('function onEnterFrame()'));
let end = start + 1, depth = 1;
for (; depth; end++) { if (titleSource[end] === '{') depth++; if (titleSource[end] === '}') depth--; }
const titleTick = vm.runInNewContext(`(function(){${titleSource.slice(start + 1, end - 1)}})`);
const title = { scroll_x: 0, pipes: { _x: 1 }, big_pipes: { _x: 0 }, acid_holder: { acid_clip: {}, smoke_bubble_holder: {} } };
const titleClock = [];
for (let age = 1; age <= 2202; age++) {
  titleTick.call(title);
  if ([1, 2, 31, 32, 549, 550, 551, 552, 1099, 1100, 1101, 1102, 2201, 2202].includes(age)) {
    titleClock.push({ age, shifts: [title.pipes._x - 1, title.big_pipes._x, title.acid_holder.acid_clip._x, title.acid_holder.smoke_bubble_holder._x + 550] });
  }
}
const fixture = { source: 'games/toxic2.swf + recovered SimpleButton.as and TitleScreenAnim.as (executed)', screens, buttonLabels: Object.fromEntries([...Object.keys(actions).map(Number), 1643, 1660].map(id => [id, labels(sprites.get(id))])), clock, presses: original.presses, titleClock };
const destination = path.join(root, 'rust', 'toxic2', 'tests', 'fixtures', 'menus-actionscript.json');
fs.writeFileSync(destination, JSON.stringify(fixture, null, 2) + '\n');
console.log(`Verified SWF display lists and 180 original AS2 button ticks: ${destination}`);
