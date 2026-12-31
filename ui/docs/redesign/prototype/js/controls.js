// DOM helpers and the form controls. `data-w` names the workflow-settings.csv rows a control covers.

function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith('on')) node[k] = v;
    else if (k === 'html') node.innerHTML = v;
    else node.setAttribute(k, v === true ? '' : v);
  }
  node.append(...children.flat(Infinity).filter((c) => c !== null && c !== undefined && c !== false));
  return node;
}

/** Build notes: 'new' = the server already does it, no screen today; 'server' = needs server work. */
const tag = (kind) => kind && el('span', { class: `tag ${kind}` }, kind === 'new' ? 'new on screen' : 'needs server work');

const button = (label, onclick, o = {}) =>
  el('button', { type: 'button', class: o.class, title: o.title, disabled: o.disabled, onclick, 'data-w': o.w, 'data-k': o.k,
    'aria-pressed': o.pressed === undefined ? undefined : String(o.pressed), 'aria-label': o.aria }, label, tag(o.tag));

const help = (text) => text && el('span', { class: 'help', tabindex: '0', 'data-w': 'W066', 'aria-label': text }, '?', el('span', { class: 'tip' }, text));

function row(o, control, extra) {
  return el('div', { class: 'field', 'data-w': o.w },
    el('div', { class: 'field-head' }, el('label', {}, o.label), help(o.help), tag(o.tag), extra), control);
}

/**
 * A number with a slider and − / + steps. `get`/`set` read and write state; `onlive` redraws
 * while the slider moves; one undo step is recorded when it is let go.
 */
function number(o) {
  const value = o.get(), shown = value ?? '';
  const apply = (v) => commit(() => o.set(v));
  const parse = (text) => {
    if (text.trim() === '' && o.blank !== undefined) return null;
    const n = Number(text);
    return Number.isFinite(n) && n >= (o.min ?? -Infinity) && n <= (o.hardMax ?? Infinity) ? n : undefined;
  };
  const input = el('input', { class: 'num', inputmode: 'decimal', value: shown, placeholder: o.blank, 'aria-label': o.label, 'data-k': o.k,
    onchange: (e) => {
      const v = parse(e.target.value);
      if (v === undefined) { toast(`${o.label}: enter a number${o.min !== undefined ? ` from ${o.min}` : ''}${o.hardMax !== undefined ? ` to ${o.hardMax}` : ''}.`); render(); }
      else apply(v);
    } });
  const nudge = (dir) => (e) => apply(clamp(+fmt((o.get() ?? o.from ?? 0) + dir * o.step * (e.shiftKey ? 10 : 1), 3), o.min ?? -Infinity, o.hardMax ?? o.max ?? Infinity));
  const slider = o.max !== undefined && el('input', { type: 'range', min: o.min, max: o.max, step: o.step, value: value ?? o.from ?? o.min, 'aria-label': `${o.label} slider`, 'data-k': `${o.k}-r`,
    oninput: (e) => { live(() => o.set(+e.target.value)); input.value = e.target.value; o.onlive?.(); },
    onchange: () => { done(); render(); } });
  const reset = o.def !== undefined && value !== o.def &&
    button('↺', () => apply(o.def), { class: 'icon ghost reset', title: `Back to ${o.def === null ? 'blank' : o.def}`, aria: `Reset ${o.label}` });
  return row(o, el('div', { class: 'control' }, slider,
    el('div', { class: 'stepper' }, button('−', nudge(-1), { class: 'ghost', aria: `Less ${o.label}`, k: `${o.k}-m` }), input,
      el('span', { class: 'unit' }, o.unit ?? 'mm'), button('+', nudge(1), { class: 'ghost', aria: `More ${o.label}`, k: `${o.k}-p` }))), reset);
}

function select(o) {
  return row(o, el('select', { 'aria-label': o.label, 'data-k': o.k, disabled: o.disabled, onchange: (e) => commit(() => o.set(e.target.value)) },
    o.options.map(([v, label]) => el('option', { value: v, selected: String(v) === String(o.get()) }, label))));
}

function segmented(o) {
  return row(o, el('div', { class: 'segmented', role: 'group', 'aria-label': o.label },
    o.options.map(([v, label]) => button(label, () => (o.pick ? o.pick(v) : commit(() => o.set(v))), { pressed: o.get() === v, k: `${o.k}-${v}` }))));
}

function toggle(o) {
  return el('div', { class: 'field toggle', 'data-w': o.w },
    el('label', { class: 'switch' }, el('input', { type: 'checkbox', role: 'switch', checked: o.get(), 'data-k': o.k, onchange: (e) => commit(() => o.set(e.target.checked)) }),
      el('span', { class: 'track' }), o.label), help(o.help), tag(o.tag));
}

function text(o) {
  return row(o, el('input', { type: o.type ?? 'text', value: o.get(), placeholder: o.placeholder, 'aria-label': o.label, 'data-k': o.k,
    onchange: (e) => commit(() => o.set(e.target.value.trim())) }));
}

/** An expandable section; it stays as the user left it. */
const open = new Set();
function section(id, title, children, o = {}) {
  if (o.open && !open.has(`!${id}`)) open.add(id);
  return el('details', { class: `section ${o.class ?? ''}`, open: open.has(id), 'data-w': o.w,
    ontoggle: (e) => { if (e.target.open) { open.add(id); open.delete(`!${id}`); } else { open.delete(id); open.add(`!${id}`); } } },
    el('summary', {}, el('span', {}, title), o.summary && el('span', { class: 'summary' }, o.summary)), el('div', { class: 'section-body' }, children));
}
const advanced = (id, children, summary) => section(id, 'Advanced', children, { class: 'advanced', summary });

/* ---- toast, dialog, download ---- */

let toastTimer;
function toast(message, action) {
  const box = document.getElementById('toast');
  box.replaceChildren(el('span', {}, message), action ? button(action.label, () => { box.hidden = true; action.run(); }) : '');
  box.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { box.hidden = true; }, 5000);
}

function dialog(title, body, actions = []) {
  const box = el('dialog', { onclose: () => box.remove() });
  box.append(el('header', {}, el('h2', {}, title), button('✕', () => box.close(), { class: 'icon ghost', aria: 'Close' })),
    el('div', { class: 'dialog-body' }, body),
    el('footer', {}, actions.map((a) => button(a.label, () => { box.close(); a.run?.(); }, { class: a.class }))));
  document.body.append(box);
  box.showModal();
  return box;
}
const confirmThen = (title, message, label, run) =>
  dialog(title, el('p', {}, message), [{ label: 'Cancel' }, { label, class: 'danger', run }]);

let saving = Promise.resolve();
/** Save a file. A hosted copy of the page has to ask its host, one file at a time. */
function download(name, content, type) {
  saving = saving.then(async () => {
    const host = await window.claude?.use?.('downloads').catch(() => null);
    if (host)
      return host.save({ filename: name, data: content }).catch((e) =>
        toast(e.code === 'rejected_extension' ? `This view cannot save ${name}. Open the prototype file itself for it.` : `${name} was not saved.`));
    const url = URL.createObjectURL(new Blob([content], { type }));
    el('a', { href: url, download: name }).click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  });
}

/** A small outline drawing for cards and lists. */
function thumb(pts, holes = []) {
  const b = bbox(pts), pad = Math.max(b.w, b.h) * 0.08 + 2;
  const d = (r) => `M${r.map(([x, y]) => `${fmt(x)} ${fmt(y)}`).join('L')}Z`;
  return el('span', { class: 'thumb', html: `<svg viewBox="${b.x0 - pad} ${b.y0 - pad} ${b.w + 2 * pad} ${b.h + 2 * pad}" aria-hidden="true">
<path class="shape" d="${d(pts)}"/>${holes.map((c) => `<path class="hole" d="${d(cutRing(c))}"/>`).join('')}</svg>` });
}
