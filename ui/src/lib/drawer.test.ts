import { describe, expect, it } from 'vitest';
import {
  CHAMFER_RANGE,
  CLEARANCE_RANGE,
  HEIGHT_UNITS_RANGE,
  MARGIN_RANGE,
  PADDING_RANGE,
  PARAM_HINTS,
  baseSummary,
  boardSummary,
  cutoutSummary,
  depthSlider,
  dimensionsSummary,
  parseMaxDepth,
  profileSummary,
  sliderValue,
  toolSummary,
} from './drawer';

describe('dimensions summary', () => {
  it('names the height and the grid with its millimetre size', () => {
    expect(dimensionsSummary(4, { x: 2, y: 5 }, true)).toBe('4 u · 2×5 · 84 × 210 mm');
  });

  it('names the outer margin when the bin has one', () => {
    expect(dimensionsSummary(4, { x: 2, y: 5 }, true, 5)).toBe(
      '4 u · outer margin 5 mm · 2×5 · 84 × 210 mm',
    );
    expect(dimensionsSummary(4, { x: 2, y: 5 }, true, 0)).toBe('4 u · 2×5 · 84 × 210 mm');
  });

  it('says the grid fits automatically before it is sized', () => {
    expect(dimensionsSummary(4, null, true)).toBe('4 u · grid fits automatically');
  });

  it('says there is no tool', () => {
    expect(dimensionsSummary(4, null, false)).toBe('no tool');
  });
});

describe('outer margin', () => {
  it('is 1 to 20 mm in half-millimetre steps, with a tip', () => {
    expect(MARGIN_RANGE).toEqual({ min: 1, max: 20, step: 0.5 });
    expect(PARAM_HINTS.margin.length).toBeGreaterThan(20);
  });
});

describe('cutout summary', () => {
  it('reads depth, clearance and chamfer', () => {
    expect(cutoutSummary(20, 1, 0)).toBe('20 mm deep · clearance 1 mm · no chamfer');
    expect(cutoutSummary(12.5, 0.5, 3)).toBe('12.5 mm deep · clearance 0.5 mm · chamfer 3 mm');
  });
});

describe('base summary', () => {
  it('names the enabled base features', () => {
    expect(baseSummary(true, true)).toBe('stacking lip · magnets');
    expect(baseSummary(true, false)).toBe('stacking lip · no magnets');
    expect(baseSummary(false, true)).toBe('no lip · magnets');
    expect(baseSummary(false, false)).toBe('no lip · no magnets');
  });
});

describe('board summary', () => {
  it('reads the placed count, snap step and save state', () => {
    expect(boardSummary(2, 0, 'idle')).toBe('2 tools · snap off');
    expect(boardSummary(1, 1, 'saved')).toBe('1 tool · snap 1 mm · saved');
    expect(boardSummary(3, 5, 'saving')).toBe('3 tools · snap 5 mm · saving…');
    expect(boardSummary(2, 0, 'failed')).toBe('2 tools · snap off · not saved');
  });
});

describe('tool summary', () => {
  it('reads the measured thickness and station count', () => {
    expect(toolSummary({ thickness_mm: 20, stations: [{ u: 0, thickness_mm: 20 }] })).toBe(
      'thickness 20 mm · 1 station',
    );
    expect(toolSummary({ thickness_mm: null, stations: [] })).toBe('no thickness profile');
    expect(
      toolSummary({
        thickness_mm: null,
        stations: [
          { u: 0, thickness_mm: 30 },
          { u: 50, thickness_mm: 12 },
        ],
      }),
    ).toBe('2 stations');
  });
});

describe('parametric controls', () => {
  it('spans height units 2..20 in whole units', () => {
    expect(HEIGHT_UNITS_RANGE).toEqual({ min: 2, max: 20, step: 1 });
  });

  it('spans clearance 0..5 mm and top chamfer 0..5 mm', () => {
    expect(CLEARANCE_RANGE).toEqual({ min: 0, max: 5, step: 0.05 });
    expect(CHAMFER_RANGE).toEqual({ min: 0, max: 5, step: 0.25 });
  });

  it('spans the cutout depth from the 5 mm floor to the ceiling the API reported', () => {
    expect(depthSlider(21.25)).toEqual({ min: 5, max: 21.25, step: 0.25 });
    expect(depthSlider(7.25)).toEqual({ min: 5, max: 7.25, step: 0.25 });
  });

  it('falls back to the default 20 mm depth before an answer names the ceiling', () => {
    expect(depthSlider(null)).toEqual({ min: 5, max: 20, step: 0.25 });
  });

  it('reads the ceiling header, refusing an empty or broken one', () => {
    expect(parseMaxDepth('21.2500')).toBe(21.25);
    expect(parseMaxDepth('')).toBeNull();
    expect(parseMaxDepth(null)).toBeNull();
    expect(parseMaxDepth('deep')).toBeNull();
  });

  it('clamps a typed value into the slider span for the thumb', () => {
    expect(sliderValue('4', { min: 1, max: 20 })).toBe(4);
    expect(sliderValue('30', { min: 1, max: 20 })).toBe(20);
    expect(sliderValue('0', { min: 1, max: 20 })).toBe(1);
    expect(sliderValue('', { min: 1, max: 20 })).toBe(1);
    expect(sliderValue('2.5', { min: 0, max: 5 })).toBe(2.5);
  });
});

describe('tool margin', () => {
  it('spans 0..10 mm in half-millimetre steps', () => {
    expect(PADDING_RANGE).toEqual({ min: 0, max: 10, step: 0.5 });
  });

  it('reads the tool margin in the cutout summary only when it is above zero', () => {
    expect(cutoutSummary(20, 1, 0)).toBe('20 mm deep · clearance 1 mm · no chamfer');
    expect(cutoutSummary(20, 1, 0, 2)).toBe(
      '20 mm deep · clearance 1 mm · no chamfer · tool margin 2 mm',
    );
  });
});

describe('profile summary', () => {
  it('says when there is no profile', () => {
    expect(profileSummary([], null)).toBe('no thickness profile — the pocket takes the cutout depth');
  });

  it('names the station count, the thickness range and the step', () => {
    expect(profileSummary([{ u: 0, thickness_mm: 33 }, { u: 50, thickness_mm: 13 }], 0.1)).toBe(
      '2 stations · 13–33 mm · step 0.1 mm',
    );
    expect(profileSummary([{ u: 0, thickness_mm: 20 }], 2)).toBe('1 station · 20 mm · step 2 mm');
    expect(profileSummary([{ u: 0, thickness_mm: 20 }], null)).toBe('1 station · 20 mm');
  });
});

describe('parameter hints', () => {
  it('gives each parameter a short explanation that ends in a full stop', () => {
    expect(Object.keys(PARAM_HINTS)).toEqual([
      'height_units',
      'cutout_depth',
      'chamfer',
      'clearance',
      'tool_margin',
      'margin',
      'lip',
      'magnets',
      'turn',
    ]);
    for (const [key, hint] of Object.entries(PARAM_HINTS)) {
      expect(hint.length, key).toBeLessThanOrEqual(120);
      expect(hint.endsWith('.'), key).toBe(true);
    }
  });

  it('explains what clearance is for', () => {
    expect(PARAM_HINTS.clearance).toContain('Space added around every tool outline');
  });
});
