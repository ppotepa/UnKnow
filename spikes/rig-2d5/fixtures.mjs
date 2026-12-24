// node fixtures.mjs OUT_DIR [people] [first]: writes figures as this mock-up builds them, for the example `parity` of the library
// vendor/procedural-characters-frontend, which builds the same ones and says what differs. OUT_DIR belongs on a build drive.
//   cases.txt          the name of each case, a line each
//   NAME.json          who it is and the style, as the library reads them (figure::Settings::read)
//   NAME.txt           key=value lines: the moment, what is seen, the counts, and a line for each material and each part
//   NAME.vertices.f32  8 numbers a corner: place, slope, place on the sheet      NAME.triangles.u32  3 corners each
//   NAME.material.u16, NAME.part.u16   one a triangle
//   NAME.rgba          for a picture, in place of the mesh: 4 bytes a point
// All numbers are little endian. The list is always the same: each person with every action at 3 moments, then 48 pictures.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

const [, , out, people = '24', first = '1'] = process.argv;
if (!out) {
  console.error('node fixtures.mjs OUT_DIR [people] [first]');
  process.exit(2);
}
const here = fileURLToPath(new URL('.', import.meta.url));
const from = path.resolve(here, '../..');
if (!path.relative(from, path.resolve(out)).startsWith('..') && !path.isAbsolute(path.relative(from, path.resolve(out)))) {
  console.error('OUT_DIR must lie outside the repository');
  process.exit(2);
}
fs.mkdirSync(out, {recursive: true});
const style = JSON.parse(fs.readFileSync(path.join(from, 'crates/faces/src/figure-style.json'), 'utf8')).figure;

// a picture is made in the browser's own type
globalThis.ImageData = class {
  constructor(width, height) {
    Object.assign(this, {width, height, data: new Uint8ClampedArray(width * height * 4)});
  }
};
// All files of the page, in its order, as one function: that is fast, and nothing of them is changed.
const page = fs.readFileSync(here + 'index.html', 'utf8');
const source = [...page.matchAll(/<script src="(\w+)\.js"/g)]
  .map(([, name]) => name)
  .filter(name => name !== 'page')
  .map(name => fs.readFileSync(here + name + '.js', 'utf8').replace("'use strict';", ''))
  .join('\n');

const make = `
Object.assign(TUNE, DEFAULTS, lookOf(style.profile, style.much), shapeOf(style.shape, style.shapeMuch), style.own);
const actions = Object.keys(ACTIONS);
// Feelings and wounds follow from the number, as in check.mjs.
const feelsOf = n => {
  const f = {...CALM, wounds: []}, k = Object.keys(FEEL);
  if (n % 4) {
    f[k[n % 8]] = Math.round(40 + 60 * hash(n * 3.3));
    if (n % 3 === 0) f[k[(n * 5 + 3) % 8]] = 75;
  }
  if (n % 3 === 1) f.wounds = [{part: WOUND_PARTS[n % 5], right: n % 2 === 0, depth: 1 + n % 3}];
  if (n % 7 === 2) f.wounds = [...f.wounds, {part: 'leg', right: n % 2 === 1, depth: 3}];
  return f;
};
// Some in a cloak, a few children, some with a bandage; the rest as they come.
const personOf = n => {
  const p = someone(n);
  if (n % 3 === 1) p.over = 'cloak';
  if (n % 7 === 5) p.age = 3 + n % 12;
  if (n % 5 === 3) p.bandage = true;
  return p;
};
const caseOf = (n, action, moment, seen) => {
  const person = personOf(n), feel = feelsOf(n), a = actions.indexOf(action);
  const phase = (moment + hash(n * 5 + a)) / 3, cycle = (n * 7 + moment * 3) % 11;
  const o = {...PLAIN, ...person, ...TUNE, feel, action, talk: n % 5 === 0, cycle, phase, cam: 0, ...seen};
  return {o, person, feel, clock: (cycle + phase) * ACTIONS[action].time / tempoOf(o)};
};
const describe = (name, {o, person, feel, clock}, more) => {
  // the library draws a sword only for one who has one; here a blow with it brings it along
  const held = ACTIONS[o.action].tool === 'sword' ? 'sword' : 'none';
  put(name + '.json', JSON.stringify({figure: style, person: {...person, held}, feel}, null, 1));
  const lines = {action: o.action, cycle: o.cycle, phase: o.phase, clock, talk: o.talk, yaw: o.yaw, pitch: o.pitch, ...more.one};
  put(name + '.txt', [...Object.entries(lines), ...(more.many || [])].map(([k, v]) => k + '=' + v).join('\\n') + '\\n');
};
const names = [];
for (let n = first; n < first + people; n++) for (const action of actions) for (let moment = 0; moment < 3; moment++) {
  const name = [n, action, moment].join('-'), it = caseOf(n, action, moment, {yaw: 0, pitch: 0}), sc = new Scene(.8);
  figureAt(sc, it.o, poseOf(it.o, it.clock), it.clock);
  describe(name, it, {
    one: {fine: sc.fine, vertices: sc.nv, triangles: sc.nt},
    many: [...sc.mats.map(m => ['material', [...m.c, m.kind, m.weight].join(' ')]), ...sc.parts.map(p => ['part', p])]});
  put(name + '.vertices.f32', V.subarray(0, sc.nv * 8));
  put(name + '.triangles.u32', Uint32Array.from(I3.subarray(0, sc.nt * 3)));
  put(name + '.material.u16', Uint16Array.from(TM.subarray(0, sc.nt)));
  put(name + '.part.u16', Uint16Array.from(TP.subarray(0, sc.nt)));
  names.push(name);
}
// Pictures as the game asks for them: every action, all eight directions, from the camera of the street.
const [W, H] = [240, 300];
for (let i = 0; i < 48; i++) {
  const n = first + i % people, action = actions[i % actions.length], turn = (i + (i >> 3)) % 8;
  const name = ['picture', n, action, turn].join('-'), it = caseOf(n, action, i % 3, {yaw: turn * 45, pitch: TUNE.pitch});
  const picture = render(it.o, poseOf(it.o, it.clock), it.clock, W, H, TUNE.size, 0, TUNE.draw === 'smooth');
  describe(name, it, {one: {width: W, height: H, under: Math.round(H * .1), tall: TUNE.size}});
  put(name + '.rgba', picture.data);
  names.push(name);
}
put('cases.txt', names.join('\\n') + '\\n');
return names.length;`;

const put = (name, what) =>
  fs.writeFileSync(path.join(out, name), typeof what === 'string' ? what : Buffer.from(what.buffer, what.byteOffset, what.byteLength));
const count = new Function('style', 'people', 'first', 'put', `'use strict';${source}\n${make}`)(style, +people, +first, put);
console.log(`${count} cases in ${out}`);
