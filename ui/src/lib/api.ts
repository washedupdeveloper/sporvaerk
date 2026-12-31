// The HTTP client: the only place this app knows the backend's URLs and JSON shapes.

export interface Point {
  x: number;
  y: number;
}

export interface Station {
  u: number;
  thickness_mm: number;
}

/** A scoop: the cut the backend models for finger holes and channels (`sporvaerk_core::Cut`). */
export interface Cut {
  x: number;
  y: number;
  radius: number;
  shape: string;
  width?: number | null;
  height?: number | null;
  rotation: number;
  corner_radius?: number | null;
  depth_override?: number | null;
  /** The tool this cut is pinned to: a channel pinned to a placed tool rides its moves. */
  pinned_to?: number | null;
  group?: number | null;
}

/** What the photos, or the user's own cross sections, say about a tool's underside. */
export interface ProfileShape {
  under: number[];
  cross: number[];
  /** Hand-tuned sections, in place of the two above: see `section.ts`. */
  length?: { at: number; rise: number; sharp?: boolean }[];
  width?: { at: number; rise: number; sharp?: boolean }[];
  /** The photos' own traced points as sections, kept so they can be chosen later. */
  traced?: import('./section').Section | null;
}

export interface Tool {
  id: number;
  /** Deleted for good, and only still here for the saved bins that hold it. */
  purged?: boolean;
  /** Set by the app on a tool that is out of the library: see `App.svelte`. */
  trashed?: boolean;
  name: string;
  thickness_mm: number | null;
  stations: Station[];
  /** The traced outline in millimetres, centred on the tool's own origin. */
  outline: Point[];
  profile_axis_deg?: number | null;
  profile_step_mm?: number | null;
  /** The underside read from the photos: see `depthFrom`. */
  profile_shape?: ProfileShape | null;
  smoothed: boolean;
  smooth_level: number;
  finger_holes: Cut[];
  /** The trace it was made from, when it was made from one. */
  trace_id?: number | null;
  /** Shared by all versions of one tool; `version` counts up within it. */
  family?: number;
  version?: number;
  /** Degrees the outline has been turned from the trace. */
  frame_deg?: number;
}

export interface ProfileResponse {
  tool: Tool;
  step_mm: number;
  t_max: number;
  depths: number[];
}

/** What the backend reported about a generated solid, taken from the STL's headers. */
export interface BinInfo {
  volume: number;
  triangles: number;
  watertight: boolean;
  grid: string | null;
  rotations: string | null;
  /** The placements the pockets were cut at, after any fit: `id:x:y:rot,…` (raw header). */
  placements: string | null;
  /** The wall/lip inset the pockets must stay inside, mm (raw header). */
  inset: string | null;
  /** The interior rect the cut was clipped to, in the layout frame: `minX:minY:maxX:maxY`. */
  interior: string | null;
  /** The deepest pocket the bin's height allows, mm (raw header). */
  maxDepth: string | null;
}

export interface BinResult extends BinInfo {
  url: string;
}

/** Bin options a caller may override. Any omitted field is chosen by the backend. */
export interface BinOptions {
  height_units?: number;
  magnets?: boolean;
  stacking_lip?: boolean;
  cutout_depth?: number;
  clearance?: number;
  cutout_chamfer?: number;
  /** Material kept between pockets and to the wall, mm (0 when omitted). */
  padding?: number;
  /** The bin's outer margin, mm: nothing is cut closer to the edge than this. */
  margin_mm?: number;
  /** Bin-level finger channels (bin-layout millimetres): each centre is clamped by the API. */
  channels?: Cut[];
  /** Text labels on the bin's top face, raised or engraved. */
  labels?: Label[];
  /** The grid stays as it is instead of resizing to its contents; kept with the bin. */
  fixed_size?: boolean;
  /** Tools push each other apart (true when omitted); off lets them overlap. */
  collide?: boolean;
}

/** A tracing session: the upload, the scale chosen for it and the outline it produced. */
export interface TraceSession {
  id: number;
  width: number;
  height: number;
  /** The four paper corners in photo pixels `[x, y]`, TL/TR/BR/BL, when a sheet is set. */
  corners: [number, number][] | null;
  sheet: string | null;
  mode: 'none' | 'sheet' | 'reference';
  reference: { start: [number, number]; end: [number, number]; length_mm: number } | null;
  mm_per_px: number | null;
  outline: Point[];
}

/** What `POST /api/traces` answers: the session plus what was detected on the photo. */
export interface Uploaded {
  trace: TraceSession;
  paper: string | null;
  papers: string[];
}

/** One traced candidate: relative points, holes, and where it sits in the corrected photo. */
export interface TracedOutline {
  points: Point[];
  holes: Point[][];
  /** The bounding-box centre in the corrected photo, mm from its top-left. */
  origin_mm: [number, number];
  width_mm: number;
  height_mm: number;
  /** The mirror axis this outline was enforced about, when symmetry was on. */
  symmetry?: { angle_deg: number; through: [number, number]; score: number };
  /** The plumb rotation the tracer applied, degrees (0 when already plumb or round). */
  aligned_deg?: number;
}

/** What `POST /api/traces/{id}/trace` answers. */
export interface Traced {
  model: string;
  mm_per_px: number;
  /** The corrected photo's size in millimetres: the overlay's viewBox. */
  photo_mm: [number, number];
  outlines: TracedOutline[];
  /** The URL of this trace's mask as a PNG the corrected photo's size (the overlay). */
  mask_url?: string;
  /** The outline smoothing level (0..1) this answer was derived at. */
  level?: number;
  /** Whether the outlines were enforced mirror-symmetric. */
  symmetrize: boolean;
}

async function failure(res: Response): Promise<string> {
  let message = `${res.status} ${res.statusText}`;
  try {
    const body = (await res.json()) as { error?: string };
    if (body.error) message = body.error;
  } catch {
    // not JSON: keep the status line
  }
  return message;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    ...init,
    headers: { 'content-type': 'application/json', ...(init?.headers ?? {}) },
  });
  if (!res.ok) throw new Error(await failure(res));
  return (await res.json()) as T;
}

function query(opts: BinOptions): string {
  const p = new URLSearchParams();
  for (const [k, v] of Object.entries(opts)) {
    if (v !== undefined && v !== null) p.set(k, String(v));
  }
  const s = p.toString();
  return s === '' ? '' : `?${s}`;
}

function info(res: Response): BinInfo {
  const num = (name: string) => Number(res.headers.get(name) ?? '0');
  return {
    volume: num('x-sporvaerk-volume-mm3'),
    triangles: num('x-sporvaerk-triangles'),
    watertight: (res.headers.get('x-sporvaerk-watertight') ?? 'false') === 'true',
    grid: res.headers.get('x-sporvaerk-grid'),
    rotations: res.headers.get('x-sporvaerk-rotations'),
    placements: res.headers.get('x-sporvaerk-placements'),
    inset: res.headers.get('x-sporvaerk-inset-mm'),
    interior: res.headers.get('x-sporvaerk-interior-mm'),
    maxDepth: res.headers.get('x-sporvaerk-max-depth-mm'),
  };
}

/** POST an endpoint that answers with a binary STL and its headers, and keep the blob. */
async function stl(path: string, body?: unknown): Promise<BinResult> {
  const res = await fetch(path, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!res.ok) throw new Error(await failure(res));
  const blob = await res.blob();
  return { ...info(res), url: URL.createObjectURL(blob) };
}

export function listTools(): Promise<Tool[]> {
  return request<Tool[]>('/api/tools');
}

/** The tools waiting in the trash (recoverable). */
export function listTrashed(): Promise<Tool[]> {
  return request<Tool[]>('/api/tools?trash=1');
}

/** Move a tool to the trash; a 204 has no body, so this does not go through `request`. */
export async function trashTool(id: number): Promise<void> {
  const res = await fetch(`/api/tools/${id}/trash`, { method: 'POST' });
  if (!res.ok) throw new Error(await failure(res));
}

/** Bring a trashed tool back to the library. */
export async function restoreTool(id: number): Promise<void> {
  const res = await fetch(`/api/tools/${id}/restore`, { method: 'POST' });
  if (!res.ok) throw new Error(await failure(res));
}

/** Permanently delete one tool (its stored bins are pruned with it). */
export async function purgeTool(id: number): Promise<void> {
  const res = await fetch(`/api/tools/${id}`, { method: 'DELETE' });
  if (!res.ok) throw new Error(await failure(res));
}

/** Rename a stored tool; the answer is the whole tool with its new name. */
export function renameTool(id: number, name: string): Promise<Tool> {
  return request<Tool>(`/api/tools/${id}/name`, {
    method: 'POST',
    body: JSON.stringify({ name }),
  });
}

/** Permanently delete every trashed tool; answers how many were purged. */
export async function emptyTrash(): Promise<number> {
  const out = await request<{ purged: number }>('/api/tools/trash/empty', { method: 'POST' });
  return out.purged;
}

/** Keep a photo of one side with the tool. */
export async function putToolPhoto(id: number, view: string, file: File): Promise<void> {
  const res = await fetch(`/api/tools/${id}/photos/${view}`, { method: 'PUT', body: file });
  if (!res.ok) throw new Error(await failure(res));
}

export function createTool(
  name: string,
  thicknessMm: number | null,
  outline: Point[] = [],
  smoothed = true,
  extra: { smooth_level?: number; finger_holes?: Cut[]; trace_id?: number; version_of?: number } = {},
): Promise<Tool> {
  return request<Tool>('/api/tools', {
    method: 'POST',
    body: JSON.stringify({ name, thickness_mm: thicknessMm, outline, smoothed, ...extra }),
  });
}

export function setOutline(id: number, outline: Point[]): Promise<Tool> {
  return request<Tool>(`/api/tools/${id}/outline`, {
    method: 'POST',
    body: JSON.stringify({ outline }),
  });
}

/** Turn a tool's outline about its centre: `deg` clockwise on screen. */
/** Copy a tool as its newest version: how an old one comes back. */
export function newVersion(id: number): Promise<Tool> {
  return request<Tool>(`/api/tools/${id}/versions`, { method: 'POST' });
}

export function turnTool(id: number, deg: number): Promise<Tool> {
  return request<Tool>(`/api/tools/${id}/turn`, {
    method: 'POST',
    body: JSON.stringify({ deg }),
  });
}

/** Straighten a tool's outline: the API turns its long axis plumb and says by how much. */
export function straightenTool(id: number): Promise<{ tool: Tool; turned_deg: number }> {
  return request<{ tool: Tool; turned_deg: number }>(`/api/tools/${id}/straighten`, {
    method: 'POST',
    body: JSON.stringify({}),
  });
}

/** Replace a tool's finger holes: an empty list clears them. */
export function setFingerHoles(toolId: number, holes: Cut[]): Promise<Tool> {
  return request<Tool>(`/api/tools/${toolId}/finger-holes`, {
    method: 'POST',
    body: JSON.stringify({ finger_holes: holes }),
  });
}

export function setThicknessProfile(
  id: number,
  stations: Station[],
  stepMm: number,
  axisDeg: number,
  shape?: ProfileShape,
): Promise<ProfileResponse> {
  return request<ProfileResponse>(`/api/tools/${id}/thickness-profile`, {
    method: 'POST',
    body: JSON.stringify({ stations, step_mm: stepMm, axis_deg: axisDeg, shape }),
  });
}

/** Build the bin for one stored tool: the grid is auto-sized by the backend. */
export function generateBinForTool(id: number, opts: BinOptions = {}): Promise<BinResult> {
  return stl(`/api/tools/${id}/bin${query(opts)}`);
}

/** One tool placed by hand on the bin's 2D plane: the pocket's bounding-box centre in the
 *  bin's layout frame (mm from the bin's top-left) and the quarter turn it sits at. */
export interface Placement {
  tool_id: number;
  x_mm: number;
  y_mm: number;
  rotation_deg: number;
  /** Resized on the plane: the outline and its finger holes are scaled by this. */
  scale?: number;
  /** Items sharing a number are selected and transformed together. */
  group?: number | null;
}

/** A bin may hold several copies of a tool: the board numbers the extra ones into
 *  `tool_id`, and the API only ever sees the tool's own. */
export const INSTANCE = 1_000_000;
export const realId = (id: number) => id % INSTANCE;
export const asSent = (list: Placement[]) =>
  list.map((p) => ({ ...p, tool_id: realId(p.tool_id) }));

/** Build a bin from placements the caller names: the backend owns clearance, inset, grid.
 *  With no grid named (null) the backend fits it to the placed pockets and centres the group. */
export function layoutBin(
  grid: { grid_x: number; grid_y: number } | null,
  placements: Placement[],
  opts: BinOptions = {},
): Promise<BinResult> {
  return stl('/api/bins/layout', { ...(grid ?? {}), ...opts, placements: asSent(placements) });
}

/** One placed pocket's ring as the layout cut it: the outline grown by the fit clearance and
 *  clipped to the interior, in the layout frame (mm from the bin's top-left, y down). */
export interface PocketRing {
  tool_id: number;
  outer: [number, number][];
  holes: [number, number][][];
  /** The tool's margin footprint (the pocket grown by half the padding) in the layout frame. */
  margin: [number, number][];
}

/** What the layout cut, as the 2D plane draws it: the rings, the interior rect, the resolved
 *  placements and the clamped channels. */
export interface RingsResult {
  grid: string;
  interior: [number, number, number, number];
  placements: Placement[];
  pockets: PocketRing[];
  channels: Cut[];
}

/** The same layout the STL answer cuts, reported as rings: the plane draws these, so a
 *  pocket is drawn grown by its clearance and clipped, not as the traced outline. */
export function layoutRings(
  grid: { grid_x: number; grid_y: number } | null,
  placements: Placement[],
  opts: BinOptions = {},
): Promise<RingsResult> {
  return request<RingsResult>('/api/bins/layout?rings=1', {
    method: 'POST',
    body: JSON.stringify({ ...(grid ?? {}), ...opts, placements: asSent(placements) }),
  });
}

/** The body a stored bin is saved with: numeric grid, options and placements. */
/** A text label on the bin's top face, raised or engraved. */
export interface Label {
  text: string;
  x_mm: number;
  y_mm: number;
  rotation_deg: number;
  size_mm: number;
  depth_mm: number;
  family: 'sans' | 'serif';
  mode: 'raised' | 'engraved';
  group?: number | null;
}

export interface BinSaveBody {
  labels?: Label[];
  grid_x: number;
  grid_y: number;
  height_units: number;
  magnets: boolean;
  stacking_lip: boolean;
  cutout_depth: number;
  clearance: number;
  cutout_chamfer: number;
  padding: number;
  margin_mm: number;
  fixed_size?: boolean;
  collide?: boolean;
  placements: Placement[];
  channels?: Cut[];
  name?: string;
}

/** A stored bin row (`GET /api/bins`). */
export interface SavedBin extends BinSaveBody {
  id: number;
  name: string;
  created_at: string;
}

/** Stored bins, oldest first; with a tool id only the ones whose board holds it. */
export function listBins(toolId?: number): Promise<SavedBin[]> {
  const s = toolId === undefined ? '' : `?tool_id=${toolId}`;
  return request<SavedBin[]>(`/api/bins${s}`);
}

/** Store a new bin. */
export function createBin(body: BinSaveBody): Promise<SavedBin> {
  return request<SavedBin>('/api/bins', { method: 'POST', body: JSON.stringify(body) });
}

/** Replace a stored bin's grid, options and placements. */
export function updateBin(id: number, body: BinSaveBody): Promise<SavedBin> {
  return request<SavedBin>(`/api/bins/${id}`, { method: 'PUT', body: JSON.stringify(body) });
}

/** Delete a stored bin; a 204 has no body, so this does not go through `request`. */
export async function deleteBin(id: number): Promise<void> {
  const res = await fetch(`/api/bins/${id}`, { method: 'DELETE' });
  if (!res.ok) throw new Error(await failure(res));
}

/** Nest several stored tools into one bin. */
export function nestBins(
  toolIds: number[],
  opts: BinOptions & { grid_x?: number; grid_y?: number } = {},
): Promise<BinResult> {
  return stl('/api/bins/nest', { tool_ids: toolIds, ...opts });
}

/** Upload a photo: the raw file is the request body; the answer carries the sheet corners. */
export async function uploadTrace(file: File): Promise<Uploaded> {
  const res = await fetch('/api/traces', {
    method: 'POST',
    headers: { 'content-type': file.type || 'application/octet-stream' },
    body: file,
  });
  if (!res.ok) throw new Error(await failure(res));
  return (await res.json()) as Uploaded;
}

/** Scale the photo by a sheet: four corners in photo pixels and the paper's name. */
export function setTraceSheet(
  id: number,
  corners: [number, number][],
  paper: string,
): Promise<TraceSession> {
  return request<TraceSession>(`/api/traces/${id}/sheet`, {
    method: 'POST',
    body: JSON.stringify({ corners, paper }),
  });
}

/** Scale the photo by a caliper length: two points in photo pixels and the millimetres. */
export function setTraceReference(
  id: number,
  start: [number, number],
  end: [number, number],
  lengthMm: number,
): Promise<TraceSession> {
  return request<TraceSession>(`/api/traces/${id}/reference`, {
    method: 'POST',
    body: JSON.stringify({ start, end, length_mm: lengthMm }),
  });
}

/** Run the saliency model on the scaled photo and trace its outlines. */
export function tracePhoto(
  id: number,
  model?: string,
  level?: number,
  symmetrize?: boolean,
): Promise<Traced> {
  const body: { model?: string; level?: number; symmetrize?: boolean } = {};
  if (model) body.model = model;
  if (level !== undefined) body.level = level;
  if (symmetrize !== undefined) body.symmetrize = symmetrize;
  return request<Traced>(`/api/traces/${id}/trace`, {
    method: 'POST',
    body: JSON.stringify(body),
  });
}

/** Re-derive the outlines from the stored mask (no model call): a new smoothing level and/or
 * the symmetry toggle. Omitted fields keep the session's stored values. */
export function smoothTrace(
  id: number,
  opts: { level?: number; symmetrize?: boolean },
): Promise<Traced> {
  return request<Traced>(`/api/traces/${id}/smooth`, {
    method: 'POST',
    body: JSON.stringify(opts),
  });
}

/** Store a hand-edited outline ring: the same frame `TracedOutline.points` uses. */
export function saveTraceOutline(id: number, points: Point[]): Promise<TraceSession> {
  return request<TraceSession>(`/api/traces/${id}/outline`, {
    method: 'POST',
    body: JSON.stringify({ points }),
  });
}

/** Turn the trace session's stored outline into a stored tool. */
export function traceToTool(
  id: number,
  name: string,
  thicknessMm: number | null,
): Promise<Tool> {
  return request<Tool>(`/api/traces/${id}/to-tool`, {
    method: 'POST',
    body: JSON.stringify({ name, thickness_mm: thicknessMm }),
  });
}

/** The corrected photo's PNG URL; `rev` busts the cache after a rescale. */
export function correctedPreviewUrl(id: number, rev: number): string {
  return `/api/traces/${id}/corrected?rev=${rev}`;
}

/** The traced mask's PNG URL (the corrected photo's size); `rev` busts the cache after a retrace. */
export function maskPreviewUrl(id: number, rev: number): string {
  return `/api/traces/${id}/mask?rev=${rev}`;
}

/** The drawer foam cut sheet request: the drawer, the material and which tools to place. */
export interface FoamBody {
  drawer_w: number;
  drawer_h: number;
  foam_mm?: number;
  clearance_mm?: number;
  web_mm?: number;
  tool_ids?: number[];
}

/** The manifest of a planned foam sheet (the same fields the legacy manifest.json carried). */
export interface FoamManifest {
  drawer: { width: number; height: number };
  foam_mm: number;
  clearance_mm: number;
  web_mm: number;
  panel: { width: number; height: number };
  page: { width: number; height: number; panel_y: number; check_strip_mm: number };
  rulers: { name: string; length_mm: number; major_mm: number; x: number; y: number }[];
  layers: string[];
  units: string;
  pockets: {
    source: string;
    index: number;
    rotation_deg: number;
    x: number;
    y: number;
    bbox: [number, number, number, number];
    width: number;
    height: number;
    area_mm2: number;
    hole_count: number;
  }[];
}

/** Plan a drawer foam cut sheet: the manifest JSON. */
export function foamSheet(body: FoamBody): Promise<FoamManifest> {
  return request<FoamManifest>('/api/foam/sheet', {
    method: 'POST',
    body: JSON.stringify(body),
  });
}

/** The planned sheet as a downloadable URL (a blob) for its DXF or SVG body. */
export async function foamFile(kind: 'dxf' | 'svg', body: FoamBody): Promise<string> {
  const res = await fetch(`/api/foam/sheet.${kind}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error((await res.json()).error ?? `sheet.${kind} failed`);
  return URL.createObjectURL(await res.blob());
}

/** The Gridfinity tray request: the tools, the pocket depth and the fit rules. */
export interface TrayBody {
  tool_ids?: number[];
  tool_depth_mm?: number;
  min_floor_mm?: number;
  clearance_mm?: number;
  web_mm?: number;
  margin_mm?: number;
  cells?: [number, number];
}

/** The tray manifest: the bin, its parameters and the placed pockets. */
export interface TrayManifest {
  bin: {
    cells: [number, number];
    height_units: number;
    outer_mm: [number, number];
    height_mm: number;
    inside: string;
    stacking_lip: boolean;
  };
  interior_mm: { width: number; height: number };
  params: {
    tool_depth_mm: number;
    clearance_mm: number;
    web_mm: number;
    margin_mm: number;
  };
  pockets: {
    index: number;
    source: string;
    svg: string;
    rotation_deg: number;
    center_mm: [number, number];
    bbox_mm: [number, number, number, number];
    width_mm: number;
    height_mm: number;
    area_mm2: number;
    hole_count: number;
  }[];
}

/** Plan a Gridfinity tray: the manifest JSON. */
export function trayBin(body: TrayBody): Promise<TrayManifest> {
  return request<TrayManifest>('/api/tray/manifest', {
    method: 'POST',
    body: JSON.stringify(body),
  });
}

/** The tray bin as a downloadable STL blob URL (its size/volume in the response headers). */
export async function trayStlFile(body: TrayBody): Promise<string> {
  const res = await fetch('/api/tray/stl', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error((await res.json()).error ?? 'tray stl failed');
  return URL.createObjectURL(await res.blob());
}

/** One placed pocket's SVG as a downloadable blob URL. */
export async function trayPocketFile(index: number, body: TrayBody): Promise<string> {
  const res = await fetch(`/api/tray/pocket/${index}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error((await res.json()).error ?? 'tray pocket failed');
  return URL.createObjectURL(await res.blob());
}

/** The tray→foam sheet request: the tray manifest, its pocket SVGs and the foam thickness. */
export interface Tray2FoamBody {
  tray_manifest: unknown;
  pocket_svgs: Record<string, string>;
  foam_mm?: number;
}

/** Plan a foam sheet from a tray: the manifest JSON (tray + cut records merged in). */
export function tray2foamSheet(body: Tray2FoamBody): Promise<Record<string, unknown>> {
  return request<Record<string, unknown>>('/api/tray2foam/sheet', {
    method: 'POST',
    body: JSON.stringify(body),
  });
}

/** The tray2foam sheet as a downloadable blob URL for its DXF or SVG body. */
export async function tray2foamFile(kind: 'dxf' | 'svg', body: Tray2FoamBody): Promise<string> {
  const res = await fetch(`/api/tray2foam/sheet.${kind}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error((await res.json()).error ?? `tray2foam ${kind} failed`);
  return URL.createObjectURL(await res.blob());
}

/** The pocket SVGs of a tray as text, ready to feed tray2foam. */
export async function trayPocketTexts(
  manifest: TrayManifest,
  body: TrayBody,
): Promise<Record<string, string>> {
  const out: Record<string, string> = {};
  for (const p of manifest.pockets) {
    const res = await fetch(`/api/tray/pocket/${p.index}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
    });
    if (!res.ok) throw new Error(`pocket ${p.index} failed`);
    out[p.svg] = await res.text();
  }
  return out;
}
