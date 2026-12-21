<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import AppIcon from '../../../components/AppIcon.vue';
import type { DeckModel } from '../../../core/types';
import { padNumber } from '../../../core/palette';
import type { DeckEmits } from '../../types';
import FieldCassette from './FieldCassette.vue';

const props = defineProps<{
  model: DeckModel;
  interactive?: boolean;
}>();

const emit = defineEmits<DeckEmits>();

const loaded = computed(() => Boolean(props.model.release));
const isPlaying = computed(() => props.model.status === 'playing');
const isScanning = computed(() => props.model.status === 'scanning');
const playDisabled = computed(() => !loaded.value || props.model.status === 'loading');
const pauseDisabled = computed(() => !isPlaying.value && !isScanning.value);
const scanDisabled = computed(
  () => !loaded.value || ['idle', 'loading', 'error'].includes(props.model.status),
);
const ejectDisabled = computed(() => !loaded.value);
const indexDisabled = computed(() => !loaded.value);

const statusLabel = computed(() => {
  switch (props.model.status) {
    case 'loading':
      return 'LOAD';
    case 'playing':
      return 'PLAY';
    case 'paused':
      return 'PAUSE';
    case 'scanning':
      return props.model.scanDirection === 1 ? 'FF' : 'REW';
    case 'ended':
      return 'END';
    case 'error':
      return 'ERROR';
    case 'idle':
    default:
      return 'NO TAPE';
  }
});

const statusTone = computed(() => {
  switch (props.model.status) {
    case 'playing':
      return 'amber';
    case 'scanning':
      return 'hot';
    case 'loading':
      return 'blink';
    case 'paused':
      return 'dim';
    case 'ended':
      return 'dim';
    case 'error':
      return 'red';
    default:
      return 'off';
  }
});

const trackLine = computed(() => {
  const { release, track, trackIndex } = props.model;
  if (!release) return 'DROP A CASSETTE TO BEGIN';
  if (!track) return `${release.tracks.length} TRACKS`;
  return `${padNumber(trackIndex + 1)} · ${track.title}`;
});

const counterDigits = computed(() => {
  const ticks = Math.floor((props.model.programPositionMs / 1000) * 1.25) % 1000;
  return padNumber(ticks, 3).split('');
});

const vuTicks = computed(() => {
  return [-48, -36, -24, -12, 0, 12, 24, 36, 48].map((angle, index) => {
    const rad = (angle * Math.PI) / 180;
    const inner = index === 8 ? 40 : 43;
    const outer = 47;
    return {
      x1: 60 + Math.sin(rad) * inner,
      y1: 70 - Math.cos(rad) * inner,
      x2: 60 + Math.sin(rad) * outer,
      y2: 70 - Math.cos(rad) * outer,
      hot: index >= 7,
    };
  });
});

const angleLeft = ref(0);
const angleRight = ref(0);
const vuAngle = ref(-37);

let rafId: number | null = null;
let lastFrameTs = 0;
let scanHoldActive = false;
let scanHoldListenersAttached = false;

function startAnimationLoop(): void {
  if (rafId !== null) return;
  lastFrameTs = 0;
  const frame = (timestamp: number) => {
    if (!lastFrameTs) lastFrameTs = timestamp;
    const dt = Math.min((timestamp - lastFrameTs) / 1000, 0.06);
    lastFrameTs = timestamp;
    const scanning = props.model.status === 'scanning';
    angleLeft.value += (scanning ? 930 : 68) * dt;
    angleRight.value += (scanning ? 1220 : 86) * dt;
    const t = timestamp / 1000;
    const flutter = scanning ? 1.35 : 1;
    vuAngle.value =
      -13 +
      Math.sin(t * 2.15) * 10 +
      Math.sin(t * 5.6 + 1.2) * 5 * flutter +
      Math.sin(t * 11.2) * 1.9 * flutter;
    rafId = requestAnimationFrame(frame);
  };
  rafId = requestAnimationFrame(frame);
}

function stopAnimationLoop(): void {
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
  lastFrameTs = 0;
}

function onWindowScanRelease(): void {
  endScanHold();
}

function attachScanReleaseListeners(): void {
  if (scanHoldListenersAttached) return;
  scanHoldListenersAttached = true;
  window.addEventListener('pointerup', onWindowScanRelease);
  window.addEventListener('pointercancel', onWindowScanRelease);
  window.addEventListener('blur', onWindowScanRelease);
}

function detachScanReleaseListeners(): void {
  if (!scanHoldListenersAttached) return;
  scanHoldListenersAttached = false;
  window.removeEventListener('pointerup', onWindowScanRelease);
  window.removeEventListener('pointercancel', onWindowScanRelease);
  window.removeEventListener('blur', onWindowScanRelease);
}

function beginScan(direction: -1 | 1): void {
  if (scanDisabled.value) return;
  scanHoldActive = true;
  emit('scan-start', direction);
}

function endScanHold(): void {
  if (!scanHoldActive) return;
  scanHoldActive = false;
  detachScanReleaseListeners();
  emit('scan-end');
}

function startScanPointer(direction: -1 | 1, event: PointerEvent): void {
  if (event.button !== 0 || scanDisabled.value) return;
  event.preventDefault();
  beginScan(direction);
  attachScanReleaseListeners();
}

function onScanKeyDown(direction: -1 | 1, event: KeyboardEvent): void {
  if (event.repeat) return;
  if (event.key !== ' ' && event.key.toLowerCase() !== 'enter') return;
  event.preventDefault();
  if (scanDisabled.value) return;
  beginScan(direction);
}

function onScanKeyUp(event: KeyboardEvent): void {
  if (event.key !== ' ' && event.key.toLowerCase() !== 'enter') return;
  event.preventDefault();
  endScanHold();
}

function pressPlay(): void {
  if (playDisabled.value) return;
  emit('toggle');
}

function pressPause(): void {
  if (pauseDisabled.value) return;
  emit('pause');
}

function pressEject(): void {
  if (ejectDisabled.value) return;
  emit('eject');
}

function openTracks(): void {
  if (indexDisabled.value) return;
  emit('open-tracks');
}

watch(
  () => props.model.status,
  (status) => {
    if (status === 'playing' || status === 'scanning') {
      startAnimationLoop();
    } else {
      stopAnimationLoop();
      vuAngle.value = -37;
    }
  },
);

onMounted(() => {
  if (props.model.status === 'playing' || props.model.status === 'scanning') {
    startAnimationLoop();
  }
});

onBeforeUnmount(() => {
  stopAnimationLoop();
  if (scanHoldActive) {
    scanHoldActive = false;
    detachScanReleaseListeners();
    emit('scan-end');
  }
  detachScanReleaseListeners();
});
</script>

<template>
  <div class="field-stage">
    <div class="field-machine" :class="[`status-${model.status}`]">
      <div class="field-handle" aria-hidden="true">
        <span class="handle-rivet left"></span>
        <span class="handle-rivet right"></span>
      </div>

      <div class="field-body">
        <div class="top-cap">
          <div class="cap-brand">
            <span class="cap-name">FIELD NOTE</span>
            <span class="cap-sub">PORTABLE CASSETTE · STEREO</span>
          </div>
          <div class="cap-right">
            <span class="cap-model">FN-7</span>
            <span class="cap-mark"><i></i>SPINDLE</span>
          </div>
        </div>

        <section class="speaker" aria-label="扬声器">
          <div class="speaker-frame">
            <div class="speaker-grille"></div>
            <span class="speaker-screw one" aria-hidden="true"></span>
            <span class="speaker-screw two" aria-hidden="true"></span>
            <span class="speaker-screw three" aria-hidden="true"></span>
            <span class="speaker-screw four" aria-hidden="true"></span>
            <div class="speaker-badge">
              <span>FULL RANGE</span>
              <i></i>
              <span>LOW NOISE</span>
            </div>
          </div>
        </section>

        <section class="cassette-bay" aria-label="磁带舱">
          <div class="bay-inner">
            <template v-if="model.release">
              <div class="bay-cassette">
                <FieldCassette
                  :release="model.release"
                  :track="model.track"
                  :track-index="model.trackIndex"
                  :angle-left="angleLeft"
                  :angle-right="angleRight"
                />
              </div>
            </template>
            <div v-else class="bay-empty">
              <span class="empty-kicker">NO TAPE</span>
              <strong>把磁带拖到这里</strong>
              <span class="empty-en">DROP A CASSETTE</span>
              <span class="empty-arrow" aria-hidden="true">↘</span>
            </div>
            <span class="bay-hinge top" aria-hidden="true"></span>
            <span class="bay-hinge bottom" aria-hidden="true"></span>
            <div class="door-glass" aria-hidden="true"></div>
            <div class="door-glare" aria-hidden="true"></div>
          </div>
          <span class="bay-latch" aria-hidden="true"></span>
        </section>

        <section class="readout" aria-label="播放状态">
          <span class="status-led" :class="`is-${statusTone}`" aria-hidden="true"></span>
          <div class="readout-copy">
            <span class="readout-label">{{ statusLabel }}</span>
            <strong>{{ model.release?.title || 'NO TAPE LOADED' }}</strong>
            <small>{{ trackLine }}</small>
          </div>
          <div class="counter" aria-hidden="true">
            <span class="counter-caption">COUNTER</span>
            <div class="counter-digits">
              <span v-for="(digit, index) in counterDigits" :key="index">{{ digit }}</span>
            </div>
          </div>
        </section>

        <aside class="side-column">
          <div class="vu-meter" aria-hidden="true">
            <div class="vu-header">
              <span>VU</span>
              <span>LEVEL</span>
            </div>
            <div class="vu-face">
              <svg class="vu-svg" viewBox="0 0 120 74">
                <path class="vu-arc" d="M25.8 39.2 A46 46 0 0 1 94.2 39.2" />
                <path class="vu-arc-hot" d="M 84.1 32.4 A46 46 0 0 1 94.2 39.2" />
                <line
                  v-for="tick in vuTicks"
                  :key="`${tick.x1}-${tick.y1}`"
                  :x1="tick.x1"
                  :y1="tick.y1"
                  :x2="tick.x2"
                  :y2="tick.y2"
                  :class="{ 'is-hot': tick.hot }"
                  class="vu-tick"
                />
                <g :transform="`rotate(${vuAngle.toFixed(2)} 60 70)`">
                  <line class="vu-needle" x1="60" y1="70" x2="60" y2="20" />
                  <circle class="vu-needle-cap" cx="60" cy="70" r="3.6" />
                </g>
                <text x="18" y="57" class="vu-text">-</text>
                <text x="100" y="57" class="vu-text">+</text>
              </svg>
              <div class="vu-glass" aria-hidden="true"></div>
            </div>
          </div>

          <div class="side-plaque">
            <span class="plaque-brand">SPINDLE</span>
            <span class="plaque-model">FIELD NOTE · FN-7</span>
            <span class="plaque-sub">STEREO CASSETTE</span>
          </div>

          <div class="jacks" aria-label="接口">
            <div class="jack">
              <span class="jack-hole"></span>
              <small>PHONES</small>
            </div>
            <div class="jack">
              <span class="jack-hole"></span>
              <small>MIC</small>
            </div>
          </div>
        </aside>

        <div class="key-row" role="group" aria-label="磁带机操作">
          <button
            type="button"
            class="transport-key key-rew"
            :class="{ 'is-engaged': model.scanDirection === -1 && isScanning }"
            :disabled="scanDisabled"
            aria-label="按住快退"
            @pointerdown="startScanPointer(-1, $event)"
            @keydown="onScanKeyDown(-1, $event)"
            @keyup="onScanKeyUp"
            @contextmenu.prevent
          >
            <AppIcon name="rewind" :size="20" />
            <span class="key-name">REW</span>
          </button>
          <button
            type="button"
            class="transport-key key-play"
            :class="{ 'is-engaged': isPlaying }"
            :disabled="playDisabled"
            aria-label="播放或暂停"
            :aria-pressed="isPlaying"
            @click="pressPlay"
          >
            <AppIcon name="play" :size="20" />
            <span class="key-name">PLAY</span>
          </button>
          <button
            type="button"
            class="transport-key key-ff"
            :class="{ 'is-engaged': model.scanDirection === 1 && isScanning }"
            :disabled="scanDisabled"
            aria-label="按住快进"
            @pointerdown="startScanPointer(1, $event)"
            @keydown="onScanKeyDown(1, $event)"
            @keyup="onScanKeyUp"
            @contextmenu.prevent
          >
            <AppIcon name="fast-forward" :size="20" />
            <span class="key-name">FF</span>
          </button>
          <button
            type="button"
            class="transport-key"
            :class="{ 'is-engaged': model.status === 'paused' && loaded }"
            :disabled="pauseDisabled"
            aria-label="暂停"
            @click="pressPause"
          >
            <AppIcon name="pause" :size="20" />
            <span class="key-name">PAUSE</span>
          </button>
          <button
            type="button"
            class="transport-key key-index"
            :disabled="indexDisabled"
            aria-label="打开曲目单"
            @click="openTracks"
          >
            <AppIcon name="tracks" :size="20" />
            <span class="key-name">INDEX</span>
          </button>
          <button
            type="button"
            class="transport-key key-eject"
            :disabled="ejectDisabled"
            aria-label="弹出磁带"
            @click="pressEject"
          >
            <AppIcon name="eject" :size="20" />
            <span class="key-name">EJECT</span>
          </button>
        </div>

        <div class="base-print" aria-hidden="true">
          <span>SERIES 07</span>
          <i></i>
          <span>ANALOG AFTERNOONS</span>
          <i></i>
          <span>4× AA</span>
        </div>
      </div>

      <div class="field-foot left" aria-hidden="true"></div>
      <div class="field-foot right" aria-hidden="true"></div>
    </div>
  </div>
</template>

<style scoped>
.field-stage {
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  overflow: visible;
}

.field-machine {
  position: relative;
  width: 760px;
  height: 520px;
  flex: none;
  filter: drop-shadow(0 30px 28px rgba(0, 0, 0, 0.36));
}

.field-handle {
  position: absolute;
  z-index: 1;
  top: 0;
  left: 50%;
  width: 310px;
  height: 78px;
  transform: translateX(-50%);
  border: 11px solid #3d2b1e;
  border-bottom: 0;
  border-radius: 160px 160px 0 0;
  background: transparent;
  box-shadow:
    inset 0 2px 0 rgba(255, 219, 176, 0.16),
    0 0 0 1px rgba(16, 10, 7, 0.55),
    0 8px 12px rgba(0, 0, 0, 0.24);
}

.field-handle::before {
  content: '';
  position: absolute;
  inset: -9px -8px auto;
  height: 11px;
  border-radius: 160px 160px 0 0;
  background: linear-gradient(180deg, rgba(255, 206, 159, 0.16), transparent 75%);
  pointer-events: none;
}

.handle-rivet {
  position: absolute;
  top: 50%;
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f3d599 0 18%, #a57c45 22% 58%, #4d3421 65%);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.5);
}

.handle-rivet.left {
  left: 58px;
}

.handle-rivet.right {
  right: 58px;
}

.field-body {
  position: absolute;
  left: 0;
  right: 0;
  top: 26px;
  bottom: 10px;
  overflow: hidden;
  border-radius: 31px 31px 25px 25px;
  background:
    radial-gradient(95% 80% at 15% -5%, rgba(255, 255, 255, 0.14), transparent 48%),
    radial-gradient(120% 120% at 80% 105%, rgba(5, 8, 5, 0.48), transparent 48%),
    linear-gradient(165deg, #5e6b53 0%, #4e5c48 36%, #3c4939 70%, #303a2e 100%);
  border: 1px solid rgba(248, 232, 205, 0.22);
  box-shadow:
    inset 0 2px 0 rgba(255, 255, 255, 0.16),
    inset 0 -7px 11px rgba(5, 8, 5, 0.38),
    0 9px 0 rgba(22, 16, 11, 0.45),
    0 20px 24px rgba(0, 0, 0, 0.32);
}

.field-body::before {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 0;
  pointer-events: none;
  background:
    url('/textures/grain.png') center / 420px auto,
    linear-gradient(90deg, rgba(255, 255, 255, 0.04), transparent 12%, transparent 88%, rgba(0, 0, 0, 0.12));
  opacity: 0.5;
  mix-blend-mode: soft-light;
}

.top-cap {
  position: absolute;
  z-index: 4;
  top: 0;
  left: 0;
  right: 0;
  height: 43px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 24px 0 27px;
  color: #362a1e;
  border-radius: 30px 30px 15px 15px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.4), transparent 38%),
    url('/textures/paper.png') center / cover,
    linear-gradient(180deg, #efe3ce, #d3c09e);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.65),
    inset 0 -2px 0 rgba(94, 68, 39, 0.22),
    0 5px 9px rgba(20, 14, 9, 0.25);
}

.cap-brand {
  display: flex;
  align-items: baseline;
  gap: 12px;
  min-width: 0;
}

.cap-name {
  font-family: var(--font-display);
  font-weight: 700;
  font-size: 22px;
  letter-spacing: 0.015em;
  line-height: 1;
}

.cap-sub {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.15em;
  color: rgba(54, 42, 30, 0.58);
  white-space: nowrap;
}

.cap-right {
  display: flex;
  align-items: center;
  gap: 13px;
  font-family: var(--font-mono);
}

.cap-model {
  padding: 3px 7px 2px;
  border: 1px solid rgba(54, 42, 30, 0.35);
  border-radius: 4px;
  font-size: 9px;
  letter-spacing: 0.08em;
  opacity: 0.7;
}

.cap-mark {
  display: flex;
  align-items: center;
  gap: 5px;
  font-size: 8px;
  letter-spacing: 0.14em;
  color: rgba(54, 42, 30, 0.68);
}

.cap-mark i {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--orange-deep);
}

.speaker {
  position: absolute;
  z-index: 2;
  left: 23px;
  top: 56px;
  width: 228px;
  height: 318px;
}

.speaker-frame {
  position: absolute;
  inset: 0;
  overflow: hidden;
  border-radius: 18px;
  background:
    linear-gradient(145deg, rgba(255, 255, 255, 0.11), transparent 35%),
    linear-gradient(160deg, #1e241d, #111611 60%, #1d231b);
  border: 1px solid rgba(242, 231, 213, 0.18);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.12),
    inset 0 -8px 14px rgba(0, 0, 0, 0.36),
    0 3px 7px rgba(0, 0, 0, 0.25);
}

.speaker-grille {
  position: absolute;
  inset: 12px;
  border-radius: 12px;
  background-color: #0e120e;
  background-image:
    radial-gradient(circle at 2.2px 2.2px, #070806 0 2.2px, transparent 2.7px),
    radial-gradient(circle at 4px 4px, rgba(255, 255, 255, 0.09) 0 0.8px, transparent 1.2px);
  background-size: 14px 14px, 14px 14px;
  background-position: 0 0, 1px 1px;
  box-shadow:
    inset 0 3px 8px rgba(0, 0, 0, 0.7),
    inset 0 0 0 2px rgba(255, 255, 255, 0.025);
  filter: contrast(1.05);
}

.speaker-grille::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background:
    linear-gradient(110deg, rgba(255, 255, 255, 0.08), transparent 24%, transparent 72%, rgba(0, 0, 0, 0.28)),
    radial-gradient(ellipse at 50% 50%, transparent 35%, rgba(0, 0, 0, 0.36) 100%);
}

.speaker-screw {
  position: absolute;
  z-index: 2;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #a7aa9d 0 18%, #4f5448 25% 60%, #171b16 70%);
  box-shadow: 0 1px 1px rgba(0, 0, 0, 0.5);
}

.speaker-screw.one {
  top: 8px;
  left: 8px;
}

.speaker-screw.two {
  top: 8px;
  right: 8px;
}

.speaker-screw.three {
  bottom: 8px;
  left: 8px;
}

.speaker-screw.four {
  right: 8px;
  bottom: 8px;
}

.speaker-badge {
  position: absolute;
  z-index: 2;
  left: 50%;
  bottom: 22px;
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 5px 9px 4px;
  transform: translateX(-50%);
  color: #d7c6a8;
  border: 1px solid rgba(211, 191, 158, 0.34);
  border-radius: 4px;
  background: rgba(10, 13, 9, 0.6);
  font-family: var(--font-mono);
  font-size: 6.5px;
  letter-spacing: 0.11em;
  white-space: nowrap;
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.35);
}

.speaker-badge i {
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: var(--orange);
}

.cassette-bay {
  position: absolute;
  z-index: 3;
  left: 270px;
  top: 56px;
  width: 338px;
  height: 214px;
}

.bay-inner {
  position: absolute;
  inset: 0;
  overflow: hidden;
  border-radius: 17px;
  background:
    radial-gradient(ellipse at 50% 42%, rgba(73, 60, 43, 0.4), transparent 60%),
    linear-gradient(160deg, #242c23 0%, #121711 55%, #0b0e0a 100%);
  border: 1px solid rgba(242, 231, 213, 0.2);
  box-shadow:
    inset 0 8px 18px rgba(0, 0, 0, 0.62),
    inset 0 -2px 0 rgba(255, 255, 255, 0.07),
    0 3px 0 rgba(255, 255, 255, 0.05);
}

.bay-inner::before {
  content: '';
  position: absolute;
  z-index: 4;
  inset: 0;
  pointer-events: none;
  border-radius: 17px;
  box-shadow: inset 0 0 0 7px rgba(19, 26, 19, 0.5), inset 0 0 0 8px rgba(255, 255, 255, 0.045);
}

.bay-cassette {
  position: absolute;
  z-index: 2;
  width: 290px;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%) rotate(-0.45deg);
}

.bay-empty {
  position: absolute;
  z-index: 2;
  top: 50%;
  left: 50%;
  width: 265px;
  padding: 17px 20px 16px;
  transform: translate(-50%, -50%) rotate(-1.25deg);
  color: #3a2d20;
  text-align: center;
  border: 1px dashed rgba(74, 53, 33, 0.55);
  border-radius: 4px;
  background:
    linear-gradient(160deg, rgba(255, 255, 255, 0.25), transparent 45%),
    url('/textures/paper.png') center / cover,
    #e4d4b9;
  box-shadow: 0 8px 14px rgba(0, 0, 0, 0.45);
}

.empty-kicker {
  display: block;
  font-family: var(--font-mono);
  font-size: 7.5px;
  letter-spacing: 0.18em;
  opacity: 0.52;
}

.bay-empty strong {
  display: block;
  margin-top: 8px;
  font-family: var(--font-display);
  font-size: 23px;
  font-weight: 500;
  letter-spacing: -0.015em;
}

.empty-en {
  display: block;
  margin-top: 8px;
  font-family: var(--font-mono);
  font-size: 7.5px;
  letter-spacing: 0.13em;
  opacity: 0.48;
}

.empty-arrow {
  position: absolute;
  right: -13px;
  bottom: -17px;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  color: var(--cream);
  background: var(--orange-deep);
  border-radius: 50%;
  font-size: 18px;
  box-shadow: 0 4px 7px rgba(0, 0, 0, 0.35), inset 0 1px 0 rgba(255, 255, 255, 0.22);
}

.bay-hinge {
  position: absolute;
  z-index: 5;
  right: 8px;
  width: 9px;
  height: 34px;
  border-radius: 3px;
  background: linear-gradient(90deg, #2b3229, #7e8b74 50%, #232a22);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.5);
}

.bay-hinge.top {
  top: 34px;
}

.bay-hinge.bottom {
  bottom: 34px;
}

.bay-latch {
  position: absolute;
  z-index: 6;
  left: 50%;
  bottom: -5px;
  width: 54px;
  height: 11px;
  transform: translateX(-50%);
  border-radius: 0 0 5px 5px;
  background: linear-gradient(180deg, #a99574, #786649);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.3), 0 3px 4px rgba(0, 0, 0, 0.4);
}

.bay-latch::after {
  content: '';
  position: absolute;
  left: 50%;
  top: 3px;
  width: 20px;
  height: 3px;
  transform: translateX(-50%);
  border-radius: 2px;
  background: rgba(35, 25, 17, 0.55);
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.35);
}

.door-glass {
  position: absolute;
  z-index: 7;
  inset: 0;
  pointer-events: none;
  border-radius: 17px;
  background:
    linear-gradient(108deg, rgba(255, 255, 255, 0.08), transparent 25%, transparent 76%, rgba(0, 0, 0, 0.06)),
    linear-gradient(to bottom, rgba(255, 255, 255, 0.04), transparent 25%);
}

.door-glare {
  position: absolute;
  z-index: 8;
  top: -55%;
  left: -22%;
  width: 37%;
  height: 230%;
  pointer-events: none;
  transform: rotate(23deg);
  background: linear-gradient(90deg, transparent, rgba(255, 241, 216, 0.07) 40%, rgba(255, 241, 216, 0.13) 50%, transparent);
  filter: blur(1px);
}

.readout {
  position: absolute;
  z-index: 3;
  left: 270px;
  top: 279px;
  width: 338px;
  height: 84px;
  display: flex;
  align-items: center;
  gap: 11px;
  padding: 0 14px;
  overflow: hidden;
  border-radius: 13px;
  background:
    linear-gradient(160deg, rgba(255, 255, 255, 0.08), transparent 35%),
    linear-gradient(160deg, #141e16, #0b100c 68%, #172017);
  border: 1px solid rgba(242, 231, 213, 0.19);
  box-shadow:
    inset 0 4px 10px rgba(0, 0, 0, 0.48),
    inset 0 0 0 1px rgba(255, 255, 255, 0.02),
    0 2px 5px rgba(0, 0, 0, 0.2);
}

.readout::after {
  content: '';
  position: absolute;
  inset: 0;
  pointer-events: none;
  background: linear-gradient(110deg, rgba(255, 255, 255, 0.06), transparent 28%, transparent 76%, rgba(0, 0, 0, 0.2));
}

.status-led {
  position: relative;
  z-index: 1;
  width: 8px;
  height: 8px;
  flex: none;
  border-radius: 50%;
  background: #342a1e;
  box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.6);
}

.status-led.is-off {
  background: #2a251d;
}

.status-led.is-amber {
  background: #ffc06e;
  box-shadow: 0 0 9px rgba(255, 172, 88, 0.8), inset 0 1px 0 rgba(255, 255, 255, 0.5);
}

.status-led.is-hot {
  background: var(--orange);
  box-shadow: 0 0 12px rgba(230, 91, 51, 0.9), inset 0 1px 0 rgba(255, 255, 255, 0.4);
  animation: spindle-light-breathe 650ms ease-in-out infinite;
}

.status-led.is-blink {
  background: #ffb25e;
  box-shadow: 0 0 8px rgba(255, 170, 80, 0.7);
  animation: spindle-light-breathe 900ms ease-in-out infinite;
}

.status-led.is-dim {
  background: #b87a3f;
  box-shadow: 0 0 3px rgba(184, 122, 63, 0.4);
}

.status-led.is-red {
  background: #e0573e;
  box-shadow: 0 0 9px rgba(224, 87, 62, 0.8);
}

.readout-copy {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
  gap: 2px;
  color: var(--cream);
}

.readout-label {
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.19em;
  color: #d5a163;
}

.readout-copy strong {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 500;
  line-height: 1.05;
  letter-spacing: -0.01em;
  color: #f5ebda;
}

.readout-copy small {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-family: var(--font-mono);
  font-size: 7px;
  letter-spacing: 0.01em;
  color: rgba(242, 231, 213, 0.55);
}

.counter {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 4px;
  flex: none;
}

.counter-caption {
  font-family: var(--font-mono);
  font-size: 6px;
  letter-spacing: 0.16em;
  color: rgba(242, 231, 213, 0.35);
}

.counter-digits {
  display: flex;
  gap: 2px;
  padding: 3px 3px 2px;
  border-radius: 4px;
  background: #0e0d0a;
  box-shadow: inset 0 2px 3px rgba(0, 0, 0, 0.75), 0 1px 0 rgba(255, 255, 255, 0.07);
}

.counter-digits span {
  display: grid;
  place-items: center;
  width: 13px;
  height: 20px;
  border-radius: 2px;
  background: linear-gradient(180deg, #1e1c17, #11100d);
  color: #e9dcc7;
  font-family: var(--font-mono);
  font-size: 16px;
  font-weight: 500;
  line-height: 1;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.09);
}

.side-column {
  position: absolute;
  z-index: 3;
  left: 624px;
  top: 56px;
  width: 112px;
}

.vu-meter {
  position: relative;
  width: 112px;
  height: 110px;
  overflow: hidden;
  border-radius: 9px;
  border: 1px solid rgba(24, 18, 13, 0.65);
  background: linear-gradient(160deg, #63543f, #332a1f);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.26),
    0 3px 7px rgba(0, 0, 0, 0.33);
}

.vu-header {
  display: flex;
  justify-content: space-between;
  padding: 6px 8px 0;
  color: #2e2419;
  font-family: var(--font-mono);
  font-size: 6px;
  font-weight: 600;
  letter-spacing: 0.1em;
  opacity: 0.66;
}

.vu-face {
  position: absolute;
  left: 6px;
  right: 6px;
  top: 21px;
  bottom: 6px;
  overflow: hidden;
  border-radius: 5px;
  background:
    radial-gradient(130% 100% at 50% 100%, #faf0d8 0%, #e7d5b1 55%, #c4af8a 100%);
  box-shadow:
    inset 0 2px 7px rgba(67, 46, 24, 0.4),
    inset 0 0 0 1px rgba(83, 59, 33, 0.28);
}

.vu-svg {
  width: 100%;
  height: 100%;
  display: block;
}

.vu-arc {
  fill: none;
  stroke: rgba(56, 41, 27, 0.68);
  stroke-width: 1.2;
}

.vu-arc-hot {
  fill: none;
  stroke: #b84428;
  stroke-width: 2;
  stroke-linecap: round;
}

.vu-tick {
  stroke: rgba(53, 39, 25, 0.7);
  stroke-width: 1.15;
}

.vu-tick.is-hot {
  stroke: #b84428;
}

.vu-needle {
  stroke: #b43e22;
  stroke-width: 1.4;
  stroke-linecap: round;
}

.vu-needle-cap {
  fill: #231a12;
  stroke: rgba(245, 229, 202, 0.35);
  stroke-width: 0.8;
}

.vu-text {
  font-family: var(--font-mono);
  font-size: 6px;
  fill: rgba(58, 42, 26, 0.65);
}

.vu-glass {
  position: absolute;
  inset: 0;
  pointer-events: none;
  border-radius: 5px;
  background:
    linear-gradient(115deg, rgba(255, 255, 255, 0.35), transparent 28%, transparent 70%, rgba(91, 63, 35, 0.08)),
    linear-gradient(to bottom, transparent 55%, rgba(94, 63, 33, 0.12));
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22);
}

.side-plaque {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  width: 112px;
  height: 62px;
  margin-top: 12px;
  overflow: hidden;
  color: #e7d5b8;
  border: 1px solid rgba(242, 231, 213, 0.17);
  border-radius: 6px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.08), transparent 45%),
    #242b23;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.1), 0 2px 5px rgba(0, 0, 0, 0.25);
}

.plaque-brand {
  font-family: var(--font-display);
  font-size: 17px;
  font-weight: 600;
  letter-spacing: 0.04em;
  line-height: 1;
}

.plaque-model,
.plaque-sub {
  font-family: var(--font-mono);
  font-size: 5.5px;
  letter-spacing: 0.09em;
  color: rgba(242, 231, 213, 0.5);
}

.plaque-sub {
  font-size: 5px;
  letter-spacing: 0.14em;
}

.jacks {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  margin-top: 12px;
  padding: 12px 0 11px;
  width: 112px;
  border: 1px solid rgba(242, 231, 213, 0.1);
  border-radius: 8px;
  background: linear-gradient(160deg, rgba(40, 49, 38, 0.88), rgba(21, 28, 22, 0.8));
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.07);
}

.jack {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
}

.jack-hole {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background:
    radial-gradient(circle at 50% 50%, #070806 0 33%, #2a2c26 36% 49%, #6b6b5c 51% 59%, #1c1f1a 62% 100%);
  box-shadow:
    inset 0 2px 4px rgba(0, 0, 0, 0.8),
    0 1px 0 rgba(255, 255, 255, 0.14);
}

.jack small {
  font-family: var(--font-mono);
  font-size: 5.5px;
  letter-spacing: 0.15em;
  color: rgba(242, 231, 213, 0.46);
}

.key-row {
  position: absolute;
  z-index: 4;
  left: 23px;
  right: 23px;
  top: 384px;
  height: 66px;
  display: flex;
  align-items: stretch;
  gap: 8px;
}

.transport-key {
  position: relative;
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  height: 62px;
  padding: 0;
  color: #35291e;
  border: 1px solid rgba(255, 255, 255, 0.45);
  border-radius: 8px 8px 11px 11px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.58), transparent 40%),
    linear-gradient(180deg, #f2e6d2 0%, #e2d1b4 74%, #c5b08d 100%);
  box-shadow:
    0 4px 0 #8c775a,
    0 4px 0 1px rgba(65, 46, 28, 0.44),
    0 8px 10px rgba(0, 0, 0, 0.34),
    inset 0 1px 0 rgba(255, 255, 255, 0.48);
  cursor: pointer;
  transition: transform 80ms ease, box-shadow 80ms ease, filter 160ms ease;
  user-select: none;
  touch-action: none;
}

.transport-key:hover:not(:disabled) {
  filter: brightness(1.05);
}

.transport-key:active:not(:disabled),
.transport-key.is-engaged {
  transform: translateY(4px);
  box-shadow:
    0 0 0 #8c775a,
    0 0 0 1px rgba(65, 46, 28, 0.4),
    0 3px 5px rgba(0, 0, 0, 0.3),
    inset 0 2px 4px rgba(73, 52, 31, 0.28);
}

.transport-key:disabled {
  opacity: 0.56;
  cursor: default;
  filter: saturate(0.76);
}

.transport-key .key-name {
  font-family: var(--font-mono);
  font-size: 7.5px;
  font-weight: 500;
  letter-spacing: 0.12em;
  line-height: 1;
}

.transport-key.key-play {
  color: #24130b;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.38), transparent 42%),
    linear-gradient(180deg, #f29a6f 0%, #e0643b 74%, #b9421d 100%);
  border-color: rgba(255, 219, 192, 0.6);
  box-shadow:
    0 4px 0 #7b2f15,
    0 4px 0 1px rgba(49, 22, 10, 0.44),
    0 8px 10px rgba(0, 0, 0, 0.34),
    inset 0 1px 0 rgba(255, 255, 255, 0.36);
}

.transport-key.key-play:active:not(:disabled),
.transport-key.key-play.is-engaged {
  box-shadow:
    0 0 0 #7b2f15,
    0 0 0 1px rgba(49, 22, 10, 0.48),
    0 3px 5px rgba(0, 0, 0, 0.3),
    inset 0 2px 4px rgba(72, 24, 8, 0.36);
}

.transport-key.key-index {
  color: #d9c5a5;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.12), transparent 40%),
    linear-gradient(180deg, #3a4234, #22291f 65%, #161c16);
  border-color: rgba(242, 231, 213, 0.2);
  box-shadow:
    0 4px 0 #0c100c,
    0 4px 0 1px rgba(0, 0, 0, 0.45),
    0 8px 10px rgba(0, 0, 0, 0.34),
    inset 0 1px 0 rgba(255, 255, 255, 0.13);
}

.transport-key.key-index:active:not(:disabled) {
  box-shadow:
    0 0 0 #0c100c,
    0 0 0 1px rgba(0, 0, 0, 0.45),
    0 3px 5px rgba(0, 0, 0, 0.3),
    inset 0 2px 4px rgba(0, 0, 0, 0.35);
}

.base-print {
  position: absolute;
  z-index: 2;
  left: 0;
  right: 0;
  bottom: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  font-family: var(--font-mono);
  font-size: 5.5px;
  letter-spacing: 0.17em;
  color: rgba(242, 231, 213, 0.3);
}

.base-print i {
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: rgba(230, 91, 51, 0.64);
}

.field-foot {
  position: absolute;
  z-index: 0;
  bottom: 1px;
  width: 165px;
  height: 13px;
  border-radius: 0 0 9px 9px;
  background: linear-gradient(180deg, #201811, #0e0b08);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.07), 0 3px 5px rgba(0, 0, 0, 0.35);
}

.field-foot.left {
  left: 44px;
}

.field-foot.right {
  right: 44px;
}
</style>
