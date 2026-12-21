<script setup lang="ts">
/**
 * Classic Turntable — compact direct-drive deck for the 400×240 classic stage.
 *
 * Geometry (machine units are CSS px; the object is 372×218, centred in the
 * 400×240 host):
 *
 *   record centre   C = (140, 110)   platter radius 91, record radius 82
 *   groove band     r = 74 px (outer groove, progress 0) … 35 px (inner groove, progress 1)
 *   tonearm pivot   P = (300, 134)   right of the platter, effective length L = 128
 *   arm rest        290°, stylus parked at the upper right, clear of the record
 *
 * With D = |P → C|, a stylus on a groove circle of radius r sits at arm angle
 *
 *   θ(r) = angle(P → C) + acos((D² + L² − r²) / (2·D·L))
 *
 * (angles grow clockwise on screen, SVG convention). For the numbers above:
 *
 *   θ(35) ≈ 192.2°  inner groove / end of the program
 *   θ(74) ≈ 215.0°  outer groove / start of the program
 *   θ(82) ≈ 218.6°  record edge — the last angle that still counts as "on the record"
 *   θ(rest) = 290°  arm rest, stylus well clear of the record
 *
 * r(θ) grows monotonically across that sweep, so progress is simply
 *
 *   progress = clamp((74 − r(θ)) / (74 − 35), 0, 1)
 *
 * The needle counts as "over the record" while θ ∈ [θ(inner), θ(edge)].
 * Releasing in the lead-in ring (74 < r ≤ 82) drops at progress 0; releasing
 * past the record edge (or back at the rest) lifts the arm back to rest
 * without emitting needle-drop.
 *
 * Dragging is relative: we track how far the pointer turns around the pivot
 * (shortest angular delta per sample) and turn the arm by the same amount,
 * clamped between the inner-groove stop and the rest stop. Grabbing the hit
 * area slightly off the arm's centre line therefore never makes the arm jump,
 * and a full circle of pointer movement can never drive the arm past its stops.
 *
 * Interaction state:
 *   needleOnRecord = false  arm at rest (or under the user's pointer while dragging)
 *   needleOnRecord = true   needle lowered; while the deck is playing the arm
 *                           angle follows programPositionMs / programDurationMs.
 * Pointerdown emits needle-lift (the app pauses); a valid release emits
 * needle-drop(progress) (the app cues the engine and resumes). The local state
 * is updated from model.status: a new record parks the arm, 'playing' without a
 * local drop puts it on the record at the current program position, 'ended'
 * sends it back to rest, and pausing (or any other status) keeps a lowered
 * needle where it is.
 */
import { computed, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue';
import type { CSSProperties } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { DeckModel } from '../../../core/types';
import type { DeckEmits } from '../../types';

const props = defineProps<{ model: DeckModel; doorOpen?: boolean; interactive?: boolean }>();
const emit = defineEmits<DeckEmits>();

/* ---------- geometry, in machine px ---------- */

const MACHINE = { width: 372, height: 218 } as const;
const PLATTER = { x: 140, y: 110, r: 91 } as const;
const RECORD_RADIUS = 82;
const GROOVE_OUTER_RADIUS = 74;
const GROOVE_INNER_RADIUS = 35;
const LABEL_RADIUS = 26.5;
const PIVOT = { x: 300, y: 134 } as const;
/** Pivot → stylus. The stylus tip in the arm SVG is drawn at x = ARM_LENGTH. */
const ARM_LENGTH = 128;
const ARM_REST_ANGLE = 290;
/**
 * Distance from the pivot to the point where the parked tube sits in its
 * cradle. Kept well behind the headshell so the rest stays readable when the
 * arm is parked on it, not only when the arm is out over the record.
 */
const REST_CONTACT = 76;
/** Drawing box of the rotating arm SVG in arm-local coordinates (pivot at 0,0). */
const ARM_ART = { left: -84, top: -34, width: 240, height: 68 } as const;

/** 33⅓ rpm = 200°/s. */
const SPIN_SPEED = 200;

const DEG = 180 / Math.PI;

function normalizeAngle(angle: number): number {
  return ((angle % 360) + 360) % 360;
}

function clamp(value: number, minimum: number, maximum: number): number {
  return Math.min(maximum, Math.max(minimum, value));
}

const PIVOT_TO_CENTER = Math.hypot(PLATTER.x - PIVOT.x, PLATTER.y - PIVOT.y);
/** Direction from the pivot to the record centre, clockwise from +x. */
const CENTER_ANGLE = normalizeAngle(Math.atan2(PLATTER.y - PIVOT.y, PLATTER.x - PIVOT.x) * DEG);

/** Arm angle that places the stylus on a circle of `radius` around the record centre. */
function armAngleForRadius(radius: number): number {
  const cosine =
    (PIVOT_TO_CENTER * PIVOT_TO_CENTER + ARM_LENGTH * ARM_LENGTH - radius * radius) /
    (2 * PIVOT_TO_CENTER * ARM_LENGTH);
  return normalizeAngle(CENTER_ANGLE + Math.acos(clamp(cosine, -1, 1)) * DEG);
}

const ARM_INNER_ANGLE = armAngleForRadius(GROOVE_INNER_RADIUS);
const ARM_EDGE_ANGLE = armAngleForRadius(RECORD_RADIUS);

/** Distance from the record centre to the stylus at a given arm angle. */
function stylusRadiusAt(angle: number): number {
  const sweep = (angle - CENTER_ANGLE) / DEG;
  return Math.sqrt(
    PIVOT_TO_CENTER * PIVOT_TO_CENTER +
      ARM_LENGTH * ARM_LENGTH -
      2 * PIVOT_TO_CENTER * ARM_LENGTH * Math.cos(sweep),
  );
}

function angleForProgress(progress: number): number {
  const radius =
    GROOVE_OUTER_RADIUS - (GROOVE_OUTER_RADIUS - GROOVE_INNER_RADIUS) * clamp(progress, 0, 1);
  return armAngleForRadius(radius);
}

function progressForAngle(angle: number): number {
  const radius = stylusRadiusAt(angle);
  return clamp(
    (GROOVE_OUTER_RADIUS - radius) / (GROOVE_OUTER_RADIUS - GROOVE_INNER_RADIUS),
    0,
    1,
  );
}

/** True while the stylus is on the record surface (grooves or its lead-in rim). */
function isOverRecord(angle: number): boolean {
  return angle >= ARM_INNER_ANGLE - 0.02 && angle <= ARM_EDGE_ANGLE + 0.02;
}

/** The arm may only swing between the inner-groove stop and the arm-rest stop. */
function clampArmAngle(angle: number): number {
  return clamp(angle, ARM_INNER_ANGLE, ARM_REST_ANGLE);
}

const REST_POINT = {
  x: PIVOT.x + REST_CONTACT * Math.cos(ARM_REST_ANGLE / DEG),
  y: PIVOT.y + REST_CONTACT * Math.sin(ARM_REST_ANGLE / DEG),
};

const uid = useId();
const baseFill = `url(#${uid}-base)`;
const restFill = `url(#${uid}-rest)`;
const tubeFill = `url(#${uid}-tube)`;
const weightFill = `url(#${uid}-weight)`;
const hubFill = `url(#${uid}-hub)`;
const headFill = `url(#${uid}-head)`;
const chromeFill = `url(#${uid}-chrome)`;

/* ---------- model-derived flags and labels ---------- */

const hasRelease = computed(() => props.model.release !== null);
const canInteract = computed(() => props.interactive !== false);
const isPlaying = computed(() => props.model.status === 'playing');
const isLoading = computed(() => props.model.status === 'loading');
/**
 * The arm is grabbable while a record is on the platter and settled. While the
 * engine is still loading we keep the arm parked: the shell ignores a cue in
 * that window, so accepting a drop here would only make the needle snap back.
 */
const canCue = computed(() => canInteract.value && hasRelease.value && !isLoading.value);

const releaseTitle = computed(() => props.model.release?.title ?? '');
const releaseArtist = computed(() => props.model.release?.artist ?? '');

const machineLabel = computed(() => {
  if (!hasRelease.value) return '经典黑胶唱机，转盘空着，等待唱片';
  return `经典黑胶唱机，唱盘上是《${releaseTitle.value.trim() || '未命名唱片'}》`;
});

/* ---------- record progress and the needle ---------- */

/**
 * Locally lowered needle. False while parked, while the user is holding the
 * arm, and after the program has ended; set by a successful drop, or synced
 * from the model when status turns to 'playing' on its own.
 */
const needleOnRecord = ref(false);

function programProgress(): number {
  const total = props.model.programDurationMs;
  if (!Number.isFinite(total) || total <= 0) return 0;
  const position = Number.isFinite(props.model.programPositionMs) ? props.model.programPositionMs : 0;
  return clamp(position / total, 0, 1);
}

/** Where the arm prefers to be when the user is not holding it. */
const parkedAngle = computed(() => {
  if (!hasRelease.value || !needleOnRecord.value) return ARM_REST_ANGLE;
  return angleForProgress(programProgress());
});

const dragging = ref(false);
const dragAngle = ref<number | null>(null);

const armAngle = computed(() =>
  dragging.value && dragAngle.value !== null ? dragAngle.value : parkedAngle.value,
);

/** Headshell sits a hair off the surface whenever the stylus is not tracking. */
const needleLifted = computed(() => dragging.value || !needleOnRecord.value);

const armStyle = computed<CSSProperties>(() => ({
  transform: `rotate(${armAngle.value.toFixed(3)}deg)`,
}));
const armArtViewBox = `${ARM_ART.left} ${ARM_ART.top} ${ARM_ART.width} ${ARM_ART.height}`;

const geometryStyle = computed<CSSProperties>(() => ({
  '--platter-x': `${PLATTER.x}px`,
  '--platter-y': `${PLATTER.y}px`,
  '--platter-r': `${PLATTER.r}px`,
  '--record-r': `${RECORD_RADIUS}px`,
  '--label-r': `${LABEL_RADIUS}px`,
  '--pivot-x': `${PIVOT.x}px`,
  '--pivot-y': `${PIVOT.y}px`,
  '--arm-art-left': `${ARM_ART.left}px`,
  '--arm-art-top': `${ARM_ART.top}px`,
  '--arm-art-width': `${ARM_ART.width}px`,
  '--arm-art-height': `${ARM_ART.height}px`,
}));

/* ---------- platter spin: one rAF loop, only while there is motion ---------- */

const spinAngle = ref(0);
const spinStyle = computed<CSSProperties>(() => ({
  transform: `rotate(${spinAngle.value.toFixed(2)}deg)`,
}));
let spinFrameId: number | null = null;
let spinLastFrame = 0;
let spinVelocity = 0; // degrees per second

/** Spin only while the deck reports playing and the user is not lifting the arm. */
const spinTarget = computed(() =>
  isPlaying.value && hasRelease.value && !dragging.value ? SPIN_SPEED : 0,
);

function spinFrame(now: number): void {
  spinFrameId = null;
  const dt = spinLastFrame === 0 ? 0 : Math.min((now - spinLastFrame) / 1000, 0.05);
  spinLastFrame = now;

  const target = spinTarget.value;
  // Direct-drive deck: brisk spin-up, a longer inertial coast when the motor cuts.
  const tau = target > spinVelocity ? 0.36 : 0.46;
  spinVelocity += (target - spinVelocity) * (1 - Math.exp(-dt / tau));
  if (target === 0 && Math.abs(spinVelocity) < 0.5) spinVelocity = 0;

  if (spinVelocity !== 0) {
    spinAngle.value = (spinAngle.value + spinVelocity * dt) % 360;
  }

  if (target > 0 || spinVelocity !== 0) {
    spinFrameId = requestAnimationFrame(spinFrame);
  } else {
    spinLastFrame = 0;
  }
}

function ensureSpinLoop(): void {
  if (spinFrameId !== null) return;
  spinLastFrame = 0;
  spinFrameId = requestAnimationFrame(spinFrame);
}

/* ---------- pointers ---------- */

const machineRef = ref<HTMLElement | null>(null);
const rotorRef = ref<HTMLElement | null>(null);
const hitRef = ref<HTMLButtonElement | null>(null);

let activePointerId: number | null = null;
let lastPointerAngle = 0;
/** Set when the pointer came too close to the pivot to read a stable angle. */
let pointerLost = false;

/**
 * Direction from the pivot to the pointer, in the same clockwise-positive
 * degrees as the arm angles. Client pixels are mapped through the machine's
 * bounding rect so the deck keeps working if the host scales it. Returns null
 * near the pivot, where tiny movements swing the angle wildly.
 */
function samplePointer(clientX: number, clientY: number): number | null {
  const machine = machineRef.value;
  if (!machine) return null;
  const rect = machine.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return null;
  const x = ((clientX - rect.left) / rect.width) * MACHINE.width;
  const y = ((clientY - rect.top) / rect.height) * MACHINE.height;
  const dx = x - PIVOT.x;
  const dy = y - PIVOT.y;
  if (Math.hypot(dx, dy) < 12) return null;
  return normalizeAngle(Math.atan2(dy, dx) * DEG);
}

/** Signed shortest turn from one pointer direction to another, in (−180, 180]. */
function shortestDelta(from: number, to: number): number {
  let delta = (to - from) % 360;
  if (delta > 180) delta -= 360;
  else if (delta < -180) delta += 360;
  return delta;
}

/** Feed a pointer sample into the relative arm rotation. */
function trackPointer(clientX: number, clientY: number): void {
  const angle = samplePointer(clientX, clientY);
  if (angle === null) {
    pointerLost = true;
    return;
  }
  if (pointerLost) {
    // Re-anchor after a trip across the pivot: do not let one huge delta slam
    // the arm into a stop.
    pointerLost = false;
    lastPointerAngle = angle;
    return;
  }
  const current = dragAngle.value ?? ARM_REST_ANGLE;
  dragAngle.value = clampArmAngle(current + shortestDelta(lastPointerAngle, angle));
  lastPointerAngle = angle;
}

/**
 * The arm's current on-screen rotation. CSS transitions may be mid-flight, so
 * read the rendered matrix instead of the target angle; this lets a grab take
 * over exactly where the arm visually is.
 */
function readRenderedArmAngle(): number {
  const fallback = armAngle.value;
  const node = rotorRef.value;
  if (!node) return fallback;
  const transform = window.getComputedStyle(node).transform;
  if (!transform || transform === 'none') return fallback;
  try {
    const matrix = new DOMMatrixReadOnly(transform);
    const rendered = normalizeAngle(Math.atan2(matrix.b, matrix.a) * DEG);
    return Number.isFinite(rendered) ? rendered : fallback;
  } catch {
    return fallback;
  }
}

function handleWindowPointerMove(event: PointerEvent): void {
  if (!dragging.value || event.pointerId !== activePointerId) return;
  trackPointer(event.clientX, event.clientY);
}

function handleWindowPointerUp(event: PointerEvent): void {
  if (!dragging.value || event.pointerId !== activePointerId) return;
  // The release position is the last sample of the gesture; honour it.
  trackPointer(event.clientX, event.clientY);
  finishDrag(true);
}

function handleWindowPointerCancel(event: PointerEvent): void {
  if (!dragging.value || event.pointerId !== activePointerId) return;
  finishDrag(false);
}

function removeDragListeners(): void {
  window.removeEventListener('pointermove', handleWindowPointerMove);
  window.removeEventListener('pointerup', handleWindowPointerUp);
  window.removeEventListener('pointercancel', handleWindowPointerCancel);
}

/**
 * End the gesture. commit = true is a release: a stylus over the record emits
 * needle-drop(progress), anything else parks the arm. commit = false is a
 * cancel (pointercancel / lost capture): the needle is considered lifted and
 * the arm returns to rest without cueing.
 */
function finishDrag(commit: boolean): void {
  if (!dragging.value) return;
  const pointerId = activePointerId;
  const angle = clampArmAngle(dragAngle.value ?? ARM_REST_ANGLE);

  dragging.value = false;
  dragAngle.value = null;
  activePointerId = null;
  pointerLost = false;
  removeDragListeners();

  if (pointerId !== null) {
    const hit = hitRef.value;
    try {
      if (hit && hit.hasPointerCapture(pointerId)) hit.releasePointerCapture(pointerId);
    } catch {
      // Capture may already be gone (pointercancel).
    }
  }

  if (commit && hasRelease.value && isOverRecord(angle)) {
    needleOnRecord.value = true;
    emit('needle-drop', progressForAngle(angle));
  } else {
    needleOnRecord.value = false;
  }
}

function abortDrag(): void {
  if (dragging.value) finishDrag(false);
}

function onArmLostPointerCapture(event: PointerEvent): void {
  if (!dragging.value || event.pointerId !== activePointerId) return;
  finishDrag(false);
}

function onArmPointerDown(event: PointerEvent): void {
  if (!canCue.value || dragging.value) return;
  if (!event.isPrimary) return;
  if (event.pointerType === 'mouse' && event.button !== 0) return;

  const pointerAngle = samplePointer(event.clientX, event.clientY);
  if (pointerAngle === null) return;

  event.preventDefault();

  activePointerId = event.pointerId;
  lastPointerAngle = pointerAngle;
  pointerLost = false;
  dragAngle.value = clampArmAngle(readRenderedArmAngle());
  dragging.value = true;
  needleOnRecord.value = false;

  // Grabbing the arm lifts the stylus: the app pauses playback.
  emit('needle-lift');

  const hit = hitRef.value;
  if (hit) {
    hit.focus({ preventScroll: true });
    try {
      hit.setPointerCapture(event.pointerId);
    } catch {
      // Capture is an optimisation; the window listeners still finish the drag.
    }
  }
  window.addEventListener('pointermove', handleWindowPointerMove);
  window.addEventListener('pointerup', handleWindowPointerUp);
  window.addEventListener('pointercancel', handleWindowPointerCancel);
}

/* ---------- keep the local needle in step with the model ---------- */

watch(
  () => [props.model.release?.id ?? null, props.model.status] as const,
  ([releaseId, status], previous) => {
    const previousReleaseId = previous ? previous[0] : null;

    if (releaseId !== previousReleaseId) {
      // A new record (or an eject) always starts with the arm parked. If the
      // shell auto-plays the freshly dropped record, the next 'playing' tick
      // (or this one, when status is already playing) lowers the needle at the
      // current program position.
      if (dragging.value) abortDrag();
      needleOnRecord.value = status === 'playing';
      return;
    }

    if (releaseId === null) {
      needleOnRecord.value = false;
      return;
    }

    if (status === 'playing') {
      // Started externally (auto-play, replay, another transport): follow it.
      needleOnRecord.value = true;
    } else if (status === 'ended') {
      // Program over: lift the needle and let the arm walk home.
      needleOnRecord.value = false;
    }
    // 'paused', 'loading', 'idle', 'scanning', 'error': wherever the needle
    // currently is, it stays there. Pausing during a drag is ignored until the
    // release because dragging renders dragAngle instead of parkedAngle.
  },
  { immediate: true },
);

watch(canCue, (usable) => {
  if (!usable && dragging.value) abortDrag();
});

watch(spinTarget, (target) => {
  if (target > 0) ensureSpinLoop();
});

onMounted(() => {
  if (spinTarget.value > 0) ensureSpinLoop();
});

onBeforeUnmount(() => {
  // Release any active pointer capture, drop window listeners, stop the loop.
  abortDrag();
  removeDragListeners();
  spinVelocity = 0;
  if (spinFrameId !== null) {
    cancelAnimationFrame(spinFrameId);
    spinFrameId = null;
  }
});
</script>

<template>
  <div class="classic-vinyl">
    <div
      ref="machineRef"
      class="machine"
      :class="{ 'is-playing': isPlaying }"
      :style="geometryStyle"
      role="group"
      :aria-label="machineLabel"
    >
      <!-- Machined aluminium platter rim with its strobe ring; record or mat on top. -->
      <div class="platter" aria-hidden="true">
        <span class="strobe-ring"></span>

        <div v-if="hasRelease" class="record">
          <div class="record-spin" :style="spinStyle">
            <span class="record-grooves"></span>
            <span class="record-label">
              <CoverArt
                :src="model.release?.coverUrl ?? ''"
                :title="releaseTitle"
                :artist="releaseArtist"
              />
            </span>
          </div>
          <span class="record-sheen"></span>
          <span class="spindle"></span>
        </div>

        <div v-else class="mat">
          <span class="mat-surface"></span>
          <span class="spindle"></span>
        </div>
      </div>

      <!-- Static tonearm hardware: gimbal mount and the rest cradle at the top right. -->
      <svg class="arm-static" viewBox="0 0 372 218" aria-hidden="true" focusable="false">
        <defs>
          <radialGradient :id="`${uid}-base`" cx="0.35" cy="0.28" r="0.85">
            <stop offset="0" stop-color="#bcc2c5" />
            <stop offset="0.32" stop-color="#7c8387" />
            <stop offset="0.68" stop-color="#3a3f43" />
            <stop offset="1" stop-color="#101214" />
          </radialGradient>
          <linearGradient :id="`${uid}-rest`" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#f4f6f7" />
            <stop offset="0.35" stop-color="#b6bcc0" />
            <stop offset="0.6" stop-color="#5f6569" />
            <stop offset="0.82" stop-color="#cfd4d7" />
            <stop offset="1" stop-color="#4a5054" />
          </linearGradient>
        </defs>

        <g :transform="`translate(${PIVOT.x} ${PIVOT.y})`">
          <ellipse cx="2.4" cy="3.8" rx="20" ry="19.2" fill="rgba(0, 0, 0, 0.42)" />
          <circle r="17.4" :fill="baseFill" />
          <circle r="17.4" fill="none" stroke="rgba(3, 5, 7, 0.7)" stroke-width="0.9" />
          <circle r="15.2" fill="none" stroke="rgba(255, 255, 255, 0.2)" stroke-width="0.7" />
          <circle
            r="13.8"
            fill="none"
            stroke="rgba(0, 0, 0, 0.55)"
            stroke-width="1.1"
            stroke-dasharray="1.1 2.6"
          />
          <circle r="11.2" fill="#0b0d0f" />
          <circle r="11.2" fill="none" stroke="rgba(255, 255, 255, 0.1)" stroke-width="0.6" />
          <g>
            <circle cx="0" cy="-13.6" r="1.05" fill="#cdd2d5" />
            <circle cx="11.8" cy="6.8" r="1.05" fill="#c3c8cb" />
            <circle cx="-11.8" cy="6.8" r="1.05" fill="#c3c8cb" />
          </g>
        </g>

        <g :transform="`translate(${REST_POINT.x.toFixed(2)} ${REST_POINT.y.toFixed(2)}) rotate(${ARM_REST_ANGLE})`">
          <ellipse cx="1.4" cy="2.4" rx="8.6" ry="7.8" fill="rgba(0, 0, 0, 0.4)" />
          <circle r="7.4" :fill="baseFill" />
          <circle r="7.4" fill="none" stroke="rgba(3, 5, 7, 0.65)" stroke-width="0.7" />
          <path
            d="M -1.6 -5.2 L -8 -5.2 Q -9.8 -5.2 -9.8 -3.4 L -10 3.4 Q -10 5.2 -8.2 5.2 L -1.6 5.2"
            fill="none"
            :stroke="restFill"
            stroke-width="2.3"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
          <circle cx="-9.9" cy="0" r="1.5" fill="#1a1d20" />
        </g>
      </svg>

      <!--
        The rotating arm. Local coordinates: pivot at (0,0), tube along +x, the
        stylus tip exactly at (ARM_LENGTH, 0) so the math above stays true.
      -->
      <div
        ref="rotorRef"
        class="arm-rotor"
        :class="{ 'is-lifted': needleLifted, 'is-dragging': dragging }"
        :style="armStyle"
        aria-hidden="true"
      >
        <svg class="arm-art" :viewBox="armArtViewBox" focusable="false">
          <defs>
            <linearGradient :id="`${uid}-tube`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#fafcfd" />
              <stop offset="0.24" stop-color="#c8cdd0" />
              <stop offset="0.5" stop-color="#7b8286" />
              <stop offset="0.72" stop-color="#b9bec1" />
              <stop offset="1" stop-color="#474d51" />
            </linearGradient>
            <linearGradient :id="`${uid}-weight`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#5c6266" />
              <stop offset="0.2" stop-color="#33383c" />
              <stop offset="0.55" stop-color="#15181b" />
              <stop offset="0.82" stop-color="#2a2f33" />
              <stop offset="1" stop-color="#090b0c" />
            </linearGradient>
            <radialGradient :id="`${uid}-hub`" cx="0.34" cy="0.28" r="0.86">
              <stop offset="0" stop-color="#f7f9fa" />
              <stop offset="0.38" stop-color="#b4babd" />
              <stop offset="0.76" stop-color="#545a5e" />
              <stop offset="1" stop-color="#181b1e" />
            </radialGradient>
            <linearGradient :id="`${uid}-head`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#5a6064" />
              <stop offset="0.24" stop-color="#30353a" />
              <stop offset="0.62" stop-color="#14171a" />
              <stop offset="1" stop-color="#08090b" />
            </linearGradient>
            <linearGradient :id="`${uid}-chrome`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#fbfcfc" />
              <stop offset="0.4" stop-color="#c2c7ca" />
              <stop offset="0.62" stop-color="#6e7478" />
              <stop offset="0.84" stop-color="#c7cccf" />
              <stop offset="1" stop-color="#4c5256" />
            </linearGradient>
            <filter :id="`${uid}-blur`" x="-20%" y="-80%" width="140%" height="260%">
              <feGaussianBlur stdDeviation="1.6" />
            </filter>
          </defs>

          <!-- Soft shadow thrown onto the plinth and the record. -->
          <g
            class="arm-shadow"
            :filter="`url(#${uid}-blur)`"
            fill="rgba(0, 0, 0, 0.5)"
            transform="translate(1.4 2.6)"
          >
            <rect x="-70" y="-10" width="34" height="20" rx="4" />
            <rect x="-34" y="-2.4" width="140" height="4.8" rx="2.4" />
            <rect x="94" y="-8" width="36" height="16" rx="4.5" />
          </g>

          <!-- Counterweight on its stub behind the pivot. -->
          <g class="arm-weight">
            <rect x="-41" y="-2.9" width="43" height="5.8" rx="2.9" :fill="tubeFill" />
            <rect x="-69" y="-10.5" width="31" height="21" rx="3.6" :fill="weightFill" />
            <g stroke="rgba(255, 255, 255, 0.11)" stroke-width="0.9">
              <line x1="-64" y1="-9.8" x2="-64" y2="9.8" />
              <line x1="-60" y1="-10.4" x2="-60" y2="10.4" />
              <line x1="-56" y1="-10.4" x2="-56" y2="10.4" />
              <line x1="-52" y1="-10.4" x2="-52" y2="10.4" />
            </g>
            <rect x="-69" y="-7.6" width="27" height="2.2" rx="1.1" fill="rgba(255, 255, 255, 0.16)" />
            <rect x="-42" y="-11.3" width="3.2" height="22.6" rx="1.6" :fill="chromeFill" />
            <ellipse cx="-67.9" cy="0" rx="1.7" ry="10.2" fill="#0b0d0e" />
          </g>

          <!-- Tube, with a fine specular line and a tiny collar near the headshell. -->
          <g class="arm-tube">
            <rect x="-2" y="-2.7" width="106" height="5.4" rx="2.7" :fill="tubeFill" />
            <rect x="8" y="-1.6" width="92" height="0.95" rx="0.475" fill="rgba(255, 255, 255, 0.62)" />
            <circle cx="87" cy="0" r="3.4" :fill="hubFill" />
            <circle cx="87" cy="0" r="3.4" fill="none" stroke="rgba(0, 0, 0, 0.4)" stroke-width="0.5" />
          </g>

          <!-- Pivot hub. -->
          <g class="arm-hub">
            <circle r="9.2" :fill="hubFill" />
            <circle r="9.2" fill="none" stroke="rgba(3, 5, 7, 0.6)" stroke-width="0.8" />
            <circle r="3.4" fill="#121518" />
            <circle r="1.4" fill="#e3e7e9" />
            <path
              d="M -6.3 -5.1 A 8.1 8.1 0 0 1 2.2 -7.8"
              fill="none"
              stroke="rgba(255, 255, 255, 0.6)"
              stroke-width="1.2"
              stroke-linecap="round"
            />
          </g>

          <!-- Headshell, cartridge screws, cantilever and stylus. The whole front
               lifts a couple of pixels whenever the needle is not tracking. -->
          <g class="arm-front">
            <rect x="90" y="-4.9" width="9.5" height="9.8" rx="2.6" :fill="chromeFill" />
            <rect x="92" y="-8.3" width="31" height="16.6" rx="4.4" :fill="headFill" />
            <rect x="95.5" y="-6.1" width="23" height="2" rx="1" fill="rgba(255, 255, 255, 0.22)" />
            <rect
              x="103.5"
              y="-13"
              width="13.5"
              height="2.6"
              rx="1.3"
              :fill="chromeFill"
              transform="rotate(-4 103.5 -13)"
            />
            <circle cx="99.8" cy="-2.9" r="1.5" fill="#b9bec2" />
            <circle cx="99.8" cy="2.9" r="1.5" fill="#b9bec2" />
            <line x1="99" y1="-2.9" x2="100.6" y2="-2.9" stroke="#202428" stroke-width="0.7" />
            <line x1="99" y1="2.9" x2="100.6" y2="2.9" stroke="#202428" stroke-width="0.7" />
            <rect x="118.2" y="-5.8" width="3.2" height="11.6" rx="1.6" :fill="chromeFill" />
            <line
              x1="117.8"
              y1="3.6"
              :x2="ARM_LENGTH - 1.2"
              :y2="0.7"
              stroke="#cfc7b6"
              stroke-width="1.35"
              stroke-linecap="round"
            />
            <circle :cx="ARM_LENGTH" cy="0" r="1.75" fill="#f4ecdc" />
            <circle :cx="ARM_LENGTH" cy="0" r="3" fill="none" stroke="rgba(244, 236, 220, 0.25)" stroke-width="0.7" />
          </g>
        </svg>
      </div>

      <!-- Generous invisible grab strip that follows the arm. -->
      <button
        ref="hitRef"
        type="button"
        class="arm-hit"
        :class="{ 'is-grabbing': dragging }"
        :style="armStyle"
        :disabled="!canCue"
        aria-label="拖动唱臂落针"
        title="拖动唱臂落针"
        @pointerdown="onArmPointerDown"
        @lostpointercapture="onArmLostPointerCapture"
      ></button>

      <div class="badge" aria-hidden="true">
        <span
          class="power-led"
          :class="{
            'is-lit': isPlaying,
            'is-busy': isLoading,
            'is-ready': hasRelease && !isPlaying && !isLoading,
          }"
        ></span>
        <span class="badge-copy"><b>SPINDLE</b><i>DIRECT DRIVE</i></span>
      </div>
      <span class="speed-mark" aria-hidden="true">33⅓ RPM</span>
    </div>
  </div>
</template>

<style scoped>
.classic-vinyl {
  position: relative;
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  overflow: visible;
  color: #e9ecee;
  font-family: var(--font-sans);
  user-select: none;
  -webkit-user-select: none;
}

/* ---------- plinth ---------- */

.machine {
  position: relative;
  flex: none;
  width: 372px;
  height: 218px;
  border-radius: 18px;
  isolation: isolate;
  background:
    radial-gradient(120% 115% at 12% 0%, rgba(255, 255, 255, 0.1), transparent 46%),
    radial-gradient(90% 110% at 96% 100%, rgba(0, 0, 0, 0.32), transparent 56%),
    linear-gradient(154deg, #272c30 0%, #191d20 42%, #0e1113 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.24),
    inset 1px 0 0 rgba(255, 255, 255, 0.06),
    inset 0 0 0 1px rgba(0, 0, 0, 0.62),
    inset 0 -3px 5px rgba(0, 0, 0, 0.55),
    0 1px 0 rgba(255, 255, 255, 0.05),
    0 12px 18px -8px rgba(0, 0, 0, 0.72),
    0 3px 6px rgba(0, 0, 0, 0.42);
}

.machine::before {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 0;
  border-radius: inherit;
  pointer-events: none;
  background:
    url('/textures/brushed.png') center / 372px 218px,
    url('/textures/grain.png') center / 256px 256px;
  background-blend-mode: soft-light, soft-light;
  opacity: 0.17;
}

.machine::after {
  content: '';
  position: absolute;
  inset: 5px;
  z-index: 0;
  border-radius: 13px;
  pointer-events: none;
  border: 1px solid rgba(255, 255, 255, 0.055);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.04),
    0 1px 0 rgba(0, 0, 0, 0.32);
}

/* ---------- machined platter ---------- */

.platter {
  position: absolute;
  left: calc(var(--platter-x) - var(--platter-r));
  top: calc(var(--platter-y) - var(--platter-r));
  width: calc(var(--platter-r) * 2);
  height: calc(var(--platter-r) * 2);
  z-index: 1;
  border-radius: 50%;
  pointer-events: none;
  background:
    radial-gradient(circle at 32% 24%, rgba(255, 255, 255, 0.5), transparent 36%),
    conic-gradient(
      from 214deg,
      #868c90,
      #d2d7da 36deg,
      #8a9094 74deg,
      #e9eced 112deg,
      #858b8f 150deg,
      #d9dddf 190deg,
      #878d91 228deg,
      #e3e7e9 268deg,
      #8d9397 306deg,
      #868c90 360deg
    );
  box-shadow:
    0 0 0 5px #07090a,
    0 0 0 6px rgba(255, 255, 255, 0.09),
    0 6px 10px 2px rgba(0, 0, 0, 0.5),
    inset 0 1.4px 1px rgba(255, 255, 255, 0.5),
    inset 0 -4px 7px rgba(0, 0, 0, 0.42);
}

.strobe-ring {
  position: absolute;
  inset: 2px;
  border-radius: 50%;
  opacity: 0.44;
  background: repeating-conic-gradient(
    from 0deg,
    rgba(250, 252, 253, 0.92) 0deg 0.9deg,
    transparent 0.9deg 2.7deg
  );
  -webkit-mask: radial-gradient(
    farthest-side,
    transparent calc(100% - 4.5px),
    #000 calc(100% - 4.5px) calc(100% - 1px),
    transparent calc(100% - 0.5px)
  );
  mask: radial-gradient(
    farthest-side,
    transparent calc(100% - 4.5px),
    #000 calc(100% - 4.5px) calc(100% - 1px),
    transparent calc(100% - 0.5px)
  );
  transition: opacity 320ms ease;
}

.machine.is-playing .strobe-ring {
  opacity: 0.78;
}

/* ---------- record and label ---------- */

.record {
  position: absolute;
  inset: calc(var(--platter-r) - var(--record-r));
  border-radius: 50%;
  overflow: hidden;
  background: radial-gradient(circle at 50% 50%, #1b1917 0%, #0b0a0a 34%, #121110 60%, #050505 100%);
  box-shadow:
    0 1.5px 3px rgba(0, 0, 0, 0.6),
    inset 0 0 0 0.8px rgba(255, 255, 255, 0.06);
}

.record-spin {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  will-change: transform;
}

.record-grooves {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: url('/textures/vinyl-grooves.png') center / cover no-repeat;
  opacity: 0.9;
}

.record-label {
  position: absolute;
  left: 50%;
  top: 50%;
  width: calc(var(--label-r) * 2);
  height: calc(var(--label-r) * 2);
  margin: calc(var(--label-r) * -1) 0 0 calc(var(--label-r) * -1);
  border-radius: 50%;
  overflow: hidden;
  background: #d8c8ab;
  box-shadow:
    0 0 0 1.6px rgba(9, 8, 7, 0.82),
    0 0 0 2.6px rgba(236, 224, 202, 0.34),
    0 1px 2px rgba(0, 0, 0, 0.55);
}

.record-label :deep(.cover-art) {
  width: 100%;
  height: 100%;
  border-radius: 50%;
  transform: scale(1.06);
}

/* A printed ring inside the label edge keeps the cover reading as a record label. */
.record-label::after {
  content: '';
  position: absolute;
  inset: 2.4px;
  z-index: 2;
  border-radius: 50%;
  border: 1px solid rgba(246, 236, 216, 0.42);
  pointer-events: none;
}

.record-sheen {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  pointer-events: none;
  background: conic-gradient(
    from 25deg,
    transparent 0deg,
    rgba(255, 255, 255, 0.1) 26deg,
    transparent 50deg,
    transparent 145deg,
    rgba(255, 255, 255, 0.07) 168deg,
    transparent 196deg,
    transparent 360deg
  );
  mix-blend-mode: screen;
}

.spindle {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 3;
  width: 8px;
  height: 8px;
  margin: -4px 0 0 -4px;
  border-radius: 50%;
  background: radial-gradient(
    circle at 35% 30%,
    #fffdf8 0 14%,
    #c9c5bc 40%,
    #74716c 70%,
    #282522 100%
  );
  box-shadow:
    0 1px 2px rgba(0, 0, 0, 0.7),
    0 0 0 1px rgba(15, 12, 10, 0.8);
}

/* ---------- empty platter: bare rubber mat ---------- */

.mat {
  position: absolute;
  inset: calc(var(--platter-r) - var(--record-r) - 2px);
  border-radius: 50%;
  overflow: hidden;
  background: radial-gradient(circle at 38% 30%, #34383b, #1d2023 55%, #0f1113 100%);
  box-shadow:
    0 1px 5px rgba(0, 0, 0, 0.5),
    inset 0 0 18px rgba(0, 0, 0, 0.55),
    inset 0 0 0 1px rgba(255, 255, 255, 0.05);
}

.mat-surface {
  position: absolute;
  inset: 8%;
  border-radius: 50%;
  background: repeating-radial-gradient(
    circle at 50% 50%,
    transparent 0 2.2px,
    rgba(255, 255, 255, 0.045) 2.2px 2.8px
  );
}

.mat::after {
  content: '';
  position: absolute;
  inset: 30%;
  border-radius: 50%;
  border: 1px solid rgba(255, 255, 255, 0.08);
}

/* ---------- tonearm hardware (static part) ---------- */

.arm-static {
  position: absolute;
  inset: 0;
  z-index: 2;
  width: 100%;
  height: 100%;
  overflow: visible;
  pointer-events: none;
}

/* ---------- rotating arm ---------- */

.arm-rotor {
  position: absolute;
  left: var(--pivot-x);
  top: var(--pivot-y);
  z-index: 4;
  width: 0;
  height: 0;
  transform-origin: 0 0;
  pointer-events: none;
  transition: transform 620ms cubic-bezier(0.22, 0.8, 0.24, 1);
  will-change: transform;
}

.arm-rotor.is-dragging {
  transition: none;
}

.arm-art {
  position: absolute;
  left: var(--arm-art-left);
  top: var(--arm-art-top);
  width: var(--arm-art-width);
  height: var(--arm-art-height);
  overflow: visible;
}

.arm-front {
  transition: transform 240ms ease;
}

.arm-rotor.is-lifted .arm-front {
  transform: translateY(-2px);
}

.arm-rotor.is-lifted .arm-shadow {
  opacity: 0.62;
}

/* ---------- invisible grab strip (follows and matches the arm exactly) ---------- */

.arm-hit {
  position: absolute;
  left: calc(var(--pivot-x) - 24px);
  top: calc(var(--pivot-y) - 22px);
  z-index: 6;
  width: 166px;
  height: 44px;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 22px;
  background: transparent;
  color: transparent;
  cursor: grab;
  touch-action: none;
  -webkit-tap-highlight-color: transparent;
  transform-origin: 24px 22px;
  transition: transform 620ms cubic-bezier(0.22, 0.8, 0.24, 1);
  -webkit-appearance: none;
  appearance: none;
}

.arm-hit:disabled {
  cursor: default;
}

.arm-hit.is-grabbing {
  cursor: grabbing;
  transition: none;
}

.arm-hit:focus-visible {
  outline: 1.5px solid var(--orange-glow);
  outline-offset: 4px;
}

/* ---------- silkscreen and power LED ---------- */

.badge {
  position: absolute;
  left: 14px;
  top: 11px;
  z-index: 3;
  display: flex;
  align-items: center;
  gap: 5px;
  pointer-events: none;
}

.power-led {
  flex: none;
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #6d5a3f, #33291c 58%, #19140e);
  box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.6);
  transition: background 240ms ease, box-shadow 240ms ease;
}

.power-led.is-ready {
  background: radial-gradient(circle at 35% 30%, #ffe0b5 0 14%, #e08a4a 44%, #7d3212 100%);
  box-shadow: 0 0 4px rgba(230, 120, 60, 0.45);
}

.power-led.is-lit {
  background: radial-gradient(circle at 35% 30%, #fff3dc 0 16%, #ffb066 42%, #e65b33 70%, #7a2e11 100%);
  box-shadow:
    0 0 5px rgba(255, 150, 80, 0.9),
    0 0 11px rgba(230, 91, 51, 0.4);
}

.power-led.is-busy {
  background: radial-gradient(circle at 35% 30%, #ffe0b5 0 14%, #e08a4a 44%, #7d3212 100%);
  box-shadow: 0 0 4px rgba(230, 120, 60, 0.45);
  animation: spindle-light-breathe 0.9s ease-in-out infinite;
}

.badge-copy {
  display: flex;
  flex-direction: column;
  gap: 2.5px;
  line-height: 1;
}

.badge-copy b {
  font-family: var(--font-mono);
  font-size: 6px;
  font-weight: 700;
  letter-spacing: 0.22em;
  color: rgba(232, 235, 238, 0.62);
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.6);
  white-space: nowrap;
}

.badge-copy i {
  font-family: var(--font-mono);
  font-size: 4.2px;
  font-style: normal;
  letter-spacing: 0.25em;
  color: rgba(200, 205, 210, 0.35);
  white-space: nowrap;
}

.speed-mark {
  position: absolute;
  left: 14px;
  bottom: 8px;
  z-index: 3;
  font-family: var(--font-mono);
  font-size: 4.6px;
  letter-spacing: 0.2em;
  color: rgba(205, 210, 214, 0.36);
  pointer-events: none;
  white-space: nowrap;
}

@media (prefers-reduced-motion: reduce) {
  .arm-rotor,
  .arm-hit,
  .arm-front,
  .power-led,
  .strobe-ring {
    transition: none;
  }

  .power-led.is-busy {
    animation: none;
  }
}
</style>
