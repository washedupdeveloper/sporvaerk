import { describe, expect, it } from 'vitest';
import {
  IDENTITY,
  MAX_ZOOM,
  MIN_ZOOM,
  clampPan,
  clampZoom,
  contentBoxOf,
  HANDLE_SCREEN_PX,
  handleRadius,
  imageLength,
  nudgeDelta,
  panBy,
  stageTransform,
  toImagePoint,
  zoomAbout,
  zoomTo,
} from './zoom';

const W = 600;
const H = 800;
const IMG_W = 1200;
const IMG_H = 1600;

describe('clampZoom', () => {
  it('keeps the zoom between 50% and 2000% (the legacy editor range)', () => {
    expect(clampZoom(0.1)).toBe(MIN_ZOOM);
    expect(clampZoom(100)).toBe(MAX_ZOOM);
    expect(clampZoom(3)).toBe(3);
    expect(clampZoom(Number.NaN)).toBe(MIN_ZOOM);
    expect(MIN_ZOOM).toBe(0.5);
    expect(MAX_ZOOM).toBe(20);
  });
});

describe('zoomAbout', () => {
  it('can leave the view unbounded', () => {
    expect(zoomAbout(IDENTITY, 0.5, 0, 0, W, H, false)).toEqual({ scale: 0.5, tx: 0, ty: 0 });
    expect(zoomAbout(IDENTITY, 2, W * 2, 0, W, H, false).tx).toBe(-W * 2);
  });

  it('keeps the image point under the cursor stationary', () => {
    const v = zoomAbout(IDENTITY, 2, 150, 200, W, H);
    expect(v.scale).toBe(2);
    expect(v.tx).toBe(-150);
    expect(v.ty).toBe(-200);
    const before = toImagePoint(IDENTITY, 150, 200, W, H, IMG_W, IMG_H);
    const after = toImagePoint(v, 150, 200, W, H, IMG_W, IMG_H);
    expect(after).toEqual(before);
    expect(before).toEqual({ x: 300, y: 400 });
  });

  it('clamps a zoom past the ceiling', () => {
    expect(zoomAbout(IDENTITY, 100, 10, 10, W, H).scale).toBe(MAX_ZOOM);
  });

  it('zooms out below fit about the centre', () => {
    const v = zoomAbout(IDENTITY, 0.5, 300, 400, W, H);
    // 50% of a 600 x 800 wrap: the photo fills 300 x 400 and is centred
    expect(v).toEqual({ scale: 0.5, tx: 150, ty: 200 });
    // back to 100% about the centre is the identity
    expect(zoomTo(v, 1, W, H)).toEqual(IDENTITY);
  });

  it('zooms to an absolute scale about the centre', () => {
    const v = zoomTo(IDENTITY, 4, W, H);
    expect(v.scale).toBe(4);
    expect(v.tx).toBe(-W * 1.5);
    expect(v.ty).toBe(-H * 1.5);
    expect(zoomTo(v, 1, W, H)).toEqual(IDENTITY);
  });
});

describe('pan', () => {
  it('moves the photo at fit and below', () => {
    expect(panBy(IDENTITY, 100, 50, W, H)).toEqual({ scale: 1, tx: 100, ty: 50 });
    expect(panBy({ scale: 0.5, tx: 150, ty: 200 }, 0, -300, W, H)).toEqual({ scale: 0.5, tx: 150, ty: -100 });
  });

  it('moves the view while zoomed and keeps a quarter of the frame covered', () => {
    const v = zoomTo(IDENTITY, 2, W, H); // about the centre: tx -300, ty -400
    expect(v).toEqual({ scale: 2, tx: -300, ty: -400 });
    expect(panBy(v, 100, 50, W, H)).toEqual({ scale: 2, tx: -200, ty: -350 });
    const far = panBy(v, 5000, 5000, W, H);
    expect(far).toEqual({ scale: 2, tx: W * 0.75, ty: H * 0.75 });
    const other = panBy(v, -5000, -5000, W, H);
    expect(other).toEqual({ scale: 2, tx: -W * 1.75, ty: -H * 1.75 });
  });

  it('lets a gap open at an edge', () => {
    const v = { scale: 2, tx: 40, ty: -10 };
    expect(clampPan(v, W, H)).toEqual(v);
  });
});

describe('handle sizing', () => {
  // a 2800 px photo shown in a 591 CSS px wrap
  const IMG = 2800;
  const WRAP = 591;

  it('draws the handle at a constant on-screen radius for any photo and zoom', () => {
    for (const zoom of [1, 2, 4, 8]) {
      const r = handleRadius(IMG, WRAP, zoom);
      // image px -> CSS px = r * (WRAP / IMG) * zoom
      const onScreen = r * (WRAP / IMG) * zoom;
      expect(onScreen).toBeCloseTo(HANDLE_SCREEN_PX, 6);
    }
  });

  it('is resolution independent: a low-res photo and a high-res one draw the same size', () => {
    const lo = handleRadius(800, WRAP, 1) * (WRAP / 800);
    const hi = handleRadius(8000, WRAP, 1) * (WRAP / 8000);
    expect(lo).toBeCloseTo(HANDLE_SCREEN_PX, 6);
    expect(hi).toBeCloseTo(HANDLE_SCREEN_PX, 6);
  });

  it('falls back to a plain length before the wrap has been measured', () => {
    expect(handleRadius(2800, 0, 1)).toBe(HANDLE_SCREEN_PX);
    expect(imageLength(2, 2800, 0, 1)).toBe(2);
    expect(imageLength(2, 0, 591, 1)).toBe(2);
  });
});

describe('nudgeDelta', () => {
  it('maps the arrow keys to one image pixel and ignores anything else', () => {
    expect(nudgeDelta('ArrowRight', 1)).toEqual({ dx: 1, dy: 0 });
    expect(nudgeDelta('ArrowLeft', 10)).toEqual({ dx: -10, dy: 0 });
    expect(nudgeDelta('ArrowUp', 1)).toEqual({ dx: 0, dy: -1 });
    expect(nudgeDelta('ArrowDown', 1)).toEqual({ dx: 0, dy: 1 });
    expect(nudgeDelta('a', 1)).toBe(null);
    expect(nudgeDelta('Enter', 1)).toBe(null);
  });
});

describe('contentBoxOf', () => {
  it('drops the border from the box the stage covers', () => {
    // a 792 x 1120 border box with a 1 px border: 790 x 1118 of content, inset by 1 px
    const b = contentBoxOf({ left: 27, top: 226, width: 792, height: 1120 }, 1, 1, 790, 1118);
    expect(b).toEqual({ left: 28, top: 227, width: 790, height: 1118 });
  });

  it('falls back to the border box before the client box is measured', () => {
    const b = contentBoxOf({ left: 0, top: 0, width: 600, height: 800 }, 1, 1, 0, 0);
    expect(b.width).toBe(600);
    expect(b.height).toBe(800);
  });
});

describe('stageTransform', () => {
  it('is a translate followed by a scale', () => {
    expect(stageTransform({ scale: 2, tx: -150, ty: -200 })).toBe('translate(-150px, -200px) scale(2)');
  });
});
