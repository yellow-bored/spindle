<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { DeckEmits, SkinDeckProps } from '../../../skins/types';

const props = defineProps<SkinDeckProps>();
const emit = defineEmits<DeckEmits>();

/* -------------------------------------------------------------------------- */
/* Model-derived state                                                        */
/* -------------------------------------------------------------------------- */

const hasRelease = computed(() => props.model.release !== null);
const hasTracks = computed(() => props.model.release !== null && props.model.trackCount > 0);
const isInteractive = computed(() => props.interactive !== false);
const isLoading = computed(() => props.model.status === 'loading');
const isPlaying = computed(() => props.model.status === 'playing');
const isPaused = computed(() => props.model.status === 'paused');
const isScanning = computed(() => props.model.status === 'scanning');
const scanBackward = computed(() => isScanning.value && props.model.scanDirection < 0);
const scanForward = computed(() => isScanning.value && props.model.scanDirection > 0);

const canPlay = computed(() => isInteractive.value && hasRelease.value && !isLoading.value);
const canScan = computed(
  () =>
    isInteractive.value &&
    hasRelease.value &&
    ['playing', 'paused', 'scanning', 'ended'].includes(props.model.status),
);
/** PAUSE is a toggle: while paused it resumes, otherwise it sends `pause`. */
const canPause = computed(
  () =>
    isInteractive.value &&
    hasRelease.value &&
    ['playing', 'paused', 'scanning'].includes(props.model.status),
);
const canEject = computed(() => isInteractive.value && hasRelease.value);
const canBrowse = computed(() => isInteractive.value && hasTracks.value);

const releaseTitle = computed(() => (props.model.release?.title ?? '').trim() || 'Untitled release');
const releaseArtist = computed(() => (props.model.release?.artist ?? '').trim() || 'Unknown artist');
const coverSrc = computed(
  () => props.model.release?.coverUrl || props.model.release?.coverRemote || '',
);
const trackNumber = computed(() => (hasTracks.value ? pad2(currentTrackNumber()) : '--'));
const trackTitle = computed(
  () => props.model.track?.title?.trim() || (hasRelease.value ? 'No track' : 'No tape'),
);
const trackCountText = computed(() =>
  hasTracks.value ? `${pad2(currentTrackNumber())}/${pad2(props.model.trackCount)}` : '--/--',
);

const modeText = computed(() => {
  switch (props.model.status) {
    case 'playing':
      return props.model.buffering ? 'BUFFER' : 'PLAY';
    case 'paused':
      return 'PAUSE';
    case 'scanning':
      return props.model.scanDirection < 0
        ? 'SCAN <<'
        : props.model.scanDirection > 0
          ? 'SCAN >>'
          : 'SCAN';
    case 'loading':
      return 'LOAD';
    case 'ended':
      return 'END';
    case 'error':
      return 'ERROR';
    case 'idle':
    default:
      return 'STANDBY';
  }
});

const trackTimeText = computed(() => (hasTracks.value ? clock(props.model.trackPositionMs) : '--:--'));
const trackTotalText = computed(() => (hasTracks.value ? clock(props.model.trackDurationMs) : '--:--'));
const programText = computed(() =>
  hasTracks.value
    ? `${clock(props.model.programPositionMs)} / ${clock(props.model.programDurationMs)}`
    : '--:-- / --:--',
);

const readoutLabel = computed(() => {
  if (!hasRelease.value) return 'Studio 77 tape deck. No cassette loaded.';
  const parts: string[] = [];
  parts.push(
    hasTracks.value
      ? `track ${currentTrackNumber()} of ${props.model.trackCount}`
      : 'no tracks',
  );
  if (hasTracks.value) {
    parts.push(`${trackTimeText.value} of ${trackTotalText.value}`);
    parts.push(
      `program ${clock(props.model.programPositionMs)} of ${clock(props.model.programDurationMs)}`,
    );
  }
  parts.push(modeText.value.toLowerCase());
  return `Studio 77 tape deck: ${parts.join(', ')}.`;
});

const counterDigits = computed(() => {
  const position = Number.isFinite(props.model.programPositionMs)
    ? Math.max(0, props.model.programPositionMs)
    : 0;
  const ticks = hasRelease.value ? Math.floor((position / 1000) * 1.6) % 10000 : 0;
  return String(ticks).padStart(4, '0').split('');
});

const tapeLampLit = computed(() => hasRelease.value);
const lampBusy = computed(() => isLoading.value || props.model.buffering);
const powerLampLit = true;

/* -------------------------------------------------------------------------- */
/* Formatting helpers                                                         */
/* -------------------------------------------------------------------------- */

function pad2(value: number): string {
  const safe = Number.isFinite(value) ? Math.max(0, Math.floor(value)) : 0;
  return String(safe).padStart(2, '0');
}

function clock(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return '0:00';
  const totalSeconds = Math.floor(ms / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  if (hours > 0) return `${hours}:${pad2(minutes)}:${pad2(seconds)}`;
  return `${minutes}:${pad2(seconds)}`;
}

function currentTrackNumber(): number {
  if (!hasTracks.value) return 0;
  return Math.min(Math.max(props.model.trackIndex + 1, 1), props.model.trackCount);
}

/* -------------------------------------------------------------------------- */
/* Analog VU meter geometry (SVG viewBox is 160 x 100)                        */
/* -------------------------------------------------------------------------- */

interface VuMark {
  value: number;
  angle: number;
  label: string;
}

const VU_MARKS: VuMark[] = [
  { value: -20, angle: -48, label: '−20' },
  { value: -10, angle: -36, label: '−10' },
  { value: -7, angle: -27, label: '−7' },
  { value: -5, angle: -19, label: '−5' },
  { value: -3, angle: -10, label: '−3' },
  { value: -2, angle: -2, label: '−2' },
  { value: -1, angle: 6, label: '−1' },
  { value: 0, angle: 15, label: '0' },
  { value: 1, angle: 24, label: '+1' },
  { value: 2, angle: 33, label: '+2' },
  { value: 3, angle: 42, label: '+3' },
];
const VU_REST_ANGLE = -56;
const VU_ARC_START = -50;
const VU_ARC_END = 45;
const VU_PIVOT_X = 80;
const VU_PIVOT_Y = 92;
const VU_ARC_RADIUS = 89;

function vuAngle(value: number): number {
  if (value <= VU_MARKS[0].value) return VU_ARC_START;
  for (let index = 0; index < VU_MARKS.length - 1; index += 1) {
    const low = VU_MARKS[index];
    const high = VU_MARKS[index + 1];
    if (value <= high.value) {
      const span = high.value - low.value;
      const ratio = span > 0 ? (value - low.value) / span : 0;
      return low.angle + ratio * (high.angle - low.angle);
    }
  }
  return VU_MARKS[VU_MARKS.length - 1].angle;
}

function radial(angle: number, radius: number): { x: number; y: number } {
  const radians = (angle * Math.PI) / 180;
  return {
    x: VU_PIVOT_X + Math.sin(radians) * radius,
    y: VU_PIVOT_Y - Math.cos(radians) * radius,
  };
}

function arcPath(from: number, to: number, radius: number): string {
  const start = radial(from, radius);
  const end = radial(to, radius);
  return `M ${start.x.toFixed(2)} ${start.y.toFixed(2)} A ${radius} ${radius} 0 0 1 ${end.x.toFixed(2)} ${end.y.toFixed(2)}`;
}

interface VuTick {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  major: boolean;
  hot: boolean;
}

interface VuTextLabel {
  text: string;
  x: number;
  y: number;
  hot: boolean;
}

const VU_ARC = arcPath(VU_ARC_START, VU_ARC_END, VU_ARC_RADIUS);
const VU_ARC_HOT = arcPath(15, 44.5, VU_ARC_RADIUS);
const VU_PEAK_ANGLE = vuAngle(-1.2);

const VU_TICKS: VuTick[] = (() => {
  const labelled = new Set(VU_MARKS.map((mark) => mark.value));
  const ticks: VuTick[] = [];
  for (let value = -20; value <= 3; value += 1) {
    const major = labelled.has(value);
    const angle = vuAngle(value);
    const from = radial(angle, major ? 80 : 84);
    const to = radial(angle, VU_ARC_RADIUS);
    ticks.push({
      x1: from.x,
      y1: from.y,
      x2: to.x,
      y2: to.y,
      major,
      hot: value >= 0,
    });
  }
  return ticks;
})();

const VU_LABELS: VuTextLabel[] = VU_MARKS.map((mark) => {
  const point = radial(mark.angle, 72);
  return { text: mark.label, x: point.x, y: point.y, hot: mark.value >= 0 };
});

/* -------------------------------------------------------------------------- */
/* Output / balance knob scales                                               */
/* -------------------------------------------------------------------------- */

interface DialTick {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  major: boolean;
}

interface DialLabel {
  text: string;
  x: number;
  y: number;
}

const DIAL_TICKS: DialTick[] = (() => {
  const ticks: DialTick[] = [];
  for (let step = 0; step <= 10; step += 1) {
    const radians = ((-135 + step * 27) * Math.PI) / 180;
    const major = step === 0 || step === 5 || step === 10;
    const inner = major ? 44 : 46;
    ticks.push({
      x1: 50 + Math.sin(radians) * inner,
      y1: 50 - Math.cos(radians) * inner,
      x2: 50 + Math.sin(radians) * 49,
      y2: 50 - Math.cos(radians) * 49,
      major,
    });
  }
  return ticks;
})();

function dialLabels(low: string, middle: string, high: string): DialLabel[] {
  const radius = 40.5;
  const side = radius * Math.SQRT1_2;
  return [
    { text: low, x: 50 - side, y: 50 + side },
    { text: middle, x: 50, y: 50 - radius },
    { text: high, x: 50 + side, y: 50 + side },
  ];
}

const OUTPUT_LABELS = dialLabels('0', '5', '10');
const BALANCE_LABELS = dialLabels('L', '0', 'R');

/* -------------------------------------------------------------------------- */
/* Motion: reels + VU needles, driven by requestAnimationFrame                 */
/* -------------------------------------------------------------------------- */

const PLAY_REEL_SPEED = 130; // degrees per second
const SCAN_REEL_SPEED = 780;

const reelAngle = ref(0);
const vuLeftAngle = ref(VU_REST_ANGLE);
const vuRightAngle = ref(VU_REST_ANGLE);
const peakLeft = ref(false);
const peakRight = ref(false);

let frameId = 0;
let lastFrameTs = 0;
let motionPhase = 0;
let reelVelocity = 0;

const peakLampLit = computed(
  () => peakLeft.value || peakRight.value || props.model.status === 'error',
);

const reelStyle = computed(() => ({ transform: `rotate(${reelAngle.value.toFixed(2)}deg)` }));
const needleLeftStyle = computed(() => ({
  transform: `rotate(${vuLeftAngle.value.toFixed(2)}deg)`,
}));
const needleRightStyle = computed(() => ({
  transform: `rotate(${vuRightAngle.value.toFixed(2)}deg)`,
}));
const outputKnobStyle = computed(() => {
  const volume = Number.isFinite(props.model.volume)
    ? Math.min(1, Math.max(0, props.model.volume))
    : 0;
  return { transform: `rotate(${(-135 + volume * 270).toFixed(1)}deg)` };
});

const packSizes = computed(() => {
  const total = props.model.programDurationMs;
  const ratio =
    hasTracks.value && Number.isFinite(total) && total > 0
      ? Math.min(1, Math.max(0, props.model.programPositionMs / total))
      : 0;
  return { left: 34 + (1 - ratio) * 16, right: 34 + ratio * 16 };
});
const leftPackStyle = computed(() => ({
  width: `${packSizes.value.left.toFixed(1)}px`,
  height: `${packSizes.value.left.toFixed(1)}px`,
}));
const rightPackStyle = computed(() => ({
  width: `${packSizes.value.right.toFixed(1)}px`,
  height: `${packSizes.value.right.toFixed(1)}px`,
}));

/** Deterministic, audio-free "programme material" for the meters. */
function demoVu(seconds: number, offset: number): number {
  return (
    -7.1 +
    Math.sin(seconds * 1.63 + offset) * 4.9 +
    Math.sin(seconds * 4.17 + offset * 0.85 + 0.5) * 2.3 +
    Math.sin(seconds * 9.7 + offset * 1.9 + 1.2) * 1.15 +
    Math.sin(seconds * 16.4 + offset * 0.6 + 2.4) * 0.65
  );
}

function scanVu(seconds: number, offset: number): number {
  return (
    -13.2 +
    Math.sin(seconds * 11.2 + offset) * 1.7 +
    Math.sin(seconds * 24.5 + offset * 1.7) * 1.0
  );
}

function vuTargetAngle(seconds: number, offset: number): number {
  const status = props.model.status;
  if (status === 'playing') return vuAngle(demoVu(seconds, offset));
  if (status === 'scanning') return vuAngle(scanVu(seconds, offset));
  return VU_REST_ANGLE;
}

function animationFrame(timestamp: number): void {
  frameId = 0;
  const delta = lastFrameTs === 0 ? 16.7 : Math.min(64, timestamp - lastFrameTs);
  lastFrameTs = timestamp;

  const status = props.model.status;
  const moving = status === 'playing' || status === 'scanning';

  if (moving) {
    motionPhase += delta / 1000;
    const targetVelocity = status === 'scanning' ? SCAN_REEL_SPEED : PLAY_REEL_SPEED;
    reelVelocity += (targetVelocity - reelVelocity) * (1 - Math.exp(-delta / 220));
    reelAngle.value = (reelAngle.value + (reelVelocity * delta) / 1000) % 360;
  } else {
    reelVelocity = 0;
  }

  const blend = 1 - Math.exp(-delta / (moving ? 80 : 130));
  vuLeftAngle.value += (vuTargetAngle(motionPhase, 0) - vuLeftAngle.value) * blend;
  vuRightAngle.value += (vuTargetAngle(motionPhase, 1.85) - vuRightAngle.value) * blend;
  peakLeft.value = moving && vuLeftAngle.value > VU_PEAK_ANGLE;
  peakRight.value = moving && vuRightAngle.value > VU_PEAK_ANGLE;

  const settled =
    !moving &&
    Math.abs(vuLeftAngle.value - VU_REST_ANGLE) < 0.06 &&
    Math.abs(vuRightAngle.value - VU_REST_ANGLE) < 0.06;

  if (moving || !settled) {
    frameId = window.requestAnimationFrame(animationFrame);
  } else {
    vuLeftAngle.value = VU_REST_ANGLE;
    vuRightAngle.value = VU_REST_ANGLE;
    peakLeft.value = false;
    peakRight.value = false;
    reelVelocity = 0;
    lastFrameTs = 0;
  }
}

function ensureAnimation(): void {
  if (frameId !== 0) return;
  frameId = window.requestAnimationFrame(animationFrame);
}

watch(() => props.model.status, ensureAnimation, { immediate: true });

/* -------------------------------------------------------------------------- */
/* Hold-to-scan (REW / FF) with global release listeners                      */
/* -------------------------------------------------------------------------- */

let activeScanDirection: -1 | 0 | 1 = 0;
let scanPointerId: number | null = null;
let scanKey: string | null = null;

function onWindowPointerRelease(event: PointerEvent): void {
  if (scanPointerId !== null && event.pointerId === scanPointerId) endScan();
}

function onWindowKeyRelease(event: KeyboardEvent): void {
  if (scanKey !== null && event.key === scanKey) endScan();
}

function onWindowBlur(): void {
  endScan();
}

function attachScanListeners(): void {
  window.addEventListener('pointerup', onWindowPointerRelease);
  window.addEventListener('pointercancel', onWindowPointerRelease);
  window.addEventListener('keyup', onWindowKeyRelease);
  window.addEventListener('blur', onWindowBlur);
}

function detachScanListeners(): void {
  window.removeEventListener('pointerup', onWindowPointerRelease);
  window.removeEventListener('pointercancel', onWindowPointerRelease);
  window.removeEventListener('keyup', onWindowKeyRelease);
  window.removeEventListener('blur', onWindowBlur);
}

function endScan(): void {
  if (activeScanDirection === 0) return;
  activeScanDirection = 0;
  scanPointerId = null;
  scanKey = null;
  detachScanListeners();
  emit('scan-end');
}

function beginPointerScan(direction: -1 | 1, event: PointerEvent): void {
  if (!canScan.value || activeScanDirection !== 0) return;
  if (event.button !== 0) return;
  activeScanDirection = direction;
  scanPointerId = event.pointerId;
  scanKey = null;
  attachScanListeners();
  emit('scan-start', direction);
}

function beginKeyScan(direction: -1 | 1, event: KeyboardEvent): void {
  if (event.repeat || !canScan.value || activeScanDirection !== 0) return;
  activeScanDirection = direction;
  scanKey = event.key;
  scanPointerId = null;
  attachScanListeners();
  emit('scan-start', direction);
}

/* -------------------------------------------------------------------------- */
/* Intents                                                                    */
/* -------------------------------------------------------------------------- */

function pressPlay(): void {
  if (!canPlay.value) return;
  emit('toggle');
}

function pressPause(): void {
  if (!canPause.value) return;
  // The pause key is a toggle: it pauses a running tape, but resumes when the
  // deck is already latched in PAUSE. While a hold-to-scan is active it lets
  // the engine stop the scan without resuming.
  if (props.model.status === 'paused') emit('toggle');
  else emit('pause');
}

function pressEject(): void {
  if (!canEject.value) return;
  emit('eject');
}

function openTracks(): void {
  if (!canBrowse.value) return;
  emit('open-tracks');
}

onBeforeUnmount(() => {
  if (frameId !== 0) {
    window.cancelAnimationFrame(frameId);
    frameId = 0;
  }
  // A skin can be swapped away mid-hold; never leave the engine scanning.
  endScan();
});
</script>

<template>
  <div class="studio-shell">
    <section class="deck" aria-label="Studio 77 three-head cassette deck">
      <aside class="cheek cheek--left" aria-hidden="true"></aside>

      <div class="face">
        <i class="screw screw--tl" aria-hidden="true"></i>
        <i class="screw screw--tr" aria-hidden="true"></i>
        <i class="screw screw--bl" aria-hidden="true"></i>
        <i class="screw screw--br" aria-hidden="true"></i>

        <header class="face-head">
          <div class="brand">
            <svg class="brand-mark" viewBox="0 0 54 24" aria-hidden="true">
              <g fill="none" stroke="currentColor" stroke-width="2.1">
                <circle cx="13" cy="12" r="8.6" />
                <circle cx="37" cy="12" r="8.6" />
              </g>
              <g fill="currentColor">
                <circle cx="13" cy="12" r="2.2" />
                <circle cx="37" cy="12" r="2.2" />
              </g>
              <path
                d="M4.4 12h2.6M31.6 12h2.6M22.8 12h4.4"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linecap="round"
              />
            </svg>
            <span class="brand-name">STUDIO <b>77</b></span>
            <span class="brand-rule" aria-hidden="true"></span>
            <span class="brand-sub">SPINDLE<small>THREE HEAD CASSETTE DECK</small></span>
          </div>
          <div class="head-right">
            <span class="head-spec">3 HEAD · DUAL CAPSTAN · TYPE IV</span>
            <div class="lamps">
              <span class="lamp">
                <i class="led led--power" :class="{ 'is-on': powerLampLit }" aria-hidden="true"></i>
                POWER
              </span>
              <span class="lamp">
                <i
                  class="led led--tape"
                  :class="{ 'is-on': tapeLampLit, 'is-busy': lampBusy }"
                  aria-hidden="true"
                ></i>
                TAPE
              </span>
              <span class="lamp">
                <i class="led led--peak" :class="{ 'is-on': peakLampLit }" aria-hidden="true"></i>
                PEAK
              </span>
            </div>
          </div>
        </header>

        <main class="face-main">
          <div class="column column--left">
            <div class="vu-block" aria-hidden="true">
              <div class="vu-bezel">
                <div class="vu-face">
                  <svg class="vu-scale" viewBox="0 0 160 100">
                    <path class="vu-arc" :d="VU_ARC" />
                    <path class="vu-arc-hot" :d="VU_ARC_HOT" />
                    <line
                      v-for="(tick, index) in VU_TICKS"
                      :key="`vu-tick-${index}`"
                      class="vu-tick"
                      :class="{ 'is-major': tick.major, 'is-hot': tick.hot }"
                      :x1="tick.x1"
                      :y1="tick.y1"
                      :x2="tick.x2"
                      :y2="tick.y2"
                    />
                    <text
                      v-for="label in VU_LABELS"
                      :key="label.text"
                      class="vu-num"
                      :class="{ 'is-hot': label.hot }"
                      :x="label.x"
                      :y="label.y"
                      text-anchor="middle"
                      dominant-baseline="central"
                    >
                      {{ label.text }}
                    </text>
                  </svg>
                  <span class="vu-brand">SPINDLE</span>
                  <span class="vu-vu">VU</span>
                  <span class="vu-channel">L</span>
                  <span class="vu-peak" :class="{ 'is-lit': peakLeft }"><i></i>PEAK</span>
                  <span class="vu-needle" :style="needleLeftStyle"></span>
                  <span class="vu-pivot"></span>
                  <span class="vu-glass"></span>
                </div>
              </div>
              <span class="vu-caption">Left channel</span>
            </div>

            <div class="knob-block" aria-hidden="true">
              <div class="knob-dial">
                <svg class="knob-scale" viewBox="0 0 100 100">
                  <line
                    v-for="(tick, index) in DIAL_TICKS"
                    :key="`out-tick-${index}`"
                    class="knob-tick"
                    :class="{ 'is-major': tick.major }"
                    :x1="tick.x1"
                    :y1="tick.y1"
                    :x2="tick.x2"
                    :y2="tick.y2"
                  />
                  <text
                    v-for="label in OUTPUT_LABELS"
                    :key="label.text"
                    class="knob-label"
                    :x="label.x"
                    :y="label.y"
                    text-anchor="middle"
                    dominant-baseline="central"
                  >
                    {{ label.text }}
                  </text>
                </svg>
                <div class="knob">
                  <span class="knob-cap" :style="outputKnobStyle"><i class="knob-pointer"></i></span>
                </div>
              </div>
              <span class="knob-caption">Output level</span>
            </div>
          </div>

          <div class="well" :class="{ 'is-open': !hasRelease }">
            <div class="well-frame">
              <div class="well-cavity">
                <template v-if="hasRelease">
                  <div class="cassette">
                    <i class="cassette-screw cassette-screw--left" aria-hidden="true"></i>
                    <i class="cassette-screw cassette-screw--right" aria-hidden="true"></i>

                    <div class="cassette-label">
                      <div class="label-art">
                        <CoverArt :src="coverSrc" :title="releaseTitle" :artist="releaseArtist" />
                      </div>
                      <div class="label-copy">
                        <span class="label-kicker">STUDIO 77 <em>SIDE A</em></span>
                        <span class="label-title" :title="releaseTitle">{{ releaseTitle }}</span>
                        <span class="label-artist">{{ releaseArtist }}</span>
                        <span class="label-track" :title="trackTitle">
                          <b>{{ trackNumber }}</b>
                          <span class="label-track-title">{{ trackTitle }}</span>
                        </span>
                      </div>
                    </div>

                    <div class="cassette-window" aria-hidden="true">
                      <span class="reel reel--left" :style="reelStyle">
                        <i class="reel-pack" :style="leftPackStyle"></i>
                        <i class="reel-hub"></i>
                      </span>
                      <span class="reel reel--right" :style="reelStyle">
                        <i class="reel-pack" :style="rightPackStyle"></i>
                        <i class="reel-hub"></i>
                      </span>
                      <span class="window-sheen"></span>
                    </div>

                    <div class="cassette-base" aria-hidden="true">
                      <span>TYPE IV · 70 µs</span>
                      <i class="base-notch"></i>
                      <span>C-90</span>
                    </div>
                  </div>
                </template>

                <template v-else>
                  <div class="empty-well">
                    <span class="empty-spindle empty-spindle--left" aria-hidden="true"></span>
                    <span class="empty-spindle empty-spindle--right" aria-hidden="true"></span>
                    <div class="empty-head" aria-hidden="true">
                      <i class="head-left"></i>
                      <i class="pinch-roller"></i>
                      <i class="head-right"></i>
                    </div>
                    <div class="napkin">
                      <span class="napkin-kicker">STUDIO 77 · EMPTY WELL</span>
                      <span class="napkin-hand">放一盘磁带来</span>
                      <span class="napkin-note">PICK ONE FROM THE SHELF · OR DROP IT HERE</span>
                    </div>
                  </div>
                </template>

                <div class="door" aria-hidden="true">
                  <div class="door-glass"></div>
                  <div class="door-lip">
                    <span>STUDIO 77</span>
                    <span class="door-lip-mid">TAPE STABILIZER</span>
                    <span>SOFT EJECT</span>
                  </div>
                </div>
              </div>
            </div>
            <div class="well-caption" aria-hidden="true">
              <span>TYPE IV · 70 µs</span>
              <span>3 HEAD · DUAL CAPSTAN</span>
              <span>SIDE A</span>
            </div>
          </div>

          <div class="column column--right">
            <div class="vu-block" aria-hidden="true">
              <div class="vu-bezel">
                <div class="vu-face">
                  <svg class="vu-scale" viewBox="0 0 160 100">
                    <path class="vu-arc" :d="VU_ARC" />
                    <path class="vu-arc-hot" :d="VU_ARC_HOT" />
                    <line
                      v-for="(tick, index) in VU_TICKS"
                      :key="`vu-tick-${index}`"
                      class="vu-tick"
                      :class="{ 'is-major': tick.major, 'is-hot': tick.hot }"
                      :x1="tick.x1"
                      :y1="tick.y1"
                      :x2="tick.x2"
                      :y2="tick.y2"
                    />
                    <text
                      v-for="label in VU_LABELS"
                      :key="label.text"
                      class="vu-num"
                      :class="{ 'is-hot': label.hot }"
                      :x="label.x"
                      :y="label.y"
                      text-anchor="middle"
                      dominant-baseline="central"
                    >
                      {{ label.text }}
                    </text>
                  </svg>
                  <span class="vu-brand">SPINDLE</span>
                  <span class="vu-vu">VU</span>
                  <span class="vu-channel">R</span>
                  <span class="vu-peak" :class="{ 'is-lit': peakRight }"><i></i>PEAK</span>
                  <span class="vu-needle" :style="needleRightStyle"></span>
                  <span class="vu-pivot"></span>
                  <span class="vu-glass"></span>
                </div>
              </div>
              <span class="vu-caption">Right channel</span>
            </div>

            <div class="knob-block" aria-hidden="true">
              <div class="knob-dial">
                <svg class="knob-scale" viewBox="0 0 100 100">
                  <line
                    v-for="(tick, index) in DIAL_TICKS"
                    :key="`bal-tick-${index}`"
                    class="knob-tick"
                    :class="{ 'is-major': tick.major }"
                    :x1="tick.x1"
                    :y1="tick.y1"
                    :x2="tick.x2"
                    :y2="tick.y2"
                  />
                  <text
                    v-for="label in BALANCE_LABELS"
                    :key="label.text"
                    class="knob-label"
                    :x="label.x"
                    :y="label.y"
                    text-anchor="middle"
                    dominant-baseline="central"
                  >
                    {{ label.text }}
                  </text>
                </svg>
                <div class="knob">
                  <span class="knob-cap"><i class="knob-pointer"></i></span>
                </div>
              </div>
              <span class="knob-caption">Balance</span>
            </div>
          </div>
        </main>

        <section class="readout-row">
          <div class="counter" aria-hidden="true">
            <span class="counter-label">Tape counter</span>
            <div class="counter-window">
              <span v-for="(digit, index) in counterDigits" :key="`counter-${index}`" class="counter-digit">
                {{ digit }}
              </span>
            </div>
          </div>

          <div
            class="vfd"
            role="img"
            :aria-label="readoutLabel"
            :class="{
              'is-standby': !hasRelease,
              'is-loading': isLoading,
              'is-error': model.status === 'error',
            }"
          >
            <div class="vfd-cell vfd-cell--track">
              <span class="vfd-label">TRACK</span>
              <span class="vfd-value">{{ trackCountText }}</span>
            </div>
            <div class="vfd-cell vfd-cell--time">
              <span class="vfd-label vfd-mode" :class="{ 'is-blinking': isLoading }">{{ modeText }}</span>
              <span class="vfd-time-line">
                <span class="vfd-ghost" aria-hidden="true">88:88</span>
                <span class="vfd-time">{{ trackTimeText }}</span>
                <span class="vfd-total">/ {{ trackTotalText }}</span>
              </span>
            </div>
            <div class="vfd-cell vfd-cell--program">
              <span class="vfd-label">PROGRAM</span>
              <span class="vfd-value vfd-value--program">{{ programText }}</span>
            </div>
            <span class="vfd-scanlines" aria-hidden="true"></span>
          </div>

          <div class="tracks-slot">
            <button
              type="button"
              class="tracks-btn"
              :disabled="!canBrowse"
              aria-label="Open track list"
              @click="openTracks"
            >
              <span class="tracks-lamp" :class="{ 'is-on': hasTracks }" aria-hidden="true"></span>
              <span class="tracks-text">TRACKS</span>
            </button>
          </div>
        </section>

        <section class="transport">
          <div class="print-block print-block--left" aria-hidden="true">
            <span>THREE HEAD SYSTEM</span>
            <span>DUAL CAPSTAN · DIRECT DRIVE</span>
            <span>TYPE IV · METAL TAPE</span>
          </div>

          <div class="keys" role="group" aria-label="Transport controls">
            <button
              type="button"
              class="key key--scan"
              :class="{ 'is-latched': scanBackward }"
              :disabled="!canScan"
              aria-label="Rewind: hold to scan backward"
              @pointerdown="beginPointerScan(-1, $event)"
              @keydown.enter.prevent="beginKeyScan(-1, $event)"
              @keydown.space.prevent="beginKeyScan(-1, $event)"
              @contextmenu.prevent
            >
              <span class="key-led" aria-hidden="true"></span>
              <svg class="key-icon" viewBox="0 0 20 12" aria-hidden="true">
                <path d="M9.4 1.2 1 6l8.4 4.8z" fill="currentColor" />
                <path d="M18.8 1.2 10.4 6l8.4 4.8z" fill="currentColor" />
              </svg>
              <span class="key-caption" aria-hidden="true">REW</span>
            </button>

            <button
              type="button"
              class="key"
              :class="{ 'is-latched': isPlaying }"
              :disabled="!canPlay"
              :aria-pressed="isPlaying"
              aria-label="Play or pause"
              @click="pressPlay"
            >
              <span class="key-led" aria-hidden="true"></span>
              <svg class="key-icon" viewBox="0 0 20 12" aria-hidden="true">
                <path d="M4.4 1.2 17.2 6 4.4 10.8z" fill="currentColor" />
              </svg>
              <span class="key-caption" aria-hidden="true">PLAY</span>
            </button>

            <button
              type="button"
              class="key"
              :class="{ 'is-latched': isPaused }"
              :disabled="!canPause"
              :aria-pressed="isPaused"
              aria-label="Stop or pause playback"
              @click="pressPause"
            >
              <span class="key-led" aria-hidden="true"></span>
              <svg class="key-icon" viewBox="0 0 20 12" aria-hidden="true">
                <rect x="3.6" y="1" width="4.6" height="10" rx="0.7" fill="currentColor" />
                <rect x="11.8" y="1" width="4.6" height="10" rx="0.7" fill="currentColor" />
              </svg>
              <span class="key-caption key-caption--pause" aria-hidden="true">STOP/PAUSE</span>
            </button>

            <button
              type="button"
              class="key key--scan"
              :class="{ 'is-latched': scanForward }"
              :disabled="!canScan"
              aria-label="Fast forward: hold to scan forward"
              @pointerdown="beginPointerScan(1, $event)"
              @keydown.enter.prevent="beginKeyScan(1, $event)"
              @keydown.space.prevent="beginKeyScan(1, $event)"
              @contextmenu.prevent
            >
              <span class="key-led" aria-hidden="true"></span>
              <svg class="key-icon" viewBox="0 0 20 12" aria-hidden="true">
                <path d="M1.2 1.2 9.6 6 1.2 10.8z" fill="currentColor" />
                <path d="M10.6 1.2 19 6 10.6 10.8z" fill="currentColor" />
              </svg>
              <span class="key-caption" aria-hidden="true">FF</span>
            </button>

            <button
              type="button"
              class="key"
              :disabled="!canEject"
              aria-label="Eject cassette"
              @click="pressEject"
            >
              <span class="key-led" aria-hidden="true"></span>
              <svg class="key-icon" viewBox="0 0 20 12" aria-hidden="true">
                <path d="M10 1 2.4 8.4h15.2z" fill="currentColor" />
                <rect x="2.4" y="9.6" width="15.2" height="1.7" rx="0.4" fill="currentColor" />
              </svg>
              <span class="key-caption" aria-hidden="true">EJECT</span>
            </button>
          </div>

          <div class="print-block print-block--right" aria-hidden="true">
            <span>LOGIC CONTROL</span>
            <span>STUDIO 77 · SERIES 7</span>
            <span>SERIAL NO. 077-1984</span>
          </div>
        </section>

        <footer class="face-foot" aria-hidden="true">
          <span>SPINDLE AUDIO</span>
          <span class="foot-mid">STUDIO 77 · STEREO CASSETTE DECK</span>
          <span>DESIGNED 1984</span>
        </footer>
      </div>

      <aside class="cheek cheek--right" aria-hidden="true"></aside>
    </section>
  </div>
</template>

<style scoped>
.studio-shell {
  --s77-cream: #efe5d3;
  --s77-cream-soft: rgba(239, 229, 211, 0.62);
  --s77-cream-faint: rgba(239, 229, 211, 0.38);
  --s77-amber: #ffb057;
  --s77-amber-soft: #f4d8a4;
  --s77-orange: #ef6a38;
  position: relative;
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  background: transparent;
  color: var(--s77-cream);
  font-family: var(--font-mono);
  font-size: 10px;
  line-height: 1.2;
  user-select: none;
  -webkit-user-select: none;
  isolation: isolate;
}

/* -------------------------------------------------------------------------- */
/* Cabinet                                                                    */
/* -------------------------------------------------------------------------- */

.deck {
  position: relative;
  display: flex;
  flex: none;
  width: 752px;
  height: 472px;
  border-radius: 11px;
  background: #131211;
  box-shadow: var(--shadow-deep, 0 34px 70px rgba(0, 0, 0, 0.45), 0 8px 18px rgba(0, 0, 0, 0.32));
}

.cheek {
  position: relative;
  z-index: 1;
  flex: none;
  width: 24px;
  background-color: #3b2416;
  background-image:
    linear-gradient(
      180deg,
      rgba(255, 236, 210, 0.14) 0%,
      rgba(255, 255, 255, 0) 9%,
      rgba(255, 255, 255, 0) 88%,
      rgba(0, 0, 0, 0.5) 100%
    ),
    linear-gradient(
      90deg,
      rgba(0, 0, 0, 0.42) 0%,
      rgba(0, 0, 0, 0) 30%,
      rgba(0, 0, 0, 0) 68%,
      rgba(0, 0, 0, 0.5) 100%
    ),
    url('/textures/grain.png'),
    url('/textures/wood.png');
  background-position: center;
  background-repeat: no-repeat, no-repeat, repeat, no-repeat;
  background-size: 100% 100%, 100% 100%, 150px 150px, cover;
  background-blend-mode: normal, normal, soft-light, normal;
}

.cheek--left {
  border-radius: 11px 0 0 11px;
  box-shadow: inset -2px 0 3px rgba(0, 0, 0, 0.55), inset 2px 0 1px rgba(255, 220, 180, 0.08);
}

.cheek--right {
  border-radius: 0 11px 11px 0;
  box-shadow: inset 2px 0 3px rgba(0, 0, 0, 0.55), inset -2px 0 1px rgba(255, 220, 180, 0.08);
}

.face {
  position: relative;
  z-index: 2;
  flex: 1;
  min-width: 0;
  display: grid;
  grid-template-rows: 36px 232px 40px 74px minmax(0, 1fr);
  row-gap: 9px;
  padding: 13px 18px 11px;
  background-color: #131211;
  background-image:
    radial-gradient(120% 90% at 50% 0%, rgba(255, 255, 255, 0.07) 0%, rgba(255, 255, 255, 0) 46%),
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.06) 0%,
      rgba(255, 255, 255, 0) 12%,
      rgba(0, 0, 0, 0) 84%,
      rgba(0, 0, 0, 0.42) 100%
    ),
    repeating-linear-gradient(
      0deg,
      rgba(255, 255, 255, 0.024) 0,
      rgba(255, 255, 255, 0.024) 1px,
      rgba(0, 0, 0, 0) 1px,
      rgba(0, 0, 0, 0) 3px
    ),
    url('/textures/brushed.png'),
    url('/textures/grain.png');
  background-position: center;
  background-repeat: no-repeat, no-repeat, repeat, repeat, repeat;
  background-size: 100% 100%, 100% 100%, 100% 100%, 480px 190px, 240px 240px;
  background-blend-mode: normal, normal, soft-light, overlay, soft-light;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.14),
    inset 0 -1px 0 rgba(0, 0, 0, 0.85),
    inset 1px 0 0 rgba(0, 0, 0, 0.7),
    inset -1px 0 0 rgba(0, 0, 0, 0.7);
}

.screw {
  position: absolute;
  z-index: 8;
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #b9b6ad 0%, #77746d 32%, #32312e 68%, #0d0c0b 100%);
  box-shadow: 0 1px 1px rgba(0, 0, 0, 0.85), inset 0 0 0 1px rgba(0, 0, 0, 0.5);
}

.screw::after {
  content: '';
  position: absolute;
  left: 50%;
  top: 50%;
  width: 6.4px;
  height: 1.2px;
  margin: -0.6px 0 0 -3.2px;
  background: #0c0b0a;
  box-shadow: 0 1px 0 rgba(255, 255, 255, 0.14);
  transform: rotate(var(--slot, 32deg));
}

.screw--tl {
  top: 7px;
  left: 7px;
  --slot: 34deg;
}

.screw--tr {
  top: 7px;
  right: 7px;
  --slot: -40deg;
}

.screw--bl {
  bottom: 7px;
  left: 7px;
  --slot: -22deg;
}

.screw--br {
  right: 7px;
  bottom: 7px;
  --slot: 58deg;
}

/* -------------------------------------------------------------------------- */
/* Nameplate / lamps                                                          */
/* -------------------------------------------------------------------------- */

.face-head {
  position: relative;
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  min-width: 0;
}

.brand {
  display: flex;
  align-items: center;
  gap: 9px;
  min-width: 0;
}

.brand-mark {
  flex: none;
  width: 36px;
  height: 16px;
  color: var(--s77-orange);
  filter: drop-shadow(0 1px 0 rgba(0, 0, 0, 0.7));
}

.brand-name {
  font-family: var(--font-sans);
  font-weight: 700;
  font-size: 17px;
  line-height: 1;
  letter-spacing: 0.17em;
  color: var(--s77-cream);
  text-transform: uppercase;
  white-space: nowrap;
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.65);
}

.brand-name b {
  color: #ff8a55;
  font-weight: 700;
}

.brand-rule {
  flex: none;
  width: 1px;
  height: 22px;
  background: linear-gradient(
    180deg,
    rgba(239, 229, 211, 0),
    rgba(239, 229, 211, 0.34) 50%,
    rgba(239, 229, 211, 0)
  );
}

.brand-sub {
  display: flex;
  flex-direction: column;
  gap: 3px;
  font-family: var(--font-mono);
  font-size: 6.4px;
  line-height: 1;
  letter-spacing: 0.2em;
  color: var(--s77-cream-soft);
  text-transform: uppercase;
  white-space: nowrap;
}

.brand-sub small {
  font-size: 5.5px;
  letter-spacing: 0.15em;
  color: var(--s77-cream-faint);
}

.head-right {
  flex: none;
  display: flex;
  align-items: center;
  gap: 16px;
}

.head-spec {
  font-family: var(--font-mono);
  font-size: 6.2px;
  line-height: 1;
  letter-spacing: 0.18em;
  color: var(--s77-cream-faint);
  text-transform: uppercase;
  white-space: nowrap;
}

.lamps {
  display: flex;
  align-items: center;
  gap: 11px;
}

.lamp {
  display: flex;
  align-items: center;
  gap: 5px;
  font-family: var(--font-mono);
  font-size: 6.2px;
  line-height: 1;
  letter-spacing: 0.16em;
  color: var(--s77-cream-faint);
  white-space: nowrap;
}

.led {
  flex: none;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: radial-gradient(circle at 38% 32%, #4b3a2a 0%, #1b120a 58%, #070503 100%);
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.7), 0 1px 1px rgba(0, 0, 0, 0.55), 0 0 0 1px rgba(0, 0, 0, 0.7);
  transition: background 180ms ease, box-shadow 180ms ease;
}

.led--power.is-on {
  background: radial-gradient(circle at 38% 32%, #e6ffe8 0%, #93e5a2 36%, #3f9d59 76%, #1a5330 100%);
  box-shadow: 0 0 7px rgba(120, 230, 140, 0.75), 0 0 2px rgba(200, 255, 210, 0.8), 0 0 0 1px rgba(0, 0, 0, 0.7);
}

.led--tape.is-on {
  background: radial-gradient(circle at 38% 32%, #fff0d2 0%, #ffc06a 36%, #c47a25 76%, #6a3e10 100%);
  box-shadow: 0 0 7px rgba(255, 170, 80, 0.75), 0 0 2px rgba(255, 220, 170, 0.7), 0 0 0 1px rgba(0, 0, 0, 0.7);
}

.led--peak.is-on {
  background: radial-gradient(circle at 38% 32%, #ffe0d2 0%, #ff7d54 36%, #c23a1d 76%, #66180a 100%);
  box-shadow: 0 0 8px rgba(255, 110, 70, 0.8), 0 0 2px rgba(255, 200, 180, 0.7), 0 0 0 1px rgba(0, 0, 0, 0.7);
}

.led.is-busy {
  animation: s77-pulse 0.9s ease-in-out infinite;
}

@keyframes s77-pulse {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.28;
  }
}

/* -------------------------------------------------------------------------- */
/* Main row: VU meters / well / knobs                                         */
/* -------------------------------------------------------------------------- */

.face-main {
  position: relative;
  z-index: 2;
  display: grid;
  grid-template-columns: 160px minmax(0, 1fr) 160px;
  column-gap: 14px;
  min-height: 0;
}

.column {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  min-width: 0;
  min-height: 0;
}

.vu-block {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  width: 152px;
}

.vu-bezel {
  width: 152px;
  padding: 4px;
  border-radius: 4px;
  background: linear-gradient(180deg, #41403e 0%, #222220 22%, #0d0d0c 70%, #070707 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.26),
    inset 0 0 0 1px rgba(0, 0, 0, 0.8),
    0 3px 5px rgba(0, 0, 0, 0.55),
    0 10px 16px rgba(0, 0, 0, 0.32);
}

.vu-face {
  position: relative;
  aspect-ratio: 16 / 10;
  overflow: hidden;
  border-radius: 2px;
  background-color: #e9dec8;
  background-image:
    radial-gradient(ellipse at 50% 28%, rgba(255, 251, 240, 0.62) 0%, rgba(255, 251, 240, 0) 62%),
    radial-gradient(ellipse at 50% 108%, rgba(96, 66, 34, 0.34) 0%, rgba(96, 66, 34, 0) 62%),
    url('/textures/paper.png');
  background-size: 100% 100%, 100% 100%, 170px 170px;
  box-shadow: inset 0 2px 5px rgba(60, 40, 20, 0.5), inset 0 0 0 1px rgba(0, 0, 0, 0.45);
}

.vu-scale {
  position: absolute;
  z-index: 1;
  inset: 0;
  width: 100%;
  height: 100%;
}

.vu-arc {
  fill: none;
  stroke: #261c13;
  stroke-width: 1.1;
}

.vu-arc-hot {
  fill: none;
  stroke: #bf3f1f;
  stroke-width: 2;
  stroke-linecap: round;
}

.vu-tick {
  stroke: #2a2017;
  stroke-width: 0.8;
  stroke-linecap: round;
}

.vu-tick.is-major {
  stroke-width: 1.3;
}

.vu-tick.is-hot {
  stroke: #9c3120;
}

.vu-num {
  font-family: var(--font-mono);
  font-size: 6.6px;
  font-weight: 500;
  fill: #2b1f14;
}

.vu-num.is-hot {
  fill: #a3351d;
}

.vu-brand {
  position: absolute;
  z-index: 2;
  top: 5px;
  left: 7px;
  font-family: var(--font-mono);
  font-size: 4.4px;
  line-height: 1;
  letter-spacing: 0.18em;
  color: rgba(44, 30, 18, 0.62);
}

.vu-vu {
  position: absolute;
  z-index: 2;
  top: 4px;
  right: 7px;
  font-family: var(--font-sans);
  font-weight: 700;
  font-size: 8px;
  line-height: 1;
  letter-spacing: 0.06em;
  color: rgba(43, 29, 17, 0.82);
}

.vu-channel {
  position: absolute;
  z-index: 2;
  left: 7px;
  bottom: 5px;
  font-family: var(--font-mono);
  font-weight: 500;
  font-size: 8px;
  line-height: 1;
  color: rgba(43, 29, 17, 0.78);
}

.vu-peak {
  position: absolute;
  z-index: 2;
  right: 6px;
  bottom: 5px;
  display: flex;
  align-items: center;
  gap: 3px;
  font-family: var(--font-mono);
  font-size: 4px;
  line-height: 1;
  letter-spacing: 0.1em;
  color: rgba(43, 29, 17, 0.6);
}

.vu-peak i {
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: #4a2a1f;
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.6), 0 0 0 0.5px rgba(0, 0, 0, 0.4);
  transition: background 100ms linear, box-shadow 100ms linear;
}

.vu-peak.is-lit i {
  background: #ff6e3c;
  box-shadow: 0 0 5px rgba(255, 110, 60, 0.85), inset 0 1px 1px rgba(255, 220, 190, 0.6);
}

.vu-needle {
  position: absolute;
  z-index: 3;
  left: 50%;
  top: 6%;
  width: 2.2px;
  height: 86%;
  margin-left: -1.1px;
  transform-origin: 50% 100%;
  border-radius: 1px 1px 0 0;
  background: linear-gradient(180deg, #ff7a42 0%, #ee5a2a 42%, #c0401c 100%);
  box-shadow: 0 1px 1px rgba(40, 20, 5, 0.35);
  will-change: transform;
}

.vu-needle::after {
  content: '';
  position: absolute;
  left: 0;
  top: 100%;
  width: 100%;
  height: 8px;
  border-radius: 0 0 1px 1px;
  background: linear-gradient(180deg, #a4371c, #7d2a15);
}

.vu-pivot {
  position: absolute;
  z-index: 4;
  left: 50%;
  top: 92%;
  width: 11px;
  height: 11px;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background: radial-gradient(circle at 36% 30%, #78746c 0%, #393631 38%, #151412 68%, #050505 100%);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.65), inset 0 1px 1px rgba(255, 255, 255, 0.22);
}

.vu-glass {
  position: absolute;
  z-index: 5;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(
      112deg,
      rgba(255, 255, 255, 0.44) 0%,
      rgba(255, 255, 255, 0.14) 9%,
      rgba(255, 255, 255, 0) 21%,
      rgba(255, 255, 255, 0) 68%,
      rgba(255, 255, 255, 0.13) 83%,
      rgba(255, 255, 255, 0.02) 93%
    ),
    radial-gradient(ellipse at 84% 6%, rgba(255, 255, 255, 0.32) 0%, rgba(255, 255, 255, 0) 46%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.36), inset 0 -7px 10px rgba(50, 30, 12, 0.18);
}

.vu-caption {
  font-family: var(--font-mono);
  font-size: 6.6px;
  line-height: 1;
  letter-spacing: 0.22em;
  color: var(--s77-cream-faint);
  text-transform: uppercase;
  white-space: nowrap;
}

.knob-block {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1px;
}

.knob-dial {
  position: relative;
  display: grid;
  place-items: center;
  width: 92px;
  height: 92px;
}

.knob-scale {
  position: absolute;
  z-index: 0;
  inset: 0;
  width: 100%;
  height: 100%;
}

.knob-tick {
  stroke: rgba(239, 229, 211, 0.36);
  stroke-width: 1;
  stroke-linecap: round;
}

.knob-tick.is-major {
  stroke: rgba(239, 229, 211, 0.72);
  stroke-width: 1.5;
}

.knob-label {
  font-family: var(--font-mono);
  font-size: 6px;
  font-weight: 500;
  letter-spacing: 0.04em;
  fill: rgba(239, 229, 211, 0.58);
}

.knob {
  position: relative;
  z-index: 1;
  width: 62px;
  height: 62px;
  border-radius: 50%;
  background: conic-gradient(
    from 210deg,
    #4b4a47 0deg,
    #7c7a73 46deg,
    #2c2b29 104deg,
    #5b5955 168deg,
    #252422 226deg,
    #66645f 288deg,
    #454441 360deg
  );
  box-shadow:
    0 7px 9px rgba(0, 0, 0, 0.6),
    0 2px 2px rgba(0, 0, 0, 0.5),
    inset 0 0 0 1px rgba(0, 0, 0, 0.6),
    inset 0 1px 0 rgba(255, 255, 255, 0.14);
}

.knob::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: repeating-conic-gradient(
    from 0deg,
    rgba(255, 255, 255, 0.16) 0deg 1.6deg,
    rgba(255, 255, 255, 0) 1.6deg 7.2deg
  );
  -webkit-mask: radial-gradient(circle, rgba(0, 0, 0, 0) 0 57%, #000 58% 100%);
  mask: radial-gradient(circle, rgba(0, 0, 0, 0) 0 57%, #000 58% 100%);
  opacity: 0.75;
}

.knob-cap {
  position: absolute;
  inset: 8px;
  display: block;
  border-radius: 50%;
  background: radial-gradient(circle at 34% 25%, #64625d 0%, #33322f 42%, #1a1918 72%, #0c0c0b 100%);
  box-shadow:
    inset 0 1px 1px rgba(255, 255, 255, 0.24),
    inset 0 -3px 4px rgba(0, 0, 0, 0.65),
    0 2px 3px rgba(0, 0, 0, 0.55);
}

.knob-cap::after {
  content: '';
  position: absolute;
  inset: 40%;
  border-radius: 50%;
  background:
    radial-gradient(circle at 38% 32%, rgba(255, 255, 255, 0.2) 0%, rgba(255, 255, 255, 0) 55%),
    #171615;
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.6), 0 0 0 1px rgba(0, 0, 0, 0.45);
}

.knob-pointer {
  position: absolute;
  left: 50%;
  top: 3px;
  width: 2px;
  height: 11px;
  margin-left: -1px;
  border-radius: 1px;
  background: var(--s77-amber-soft);
  box-shadow: 0 0 3px rgba(255, 180, 90, 0.45);
}

.knob-caption {
  font-family: var(--font-mono);
  font-size: 6.6px;
  line-height: 1;
  letter-spacing: 0.2em;
  color: var(--s77-cream-faint);
  text-transform: uppercase;
  white-space: nowrap;
}

/* -------------------------------------------------------------------------- */
/* Cassette well and glass door                                               */
/* -------------------------------------------------------------------------- */

.well {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 0;
  min-height: 0;
}

.well-frame {
  position: relative;
  flex: 1;
  min-height: 0;
  padding: 6px;
  border-radius: 8px;
  background: linear-gradient(180deg, #454340 0%, #252422 6%, #0e0d0c 56%, #070706 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.3),
    inset 0 0 0 1px rgba(0, 0, 0, 0.85),
    0 5px 10px rgba(0, 0, 0, 0.55),
    0 14px 22px rgba(0, 0, 0, 0.32);
}

.well-cavity {
  position: relative;
  height: 100%;
  overflow: hidden;
  border-radius: 4px;
  background: radial-gradient(ellipse at 50% 20%, #241d17 0%, #0d0b09 54%, #050403 100%);
  box-shadow: inset 0 3px 9px rgba(0, 0, 0, 0.85);
  perspective: 900px;
}

.well-caption {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 2px;
  font-family: var(--font-mono);
  font-size: 6.2px;
  line-height: 1;
  letter-spacing: 0.14em;
  color: var(--s77-cream-faint);
  text-transform: uppercase;
  white-space: nowrap;
}

/* The cassette itself ------------------------------------------------------ */

.cassette {
  position: absolute;
  z-index: 1;
  left: 50%;
  top: 50%;
  width: 272px;
  height: 170px;
  overflow: hidden;
  border-radius: 7px;
  transform: translate(-50%, -50%);
  background-color: #211d1a;
  background-image:
    linear-gradient(
      155deg,
      rgba(255, 255, 255, 0.13) 0%,
      rgba(255, 255, 255, 0) 22%,
      rgba(0, 0, 0, 0) 68%,
      rgba(0, 0, 0, 0.42) 100%
    ),
    repeating-linear-gradient(
      90deg,
      rgba(255, 255, 255, 0.022) 0,
      rgba(255, 255, 255, 0.022) 1px,
      rgba(255, 255, 255, 0) 1px,
      rgba(255, 255, 255, 0) 4px
    ),
    url('/textures/grain.png');
  background-size: 100% 100%, 100% 100%, 150px 150px;
  background-blend-mode: normal, normal, soft-light;
  box-shadow:
    0 14px 20px rgba(0, 0, 0, 0.66),
    0 2px 3px rgba(0, 0, 0, 0.6),
    inset 0 1px 0 rgba(255, 255, 255, 0.2),
    inset 0 0 0 1px rgba(0, 0, 0, 0.65);
}

.cassette-screw {
  position: absolute;
  top: 3px;
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #b1aea5, #5d5a54 46%, #1a1918 100%);
  box-shadow: 0 0 0 0.5px rgba(0, 0, 0, 0.7);
}

.cassette-screw--left {
  left: 3px;
}

.cassette-screw--right {
  right: 3px;
}

.cassette-label {
  position: absolute;
  top: 8px;
  left: 9px;
  right: 9px;
  height: 64px;
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 5px 6px;
  overflow: hidden;
  border-radius: 2px;
  background-color: #e9deca;
  background-image:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.3) 0%,
      rgba(255, 255, 255, 0) 24%,
      rgba(255, 255, 255, 0) 76%,
      rgba(88, 60, 30, 0.16) 100%
    ),
    url('/textures/paper.png');
  background-size: 100% 100%, 150px 150px;
  box-shadow:
    0 0 0 1px rgba(20, 14, 9, 0.35),
    0 2px 3px rgba(0, 0, 0, 0.45),
    inset 0 1px 0 rgba(255, 255, 255, 0.55);
}

.label-art {
  flex: none;
  width: 46px;
  height: 46px;
  overflow: hidden;
  border-radius: 1px;
  background: #1a1410;
  box-shadow: 0 0 0 1px rgba(30, 20, 12, 0.5), 0 1px 2px rgba(0, 0, 0, 0.35);
}

.label-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 2px;
}

.label-kicker {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  font-family: var(--font-mono);
  font-size: 5.4px;
  line-height: 1;
  letter-spacing: 0.16em;
  color: #a54922;
  text-transform: uppercase;
  white-space: nowrap;
}

.label-kicker em {
  font-style: normal;
  font-size: 5px;
  letter-spacing: 0.16em;
  color: rgba(70, 48, 28, 0.72);
}

.label-title {
  display: block;
  overflow: hidden;
  font-family: var(--font-display);
  font-weight: 600;
  font-size: 12px;
  line-height: 1.04;
  letter-spacing: -0.01em;
  color: #241a12;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.label-artist {
  display: block;
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 6.2px;
  line-height: 1.15;
  letter-spacing: 0.12em;
  color: #5c4532;
  text-transform: uppercase;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.label-track {
  display: flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
  margin-top: 1px;
  padding-top: 2px;
  border-top: 1px solid rgba(76, 52, 30, 0.34);
  font-family: var(--font-mono);
  font-size: 6.6px;
  line-height: 1.15;
  color: #2a1f16;
  white-space: nowrap;
}

.label-track b {
  flex: none;
  font-weight: 500;
  letter-spacing: 0.04em;
  color: #b64723;
}

.label-track-title {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.cassette-window {
  position: absolute;
  top: 78px;
  left: 50%;
  width: 176px;
  height: 56px;
  margin-left: -88px;
  overflow: hidden;
  border-radius: 3px;
  background: radial-gradient(ellipse at 50% 30%, #1b1613 0%, #0a0807 72%, #060505 100%);
  box-shadow:
    inset 0 2px 5px rgba(0, 0, 0, 0.9),
    inset 0 0 0 1px rgba(0, 0, 0, 0.65),
    0 0 0 1px rgba(255, 255, 255, 0.07);
}

.reel {
  position: absolute;
  top: 2px;
  width: 52px;
  height: 52px;
  border-radius: 50%;
  will-change: transform;
}

.reel--left {
  left: 24px;
}

.reel--right {
  right: 24px;
}

.reel-pack {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background:
    radial-gradient(circle at 36% 30%, rgba(255, 255, 255, 0.2) 0%, rgba(255, 255, 255, 0) 36%),
    repeating-radial-gradient(
      circle at 50% 50%,
      rgba(0, 0, 0, 0) 0,
      rgba(0, 0, 0, 0) 2px,
      rgba(0, 0, 0, 0.2) 2px,
      rgba(0, 0, 0, 0.2) 3px
    ),
    #3d2c22;
  box-shadow: inset 0 0 7px rgba(0, 0, 0, 0.7), 0 1px 2px rgba(0, 0, 0, 0.6);
}

.reel-hub {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 22px;
  height: 22px;
  margin: -11px 0 0 -11px;
  border-radius: 50%;
  background:
    radial-gradient(circle at 50% 50%, #17120f 0 32%, rgba(0, 0, 0, 0) 33%),
    radial-gradient(circle at 68% 28%, #17120f 0 5%, rgba(0, 0, 0, 0) 6%),
    radial-gradient(circle at 30% 66%, #17120f 0 4%, rgba(0, 0, 0, 0) 5%),
    radial-gradient(circle at 40% 30%, #fff8e8 0%, #e6dac0 46%, #b7a88c 100%);
  box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.55), 0 1px 2px rgba(0, 0, 0, 0.55);
}

.reel-hub::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: repeating-conic-gradient(
    from 0deg,
    rgba(0, 0, 0, 0) 0deg 20deg,
    #efe4cd 20deg 30deg,
    rgba(0, 0, 0, 0) 30deg 60deg
  );
  -webkit-mask: radial-gradient(circle, rgba(0, 0, 0, 0) 0 27%, #000 28% 36%, rgba(0, 0, 0, 0) 37%);
  mask: radial-gradient(circle, rgba(0, 0, 0, 0) 0 27%, #000 28% 36%, rgba(0, 0, 0, 0) 37%);
}

.window-sheen {
  position: absolute;
  z-index: 3;
  inset: 0;
  pointer-events: none;
  background: linear-gradient(
    106deg,
    rgba(255, 255, 255, 0.2) 0%,
    rgba(255, 255, 255, 0.04) 14%,
    rgba(255, 255, 255, 0) 26%,
    rgba(255, 255, 255, 0) 74%,
    rgba(255, 255, 255, 0.06) 88%,
    rgba(255, 255, 255, 0) 100%
  );
}

.cassette-base {
  position: absolute;
  left: 50%;
  bottom: 6px;
  width: 218px;
  height: 18px;
  margin-left: -109px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 8px;
  clip-path: polygon(2.5% 0, 97.5% 0, 100% 100%, 0 100%);
  background: linear-gradient(180deg, #35302b 0%, #1e1a17 44%, #100e0c 100%);
  font-family: var(--font-mono);
  font-size: 5.2px;
  line-height: 1;
  letter-spacing: 0.14em;
  color: rgba(230, 216, 193, 0.5);
  text-transform: uppercase;
  white-space: nowrap;
}

.base-notch {
  width: 42px;
  height: 8px;
  border-radius: 50% 50% 0 0 / 100% 100% 0 0;
  background: #060505;
  box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.8), 0 1px 0 rgba(255, 255, 255, 0.08);
}

/* Empty well ---------------------------------------------------------------- */

.empty-well {
  position: absolute;
  z-index: 1;
  inset: 0;
}

.empty-spindle {
  position: absolute;
  top: 20%;
  width: 44px;
  height: 44px;
  border-radius: 50%;
  background: radial-gradient(circle at 40% 30%, #81776a 0%, #3a322a 44%, #14100d 82%);
  box-shadow:
    inset 0 0 0 1px rgba(0, 0, 0, 0.65),
    0 3px 6px rgba(0, 0, 0, 0.65),
    0 0 0 4px rgba(255, 255, 255, 0.025);
}

.empty-spindle::before {
  content: '';
  position: absolute;
  inset: 27%;
  border-radius: 50%;
  background: repeating-conic-gradient(
    from 0deg,
    #d9cdb6 0deg 18deg,
    rgba(0, 0, 0, 0) 18deg 60deg
  );
  -webkit-mask: radial-gradient(circle, rgba(0, 0, 0, 0) 0 22%, #000 23% 100%);
  mask: radial-gradient(circle, rgba(0, 0, 0, 0) 0 22%, #000 23% 100%);
  opacity: 0.62;
}

.empty-spindle--left {
  left: 26%;
}

.empty-spindle--right {
  right: 26%;
}

.empty-head {
  position: absolute;
  left: 50%;
  bottom: 10px;
  width: 132px;
  height: 34px;
  transform: translateX(-50%);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 10px;
  border-radius: 3px;
  background: linear-gradient(180deg, #4a4640 0%, #26231f 35%, #0d0c0b 100%);
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.7), inset 0 1px 0 rgba(255, 255, 255, 0.2);
}

.head-left,
.head-right {
  width: 38px;
  height: 16px;
  border-radius: 2px;
  background: linear-gradient(180deg, #54504a 0%, #b9b6ad 30%, #4a4741 50%, #1d1b18 100%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.3), 0 1px 2px rgba(0, 0, 0, 0.7);
}

.pinch-roller {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: radial-gradient(circle at 38% 32%, #4a4642 0%, #1d1b19 45%, #060606 100%);
  box-shadow: 0 0 0 2px rgba(120, 110, 95, 0.25), 0 1px 2px rgba(0, 0, 0, 0.7);
}

.napkin {
  position: absolute;
  z-index: 2;
  left: 50%;
  top: 53%;
  width: 206px;
  transform: translate(-50%, -50%) rotate(-2.4deg);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 11px 14px 10px;
  text-align: center;
  color: #2f2218;
  background-color: #ece0c9;
  background-image:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.42) 0%,
      rgba(255, 255, 255, 0) 30%,
      rgba(90, 62, 34, 0.14) 100%
    ),
    url('/textures/paper.png');
  background-size: 100% 100%, 170px 170px;
  box-shadow:
    0 8px 14px rgba(0, 0, 0, 0.55),
    inset 0 1px 0 rgba(255, 255, 255, 0.5),
    0 0 0 1px rgba(70, 46, 24, 0.3);
  clip-path: polygon(
    0 4%,
    4% 0,
    12% 3%,
    26% 0.5%,
    44% 2.5%,
    63% 0,
    82% 3%,
    94% 0.5%,
    100% 4%,
    99% 96%,
    93% 100%,
    80% 97.5%,
    65% 100%,
    49% 98%,
    31% 100%,
    15% 97.5%,
    3% 100%,
    0 96%
  );
}

.napkin-kicker {
  font-family: var(--font-mono);
  font-size: 5.4px;
  line-height: 1;
  letter-spacing: 0.2em;
  color: #a94822;
  text-transform: uppercase;
}

.napkin-hand {
  font-family: 'KaiTi', 'STKaiti', 'Kaiti SC', var(--font-hand);
  font-weight: 500;
  font-size: 26px;
  line-height: 1.05;
  letter-spacing: 0.02em;
  color: #2c1f15;
  transform: rotate(-1deg);
}

.napkin-note {
  font-family: var(--font-mono);
  font-size: 5.4px;
  line-height: 1.3;
  letter-spacing: 0.14em;
  color: rgba(62, 42, 26, 0.72);
  text-transform: uppercase;
}

/* Glass door ---------------------------------------------------------------- */

.door {
  position: absolute;
  z-index: 6;
  inset: 0;
  display: flex;
  flex-direction: column;
  pointer-events: none;
  transform-origin: 50% 0%;
  transition: transform 600ms cubic-bezier(0.22, 0.78, 0.22, 1), opacity 500ms ease, filter 500ms ease;
}

.door-glass {
  position: relative;
  flex: 1;
  min-height: 0;
  background:
    linear-gradient(
      108deg,
      rgba(255, 255, 255, 0.2) 0%,
      rgba(255, 255, 255, 0.06) 12%,
      rgba(255, 255, 255, 0) 23%,
      rgba(255, 255, 255, 0) 66%,
      rgba(255, 255, 255, 0.07) 79%,
      rgba(255, 255, 255, 0) 91%
    ),
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.1) 0%,
      rgba(255, 255, 255, 0) 14%,
      rgba(255, 255, 255, 0) 80%,
      rgba(0, 0, 0, 0.22) 100%
    );
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.07), inset 0 10px 16px rgba(0, 0, 0, 0.18);
}

.door-glass::after {
  content: '';
  position: absolute;
  inset: 0;
  background: url('/textures/grain.png');
  background-size: 180px 180px;
  opacity: 0.22;
  mix-blend-mode: overlay;
}

.door-lip {
  position: relative;
  flex: none;
  height: 22px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 12px;
  background: linear-gradient(180deg, #3e3c39 0%, #1e1d1b 20%, #0d0d0c 100%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.24), 0 -3px 8px rgba(0, 0, 0, 0.58);
  font-family: var(--font-mono);
  font-size: 5.4px;
  line-height: 1;
  letter-spacing: 0.16em;
  color: rgba(239, 229, 211, 0.44);
  text-transform: uppercase;
  white-space: nowrap;
}

.door-lip-mid {
  font-size: 5px;
  color: rgba(239, 229, 211, 0.3);
}

.well.is-open .door {
  transform: rotateX(72deg);
  opacity: 0.72;
  filter: brightness(0.62) saturate(0.8);
}

/* -------------------------------------------------------------------------- */
/* Readout row: tape counter / VFD / tracks                                   */
/* -------------------------------------------------------------------------- */

.readout-row {
  position: relative;
  z-index: 2;
  display: grid;
  grid-template-columns: 160px minmax(0, 1fr) 160px;
  column-gap: 14px;
  align-items: center;
  min-height: 0;
}

.counter {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
  padding-left: 2px;
}

.counter-label {
  font-family: var(--font-mono);
  font-size: 6.1px;
  line-height: 1;
  letter-spacing: 0.2em;
  color: var(--s77-cream-faint);
  text-transform: uppercase;
  white-space: nowrap;
}

.counter-window {
  display: flex;
  gap: 1px;
  padding: 2px;
  border-radius: 2px;
  background: #070707;
  box-shadow:
    inset 0 2px 4px rgba(0, 0, 0, 0.9),
    0 1px 0 rgba(255, 255, 255, 0.08),
    0 0 0 1px rgba(0, 0, 0, 0.75);
}

.counter-digit {
  display: grid;
  place-items: center;
  width: 12px;
  height: 20px;
  overflow: hidden;
  background: linear-gradient(180deg, #423e39 0%, #201d1a 38%, #090908 50%, #221f1c 62%, #3b3732 100%);
  box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 2px 3px rgba(0, 0, 0, 0.45);
  font-family: var(--font-mono);
  font-weight: 500;
  font-size: 11px;
  line-height: 1;
  color: #efe5d3;
  text-shadow: 0 1px 1px rgba(0, 0, 0, 0.7);
}

.vfd {
  position: relative;
  display: flex;
  align-items: stretch;
  gap: 10px;
  height: 40px;
  min-width: 0;
  padding: 4px 11px;
  overflow: hidden;
  border-radius: 3px;
  background: linear-gradient(180deg, #0a0705 0%, #150e08 42%, #090604 100%);
  box-shadow:
    inset 0 2px 5px rgba(0, 0, 0, 0.9),
    inset 0 0 0 1px rgba(0, 0, 0, 0.85),
    0 0 0 1px #2b2a28,
    0 1px 0 rgba(255, 255, 255, 0.08),
    0 4px 8px rgba(0, 0, 0, 0.45);
  color: var(--s77-amber);
  font-family: var(--font-mono);
  text-transform: uppercase;
}

.vfd-cell {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 2px;
  min-width: 0;
}

.vfd-cell--track {
  flex: none;
}

.vfd-cell--time {
  flex: 1;
}

.vfd-cell--program {
  flex: none;
  align-items: flex-end;
  text-align: right;
}

.vfd-label {
  font-size: 6.1px;
  line-height: 1;
  letter-spacing: 0.2em;
  color: rgba(255, 176, 87, 0.62);
  white-space: nowrap;
}

.vfd-mode {
  letter-spacing: 0.22em;
}

.vfd-mode.is-blinking {
  animation: s77-pulse 0.85s ease-in-out infinite;
}

.vfd-value {
  font-size: 10.5px;
  line-height: 1.15;
  font-weight: 500;
  letter-spacing: 0.04em;
  font-variant-numeric: tabular-nums;
  color: #ffbd6e;
  text-shadow: 0 0 6px rgba(255, 150, 60, 0.5);
  white-space: nowrap;
}

.vfd-value--program {
  font-size: 9.6px;
  letter-spacing: 0.01em;
}

.vfd-time-line {
  position: relative;
  display: flex;
  align-items: baseline;
  gap: 5px;
  min-width: 0;
  white-space: nowrap;
}

.vfd-ghost {
  position: absolute;
  left: 0;
  top: 0;
  pointer-events: none;
  font-size: 19px;
  line-height: 1;
  font-weight: 500;
  letter-spacing: 0.02em;
  color: rgba(255, 150, 60, 0.08);
}

.vfd-time {
  position: relative;
  font-size: 19px;
  line-height: 1;
  font-weight: 500;
  letter-spacing: 0.02em;
  font-variant-numeric: tabular-nums;
  color: #ffc57e;
  text-shadow: 0 0 9px rgba(255, 150, 60, 0.55), 0 0 2px rgba(255, 220, 160, 0.5);
}

.vfd-total {
  position: relative;
  font-size: 9px;
  line-height: 1;
  letter-spacing: 0.04em;
  color: rgba(255, 176, 87, 0.55);
}

.vfd.is-standby .vfd-value,
.vfd.is-standby .vfd-time,
.vfd.is-standby .vfd-total {
  opacity: 0.34;
  text-shadow: none;
}

.vfd.is-standby .vfd-label {
  color: rgba(255, 176, 87, 0.4);
}

.vfd.is-error .vfd-mode {
  color: #ff8062;
  text-shadow: 0 0 6px rgba(255, 90, 60, 0.6);
}

.vfd-scanlines {
  position: absolute;
  z-index: 2;
  inset: 0;
  pointer-events: none;
  background:
    repeating-linear-gradient(
      0deg,
      rgba(0, 0, 0, 0.22) 0,
      rgba(0, 0, 0, 0.22) 1px,
      rgba(0, 0, 0, 0) 1px,
      rgba(0, 0, 0, 0) 3px
    ),
    linear-gradient(
      112deg,
      rgba(255, 255, 255, 0.1) 0%,
      rgba(255, 255, 255, 0) 16%,
      rgba(255, 255, 255, 0) 80%,
      rgba(255, 255, 255, 0.05) 100%
    );
}

.tracks-slot {
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 0;
}

.tracks-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  height: 30px;
  padding: 0 13px 0 10px;
  border: 1px solid #000;
  border-radius: 3px;
  background: linear-gradient(180deg, #3a3a38 0%, #262625 45%, #161615 100%);
  color: var(--s77-cream);
  font-family: var(--font-mono);
  font-size: 8px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.2em;
  text-transform: uppercase;
  white-space: nowrap;
  cursor: pointer;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.16),
    0 3px 0 #070707,
    0 5px 7px rgba(0, 0, 0, 0.55);
  transition: transform 80ms ease, box-shadow 80ms ease, background 120ms ease, filter 120ms ease,
    opacity 120ms ease;
}

.tracks-btn:hover:not(:disabled) {
  background: linear-gradient(180deg, #464644 0%, #2c2c2a 45%, #1a1a19 100%);
}

.tracks-btn:active:not(:disabled) {
  transform: translateY(2px);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.1), 0 1px 0 #070707, 0 2px 3px rgba(0, 0, 0, 0.5);
}

.tracks-btn:disabled {
  opacity: 0.42;
  filter: saturate(0.5) brightness(0.86);
  cursor: default;
  transform: translateY(1px);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.08), 0 2px 0 #070707, 0 3px 5px rgba(0, 0, 0, 0.32);
}

.tracks-lamp {
  flex: none;
  width: 16px;
  height: 4px;
  border-radius: 2px;
  background: #1a120a;
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.8), 0 0 0 1px rgba(0, 0, 0, 0.6);
  transition: background 150ms ease, box-shadow 150ms ease;
}

.tracks-lamp.is-on {
  background: var(--s77-amber);
  box-shadow: 0 0 6px rgba(255, 160, 70, 0.72), inset 0 1px 1px rgba(255, 255, 255, 0.5);
}

/* -------------------------------------------------------------------------- */
/* Transport: piano keys                                                     */
/* -------------------------------------------------------------------------- */

.transport {
  position: relative;
  z-index: 2;
  display: grid;
  grid-template-columns: 160px minmax(0, 1fr) 160px;
  column-gap: 14px;
  align-items: start;
  min-height: 0;
}

.print-block {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding-top: 2px;
  font-family: var(--font-mono);
  font-size: 6.1px;
  line-height: 1.35;
  letter-spacing: 0.14em;
  color: rgba(239, 229, 211, 0.32);
  text-transform: uppercase;
  white-space: nowrap;
}

.print-block--left {
  align-items: flex-start;
  padding-left: 4px;
}

.print-block--right {
  align-items: flex-end;
  padding-right: 4px;
  text-align: right;
}

.print-block span:first-child {
  color: rgba(239, 229, 211, 0.46);
}

.keys {
  display: flex;
  align-items: flex-start;
  justify-content: center;
  gap: 6px;
  min-width: 0;
  padding-top: 2px;
}

.key {
  position: relative;
  flex: none;
  width: 52px;
  height: 58px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 7px 2px 0;
  border: 0;
  border-radius: 2.5px 2.5px 3px 3px;
  background: linear-gradient(180deg, #3f3d3a 0%, #2b2a28 36%, #181716 100%);
  color: var(--s77-cream);
  font-family: var(--font-mono);
  cursor: pointer;
  transform: translateY(-1px);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.26),
    inset 0 0 0 1px rgba(0, 0, 0, 0.58),
    inset 0 -8px 10px rgba(0, 0, 0, 0.34),
    0 4px 0 #080807,
    0 7px 9px rgba(0, 0, 0, 0.52);
  transition: transform 70ms ease, box-shadow 70ms ease, background 120ms ease, opacity 120ms ease,
    filter 120ms ease;
  touch-action: none;
  -webkit-tap-highlight-color: transparent;
}

.key::before {
  content: '';
  position: absolute;
  left: 2px;
  right: 2px;
  top: 1px;
  height: 1px;
  pointer-events: none;
  background: linear-gradient(
    90deg,
    rgba(255, 255, 255, 0) 0%,
    rgba(255, 255, 255, 0.34) 50%,
    rgba(255, 255, 255, 0) 100%
  );
}

.key:hover:not(:disabled) {
  background: linear-gradient(180deg, #4a4844 0%, #343230 36%, #1d1c1a 100%);
}

.key:active:not(:disabled),
.key.is-latched {
  transform: translateY(3px);
  background: linear-gradient(180deg, #2e2d2b 0%, #222120 38%, #131312 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.12),
    inset 0 0 0 1px rgba(0, 0, 0, 0.65),
    inset 0 5px 8px rgba(0, 0, 0, 0.4),
    0 1px 0 #070706,
    0 2px 4px rgba(0, 0, 0, 0.45);
}

.key:disabled {
  opacity: 0.42;
  filter: saturate(0.5) brightness(0.86);
  cursor: default;
  transform: translateY(1px);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.1),
    inset 0 0 0 1px rgba(0, 0, 0, 0.55),
    0 3px 0 #070706,
    0 4px 6px rgba(0, 0, 0, 0.32);
}

.key-led {
  flex: none;
  width: 18px;
  height: 5px;
  border-radius: 2px;
  background: #1a120a;
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.85), 0 0 0 1px rgba(0, 0, 0, 0.65);
  transition: background 150ms ease, box-shadow 150ms ease;
}

.key.is-latched .key-led,
.key--scan:active:not(:disabled) .key-led {
  background: var(--s77-amber);
  box-shadow: 0 0 7px rgba(255, 160, 70, 0.78), inset 0 1px 1px rgba(255, 255, 255, 0.55);
}

.key-icon {
  flex: none;
  width: 18px;
  height: 11px;
  margin-top: 1px;
  color: rgba(239, 229, 211, 0.86);
  filter: drop-shadow(0 1px 0 rgba(0, 0, 0, 0.5));
}

.key-caption {
  font-size: 6.8px;
  line-height: 1;
  font-weight: 500;
  letter-spacing: 0.1em;
  color: var(--s77-cream-soft);
  text-transform: uppercase;
  white-space: nowrap;
}

.key-caption--pause {
  font-size: 6px;
  letter-spacing: 0.04em;
}

/* -------------------------------------------------------------------------- */
/* Bottom print                                                               */
/* -------------------------------------------------------------------------- */

.face-foot {
  position: relative;
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-width: 0;
  border-top: 1px solid rgba(255, 255, 255, 0.07);
  font-family: var(--font-mono);
  font-size: 6px;
  line-height: 1;
  letter-spacing: 0.18em;
  color: rgba(239, 229, 211, 0.3);
  text-transform: uppercase;
  white-space: nowrap;
}

.foot-mid {
  letter-spacing: 0.24em;
  color: rgba(239, 229, 211, 0.42);
}
</style>
