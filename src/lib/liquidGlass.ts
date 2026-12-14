const namespace = 'http://www.w3.org/2000/svg';
const surfaces = [
  '.sidebar', '.topbar', '.profile-dialog', '.select-options', '.card-dropdown',
  '.category-options', '.note-suggestions', '.parfumo-note-results', '.background-task',
  '.settings-card', '.empty-state', '.note-card', '.fragrance-card', '.form-card', '.glass-panel',
  '.primary-button', '.back-button', '.filter-button', '.detail-edit', '.parfumo-save-button',
  '.parfumo-disconnect-button', '.update-check', '.pagination button', '.sidebar-toggle',
  '.drawer-close', '.top-back', '.mobile-menu', '.dialog-close', '.card-menu', '.avatar',
  '.palette-button', '.choice-grid button', '.note-toolbar-actions button', '.note-entry > button',
  '.new-note-form > button', '.rename-note-form button[type="submit"]', '.glass-control',
  '.nav-link', '.shelf-filters button', '.layout-switch button',
  '.search-box', '.text-input', '.field input:not([type="checkbox"]):not([type="range"])',
  '.field textarea', '.category-trigger', '.note-entry input', '.new-note-form input',
  '.note-image-form input', '.rename-note-form input', '.profile-url-row input'
].join(',');

function makeMap(canvas: HTMLCanvasElement, context: CanvasRenderingContext2D, width: number, height: number, radius: number) {
  canvas.width = Math.min(width, 192);
  canvas.height = Math.min(height, 192);
  const pixels = context.createImageData(canvas.width, canvas.height);
  const halfWidth = width / 2;
  const halfHeight = height / 2;
  const bevel = Math.min(26, Math.max(7, radius * .9), halfHeight * .7, halfWidth * .7);

  for (let row = 0; row < canvas.height; row++) {
    const y = (row + .5) * height / canvas.height - halfHeight;
    for (let column = 0; column < canvas.width; column++) {
      const x = (column + .5) * width / canvas.width - halfWidth;
      // Signed distance to the rounded outline and the outward normal at that point.
      const dx = Math.abs(x) - halfWidth + radius;
      const dy = Math.abs(y) - halfHeight + radius;
      const corner = Math.hypot(Math.max(0, dx), Math.max(0, dy));
      const distance = Math.max(0, radius - corner - Math.min(0, Math.max(dx, dy)));
      const normalX = Math.sign(x) * (corner ? Math.max(0, dx) / corner : Number(dx > dy));
      const normalY = Math.sign(y) * (corner ? Math.max(0, dy) / corner : Number(dx <= dy));
      // Curve the image toward the center at the bevel, tapering to a flat center.
      const bend = 118 * Math.pow(Math.max(0, 1 - distance / bevel), 1.7);
      const offset = (row * canvas.width + column) * 4;
      pixels.data[offset] = 128 - normalX * bend;
      pixels.data[offset + 1] = 128 - normalY * bend;
      pixels.data[offset + 3] = 255;
    }
  }
  context.putImageData(pixels, 0, 0);
  return canvas.toDataURL();
}

export function mountLiquidGlass(definitions: SVGDefsElement) {
  // WebKit accepts SVG URLs here, but drops the whole backdrop filter when it paints them.
  const userAgent = navigator.userAgent;
  if (userAgent.includes('AppleWebKit') && !/Chrom(?:e|ium)\//.test(userAgent)) return;
  if (!CSS.supports('backdrop-filter', 'url("#glass-lens")')) return;
  const reducedTransparency = matchMedia('(prefers-reduced-transparency: reduce), (forced-colors: active)');
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const canvas = document.createElement('canvas');
  const context = canvas.getContext('2d');
  if (!context) return;

  const filters = new Map<string, { element: SVGFilterElement; count: number }>();
  const targets = new Map<HTMLElement, string>();
  let nextId = 0;
  let frame = 0;

  function release(key: string) {
    const filter = filters.get(key);
    if (filter && --filter.count === 0) {
      filter.element.remove();
      filters.delete(key);
    }
  }

  function resize(target: HTMLElement, width: number, height: number) {
    const previous = targets.get(target) ?? '';
    const style = getComputedStyle(target);
    const rounded = style.borderTopLeftRadius;
    const radius = Math.min(parseFloat(rounded) * (rounded.endsWith('%') ? width / 100 : 1), width / 2, height / 2);
    const key = width >= 4 && height >= 4 ? `${width}:${height}:${radius}` : '';
    if (key === previous) return;
    release(previous);
    targets.set(target, key);
    if (!key) {
      target.removeAttribute('data-glass-lens');
      target.style.removeProperty('--glass-lens');
      return;
    }

    let filter = filters.get(key);
    if (!filter) {
      const element = document.createElementNS(namespace, 'filter');
      element.id = `glass-lens-${++nextId}`;
      element.setAttribute('color-interpolation-filters', 'sRGB');
      const map = document.createElementNS(namespace, 'feImage');
      map.setAttribute('href', makeMap(canvas, context!, width, height, radius));
      map.setAttribute('preserveAspectRatio', 'none');
      map.setAttribute('result', 'bevel');
      // Fill the element's border box, excluding the extra filter region.
      for (const [name, value] of Object.entries({ x: '0%', y: '0%', width: '100%', height: '100%' })) {
        element.setAttribute(name, value);
      }
      const lens = document.createElementNS(namespace, 'feDisplacementMap');
      lens.setAttribute('in', 'SourceGraphic');
      lens.setAttribute('in2', 'bevel');
      lens.setAttribute('scale', '54');
      lens.setAttribute('xChannelSelector', 'R');
      lens.setAttribute('yChannelSelector', 'G');
      element.append(map, lens);
      definitions.append(element);
      filter = { element, count: 0 };
      filters.set(key, filter);
    }
    filter.count++;
    target.style.setProperty('--glass-lens', `url("#${filter.element.id}")`);
    target.setAttribute('data-glass-lens', '');
  }

  const sizes = new ResizeObserver(entries => {
    for (const { target } of entries) {
      if (target instanceof HTMLElement && targets.has(target)) resize(target, target.offsetWidth, target.offsetHeight);
    }
  });

  function sync() {
    frame = 0;
    for (const [target, key] of targets) {
      if (target.isConnected && !reducedTransparency.matches) continue;
      sizes.unobserve(target);
      target.removeAttribute('data-glass-lens');
      target.style.removeProperty('--glass-lens');
      release(key);
      targets.delete(target);
    }
    if (reducedTransparency.matches) return;
    for (const target of document.querySelectorAll<HTMLElement>(surfaces)) {
      if (targets.has(target)) continue;
      targets.set(target, '');
      sizes.observe(target, { box: 'border-box' });
    }
  }

  const tree = new MutationObserver(records => {
    if (frame || !records.some(({ target, addedNodes, removedNodes }) =>
      !definitions.contains(target) && [...addedNodes, ...removedNodes].some(node => node instanceof Element)
    )) return;
    frame = requestAnimationFrame(sync);
  });
  function reflectPointer(event: PointerEvent) {
    if (event.pointerType !== 'mouse' || reducedMotion.matches || !(event.target instanceof Element)) return;
    const button = event.target.closest<HTMLElement>('button[data-glass-lens]');
    const card = event.target.closest<HTMLElement>('.fragrance-card[data-glass-lens]');
    for (const surface of [button, card]) {
      if (!surface) continue;
      const rect = surface.getBoundingClientRect();
      surface.style.setProperty('--glass-light-x', `${event.clientX - rect.left}px`);
      surface.style.setProperty('--glass-light-y', `${event.clientY - rect.top}px`);
    }
  }
  tree.observe(document.body, { childList: true, subtree: true });
  document.addEventListener('pointermove', reflectPointer, { passive: true });
  reducedTransparency.addEventListener('change', sync);
  sync();
  return () => {
    cancelAnimationFrame(frame);
    tree.disconnect();
    sizes.disconnect();
    document.removeEventListener('pointermove', reflectPointer);
    reducedTransparency.removeEventListener('change', sync);
    for (const target of targets.keys()) {
      target.removeAttribute('data-glass-lens');
      target.style.removeProperty('--glass-lens');
    }
    definitions.replaceChildren();
  };
}
