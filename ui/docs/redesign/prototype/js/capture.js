// New tool: Photo → Scale → Outline → Save. Photo detection and tracing are simulated; the
// scale maths, smoothing, symmetry and point editing are real.

const PAPERS = { a4: [210, 297, 'A4'], letter: [216, 279, 'Letter'], a3: [297, 420, 'A3'], tabloid: [279, 432, 'Tabloid'] };
let draft = null;

/** Draw a stand-in photo: a tilted A4 sheet on a bench with the flush cutters on it. */
function samplePhoto() {
  const cv = el('canvas', { width: 1200, height: 900 }), g = cv.getContext('2d');
  g.fillStyle = '#5b4a3a';
  g.fillRect(0, 0, 1200, 900);
  const poly = (pts, fill) => { g.beginPath(); pts.forEach((p, i) => g[i ? 'lineTo' : 'moveTo'](...p)); g.closePath(); g.fillStyle = fill; g.fill(); };
  poly(sampleSheet(), '#e9e8e3');
  poly(sampleShapes()[0].map((p) => turnPoint(p, 24)).map(([x, y]) => [600 + x * 3, 450 + y * 3]), '#2a2d33');
  return cv.toDataURL('image/jpeg', 0.85);
}
/** The sheet's corners in the sample photo: A4 landscape at 3 px per mm, turned 3 degrees. */
const sampleSheet = () => [[-445.5, -315], [445.5, -315], [445.5, 315], [-445.5, 315]].map((p) => turnPoint(p, -3)).map(([x, y]) => [x + 600, y + 450]);

function startCapture(photo, isSample) {
  const image = new Image();
  image.onload = () => {
    const w = image.naturalWidth, h = image.naturalHeight;
    const jitter = [[5, -4], [-6, 3], [4, 6], [-3, -5]];
    draft = {
      step: 'scale', photo, isSample, w, h, found: isSample, method: isSample ? 'paper' : 'measure', paper: 'a4',
      corners: isSample ? sampleSheet().map((p, i) => [p[0] + jitter[i][0], p[1] + jitter[i][1]])
        : [[0.12, 0.12], [0.88, 0.12], [0.88, 0.88], [0.12, 0.88]].map(([x, y]) => [x * w, y * h]),
      ref: [[w * 0.25, h / 2], [w * 0.75, h / 2]], length: null, handle: 0, mmpp: null, model: state.server.model,
      level: 0.5, symmetrize: false, mask: true, candidate: 0, edited: null, undo: [], redo: [], error: null, showPhoto: false,
      name: `tool ${state.tools.length + 1}`, notch: false, ...copy(DEFAULTS.tool), smoothed: false,
    };
    go('#/new');
    render();
  };
  image.onerror = () => toast('That photo could not be read.');
  image.src = photo;
}

/** Millimetres per photo pixel from the chosen method, or null. */
function scaleOf(dr) {
  if (dr.method === 'measure') return dr.length > 0 ? dr.length / (dist(...dr.ref) || 1) : null;
  const c = dr.corners, a = (dist(c[0], c[1]) + dist(c[3], c[2])) / 2, b = (dist(c[1], c[2]) + dist(c[0], c[3])) / 2;
  const [short, long] = PAPERS[dr.paper];
  return (long / Math.max(a, b) + short / Math.min(a, b)) / 2;
}

/** The "traced" rings in millimetres: the tool under the chosen scale, and a speck. */
function candidates() {
  const pliers = sampleShapes()[0].map((p) => turnPoint(p, 24));
  const k = draft.mmpp * 3; // the sample photo is 3 px per mm
  const shape = centred(pliers.map(([x, y]) => [x * k, y * k]));
  const upr = centred(shape.map((p) => turnPoint(p, straightenAngle(shape))));
  const speck = centred(cutRing({ shape: 'circle', x: 0, y: 0, r: 4 * k, rot: 0 }));
  return [upr, speck];
}

function derived() {
  let ring = candidates()[draft.candidate], score = null;
  if (draft.symmetrize) ({ pts: ring, score } = symmetrise(ring));
  return { ring: centred(smooth(ring, draft.level)), score };
}
const draftRing = () => draft.edited ?? derived().ring;

/** A change that redraws the traced outline drops hand edits: ask first. */
function redrawOutline(change) {
  const run = () => { change(); Object.assign(draft, { edited: null, undo: [], redo: [] }); ui.point = null; render(); };
  if (draft.edited) confirmThen('Drop your point edits?', 'This redraws the traced outline.', 'Redraw', run);
  else run();
  render();
}

function applyScale() {
  draft.mmpp = scaleOf(draft);
  if (!draft.mmpp) { draft.error = 'Type the length you measured.'; render(); return; }
  draft.error = null;
  draft.step = 'tracing';
  render();
  setTimeout(() => { if (draft?.step === 'tracing') { draft.step = 'outline'; draft.edited = null; draft.undo = []; draft.redo = []; render(); } }, 700);
}

function draftDoc(redraw) {
  let before = null;
  const move = (from, to) => { if (!draft[from].length) return; draft[to].push(draft.edited); draft.edited = draft[from].pop(); ui.point = null; render(); };
  return {
    get: draftRing,
    preview: (pts) => { before ??= { edited: draft.edited }; draft.edited = pts; redraw(); },
    save: (pts) => { draft.undo = [...draft.undo, before ? before.edited : draft.edited].slice(-50); draft.redo = []; draft.edited = pts; before = null; render(); },
    undo: () => move('undo', 'redo'), redo: () => move('redo', 'undo'),
    canUndo: () => draft.undo.length > 0, canRedo: () => draft.redo.length > 0,
    edited: () => draft.edited !== null,
    reset: () => { draft.undo.push(draft.edited); draft.redo = []; draft.edited = null; ui.point = null; render(); },
  };
}

function saveDraft(thenBin) {
  const id = state.seq + 1, pts = draftRing();
  const { name, thickness, stations, step, axis, smoothed, smoothLevel, notch } = draft;
  commit(() => {
    state.seq = id;
    state.tools.push(newTool(id, name.trim() || `tool ${state.tools.length + 1}`, pts,
      { thickness, stations, step, axis, smoothed, smoothLevel, holes: notch ? [notchFor(pts)] : [] }));
  });
  draft = null;
  if (thenBin) makeLayout('bin', [id]);
  else { toast('Saved to the library.'); go(`#/tool/${id}`); }
}

function photoCanvas() {
  return canvas({
    key: `photo-${draft.w}x${draft.h}`, label: 'Photo with scale handles', w: draft.method === 'paper' ? 'W024' : 'W026', zoomW: 'W020',
    bounds: () => [0, 0, draft.w, draft.h],
    draw: (px) => {
      const sel = (i) => (draft.handle === i ? 'selected' : '');
      const marks = draft.method === 'paper'
        ? `<path class="sheet" d="${d(draft.corners)}"/>${draft.corners.map((p, i) => handle(p[0], p[1], `corner:${i}`, px, i + 1, sel(i))).join('')}`
        : `<path class="caliper" d="M${draft.ref[0]}L${draft.ref[1]}"/>${draft.ref.map((p, i) => handle(p[0], p[1], `ref:${i}`, px, 'AB'[i], sel(i))).join('')}`;
      return `<image href="${draft.photo}" width="${draft.w}" height="${draft.h}"/>${marks}`;
    },
    down: (hit) => {
      if (!hit) return null;
      const list = hit[0] === 'corner' ? draft.corners : draft.ref, i = +hit[1];
      draft.handle = i;
      return { move: (p) => { list[i] = [clamp(p[0], 0, draft.w), clamp(p[1], 0, draft.h)]; }, up: render };
    },
    keydown: (e) => {
      const list = draft.method === 'paper' ? draft.corners : draft.ref;
      const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
      if (e.key === '[' || e.key === ']') draft.handle = (draft.handle + (e.key === ']' ? 1 : list.length - 1)) % list.length;
      else if (by) {
        const i = draft.handle % list.length, k = e.shiftKey ? 10 : 1;
        list[i] = [list[i][0] + by[0] * k, list[i][1] + by[1] * k];
      } else return;
      e.preventDefault();
      render();
    },
  });
}

function scalePanel() {
  const mmpp = scaleOf(draft);
  return [
    !draft.found && el('p', { class: 'notice', role: 'status', 'data-w': 'W023' }, 'No paper found. Mark a length you know, or drag the corners onto your sheet.'),
    draft.found && el('p', { class: 'notice ok', 'data-w': 'W023' }, 'A4 paper found. Check the four corners.'),
    segmented({ label: 'Scale method', k: 'method', w: 'W022', get: () => draft.method, pick: (v) => { draft.method = v; draft.handle = 0; render(); },
      options: [['paper', 'Paper corners'], ['measure', 'Measured length']] }),
    draft.method === 'paper'
      ? el('div', { class: 'field', 'data-w': 'W025' }, el('label', {}, 'Paper size'),
        el('select', { 'aria-label': 'Paper size', 'data-k': 'paper', onchange: (e) => { draft.paper = e.target.value; render(); } },
          Object.entries(PAPERS).map(([id, [a, b, name]]) => el('option', { value: id, selected: draft.paper === id }, `${name}, ${a} × ${b} mm`))))
      : el('div', { class: 'field', 'data-w': 'W027' }, el('label', {}, 'Measured length (mm)'),
        el('input', { class: 'num wide', inputmode: 'decimal', value: draft.length ?? '', placeholder: 'e.g. 150', 'aria-label': 'Measured length in mm', 'data-k': 'length',
          onchange: (e) => { const v = Number(e.target.value); draft.length = v > 0 ? v : null; draft.error = null; render(); } }),
        el('p', { class: 'muted small', 'data-w': 'W028' }, `${fmt(dist(...draft.ref))} px between handles A and B`)),
    el('p', { class: 'readout', 'data-w': 'W031' }, mmpp ? `${fmt(mmpp, 4)} mm per pixel` : 'No scale yet'),
    el('p', { class: 'muted small', 'data-w': 'W029' }, 'Click a handle, then use the arrow keys (Shift = 10 px). [ and ] switch handles.'),
    draft.error && el('p', { class: 'error', role: 'alert', 'data-w': 'W035' }, draft.error),
    button(draft.step === 'tracing' ? 'Tracing…' : 'Apply scale and trace', applyScale, { class: 'primary wide', w: 'W030', disabled: draft.step === 'tracing' || !mmpp }),
  ];
}

function outlineStage() {
  let board;
  const doc = draftDoc(() => board.draw());
  board = canvas({
    key: 'draft-outline', label: 'Traced outline', zoomW: 'W020',
    bounds: () => { const b = bbox(candidates()[0]); return [b.x0 - 25, b.y0 - 20, b.w + 50, b.h + 40]; },
    draw: (px) => {
      const ring = draftRing();
      const mask = draft.mask ? `<path class="mask" d="${d(candidates()[draft.candidate])}"/>` : '';
      return mask + ringMarkup(ring, px);
    },
    down: (hit, at) => ringDown(doc, hit, at),
    keydown: (e) => editorKeys(e, doc),
  });
  const { score } = derived();
  return [
    el('section', { class: 'stage' }, editorBar(doc),
      draft.showPhoto ? el('img', { class: 'photo-still', src: draft.photo, alt: 'The photo you uploaded' }) : board.node,
      el('div', { class: 'row' }, button(draft.showPhoto ? 'Show traced result' : 'Show the photo', () => { draft.showPhoto = !draft.showPhoto; render(); }, { w: 'W021', class: 'ghost' }))),
    el('aside', { class: 'inspector', 'data-scroll': 'capture' },
      el('p', { class: 'notice ok', 'data-w': 'W034' }, `${draft.model} · 2 shapes found · 0.7 s (simulated)`),
      el('div', { class: 'field', 'data-w': 'W040' }, el('label', {}, 'Which shape is the tool?'),
        el('div', { class: 'row' }, candidates().map((ring, i) => el('button', { type: 'button', class: 'candidate', 'aria-pressed': String(draft.candidate === i), 'data-k': `cand-${i}`,
          onclick: () => redrawOutline(() => { draft.candidate = i; }) }, thumb(ring), `${fmt(bbox(ring).w)} × ${fmt(bbox(ring).h)} mm`)))),
      el('div', { class: 'field', 'data-w': 'W036' }, el('div', { class: 'field-head' }, el('label', {}, 'Outline smoothing'), help('0 keeps every corner; 1 rounds the most. The cut follows this line.')),
        el('div', { class: 'control' }, el('input', { type: 'range', min: 0, max: 1, step: 0.05, value: draft.level, 'aria-label': 'Outline smoothing', 'data-k': 'level',
          onchange: (e) => redrawOutline(() => { draft.level = +e.target.value; }) }), el('span', { class: 'unit' }, fmt(draft.level, 2)))),
      el('div', { class: 'field toggle', 'data-w': 'W037' }, el('label', { class: 'switch' },
        el('input', { type: 'checkbox', role: 'switch', checked: draft.symmetrize, 'data-k': 'sym', onchange: (e) => redrawOutline(() => { draft.symmetrize = e.target.checked; }) }),
        el('span', { class: 'track' }), 'Enforce symmetry'), help('For pliers, scissors and spanners: mirrors the two halves.')),
      el('p', { class: 'muted small', 'data-w': 'W038' }, `${score === null ? '' : `Symmetry ${Math.round(score * 100)} %. `}Stood upright automatically.`),
      advanced('trace-adv', [
        el('div', { class: 'field', 'data-w': 'W032' }, el('label', {}, 'Trace model'),
          el('select', { 'aria-label': 'Trace model', 'data-k': 'model', onchange: (e) => { draft.model = e.target.value; render(); } },
            [['birefnet-v2', 'BiRefNet V2, most accurate'], ['birefnet-v2-lite', 'BiRefNet V2 lite, fastest']].map(([v, l]) => el('option', { value: v, selected: draft.model === v }, l)))),
        button('Trace again', () => redrawOutline(applyScale), { w: 'W033' }),
        el('label', { class: 'switch' }, el('input', { type: 'checkbox', role: 'switch', checked: draft.mask, 'data-w': 'W039', 'data-k': 'mask', onchange: (e) => { draft.mask = e.target.checked; render(); } }),
          el('span', { class: 'track' }), 'Show mask overlay'),
      ], 'model, trace again, mask'),
      button('Next: name and save', () => { draft.step = 'save'; render(); }, { class: 'primary wide', k: 'to-save' }),
      button('Make a bin now', () => saveDraft(true), { class: 'wide', w: 'W049' })),
  ];
}

function saveStage() {
  // depthFields writes to the draft; commit() only re-renders, as the library has not changed
  return [
    el('section', { class: 'stage center' }, thumb(draftRing()), el('p', { class: 'muted' }, `${fmt(bbox(draftRing()).w)} × ${fmt(bbox(draftRing()).h)} mm · ${draftRing().length} points`)),
    el('aside', { class: 'inspector', 'data-scroll': 'capture' },
      el('div', { class: 'field' }, el('label', {}, 'Name'), el('input', { value: draft.name, 'aria-label': 'Tool name', 'data-k': 'draft-name', onchange: (e) => { draft.name = e.target.value; render(); } })),
      el('label', { class: 'switch' }, el('input', { type: 'checkbox', role: 'switch', checked: draft.notch, 'data-k': 'notch', onchange: (e) => { draft.notch = e.target.checked; render(); } }),
        el('span', { class: 'track' }), 'Add a finger notch'),
      depthFields(() => draft, true),
      button('Save and make a bin', () => saveDraft(true), { class: 'primary wide', w: 'W049' }),
      button('Save to library', () => saveDraft(false), { class: 'wide', k: 'save-only' })),
  ];
}

function captureView() {
  if (!draft) return el('main', { class: 'page narrow' }, dropZone());
  const order = [['photo', 'Photo'], ['scale', 'Scale'], ['outline', 'Outline'], ['save', 'Save']];
  const at = order.findIndex(([id]) => id === (draft.step === 'tracing' ? 'scale' : draft.step));
  const steps = el('ol', { class: 'steps' }, order.map(([id, label], i) => el('li', { class: i === at ? 'now' : i < at ? 'done' : '' },
    el('button', { type: 'button', disabled: i >= at, onclick: () => {
      if (id !== 'photo') { draft.step = id; render(); return; }
      confirmThen('Start over with another photo?', 'The scale and outline edits are dropped.', 'Start over', () => { draft = null; render(); });
    } }, `${i + 1} ${label}`))));
  const body = draft.step === 'outline' ? outlineStage() : draft.step === 'save' ? saveStage()
    : [el('section', { class: 'stage' }, photoCanvas().node, !draft.isSample && el('p', { class: 'notice' }, 'Prototype: your photo is shown, but the traced shape is the sample’s.')),
      el('aside', { class: 'inspector', 'data-scroll': 'capture' }, scalePanel())];
  return el('main', { class: 'capture' }, steps, el('div', { class: 'editor two' }, body));
}
