/** The three views the single page can show. */
export type View = 'home' | 'tool' | 'trace' | 'bin' | 'foam' | 'tray';

/** The views left behind, oldest first. Home is the root: reaching it clears the trail. */
export type Trail = View[];

/**
 * Record one navigation. Going to the view you are on is not a move; going home clears the
 * trail (nothing sits behind the root); any other move appends the view being left.
 */
export function pushTrail(trail: Trail, from: View, to: View): Trail {
  if (from === to) return trail;
  if (to === 'home') return [];
  return [...trail, from];
}

/** The view a Back press returns to, and the trail that remains after it. */
export function backFrom(trail: Trail): { to: View; rest: Trail } | null {
  if (trail.length === 0) return null;
  return { to: trail[trail.length - 1], rest: trail.slice(0, -1) };
}

/** The Back control's text, naming where it goes. */
export function backLabel(destination: View): string {
  if (destination === 'home') return '← Back to home';
  if (destination === 'trace') return '← Back to the trace';
  if (destination === 'tool') return '← Back to the tool';
  if (destination === 'foam') return '← Back to the foam';
  if (destination === 'tray') return '← Back to the tray';
  return '← Back to the bin';
}

/** A stop's short name in the Home · Trace · Bin indicator. */
export function stopLabel(view: View): string {
  if (view === 'home') return 'Home';
  if (view === 'trace') return 'Trace';
  if (view === 'tool') return 'Tool';
  if (view === 'foam') return 'Foam';
  if (view === 'tray') return 'Tray';
  return 'Bin';
}

/**
 * The stops the header shows for a view. Home has no header (no stops); the workbench offers
 * home and itself, and the bin once a tool is selected; the bin view offers the workbench only
 * while a photo is in play, since with no photo there is no workbench to go to.
 */
export function viewStops(step: View, hasPhoto: boolean, hasTool: boolean): View[] {
  if (step === 'home') return [];
  if (step === 'tool') return ['home', 'tool'];
  if (step === 'trace') return hasTool ? ['home', 'trace', 'bin', 'foam', 'tray'] : ['home', 'trace'];
  if (step === 'foam') return hasTool ? ['home', 'bin', 'foam', 'tray'] : ['home', 'foam', 'tray'];
  if (step === 'tray') return hasTool ? ['home', 'bin', 'foam', 'tray'] : ['home', 'foam', 'tray'];
  return hasPhoto ? ['home', 'trace', 'bin', 'foam', 'tray'] : ['home', 'bin', 'foam', 'tray'];
}

/**
 * Where the Back control goes: the last view left behind, or home when the trail is empty, so
 * every view but home always has a way back. Null only on home itself.
 */
export function backTargetFor(step: View, trail: Trail): View | null {
  if (trail.length > 0) return trail[trail.length - 1];
  return step === 'home' ? null : 'home';
}
