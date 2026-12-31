<script lang="ts">
  import { T, Canvas } from '@threlte/core';
  import { Gizmo, Grid, OrbitControls } from '@threlte/extras';
  import type { OrbitControls as OrbitControlsImpl } from 'three/examples/jsm/controls/OrbitControls.js';
  import type { PerspectiveCamera } from 'three';
  import { DoubleSide } from 'three';
  import { STLLoader } from 'three/examples/jsm/loaders/STLLoader.js';
  import { toCreasedNormals } from 'three/examples/jsm/utils/BufferGeometryUtils.js';
  import { onDestroy, untrack } from 'svelte';
  import {
    VIEWS,
    fitDistance,
    gridFor,
    orbitLimits,
    viewPosition,
    type ViewName,
  } from '../lib/trace';
  import {
    SOLID,
    disposeOverlay,
    edgeOverlay,
    recolorOverlay,
    type ViewerMode,
  } from '../lib/viewer';

  let { url }: { url: string | null } = $props();

  // The legacy preview's palette: the solid colour, its edge colour and the grid's two greys.
  const GRID_CELL = '#27272a';
  const GRID_SECTION = '#3f3f46';
  const BG = '#0d0d0f';

  let geometry = $state.raw<import('three').BufferGeometry | null>(null);
  let radius = $state(60);
  let failure = $state<string | null>(null);
  let loadedUrl = $state<string | null>(null);
  let mode = $state<ViewerMode>('solid');

  let camera = $state<PerspectiveCamera | undefined>();
  let controls = $state<OrbitControlsImpl | undefined>();

  // The edge overlay is built from the viewer's own geometry state, not a threlte parent
  // child: a child reading `useParent()` keeps the first mesh it saw (its `fromStore().current`
  // subscribes only inside an effect), which left the previous bin's lines around a new one.
  //
  // Two effects, not one: the rebuild reads `geometry` only (the current mode is read
  // untracked), and the recolour reads `mode` and the built overlay. A single effect that
  // both read and wrote `overlay` re-triggered itself on every pass - the drawer toggle
  // ran EdgesGeometry 1000 times before Svelte aborted with effect_update_depth_exceeded.
  let overlay = $state.raw<ReturnType<typeof edgeOverlay> | null>(null);
  let previous: ReturnType<typeof edgeOverlay> | null = null;
  $effect(() => {
    const g = geometry;
    const m = untrack(() => mode);
    disposeOverlay(previous);
    previous = g ? edgeOverlay(g, m) : null;
    overlay = previous;
  });
  $effect(() => {
    const m = mode;
    const o = overlay;
    if (o) recolorOverlay(o, m);
  });
  onDestroy(() => {
    disposeOverlay(previous);
    previous = null;
  });

  $effect(() => {
    const current = url;
    if (current === null) {
      geometry?.dispose();
      geometry = null;
      failure = null;
      loadedUrl = null;
      return;
    }
    if (current === loadedUrl) return;
    loadedUrl = current;
    failure = null;
    new STLLoader().load(
      current,
      (loaded) => {
        // gentle turns are shaded as one surface; corners stay crisp
        const g = toCreasedNormals(loaded, Math.PI / 6);
        // The legacy preview centres X/Y and drops the model onto z = 0, then the group is
        // rotated -90 degrees about X so the STL's z-up frame stands on a y-up floor.
        g.computeBoundingBox();
        const box = g.boundingBox;
        if (box) {
          const cx = (box.max.x + box.min.x) / 2;
          const cy = (box.max.y + box.min.y) / 2;
          g.translate(-cx, -cy, -box.min.z);
        }
        g.computeBoundingSphere();
        const r = g.boundingSphere?.radius ?? 60;
        geometry?.dispose();
        geometry = g;
        radius = Math.max(r, 1);
      },
      undefined,
      (e) => {
        failure = e instanceof Error ? e.message : 'could not read the STL';
        geometry = null;
      },
    );
  });

  onDestroy(() => {
    geometry?.dispose();
  });

  const limits = $derived(orbitLimits(radius));
  const grid = $derived(gridFor(radius));
  const fitD = $derived(fitDistance(radius));

  /** Put the camera at a view button's position and re-aim the orbit target at the origin. */
  function applyView(view: ViewName) {
    const cam = camera;
    if (!cam) return;
    const current: [number, number, number] = [cam.position.x, cam.position.y, cam.position.z];
    const pos = viewPosition(view, fitD, current);
    cam.position.set(pos[0], pos[1], pos[2]);
    cam.up.set(0, 1, 0);
    cam.lookAt(0, 0, 0);
    if (controls) {
      controls.target.set(0, 0, 0);
      controls.update();
    }
  }

  function fit() {
    applyView('home');
  }

  // Fit once the canvas and geometry exist, and again when the model's size changes.
  $effect(() => {
    if (camera && controls && geometry && camera.userData.radius !== radius) {
      camera.userData.radius = radius;
      fit();
    }
  });
</script>

{#if failure}
  <p class="error" role="alert">{failure}</p>
{:else if geometry === null}
  <p class="muted">No solid yet — generate a bin.</p>
{:else}
  <div class="viewer" data-testid="viewer" style="background:{BG}">
    <div class="toolbar">
      {#each VIEWS as v (v.name)}
        <button onclick={() => applyView(v.name)} title={v.label} data-testid="view-{v.name}">{v.label}</button>
      {/each}
      <span class="sep"></span>
      <button
        class={mode === 'edges' ? 'active' : ''}
        onclick={() => (mode = mode === 'solid' ? 'edges' : 'solid')}
        title="Toggle edges"
        data-testid="toggle-edges"
      >
        {mode === 'solid' ? 'Edges' : 'Solid'}
      </button>
    </div>
    <Canvas>
      <T.PerspectiveCamera
        makeDefault
        fov={50}
        position={[0, 250, 250]}
        bind:ref={camera}
      />
      <T.HemisphereLight args={['#e8f8ff', '#8899aa', 1.4]} />
      <T.DirectionalLight position={[5, 10, 5]} intensity={0.7} />

      <Grid
        plane="xz"
        cellSize={grid.step}
        sectionSize={grid.step * 5}
        cellColor={GRID_CELL}
        sectionColor={GRID_SECTION}
        sectionThickness={1}
        cellThickness={0.8}
        gridSize={grid.size}
        fadeDistance={grid.size * 2}
        fadeStrength={0.6}
      />

      <T.Group rotation={[-Math.PI / 2, 0, 0]}>
        <T.Mesh {geometry}>
          <T.MeshStandardMaterial
            color={mode === 'solid' ? SOLID : '#27272a'}
            metalness={0}
            roughness={mode === 'solid' ? 0.7 : 1}
            transparent={mode === 'edges'}
            opacity={mode === 'edges' ? 0.3 : 1}
            side={DoubleSide}
          />
        </T.Mesh>
        {#if overlay}
          <T is={overlay} />
        {/if}
      </T.Group>

      <OrbitControls
        enablePan
        enableZoom
        enableRotate
        minDistance={limits.min}
        maxDistance={limits.max}
        bind:ref={controls}
      />
      <Gizmo
        placement="bottom-right"
        size={86}
        type="sphere"
        x={{ labelColor: '#ffffff' }}
        y={{ labelColor: '#ffffff' }}
        z={{ labelColor: '#ffffff' }}
      />
    </Canvas>
  </div>
{/if}

<style>
  .viewer {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 320px;
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
  }
  .toolbar {
    position: absolute;
    top: 0.5rem;
    left: 0.5rem;
    z-index: 2;
    display: flex;
    gap: 0.25rem;
    align-items: center;
  }
  .toolbar button {
    font-size: 0.8rem;
    padding: 0.25rem 0.5rem;
    background: var(--panel);
  }
  .toolbar button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  .sep {
    width: 1px;
    height: 1.2rem;
    background: var(--line);
    margin: 0 0.2rem;
  }
  .muted {
    color: var(--muted);
    margin-top: 0.75rem;
  }
  .error {
    color: var(--danger);
    margin-top: 0.75rem;
  }
</style>
