// The home page's pure helpers: the trace summary, the size label, the card meta line,
// the relative time, the name filter and the inline-rename rule. The uploader itself has no
// stage machine any more: a drop uploads the photo, and the trace starts only after the
// scale is confirmed.
import type { Tool, Traced } from './api';

/** The one-line summary of what a finished trace found, for the toast and the card. */
export function traceSummary(traced: Traced): { count: number; widthMm: number; heightMm: number; points: number } {
  const largest = traced.outlines.reduce(
    (best, o) => (o.width_mm * o.height_mm > best.width_mm * best.height_mm ? o : best),
    traced.outlines[0] ?? { width_mm: 0, height_mm: 0, points: [] },
  );
  return {
    count: traced.outlines.length,
    widthMm: largest.width_mm,
    heightMm: largest.height_mm,
    points: largest.points.length,
  };
}

/** "56.8 × 198.5 mm" for an outline's bounding box. */
export function sizeLabel(tool: { outline: { x: number; y: number }[] }): string {
  if (tool.outline.length === 0) return 'no outline';
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const p of tool.outline) {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  }
  return `${(maxX - minX).toFixed(1)} × ${(maxY - minY).toFixed(1)} mm`;
}

/** The hint under a card's name: size, points and thickness, in that order. */
export function toolCardMeta(tool: {
  outline: { x: number; y: number }[];
  thickness_mm: number | null;
}): string {
  const parts = [sizeLabel(tool)];
  if (tool.outline.length > 0) parts.push(`${tool.outline.length} pts`);
  parts.push(tool.thickness_mm === null ? 'no thickness' : `${tool.thickness_mm} mm thick`);
  return parts.join(' · ');
}

/** "Just now" / "3 h ago" / "2 days ago" — relative enough to scan a list of recent tools. */
export function whenLabel(ms: number, now: number = Date.now()): string {
  const s = Math.max(0, Math.round((now - ms) / 1000));
  if (s < 45) return 'just now';
  if (s < 3600) return `${Math.round(s / 60)} min ago`;
  if (s < 86400) return `${Math.round(s / 3600)} h ago`;
  return `${Math.round(s / 86400)} d ago`;
}

/** Filter tools by a free-text name query, case-insensitively. */
export function filterTools<T extends { name: string }>(tools: T[], query: string): T[] {
  const q = query.trim().toLowerCase();
  if (q === '') return tools;
  return tools.filter((t) => t.name.toLowerCase().includes(q));
}

/** "tool N": the first number not already taken, the Python app's convention for a new tool
 *  created from a trace with one click and no name field. */
export function nextToolName(tools: { name: string }[]): string {
  const taken = new Set(tools.map((t) => t.name.trim().toLowerCase()));
  let n = 1;
  while (taken.has(`tool ${n}`)) n += 1;
  return `tool ${n}`;
}

/** The trash control's label: plain "Trash" while empty, "Trash (n)" once something waits there. */
export function trashLabel(count: number): string {
  return count > 0 ? `Trash (${count})` : 'Trash';
}

/** Trim a name draft; inner spacing is kept as typed. */
export function cleanName(draft: string): string {
  return draft.trim();
}

/** Whether a draft should be posted: non-empty after trimming and different from the name it replaces. */
export function shouldRename(current: string, draft: string): boolean {
  const next = cleanName(draft);
  return next !== '' && next !== current;
}

/** A saved bin's name in the library: its own, or else the tools it holds. */
export function binLabel(
  bin: { name: string; placements: { tool_id: number }[] },
  tools: { id: number; name: string }[],
): string {
  return (
    bin.name ||
    bin.placements.map((p) => tools.find((t) => t.id === p.tool_id)?.name ?? 'a trashed tool').join(', ')
  );
}

const familyOf = (t: Tool) => t.family ?? t.id;

/** A tool's versions, oldest first. */
export function versionsOf(tools: Tool[], tool: Tool): Tool[] {
  return tools
    .filter((t) => familyOf(t) === familyOf(tool))
    .sort((a, b) => (a.version ?? 1) - (b.version ?? 1));
}

/** One entry for each tool: its newest version, in the order given. */
export function latestVersions(tools: Tool[]): Tool[] {
  return tools.filter((t) => versionsOf(tools, t).at(-1) === t);
}

