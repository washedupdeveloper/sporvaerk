// Pure zoom/pan maths for the trace step's photo editor: the wheel zooms about the cursor, a
// drag pans, a handle's drawn size stays fixed on screen, and the arrow keys nudge a handle one
// image pixel at a time. No DOM here, so vitest settles it in the node environment.
import type { Point } from './api';

/**
 * The photo and its SVG overlay sit in one stage transformed by
 * `translate(tx, ty) scale(scale)` with its origin at the wrap's top-left. A pointer position in
 * wrap CSS pixels maps to image pixels by inverting that transform.
 */
export interface ZoomState {
  scale: number;
  tx: number;
  ty: number;
}

export const MIN_ZOOM = 0.5;
export const MAX_ZOOM = 20;
export const ZOOM_STEP = 1.15;
export const IDENTITY: ZoomState = { scale: 1, tx: 0, ty: 0 };

function clamp(v: number, lo: number, hi: number): number {
  return Math.min(Math.max(v, lo), hi);
}

export function clampZoom(scale: number): number {
  if (!Number.isFinite(scale)) return MIN_ZOOM;
  return clamp(scale, MIN_ZOOM, MAX_ZOOM);
}

/** How much of the frame the photo keeps covering, so a pan never loses it. */
const KEEP = 0.25;

/** The photo moves freely at any zoom, as long as that much of the frame still shows it. */
export function clampPan(v: ZoomState, width: number, height: number): ZoomState {
  const held = (t: number, size: number) =>
    clamp(t, size * (KEEP - v.scale), size * (1 - KEEP));
  return { scale: v.scale, tx: held(v.tx, width), ty: held(v.ty, height) };
}

/**
 * Multiply the zoom by `factor` about a point in wrap CSS pixels (the cursor), so the image
 * point under that point stays where it is. `bounded` keeps the photo in reach.
 */
export function zoomAbout(
  v: ZoomState,
  factor: number,
  cx: number,
  cy: number,
  width: number,
  height: number,
  bounded = true,
): ZoomState {
  const scale = clampZoom(v.scale * factor);
  // the point under the cursor, in unscaled wrap pixels
  const px = (cx - v.tx) / v.scale;
  const py = (cy - v.ty) / v.scale;
  const next = { scale, tx: cx - scale * px, ty: cy - scale * py };
  return bounded ? clampPan(next, width, height) : next;
}

/** Zoom to an absolute scale about the wrap's centre (used by the +/- buttons and tests). */
export function zoomTo(
  v: ZoomState,
  scale: number,
  width: number,
  height: number,
  bounded = true,
): ZoomState {
  const target = clampZoom(scale);
  return zoomAbout(v, target / v.scale, width / 2, height / 2, width, height, bounded);
}

/** Move the view by a pointer delta in wrap CSS pixels, clamped to the content. */
export function panBy(
  v: ZoomState,
  dx: number,
  dy: number,
  width: number,
  height: number,
): ZoomState {
  return clampPan({ scale: v.scale, tx: v.tx + dx, ty: v.ty + dy }, width, height);
}

/** A box in viewport CSS pixels: where it starts and how big it is. */
export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

/**
 * The box an element's content actually covers, from its border box and its border/client
 * metrics. The stage sits inside the wrap's border, so pointer positions must be measured from
 * the padding box: measuring from the border box shifted every drag by the border's width.
 */
export function contentBoxOf(
  rect: { left: number; top: number; width: number; height: number },
  borderLeft: number,
  borderTop: number,
  clientWidth: number,
  clientHeight: number,
): Box {
  return {
    left: rect.left + borderLeft,
    top: rect.top + borderTop,
    width: clientWidth > 0 ? clientWidth : rect.width,
    height: clientHeight > 0 ? clientHeight : rect.height,
  };
}

/** A wrap-relative CSS pointer position → image pixels. */
export function toImagePoint(
  v: ZoomState,
  sx: number,
  sy: number,
  width: number,
  height: number,
  imgW: number,
  imgH: number,
): Point {
  return {
    x: ((sx - v.tx) / v.scale) / width * imgW,
    y: ((sy - v.ty) / v.scale) / height * imgH,
  };
}

/** The CSS transform for the stage element. */
export function stageTransform(v: ZoomState): string {
  return `translate(${v.tx}px, ${v.ty}px) scale(${v.scale})`;
}

/** The on-screen radius of a drag handle, in CSS pixels: the same at every zoom and for every photo. */
export const HANDLE_SCREEN_PX = 11;

/**
 * A length in image pixels that draws at `screenPx` CSS pixels: the photo is `imgW` image pixels
 * across, shown in a wrap `wrapCssWidth` CSS pixels wide, scaled by `zoom`. Handles and strokes
 * pass their desired on-screen size here so they stay grabbable whatever the photo's resolution
 * or the zoom.
 */
export function imageLength(
  screenPx: number,
  imgW: number,
  wrapCssWidth: number,
  zoom: number,
): number {
  if (!(imgW > 0) || !(wrapCssWidth > 0)) return screenPx;
  return (screenPx * imgW) / (wrapCssWidth * Math.max(zoom, MIN_ZOOM));
}

/** The handle radius in image pixels: a constant 11 CSS px on screen. */
export function handleRadius(imgW: number, wrapCssWidth: number, zoom: number): number {
  return imageLength(HANDLE_SCREEN_PX, imgW, wrapCssWidth, zoom);
}

/** Arrow-nudge steps in millimetres: 0.5 mm, 2 mm with Shift — shared by the trace point
 *  editor and the bin layout plane so both editors feel alike. */
export const NUDGE_MM = 0.5;
export const NUDGE_MM_SHIFT = 2;

export type NudgeKey = 'ArrowLeft' | 'ArrowRight' | 'ArrowUp' | 'ArrowDown';

/** The image-pixel delta for an arrow key, or null when the key is not an arrow. */
export function nudgeDelta(key: string, step = 1): { dx: number; dy: number } | null {
  switch (key) {
    case 'ArrowLeft':
      return { dx: -step, dy: 0 };
    case 'ArrowRight':
      return { dx: step, dy: 0 };
    case 'ArrowUp':
      return { dx: 0, dy: -step };
    case 'ArrowDown':
      return { dx: 0, dy: step };
    default:
      return null;
  }
}
