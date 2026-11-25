import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const source = readFileSync(new URL('../src/lib/vendor/sakuga/core.js', import.meta.url), 'utf8').replace(/export \{\};\s*$/, '');
function renderer({ width = 1920, height = 1080, ratio = 2 } = {}) {
  const callbacks = new Map(), canvases = [], draws = [];
  let nextId = 0, time = 0;
  const motion = new EventTarget(); motion.matches = false;
  const document = new EventTarget(); document.hidden = false;
  document.head = { append() {} }; document.documentElement = {};
  document.body = { append(canvas) { canvases.push(canvas); } };
  document.createElement = (tag) => {
    if (tag !== 'canvas') return {};
    const canvas = { width: 300, height: 150, style: {}, setAttribute() {} };
    const context = new Proxy({ canvas, drawImage: (...args) => draws.push(args) }, { get(target, key) { return key in target ? target[key] : () => {}; } });
    canvas.getContext = () => context;
    return canvas;
  };
  const sandbox = {
    window: {}, document, Event, Math, performance: { now: () => time },
    innerWidth: width, innerHeight: height, devicePixelRatio: ratio, scrollX: 0, scrollY: 0,
    matchMedia: () => motion,
    getComputedStyle: () => ({ getPropertyValue: () => '#67538a' }),
    requestAnimationFrame: (callback) => { callbacks.set(++nextId, callback); return nextId; },
    cancelAnimationFrame: (id) => callbacks.delete(id),
    Path2D: class { constructor() { return new Proxy({}, { get: () => () => {} }); } }
  };
  vm.runInNewContext(source, sandbox);
  return {
    fx: sandbox.window.SakugaFX, canvases, callbacks, sandbox, draws,
    step(dt = 16.667) { time += dt; const due = [...callbacks.values()]; callbacks.clear(); due.forEach((callback) => callback(time)); },
    hide() { document.hidden = true; document.dispatchEvent(new Event('visibilitychange')); },
    reduce() { motion.matches = true; motion.dispatchEvent(Object.assign(new Event('change'), { matches: true })); }
  };
}

test('small effects allocate a local canvas, even on high-DPI 4K displays', () => {
  const r = renderer({ width: 3840, height: 2160, ratio: 3 });
  r.fx.ticks(500, 400); r.step();
  assert.ok(r.fx.stats.backingPixels < 100000);
  assert.equal(r.canvases[0].hidden, false);
  assert.ok(r.canvases[0].style.transform.includes('translate('));
});
test('wide simultaneous effects obey the backing-pixel budget', () => {
  const r = renderer({ width: 3840, height: 2160, ratio: 3 });
  r.fx.puff(20, 20); r.fx.puff(3800, 2100); r.step();
  assert.ok(r.fx.stats.backingPixels <= r.fx.stats.maxPixels);
});
test('rapid repeated bursts obey the live-effect budget', () => {
  const r = renderer();
  for (let i = 0; i < 100; i++) r.fx.shards(500, 400, { n: 7 });
  assert.equal(r.fx.stats.active, r.fx.stats.maxEffects);
  assert.equal(r.callbacks.size, 1);
});
test('completed effects stop scheduling frames and release their backing store', () => {
  const r = renderer(); r.fx.puff(500, 400, { life: .1 });
  for (let i = 0; i < 10; i++) r.step();
  assert.equal(r.fx.stats.active, 0); assert.equal(r.fx.stats.running, false);
  assert.equal(r.fx.stats.backingPixels, 1); assert.equal(r.callbacks.size, 0);
});
test('hidden windows cancel live effects immediately and do not queue new ones', () => {
  const r = renderer(); r.fx.shards(500, 400); r.step(); r.hide();
  r.fx.splash(500, 400);
  assert.equal(r.fx.stats.active, 0); assert.equal(r.callbacks.size, 0);
  assert.equal(r.fx.stats.backingPixels, 1);
});
test('reduced motion cancels active effects and delayed effects', () => {
  const r = renderer(); r.fx.puff(500, 400); r.fx.later(100, () => r.fx.puff(500, 400)); r.reduce();
  for (let i = 0; i < 20; i++) r.step();
  assert.equal(r.fx.stats.active, 0); assert.equal(r.callbacks.size, 0);
  assert.equal(r.fx.stats.backingPixels, 1);
});
test('scrolling keeps the overlay aligned without resizing an unchanged backing store', () => {
  const r = renderer(); r.fx.puff(500, 400); r.step();
  const pixels = r.fx.stats.backingPixels, before = r.canvases[0].style.transform;
  r.sandbox.scrollY = 100; r.step();
  assert.notEqual(r.canvases[0].style.transform, before);
  assert.equal(r.fx.stats.backingPixels, pixels);
});
test('off-screen effects advance without painting the canvas', () => {
  const r = renderer(); r.fx.puff(500, 5000, { life: .1 }); r.step();
  assert.equal(r.canvases[0].hidden, true);
  for (let i = 0; i < 10; i++) r.step();
  assert.equal(r.fx.stats.active, 0); assert.equal(r.callbacks.size, 0);
});
test('glyphs keep their logical display size with a smaller cached bitmap', () => {
  const r = renderer(); r.fx.sfx('don', 500, 400, { size: 76 });
  for (let i = 0; i < 15; i++) r.step();
  assert.ok(r.draws[0][0].width < 200, 'cache only the resolution needed for the displayed lettering');
  const displayedWidth = r.draws.at(-1)[3];
  assert.ok(displayedWidth > 60 && displayedWidth < 120, 'lettering still renders at the requested visual scale');
});
