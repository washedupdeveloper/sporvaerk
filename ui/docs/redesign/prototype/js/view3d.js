// A small software 3D view (orthographic, painter's order) so the prototype needs no library.
// The real app renders the server's STL; this draws the same numbers.

const CAMERAS = { Home: [-35, 50], Top: [0, 90], Front: [0, 8], Right: [-90, 8] };
const cam = { yaw: -35, pitch: 50, zoom: 1, dx: 0, dy: 0, edges: false };

function view3d(layout, p) {
  const cv = el('canvas', { 'aria-label': '3D preview', 'data-k': 'view3d', tabindex: '0', 'data-w': 'W105' });
  const o = layout.opts, H = p.height, lip = layout.type === 'tray' || o.lip ? 4.4 : 0;
  const chamfer = o.chamfer ?? 0;
  function draw() {
    const w = cv.clientWidth, h = cv.clientHeight;
    if (!w || !h) return;
    const ratio = window.devicePixelRatio || 1;
    cv.width = w * ratio; cv.height = h * ratio;
    const g = cv.getContext('2d');
    g.scale(ratio, ratio);
    const style = getComputedStyle(cv), color = (name) => style.getPropertyValue(name).trim();
    const cy = Math.cos(rad(cam.yaw)), sy = Math.sin(rad(cam.yaw)), cp = Math.cos(rad(cam.pitch)), sp = Math.sin(rad(cam.pitch));
    const scale = (Math.min(w, h) / (Math.hypot(p.W, p.H) + H)) * 1.05 * cam.zoom;
    const project = ([x, y], z) => {
      const rx = (x - p.W / 2) * cy - (y - p.H / 2) * sy, ry = (x - p.W / 2) * sy + (y - p.H / 2) * cy;
      return [w / 2 + cam.dx + rx * scale, h / 2 + cam.dy + (ry * sp - (z - H / 2) * cp) * scale, ry * cp + z * sp];
    };
    const path = (rings) => {
      g.beginPath();
      rings.forEach(([ring, z]) => { ring.forEach((pt, i) => g[i ? 'lineTo' : 'moveTo'](...project(pt, z))); g.closePath(); });
    };
    const paint = (rings, fill, rule) => {
      path(rings);
      g.fillStyle = cam.edges ? color('--edge-fill') : fill;
      g.fill(rule);
      if (cam.edges) { g.strokeStyle = color('--accent'); g.lineWidth = 1; g.stroke(); }
    };
    /** Vertical walls of a ring between two heights, far faces first. */
    const walls = (ring, z0, z1, fill, outward) => {
      const s = area(ring) >= 0 ? 1 : -1;
      ring.map((a, i) => [a, ring[(i + 1) % ring.length]])
        .map(([a, b]) => {
          const n = [s * (b[1] - a[1]) * outward, -s * (b[0] - a[0]) * outward], l = Math.hypot(...n) || 1;
          const facing = (n[0] * sy + n[1] * cy) / l, side = (n[0] * cy - n[1] * sy) / l;
          return { a, b, facing, side, depth: project(a, z0)[2] + project(b, z0)[2] };
        })
        .filter((f) => f.facing * cp > 0.001)
        .sort((m, n) => m.depth - n.depth)
        .forEach((f) => {
          g.beginPath();
          [[f.a, z0], [f.b, z0], [f.b, z1], [f.a, z1]].forEach(([pt, z], i) => g[i ? 'lineTo' : 'moveTo'](...project(pt, z)));
          g.closePath();
          g.fillStyle = cam.edges ? color('--edge-fill') : fill;
          g.fill();
          g.strokeStyle = cam.edges ? color('--accent') : fill;
          g.lineWidth = 0.7;
          g.stroke();
          if (!cam.edges) { g.fillStyle = `rgba(0,0,0,${(f.side + 1) * 0.11})`; g.fill(); }
        });
    };
    const rrect = (inset) => cutRing({ shape: 'rounded_square', x: p.W / 2, y: p.H / 2, w: p.W - 0.5 - 2 * inset, h: p.H - 0.5 - 2 * inset, corner: Math.max(3.75 - inset, 1), rot: 0, r: 0 });
    const outer = rrect(0);
    walls(outer, 0, H, color('--solid-side'), 1);
    paint([[outer, H]], color('--solid-top'));
    const cuts = p.pockets.flatMap((pk) => [{ ring: pk.ring, depth: pk.depth }, ...pk.holes.map((c) => ({ ring: cutRing(c), depth: c.depth ?? pk.depth }))])
      .concat((layout.channels || []).map((c) => ({ ring: cutRing(c), depth: c.depth ?? o.depth })));
    cuts.sort((a, b) => project(a.ring[0], H)[2] - project(b.ring[0], H)[2]).forEach((cut) => {
      const floor = H - clamp(cut.depth, 0, H - 1), bevel = Math.min(chamfer, Math.max(cut.depth - 1, 0));
      const mouth = bevel ? offset(cut.ring, bevel) : cut.ring;
      g.save();
      path([[mouth, H]]);
      g.clip();
      paint([[mouth, H]], bevel ? color('--solid-bevel') : color('--solid-wall'));
      walls(cut.ring, floor, H - bevel, color('--solid-wall'), -1);
      paint([[cut.ring, floor]], color('--solid-floor'));
      g.restore();
      path([[mouth, H]]);
      g.strokeStyle = color(cam.edges ? '--accent' : '--solid-edge');
      g.lineWidth = 1;
      g.stroke();
    });
    if (lip) {
      walls(outer, H, H + lip, color('--solid-side'), 1);
      paint([[outer, H + lip], [rrect(2.6), H + lip]], color('--solid-lip'), 'evenodd');
    }
  }
  let last = null;
  cv.onpointerdown = (e) => { last = [e.clientX, e.clientY]; try { cv.setPointerCapture(e.pointerId); } catch { /* gone */ } };
  cv.onpointermove = (e) => {
    if (!last) return;
    const dx = e.clientX - last[0], dy = e.clientY - last[1];
    last = [e.clientX, e.clientY];
    if (e.shiftKey || e.buttons === 4 || e.buttons === 2) { cam.dx += dx; cam.dy += dy; }
    else { cam.yaw += dx * 0.5; cam.pitch = clamp(cam.pitch + dy * 0.4, 8, 90); }
    draw();
  };
  cv.onpointerup = cv.onpointercancel = () => { last = null; };
  cv.oncontextmenu = (e) => e.preventDefault();
  cv.addEventListener('wheel', (e) => {
    e.preventDefault();
    cam.zoom = clamp(cam.zoom * Math.exp(-clamp(e.deltaY, -100, 100) * 0.0015), 0.4, 6);
    draw();
  }, { passive: false });
  new ResizeObserver(draw).observe(cv);
  const set = (change) => () => { Object.assign(cam, change); render(); };
  return el('div', { class: 'view3d' }, cv,
    el('div', { class: 'view3d-bar' },
      el('span', { class: 'segmented', 'data-w': 'W106' },
        Object.entries(CAMERAS).map(([name, [yaw, pitch]]) => button(name, set({ yaw, pitch }), { pressed: cam.yaw === yaw && cam.pitch === pitch })),
        button('Fit', set({ zoom: 1, dx: 0, dy: 0 }))),
      button(cam.edges ? 'Solid' : 'Edges', set({ edges: !cam.edges }), { w: 'W107' })),
    el('p', { class: 'hint' }, 'Drag to orbit, Shift-drag to pan, wheel to zoom.'));
}
