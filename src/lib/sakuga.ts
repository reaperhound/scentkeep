/** Sakuga's effects, mapped to each native control without replacing its behavior. */
type Options = Record<string, number | string>;
type SakugaFX = {
  clear: () => void;
  P: { fill: string; shade: string; line: string; accent: string; ink: string; sfx: string[] };
  puff: (x: number, y: number, options?: Options) => void;
  ticks: (x: number, y: number, options?: Options) => void;
  lines: (x: number, y: number, options?: Options) => void;
  shards: (x: number, y: number, options?: Options) => void;
  slash: (x: number, y: number, options?: Options) => void;
  splash: (x: number, y: number, options?: Options) => void;
  kira: (x: number, y: number, options?: Options) => void;
  sfx: (name: string, x: number, y: number, options?: Options) => void;
};
declare global { interface Window { SakugaFX?: SakugaFX } }

type Kind = 'primary' | 'secondary' | 'radio' | 'switch' | 'checkbox' | 'tabs' | 'slider' | 'quiet';
export function mountSakuga(root: Document) {
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
  const animations = new Map<HTMLElement, Animation>();
  const pending = new Set<number>();
  type SliderPoint = { x: number; y: number; fraction: number };
  const sliders = new WeakMap<HTMLInputElement, { value: number; time: number; speed: number; emitted: number; point?: SliderPoint }>();
  const sliderQueue = new Set<HTMLInputElement>();
  let sliderFrame = 0;
  let disposed = false;
  let fx: SakugaFX | undefined;

  function palette() {
    if (!fx) return;
    const css = getComputedStyle(root.documentElement);
    const color = (name: string) => css.getPropertyValue(name).trim();
    Object.assign(fx.P, {
      fill: color('--color-card'), shade: color('--color-control-shadow'), line: color('--color-accent'),
      accent: color('--color-action'), ink: color('--color-ink'),
      sfx: [color('--color-ink'), color('--color-card')]
    });
  }
  // Local, MIT-licensed engine. No network request or external script at runtime.
  void import('./vendor/sakuga/core.js').then(() => {
    if (!disposed) { fx = window.SakugaFX; palette(); }
  });
  const theme = new MutationObserver(palette);
  theme.observe(root.documentElement, { attributes: true, attributeFilter: ['data-palette', 'data-mode'] });
  const systemTheme = window.matchMedia('(prefers-color-scheme: dark)');
  systemTheme.addEventListener('change', palette);

  function control(event: Event) {
    if (!(event.target instanceof Element)) return null;
    const element = event.target.closest<HTMLElement>('button, input[type="checkbox"], input[type="radio"], input[type="range"]');
    return element && !element.matches(':disabled, [aria-disabled="true"]') ? element : null;
  }
  function kind(element: HTMLElement): Kind {
    if (element.matches('[role="switch"], .theme-toggle')) return 'switch';
    if (element.matches('input[type="checkbox"]')) return 'checkbox';
    if (element.matches('input[type="range"]')) return 'slider';
    if (element.matches('input[type="radio"], .choice-grid button, .palette-button')) return 'radio';
    if (element.matches('.shelf-filters button, .layout-switch button, .progress button')) return 'tabs';
    if (element.matches('.primary-button')) return 'primary';
    if (element.matches('.back-button, .filter-button, .detail-edit, .parfumo-save-button, .parfumo-disconnect-button, .update-check, .pagination button, .note-entry > button, .new-note-form > button')) return 'secondary';
    return 'quiet';
  }
  function animate(element: HTMLElement, frames: Keyframe[], duration: number) {
    if (disposed || reduced.matches || root.hidden) return;
    animations.get(element)?.cancel();
    const animation = element.animate(frames, { duration, easing: 'ease-out' });
    animations.set(element, animation);
    void animation.finished.catch(() => {}).then(() => {
      if (animations.get(element) === animation) animations.delete(element);
    });
  }
  function later(callback: () => void, ms: number) {
    const id = window.setTimeout(() => {
      pending.delete(id);
      if (!disposed && !reduced.matches && !root.hidden) callback();
    }, ms);
    pending.add(id);
  }
  function at(element: HTMLElement, fraction = .5) {
    const b = element.getBoundingClientRect();
    return { x: b.left + scrollX + b.width * fraction, y: b.top + scrollY + b.height / 2, w: b.width, h: b.height };
  }
  function press(event: PointerEvent) {
    if (event.button !== 0 || reduced.matches) return;
    const element = control(event);
    if (!element) return;
    const type = kind(element);
    if (type !== 'primary' && type !== 'secondary') return;
    animate(element, [{ transform: 'scale(1)' }, { transform: type === 'primary' ? 'scale(1.08, .72)' : 'scale(1.03, .9)' }], 100);
  }
  function radioPop(element: HTMLElement) {
    const candidate = element.querySelector<HTMLElement>('.radio-dot, .palette-swatch');
    const dot = candidate?.getBoundingClientRect().width ? candidate : element.querySelector<HTMLElement>('.choice-icon') ?? element;
    const p = at(dot);
    // Radio: spring the picked dot, four wedges, drifting puffs and ポン.
    animate(dot, [{ transform: 'scale(.2)' }, { transform: 'scale(1.35)', offset: .42 }, { transform: 'scale(.94)', offset: .72 }, { transform: 'scale(1)' }], 360);
    fx?.ticks(p.x, p.y, { dir: -2.3, n: 4, r: 15, len: 12, fan: .36, life: .45 });
    fx?.puff(p.x + 18, p.y - 16, { size: 7, n: 3, vx: 16, vy: -14, life: .6 });
    fx?.sfx('pon', p.x + 25, Math.max(scrollY + 26, p.y - 35), { size: 49, life: .6 });
  }
  function activate(event: Event) {
    const element = control(event);
    if (!element || reduced.matches) return;
    const type = kind(element);
    if (type === 'quiet' || type === 'slider' || type === 'checkbox' || root.hidden) return;
    if (type === 'radio') {
      if (!element.matches('.selected, .active') && !(element instanceof HTMLInputElement)) radioPop(element);
      return;
    }
    const c = at(element);
    if (type === 'primary') {
      // Button: squash, tilted impact, tall overshoot, smoke rings and ドン lettering.
      animate(element, [
        { transform: 'scale(1.08, .72)' },
        { transform: 'rotate(-3deg) scale(.94, 1.17)', offset: .32 },
        { transform: 'rotate(1deg) scale(1.025, .97)', offset: .7 },
        { transform: 'scale(1)' }
      ], 420);
      fx?.shards(c.x, c.y, { n: 7, speed: 130, size: 5, arc: 6.28, life: .55 });
      for (const direction of [-1, 1]) fx?.puff(c.x + direction * c.w / 2, c.y, { size: 9, n: 4, vx: direction * 28, vy: -18, life: .65 });
      fx?.sfx('don', c.x, Math.max(scrollY + 35, c.y - c.h / 2 - 25), { size: 76, life: .65 });
    } else if (type === 'secondary') {
      // Secondary: a restrained corner fan, without the primary's smoke and lettering.
      animate(element, [{ transform: 'scale(1.03, .9)' }, { transform: 'scale(.985, 1.045)', offset: .4 }, { transform: 'scale(1)' }], 240);
      fx?.ticks(c.x + c.w / 2 - 4, c.y - c.h / 2, { dir: -1.05, n: 3, r: 5, len: 14, fan: .36, life: .35 });

    } else if (type === 'switch') {
      // Switch: the knob dashes in its new direction and lands in a splash crown.
      const thumb = element.querySelector<HTMLElement>('.theme-toggle-thumb');
      const track = element.querySelector<HTMLElement>('.theme-toggle-track');
      if (!thumb || !track) return;
      const on = element.getAttribute('aria-checked') !== 'true';
      const from = on ? 0 : 26, to = on ? 26 : 0, direction = on ? 1 : -1;
      animate(thumb, [
        { transform: `translateX(${from}px) scale(1)` },
        { transform: `translateX(${(from + to) / 2}px) scale(1.65, .65)`, offset: .32 },
        { transform: `translateX(${to + direction * 4}px) scale(.75, 1.22)`, offset: .64 },
        { transform: `translateX(${to}px) scale(1)` }
      ], 400);
      const p = at(track, on ? .82 : .18);
      fx?.lines(p.x - direction * 16, p.y, { n: 3, dir: on ? Math.PI : 0, len: 24, spread: 8, life: .25 });
      later(() => { fx?.splash(p.x, p.y - 5, { w: 19, h: 22, life: .45 }); fx?.kira(p.x, p.y - 12, { r: 7, life: .45 }); }, 180);
    } else if (type === 'tabs') {
      if (element.matches('.active, .current')) return;
      const previous = element.parentElement?.querySelector<HTMLElement>('.active, .current');
      const delta = previous ? at(previous).x - c.x : -12;
      later(() => {
        if (!element.isConnected || !element.matches('.active, .current')) return;
        animate(element, [
          { transform: `translateX(${delta}px) scaleX(1.12)` },
          { transform: 'translateX(0) translateY(-4px) scaleX(.97)', offset: .7 },
          { transform: 'translateX(0) translateY(0) scaleX(1)' }
        ], 320);
        fx?.lines(c.x - Math.sign(-delta) * c.w / 2, c.y, { n: 3, dir: delta < 0 ? Math.PI : 0, len: 22, spread: 7, life: .25 });
        later(() => { if (element.isConnected) fx?.puff(c.x + Math.sign(delta) * c.w / 2, c.y, { size: 6, n: 3, vx: Math.sign(delta) * 14, life: .45 }); }, 180);
      }, 0);
    }
    // Navigation, menu rows and icon buttons keep quiet native press feedback.
  }
  function checkbox(event: Event) {
    const element = control(event);
    if (!(element instanceof HTMLInputElement) || reduced.matches) return;
    if (element.type === 'range') { releaseSlider(element); return; }
    if (element.type === 'radio') { radioPop(element); return; }
    if (element.type !== 'checkbox') return;
    const c = at(element);
    animate(element, [{ transform: 'scale(.68) rotate(10deg)' }, { transform: 'scale(1.15) rotate(-3deg)', offset: .45 }, { transform: 'scale(1) rotate(0)' }], 320);
    if (!element.checked) { fx?.puff(c.x, c.y, { size: 7, n: 3, life: .4 }); return; }
    // Checkbox: crossed crescent slashes, flying crystals, then a glint.
    fx?.slash(c.x + 4, c.y, { len: 70, ang: -.42, thick: 6, life: .4 });
    fx?.slash(c.x - 3, c.y + 6, { len: 55, ang: 2.72, thick: 4, life: .45 });
    fx?.shards(c.x, c.y, { n: 5, speed: 100, size: 4, arc: 6.28, grav: 180, life: .5 });
    later(() => fx?.kira(c.x + 18, c.y - 16, { r: 7, life: .4 }), 240);
  }
  function sliderPoint(element: HTMLInputElement) {
    const fraction = (Number(element.value) - Number(element.min || 0)) / (Number(element.max || 100) - Number(element.min || 0));
    const b = element.getBoundingClientRect();
    return { x: b.left + scrollX + 13 + Math.max(0, Math.min(1, fraction)) * (b.width - 26), y: b.top + scrollY + b.height / 2, fraction };
  }
  function paintSlider(element: HTMLInputElement) {
    if (!sliderQueue.delete(element) || !element.isConnected) return;
    const last = sliders.get(element)!;
    const c = last.point = sliderPoint(element), direction = Math.sign(last.speed);
    last.emitted = performance.now();
    fx?.puff(c.x - direction * 13, c.y - 5, { size: Math.min(11, 5 + Math.abs(last.speed)), n: 3, vx: -direction * 24, vy: -15, life: .5 });
    fx?.lines(c.x - direction * 14, c.y, { n: 2, dir: direction > 0 ? Math.PI : 0, len: 24, spread: 5, life: .2 });
  }
  function flushSliders() {
    sliderFrame = 0;
    for (const element of sliderQueue) paintSlider(element);
  }
  function sliderInput(event: Event) {
    const element = event.target;
    if (!(element instanceof HTMLInputElement) || element.type !== 'range' || element.disabled || reduced.matches || root.hidden) return;
    const time = performance.now();
    const value = (Number(element.value) - Number(element.min || 0)) / (Number(element.max || 100) - Number(element.min || 0));
    let last = sliders.get(element);
    if (!last) { sliders.set(element, { value, time, speed: 0, emitted: 0 }); return; }
    last.speed = (value - last.value) / Math.max(.016, (time - last.time) / 1000);
    last.value = value; last.time = time; last.point = undefined;
    if (Math.abs(last.speed) < .35 || time - last.emitted < 75) return;
    // Read layout and emit smoke at most once per display frame, after input has settled.
    sliderQueue.add(element);
    if (!sliderFrame) sliderFrame = requestAnimationFrame(flushSliders);
  }
  function releaseSlider(element: HTMLInputElement) {
    const last = sliders.get(element);
    if (!last || Math.abs(last.speed) < .35 || performance.now() - last.time > 150) return;
    paintSlider(element);
    const c = last.point ?? sliderPoint(element), direction = Math.sign(last.speed);
    fx?.slash(c.x + direction * 12, c.y, { len: 65, ang: direction > 0 ? 0 : Math.PI, thick: 6, life: .35 });
    fx?.puff(c.x - direction * 15, c.y - 8, { size: 7, n: 3, life: .5 });
    last.speed = 0;
  }
  function stopMotion() {
    cancelAnimationFrame(sliderFrame); sliderFrame = 0; sliderQueue.clear();
    fx?.clear();
    for (const animation of animations.values()) animation.cancel();
    animations.clear();
    for (const id of pending) clearTimeout(id);
    pending.clear();
  }
  function motionChange() { if (reduced.matches) stopMotion(); }
  function visibilityChange() { if (root.hidden) stopMotion(); }
  root.addEventListener('pointerdown', press, true);
  root.addEventListener('click', activate, true);
  root.addEventListener('change', checkbox, true);
  root.addEventListener('input', sliderInput, true);
  reduced.addEventListener('change', motionChange);
  root.addEventListener('visibilitychange', visibilityChange);
  return () => {
    disposed = true; stopMotion(); theme.disconnect();
    systemTheme.removeEventListener('change', palette);
    root.removeEventListener('pointerdown', press, true);
    root.removeEventListener('click', activate, true);
    root.removeEventListener('change', checkbox, true);
    root.removeEventListener('input', sliderInput, true);
    reduced.removeEventListener('change', motionChange);
    root.removeEventListener('visibilitychange', visibilityChange);
  };
}
