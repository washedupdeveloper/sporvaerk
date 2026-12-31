// The one 2D canvas behind every screen: the wheel or a pinch zooms about the pointer, a drag on
// empty space pans one-to-one, Fit returns. Elements with data-hit="kind:index" can be dragged.

const views = {};
const d = (ring) => `M${ring.map(([x, y]) => `${x.toFixed(2)} ${y.toFixed(2)}`).join('L')}Z`;

/**
 * o.key        remembers zoom and pan per screen
 * o.bounds()   the world box [x, y, w, h] that "Fit" shows
 * o.draw(px)   SVG markup; px = millimetres per screen pixel, for constant-size handles
 * o.down(hit, point, event) -> { move(point, event), up() } to drag something. Without `move`
 *              the view pans, and `up` still runs on release.
 */
function canvas(o) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('tabindex', '0');
  svg.setAttribute('role', 'application');
  svg.setAttribute('aria-label', o.label);
  svg.dataset.k = o.key;
  const zoomLabel = el('span', { class: 'zoom-label' });
  const view = (views[o.key] ??= { zoom: 1, dx: 0, dy: 0 });
  const size = () => ({ w: svg.clientWidth || 600, h: svg.clientHeight || 400 });
  function box() {
    const [x, y, w, h] = o.bounds(), s = size();
    const scale = Math.min(s.w / w, s.h / h) * view.zoom;
    const vw = s.w / scale, vh = s.h / scale;
    return { x: x + w / 2 + view.dx - vw / 2, y: y + h / 2 + view.dy - vh / 2, w: vw, h: vh, px: 1 / scale };
  }
  function draw() {
    const b = box();
    svg.setAttribute('viewBox', `${b.x} ${b.y} ${b.w} ${b.h}`);
    svg.innerHTML = o.draw(b.px);
    zoomLabel.textContent = `${Math.round(view.zoom * 100)}%`;
  }
  const world = (e) => {
    const r = svg.getBoundingClientRect(), b = box();
    return [b.x + (e.clientX - r.left) * b.px, b.y + (e.clientY - r.top) * b.px];
  };
  /** Zoom about a screen point, keeping the world point under it still. */
  function zoomAt(factor, e) {
    const r = svg.getBoundingClientRect();
    const at = e ?? { clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 };
    const before = world(at);
    view.zoom = clamp(view.zoom * factor, 0.5, 20);
    const after = world(at);
    view.dx += before[0] - after[0];
    view.dy += before[1] - after[1];
    draw();
  }
  const fit = () => { Object.assign(view, { zoom: 1, dx: 0, dy: 0 }); draw(); };

  svg.addEventListener('wheel', (e) => {
    e.preventDefault();
    const delta = clamp(e.deltaY * (e.deltaMode ? 30 : 1), -100, 100);
    zoomAt(Math.exp(-delta * (e.ctrlKey ? 0.008 : 0.0015)), e);
  }, { passive: false });

  const pointers = new Map();
  let drag = null;
  svg.addEventListener('pointerdown', (e) => {
    if (e.button > 1) return;
    e.preventDefault();
    svg.focus({ preventScroll: true });
    try { svg.setPointerCapture(e.pointerId); } catch { /* the pointer is already gone */ }
    pointers.set(e.pointerId, [e.clientX, e.clientY]);
    if (pointers.size > 1) { drag?.up?.(); drag = null; return; }
    const hit = e.button === 0 && e.target.closest('[data-hit]')?.dataset.hit;
    drag = o.down?.(hit ? hit.split(':') : null, world(e), e) || null;
    if (drag) draw();
  });
  svg.addEventListener('pointermove', (e) => {
    const last = pointers.get(e.pointerId);
    if (!last) return;
    const others = [...pointers].filter(([id]) => id !== e.pointerId).map(([, p]) => p);
    pointers.set(e.pointerId, [e.clientX, e.clientY]);
    if (others.length) {
      // two fingers: pan by their midpoint and zoom by their spread
      const [ox, oy] = others[0];
      const was = Math.hypot(last[0] - ox, last[1] - oy), now = Math.hypot(e.clientX - ox, e.clientY - oy);
      const b = box();
      view.dx -= ((e.clientX - last[0]) / 2) * b.px;
      view.dy -= ((e.clientY - last[1]) / 2) * b.px;
      zoomAt(was ? now / was : 1, { clientX: (e.clientX + ox) / 2, clientY: (e.clientY + oy) / 2 });
    } else if (drag?.move) {
      drag.move(world(e), e);
      draw();
    } else {
      const b = box();
      view.dx -= (e.clientX - last[0]) * b.px;
      view.dy -= (e.clientY - last[1]) * b.px;
      draw();
    }
  });
  const end = (e) => {
    if (!pointers.delete(e.pointerId) || !drag) return;
    const d0 = drag;
    drag = null;
    d0.up?.();
  };
  svg.addEventListener('pointerup', end);
  svg.addEventListener('pointercancel', end);
  svg.addEventListener('keydown', (e) => o.keydown?.(e));

  const tools = el('div', { class: 'canvas-zoom', 'data-w': o.zoomW },
    button('−', () => zoomAt(1 / 1.25), { aria: 'Zoom out' }), zoomLabel, button('+', () => zoomAt(1.25), { aria: 'Zoom in' }),
    button('Fit', fit));
  const node = el('div', { class: 'canvas', 'data-w': o.w }, svg, tools);
  new ResizeObserver(draw).observe(svg);
  return { node, draw, fit };
}

/** A round handle that keeps its screen size at any zoom. */
function handle(x, y, hit, px, glyph = '', cls = '', radius = 8) {
  return `<g class="handle ${cls}" data-hit="${hit}" transform="translate(${x} ${y}) scale(${px})">
<circle r="${radius + 8}" class="reach"/><circle r="${radius}"/>${glyph && `<text y="3.5">${glyph}</text>`}</g>`;
}
