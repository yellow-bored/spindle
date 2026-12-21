<script setup lang="ts">
/**
 * Classic CD — a compact dark top-loading portable CD player, D-50-inspired (1984).
 *
 * The deck is a pure skin: it reads `model` and emits intents only. The lid is
 * driven by the application through `doorOpen`; opening/closing the lid never
 * emits `toggle`, so media can be inserted with the transport still stopped.
 */
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import { formatTime, padNumber } from '../../../core/palette';
import type { DeckModel } from '../../../core/types';
import type { DeckEmits } from '../../types';

const props = defineProps<{ model: DeckModel; doorOpen?: boolean; interactive?: boolean }>();
const emit = defineEmits<DeckEmits>();

/** Degrees per second of the visible disc. */
const SPIN_PLAYING = 104;
const SPIN_SCANNING = 620;

const discAngle = ref(0);
let spinFrame = 0;
let spinLast = 0;
let spinSpeed = 0;
let mounted = false;

const MODE_SPEECH: Record<string, string> = {
  OPEN: '舱盖打开',
  LOAD: '正在读取光盘',
  PLAY: '正在播放',
  PAUSE: '已暂停',
  SCAN: '正在扫描',
  END: '播放结束',
  ERR: '播放出错',
  STOP: '已停止',
};

const status = computed(() => props.model.status);
const release = computed(() => props.model.release);
const hasRelease = computed(() => release.value !== null);
const lidOpen = computed(() => props.doorOpen === true);
const interactive = computed(() => props.interactive !== false);
const isPlaying = computed(() => status.value === 'playing');
const isScanning = computed(() => status.value === 'scanning');
const isLoading = computed(() => status.value === 'loading');
const isError = computed(() => status.value === 'error');

/** Transport needs a closed lid, an inserted disc and a settled engine. */
const transportReady = computed(
  () =>
    interactive.value &&
    hasRelease.value &&
    !lidOpen.value &&
    !isLoading.value &&
    !isError.value,
);
const canToggle = transportReady;
const canSkip = transportReady;
const canStop = computed(
  () =>
    interactive.value &&
    hasRelease.value &&
    !lidOpen.value &&
    (isPlaying.value || status.value === 'paused' || isScanning.value),
);
const canDoor = computed(() => interactive.value);

const modeText = computed(() => {
  if (isError.value) return 'ERR';
  if (isLoading.value) return 'LOAD';
  if (lidOpen.value) return 'OPEN';
  switch (status.value) {
    case 'playing':
      return 'PLAY';
    case 'paused':
      return 'PAUSE';
    case 'scanning':
      return 'SCAN';
    case 'ended':
      return 'END';
    case 'idle':
      return hasRelease.value ? 'STOP' : 'OPEN';
    default:
      return 'STOP';
  }
});

const modeBlink = computed(
  () =>
    modeText.value === 'PAUSE' ||
    (modeText.value === 'OPEN' && !lidOpen.value && !hasRelease.value),
);

const elapsedText = computed(() =>
  hasRelease.value ? formatTime(props.model.trackPositionMs) : '--:--',
);
const totalText = computed(() =>
  hasRelease.value ? formatTime(props.model.trackDurationMs) : '--:--',
);
const trackText = computed(() => {
  if (!hasRelease.value || props.model.trackCount <= 0) return '--/--';
  return `${padNumber(props.model.trackIndex + 1, 2)}/${padNumber(props.model.trackCount, 2)}`;
});
const lcdLabel = computed(() => {
  if (!release.value) {
    return lidOpen.value ? '舱盖打开，托盘空着，请放入光盘。' : '未放入光盘，舱盖关闭。';
  }
  const mode = MODE_SPEECH[modeText.value] ?? modeText.value;
  return `${release.value.title}，${release.value.artist}；${mode}，曲目 ${trackText.value}，${elapsedText.value} / ${totalText.value}。`;
});
const discStyle = computed(() => ({
  transform: `rotate(${discAngle.value.toFixed(2)}deg)`,
}));

/* ------------------------------------------------------------------ */
/* Disc spin (rAF, independent from model time)                        */
/* ------------------------------------------------------------------ */

function spinTarget(): number {
  if (lidOpen.value) return 0;
  if (isPlaying.value) return SPIN_PLAYING;
  if (isScanning.value) return SPIN_SCANNING;
  return 0;
}

function spinTick(now: number): void {
  spinFrame = 0;
  if (!mounted) return;
  if (spinLast === 0) spinLast = now;
  const elapsed = Math.min(Math.max(now - spinLast, 0), 80) / 1000;
  spinLast = now;

  const target = spinTarget();
  const response = target > spinSpeed ? 7 : 10;
  spinSpeed += (target - spinSpeed) * (1 - Math.exp(-response * elapsed));
  if (Math.abs(target - spinSpeed) < 0.4) spinSpeed = target;

  if (spinSpeed > 0) {
    discAngle.value = (discAngle.value + spinSpeed * elapsed) % 360;
  }

  if (spinSpeed !== target || target !== 0) {
    spinFrame = requestAnimationFrame(spinTick);
  } else {
    spinSpeed = 0;
    spinLast = 0;
  }
}

function kickSpin(): void {
  if (!mounted || spinFrame !== 0) return;
  if (spinTarget() === 0 && spinSpeed < 0.4) {
    spinSpeed = 0;
    return;
  }
  spinLast = 0;
  spinFrame = requestAnimationFrame(spinTick);
}

watch([status, lidOpen], () => kickSpin());

/* ------------------------------------------------------------------ */
/* Transport intents                                                   */
/* ------------------------------------------------------------------ */

function onToggleDoor(): void {
  if (canDoor.value) emit('toggle-door');
}

function onToggle(): void {
  if (canToggle.value) emit('toggle');
}

function onStop(): void {
  if (canStop.value) emit('pause');
}

function onPrevious(): void {
  if (canSkip.value) emit('previous');
}

function onNext(): void {
  if (canSkip.value) emit('next');
}

onMounted(() => {
  mounted = true;
  kickSpin();
});

onBeforeUnmount(() => {
  mounted = false;
  if (spinFrame !== 0) {
    cancelAnimationFrame(spinFrame);
    spinFrame = 0;
  }
});
</script>

<template>
  <div
    class="classic-cd"
    :class="{
      'is-open': lidOpen,
      'is-empty': !hasRelease,
      'is-static': !interactive,
    }"
  >
    <div class="cd-player" role="group" aria-label="便携式 CD 播放器">
      <div class="cd-shadow" aria-hidden="true"></div>

      <!-- Top surface: one huge round lid over the disc bay. -->
      <div class="cd-top">
        <span class="cd-top-grain" aria-hidden="true"></span>

        <div class="cd-lid-bay">
          <div class="cd-bay" aria-hidden="true">
            <span class="cd-bay-rim"></span>
            <span class="cd-bay-well"></span>
            <span class="cd-bay-lens"></span>

            <div v-if="release" class="cd-disc" :style="discStyle">
              <span class="cd-disc-foil"></span>
              <span class="cd-disc-irid"></span>
              <span class="cd-disc-label">
                <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
                <span class="cd-disc-hole"></span>
              </span>
              <span class="cd-disc-glint"></span>
            </div>
            <div v-else-if="lidOpen" class="cd-bay-hint">
              <span class="cd-bay-ghost"></span>
              <span class="cd-bay-hint-text">INSERT DISC</span>
            </div>

            <span class="cd-bay-glare"></span>
            <span class="cd-spindle"></span>

            <!-- Spring clamp: swings down over the spindle as the lid rises. -->
            <div class="cd-clamp">
              <span class="cd-clamp-arm">
                <span class="cd-clamp-text">CAUTION</span>
              </span>
              <span class="cd-clamp-head"></span>
            </div>
          </div>

          <span class="cd-bay-shade" aria-hidden="true"></span>

          <button
            type="button"
            class="cd-lid"
            :class="{ 'is-open': lidOpen }"
            :disabled="!canDoor"
            :aria-label="lidOpen ? '合上舱盖' : '打开舱盖'"
            @click="onToggleDoor"
          >
            <span class="cd-lid-face" aria-hidden="true"></span>
            <span class="cd-lid-window" aria-hidden="true"></span>
            <span class="cd-lid-glare" aria-hidden="true"></span>
            <span class="cd-lid-ring" aria-hidden="true"></span>
            <span class="cd-lid-print" aria-hidden="true">
              <span class="cd-lid-print-name">COMPACT DISC</span>
              <span class="cd-lid-print-type">DIGITAL AUDIO</span>
            </span>
          </button>

          <span class="cd-hinge cd-hinge--left" aria-hidden="true"></span>
          <span class="cd-hinge cd-hinge--right" aria-hidden="true"></span>
        </div>

        <button
          type="button"
          class="cd-open-key"
          :disabled="!canDoor"
          :aria-pressed="lidOpen"
          aria-label="打开或合上舱盖"
          title="OPEN"
          @click="onToggleDoor"
        >
          <span class="cd-open-face" aria-hidden="true"></span>
          <span class="cd-open-label" aria-hidden="true">OPEN</span>
        </button>
      </div>

      <!-- Front edge: period LCD and the transport keys. -->
      <div class="cd-front">
        <span class="cd-front-trim" aria-hidden="true"></span>

        <div
          class="cd-lcd"
          :class="{ 'is-empty': !hasRelease, 'is-error': isError }"
          role="img"
          :aria-label="lcdLabel"
        >
          <div class="cd-lcd-top">
            <span class="cd-lcd-mode" :class="{ 'is-blinking': modeBlink }">{{ modeText }}</span>
            <span class="cd-lcd-track">{{ trackText }}</span>
          </div>
          <div class="cd-lcd-time">
            <span class="cd-lcd-elapsed" :class="{ 'is-long': elapsedText.length > 5 }">
              {{ elapsedText }}
            </span>
            <span class="cd-lcd-total">
              <span v-if="hasRelease" class="cd-lcd-sep" aria-hidden="true">/</span>{{ totalText }}
            </span>
          </div>
        </div>

        <div class="cd-keys" role="group" aria-label="播放控制">
          <div class="cd-key-pair">
            <button
              type="button"
              class="cd-key cd-key--play"
              :disabled="!canToggle"
              :aria-pressed="isPlaying"
              aria-label="播放或暂停"
              title="播放 / 暂停"
              @click="onToggle"
            >
              <svg
                v-if="isPlaying"
                class="cd-key-icon"
                viewBox="0 0 16 16"
                aria-hidden="true"
                focusable="false"
              >
                <path d="M4.2 3h2.7v10H4.2zM9.1 3h2.7v10H9.1z" />
              </svg>
              <svg
                v-else
                class="cd-key-icon"
                viewBox="0 0 16 16"
                aria-hidden="true"
                focusable="false"
              >
                <path d="M4.4 2.6v10.8L13.8 8z" />
              </svg>
            </button>

            <button
              type="button"
              class="cd-key"
              :disabled="!canStop"
              aria-label="停止（暂停）"
              title="停止"
              @click="onStop"
            >
              <svg class="cd-key-icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M3.6 3.6h8.8v8.8H3.6z" />
              </svg>
            </button>
          </div>

          <div class="cd-key-pair">
            <button
              type="button"
              class="cd-key"
              :disabled="!canSkip"
              aria-label="上一曲"
              title="上一曲"
              @click="onPrevious"
            >
              <svg class="cd-key-icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M2.9 3h1.7v10H2.9zM13 3 5.8 8l7.2 5z" />
              </svg>
            </button>

            <button
              type="button"
              class="cd-key"
              :disabled="!canSkip"
              aria-label="下一曲"
              title="下一曲"
              @click="onNext"
            >
              <svg class="cd-key-icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M11.4 3h1.7v10h-1.7zM3 3l7.2 5L3 13z" />
              </svg>
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* ------------------------------------------------------------------ */
/* Host + object                                                       */
/* ------------------------------------------------------------------ */

.classic-cd {
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  overflow: visible;
  background: transparent;
  color: #c9cecd;
  font-family: var(--font-sans);
}

.cd-player {
  position: relative;
  flex: none;
  width: 252px;
  height: 230px;
}

.cd-shadow {
  position: absolute;
  z-index: 0;
  left: 10px;
  right: 10px;
  top: 186px;
  bottom: 0;
  border-radius: 50%;
  background: radial-gradient(ellipse at 50% 38%, rgba(0, 0, 0, 0.55) 0%, rgba(0, 0, 0, 0.26) 46%, rgba(0, 0, 0, 0) 72%);
  filter: blur(6px);
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Top surface                                                         */
/* ------------------------------------------------------------------ */

.cd-top {
  position: absolute;
  z-index: 1;
  left: 0;
  top: 0;
  width: 252px;
  height: 176px;
  border-radius: 17px 17px 9px 9px;
  background:
    radial-gradient(120% 100% at 18% -6%, rgba(255, 255, 255, 0.16) 0%, rgba(255, 255, 255, 0) 52%),
    linear-gradient(145deg, #3b3f43 0%, #2e3236 34%, #24272a 66%, #1a1d1f 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.24),
    inset 1px 0 1px rgba(255, 255, 255, 0.08),
    inset -1px 0 2px rgba(0, 0, 0, 0.5),
    inset 0 -2px 4px rgba(0, 0, 0, 0.35),
    0 0 0 1px rgba(5, 6, 7, 0.7),
    0 10px 16px -6px rgba(0, 0, 0, 0.55);
}

.cd-top-grain {
  position: absolute;
  inset: 0;
  z-index: 0;
  border-radius: inherit;
  background: url('/textures/grain.png') center / 130px 130px repeat;
  mix-blend-mode: soft-light;
  opacity: 0.4;
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Lid + bay (perspective stage)                                       */
/* ------------------------------------------------------------------ */

.cd-lid-bay {
  position: absolute;
  z-index: 3;
  left: 40px;
  top: 2px;
  width: 172px;
  height: 172px;
  perspective: 720px;
  perspective-origin: 50% 0%;
  pointer-events: none;
}

.cd-bay {
  position: absolute;
  inset: 0;
  z-index: 1;
  border-radius: 50%;
  pointer-events: none;
}

.cd-bay-rim {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background:
    linear-gradient(145deg, rgba(255, 255, 255, 0.28) 0%, rgba(255, 255, 255, 0) 28%, rgba(0, 0, 0, 0.32) 68%, rgba(255, 255, 255, 0.1) 100%),
    linear-gradient(160deg, #3d4245 0%, #2c3033 45%, #1f2225 100%);
  box-shadow:
    inset 0 2px 2px rgba(255, 255, 255, 0.2),
    inset 0 0 0 1px rgba(255, 255, 255, 0.08),
    inset 0 -3px 5px rgba(0, 0, 0, 0.65),
    0 2px 4px rgba(0, 0, 0, 0.55);
}

.cd-bay-well {
  position: absolute;
  inset: 8px;
  border-radius: 50%;
  background:
    repeating-radial-gradient(
      circle at 50% 50%,
      rgba(255, 255, 255, 0.035) 0 1px,
      rgba(0, 0, 0, 0.14) 1px 2px,
      transparent 2px 6px
    ),
    radial-gradient(circle at 50% 44%, #2e3336 0%, #1e2225 38%, #111416 68%, #0b0d0f 100%);
  box-shadow:
    inset 0 9px 15px rgba(0, 0, 0, 0.92),
    inset 0 -3px 5px rgba(255, 255, 255, 0.06),
    0 0 0 1.5px rgba(0, 0, 0, 0.7),
    0 0 0 2.5px rgba(255, 255, 255, 0.12);
}

.cd-bay-lens {
  position: absolute;
  z-index: 1;
  left: 68%;
  top: 70%;
  width: 19px;
  height: 19px;
  margin: -9.5px 0 0 -9.5px;
  border-radius: 50%;
  background: radial-gradient(circle at 38% 32%, #7894a8 0%, #3b586c 34%, #15232e 68%, #070b0e 100%);
  box-shadow:
    0 0 0 2px rgba(5, 8, 10, 0.72),
    0 0 6px rgba(95, 160, 210, 0.14),
    inset 0 0 4px rgba(170, 215, 255, 0.18);
}

/* Empty tray prompt. */
.cd-bay-hint {
  position: absolute;
  inset: 0;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 5px;
  pointer-events: none;
}

.cd-bay-ghost {
  width: 96px;
  height: 96px;
  border: 1px dashed rgba(238, 243, 245, 0.32);
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 255, 255, 0.05) 0 32%, transparent 33%);
  box-shadow: inset 0 0 14px rgba(0, 0, 0, 0.4);
}

.cd-bay-hint-text {
  padding-left: 0.24em;
  font-family: var(--font-mono);
  font-size: 5.5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.24em;
  color: rgba(236, 241, 243, 0.6);
  text-shadow: 0 1px 1px rgba(0, 0, 0, 0.8);
}

/* ------------------------------------------------------------------ */
/* Disc                                                                */
/* ------------------------------------------------------------------ */

.cd-disc {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 2;
  width: 140px;
  height: 140px;
  margin: -70px 0 0 -70px;
  overflow: hidden;
  border-radius: 50%;
  box-shadow:
    0 3px 8px rgba(0, 0, 0, 0.55),
    0 0 0 0.5px rgba(255, 255, 255, 0.42);
  transform-origin: 50% 50%;
  will-change: transform;
}

.cd-disc-foil {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background:
    repeating-radial-gradient(
      circle at 50% 50%,
      rgba(255, 255, 255, 0.08) 0 1px,
      rgba(0, 0, 0, 0.05) 1px 2px,
      transparent 2px 3px
    ),
    conic-gradient(
      from 24deg at 50% 50%,
      #b7bec3 0deg,
      #eef1f2 30deg,
      #aab1b6 64deg,
      #f8f8f6 98deg,
      #c2c8cc 140deg,
      #e9eced 186deg,
      #a9b0b5 228deg,
      #f2f3f2 270deg,
      #bcc3c7 310deg,
      #d9dddf 338deg,
      #b7bec3 360deg
    );
}

.cd-disc-irid {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: url('/textures/cd-iridescence.png') center / 100% 100% no-repeat;
  mix-blend-mode: screen;
  opacity: 0.55;
  filter: saturate(1.06);
}

.cd-disc-label {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 62%;
  height: 62%;
  overflow: hidden;
  border-radius: 50%;
  background: #e6e2d8;
  box-shadow:
    0 0 0 2px rgba(250, 249, 245, 0.92),
    0 0 0 3.5px rgba(36, 42, 46, 0.34),
    0 2px 7px rgba(0, 0, 0, 0.28);
  transform: translate(-50%, -50%);
}

.cd-disc-hole {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 22%;
  height: 22%;
  border-radius: 50%;
  background: radial-gradient(circle at 50% 50%, #0d1012 0 34%, #9aa0a4 36% 58%, #3e4449 60% 100%);
  box-shadow:
    0 0 0 1px rgba(255, 255, 255, 0.35),
    inset 0 1px 2px rgba(0, 0, 0, 0.7);
  transform: translate(-50%, -50%);
}

.cd-disc-glint {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background:
    linear-gradient(118deg, rgba(255, 255, 255, 0.34) 0%, rgba(255, 255, 255, 0.08) 15%, transparent 30%, transparent 72%, rgba(255, 255, 255, 0.12) 90%, transparent 100%);
  mix-blend-mode: screen;
  opacity: 0.72;
  pointer-events: none;
}

.cd-bay-glare {
  position: absolute;
  inset: 0;
  z-index: 3;
  border-radius: 50%;
  background: linear-gradient(120deg, rgba(255, 255, 255, 0.12) 0%, rgba(255, 255, 255, 0.02) 18%, transparent 34%, transparent 100%);
  mix-blend-mode: screen;
  opacity: 0.75;
  pointer-events: none;
}

/* Hub ring: the transparent middle leaves the disc hole visible. */
.cd-spindle {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 4;
  width: 32px;
  height: 32px;
  margin: -16px 0 0 -16px;
  border-radius: 50%;
  background: radial-gradient(
    circle at 50% 50%,
    transparent 0 31%,
    rgba(20, 24, 27, 0.65) 32% 35%,
    #a9aeb2 36% 46%,
    #f4f5f5 47% 56%,
    #7f868b 57% 68%,
    #2c3135 69% 74%,
    transparent 75%
  );
  filter: drop-shadow(0 1px 1px rgba(0, 0, 0, 0.55));
  pointer-events: none;
}

/* Spring clamp over the disc; swings into place when the lid rises. */
.cd-clamp {
  position: absolute;
  z-index: 5;
  left: 0.5%;
  top: 56%;
  width: 86px;
  height: 15px;
  margin-top: -7.5px;
  opacity: 0;
  transform: rotate(-32deg);
  transform-origin: 0 50%;
  transition:
    transform 0.34s cubic-bezier(0.4, 0, 0.2, 1),
    opacity 0.16s ease;
  pointer-events: none;
}

.classic-cd.is-open .cd-clamp {
  opacity: 1;
  transform: rotate(-6.9deg);
  transition:
    transform 0.5s cubic-bezier(0.25, 1.08, 0.3, 1) 0.14s,
    opacity 0.26s ease 0.1s;
}

.cd-clamp-arm {
  position: absolute;
  left: 0;
  top: 0;
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  padding-left: 12px;
  overflow: hidden;
  border-radius: 3px 7px 7px 3px;
  background: linear-gradient(180deg, #4c5155 0%, #2c3033 42%, #181b1d 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.24),
    inset 0 -2px 2px rgba(0, 0, 0, 0.5),
    0 2px 3px rgba(0, 0, 0, 0.55);
}

.cd-clamp-text {
  font-family: var(--font-mono);
  font-size: 3.4px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.16em;
  color: rgba(206, 212, 212, 0.5);
  white-space: nowrap;
}

/* End of the arm: a round hold-down pad over the hub. */
.cd-clamp-head {
  position: absolute;
  left: 70px;
  top: 50%;
  width: 32px;
  height: 32px;
  margin-top: -16px;
  border-radius: 50%;
  background:
    radial-gradient(circle at 36% 30%, #5b6165 0%, #303538 34%, #171a1c 70%, #0c0e0f 100%);
  box-shadow:
    inset 0 1px 1px rgba(255, 255, 255, 0.26),
    inset 0 -2px 3px rgba(0, 0, 0, 0.65),
    0 0 0 1.5px rgba(8, 10, 11, 0.75),
    0 0 0 2.5px rgba(158, 165, 168, 0.36),
    0 3px 5px rgba(0, 0, 0, 0.6);
}

.cd-clamp-head::after {
  content: '';
  position: absolute;
  left: 50%;
  top: 50%;
  width: 9px;
  height: 9px;
  margin: -4.5px 0 0 -4.5px;
  border-radius: 50%;
  background: radial-gradient(circle at 40% 34%, #d6d9d9 0%, #8e9497 45%, #3a3f42 100%);
  box-shadow: 0 1px 1px rgba(0, 0, 0, 0.6);
}

.cd-bay-shade {
  position: absolute;
  inset: 0;
  z-index: 2;
  border-radius: 50%;
  background: linear-gradient(180deg, rgba(0, 0, 0, 0.68) 0%, rgba(0, 0, 0, 0.22) 20%, rgba(0, 0, 0, 0) 46%);
  opacity: 0;
  transition: opacity 0.4s ease;
  pointer-events: none;
}

.classic-cd.is-open .cd-bay-shade {
  opacity: 0.85;
}

/* ------------------------------------------------------------------ */
/* Lid button                                                          */
/* ------------------------------------------------------------------ */

.cd-lid {
  position: absolute;
  inset: 0;
  z-index: 3;
  width: 100%;
  height: 100%;
  margin: 0;
  padding: 0;
  appearance: none;
  -webkit-appearance: none;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: inherit;
  cursor: pointer;
  pointer-events: auto;
  transform: rotateX(0deg);
  transform-origin: 50% 4%;
  transition:
    transform 540ms cubic-bezier(0.36, 0.06, 0.2, 1),
    filter 220ms ease;
  will-change: transform;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}

.cd-lid:hover:not(:disabled) {
  filter: brightness(1.08);
}

.cd-lid:active:not(:disabled) {
  filter: brightness(0.97);
}

.cd-lid:disabled {
  cursor: default;
}

.cd-lid.is-open {
  transform: rotateX(-77deg);
}

.cd-lid-face {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background:
    radial-gradient(circle at 32% 25%, rgba(255, 255, 255, 0.2) 0%, rgba(255, 255, 255, 0) 44%),
    linear-gradient(135deg, #4b4f53 0%, #35393d 32%, #272a2d 58%, #3c4044 78%, #202326 100%);
  -webkit-mask: radial-gradient(circle at 50% 50%, transparent 0 56px, #000 57px);
  mask: radial-gradient(circle at 50% 50%, transparent 0 56px, #000 57px);
  pointer-events: none;
}

.cd-lid-window {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 122px;
  height: 122px;
  border-radius: 50%;
  background:
    radial-gradient(circle at 34% 26%, rgba(255, 255, 255, 0.08) 0%, rgba(255, 255, 255, 0.015) 32%, rgba(255, 255, 255, 0) 54%),
    linear-gradient(155deg, rgba(28, 35, 40, 0.12) 0%, rgba(8, 11, 14, 0.25) 58%, rgba(20, 26, 30, 0.3) 100%);
  box-shadow:
    inset 0 2px 5px rgba(0, 0, 0, 0.5),
    inset 0 -2px 3px rgba(255, 255, 255, 0.14),
    0 0 0 1.5px rgba(12, 14, 16, 0.9),
    0 0 0 2.5px rgba(169, 175, 178, 0.44),
    0 0 0 4px rgba(8, 10, 11, 0.55);
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.cd-lid-glare {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 122px;
  height: 122px;
  border-radius: 50%;
  background: linear-gradient(
    118deg,
    rgba(255, 255, 255, 0.22) 0%,
    rgba(255, 255, 255, 0.05) 16%,
    transparent 32%,
    transparent 74%,
    rgba(255, 255, 255, 0.07) 90%,
    transparent 100%
  );
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.cd-lid-ring {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  box-shadow:
    inset 0 0 0 1px rgba(206, 211, 212, 0.68),
    inset 0 0 0 2.5px rgba(6, 8, 9, 0.72),
    inset 0 2px 3px rgba(255, 255, 255, 0.2),
    inset 0 -3px 5px rgba(0, 0, 0, 0.5),
    0 0 0 1px rgba(3, 4, 5, 0.75),
    0 2px 4px rgba(0, 0, 0, 0.55);
  pointer-events: none;
}

.cd-lid-print {
  position: absolute;
  left: 50%;
  bottom: 5px;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  transform: translateX(-50%);
  text-align: center;
  white-space: nowrap;
  pointer-events: none;
}

.cd-lid-print-name {
  font-family: var(--font-sans);
  font-size: 7px;
  font-weight: 700;
  line-height: 1;
  letter-spacing: 0.18em;
  color: rgba(228, 232, 232, 0.84);
  text-shadow: 0 1px 1px rgba(0, 0, 0, 0.55);
}

.cd-lid-print-type {
  padding-left: 0.2em;
  font-family: var(--font-mono);
  font-size: 4.5px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.2em;
  color: rgba(210, 216, 216, 0.52);
}

.cd-hinge {
  position: absolute;
  z-index: 4;
  top: 1px;
  width: 24px;
  height: 6px;
  border-radius: 3px;
  background: linear-gradient(180deg, #8b9196 0%, #5c6266 34%, #2e3336 70%, #171a1c 100%);
  box-shadow:
    0 2px 3px rgba(0, 0, 0, 0.6),
    inset 0 1px 0 rgba(255, 255, 255, 0.5);
  pointer-events: none;
}

.cd-hinge::before,
.cd-hinge::after {
  content: '';
  position: absolute;
  top: 1px;
  bottom: 1px;
  width: 3px;
  border-radius: 1.5px;
  background: linear-gradient(180deg, #c8cccd 0%, #4e5458 100%);
}

.cd-hinge::before {
  left: 2px;
}

.cd-hinge::after {
  right: 2px;
}

.cd-hinge--left {
  left: 48px;
}

.cd-hinge--right {
  right: 48px;
}

/* ------------------------------------------------------------------ */
/* Triangular OPEN key on the top surface                              */
/* ------------------------------------------------------------------ */

.cd-open-key {
  position: absolute;
  z-index: 4;
  left: 203px;
  top: 136px;
  width: 44px;
  height: 34px;
  margin: 0;
  padding: 0;
  appearance: none;
  -webkit-appearance: none;
  border: 0;
  border-radius: 4px;
  background: transparent;
  color: inherit;
  cursor: pointer;
  pointer-events: auto;
  filter: drop-shadow(0 2px 2px rgba(0, 0, 0, 0.55));
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}

.cd-open-face {
  position: absolute;
  inset: 0;
  clip-path: polygon(0 50%, 100% 0, 100% 100%);
  background: linear-gradient(140deg, #565b5f 0%, #32363a 34%, #1c1f22 68%, #0f1113 100%);
  transition: filter 0.15s ease;
}

.cd-open-key:hover:not(:disabled) .cd-open-face {
  filter: brightness(1.28);
}

.cd-open-key:active:not(:disabled) .cd-open-face {
  filter: brightness(0.9);
}

.cd-open-key:disabled {
  cursor: default;
  opacity: 0.45;
}

.cd-open-key[aria-pressed='true'] .cd-open-face {
  filter: brightness(1.18);
}

.cd-open-label {
  position: absolute;
  z-index: 1;
  left: 64%;
  top: 50%;
  padding-left: 0.1em;
  transform: translate(-50%, -50%);
  font-family: var(--font-mono);
  font-size: 5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.1em;
  color: rgba(230, 233, 232, 0.82);
  text-transform: uppercase;
  white-space: nowrap;
  pointer-events: none;
}

.cd-open-key[aria-pressed='true'] .cd-open-label {
  color: #f4d9a6;
}

/* ------------------------------------------------------------------ */
/* Front edge: trim, LCD, keys                                         */
/* ------------------------------------------------------------------ */

.cd-front {
  position: absolute;
  z-index: 2;
  left: 0;
  top: 173px;
  width: 252px;
  height: 48px;
  overflow: hidden;
  border-radius: 6px 6px 15px 15px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.07) 0%, rgba(255, 255, 255, 0) 26%),
    linear-gradient(180deg, #2c3033 0%, #222628 52%, #141719 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.2),
    inset 0 2px 4px rgba(0, 0, 0, 0.25),
    0 0 0 1px rgba(4, 5, 6, 0.7),
    0 8px 12px -2px rgba(0, 0, 0, 0.55);
}

.cd-front-trim {
  position: absolute;
  z-index: 1;
  left: 0;
  top: 0;
  width: 100%;
  height: 3px;
  background: linear-gradient(
    90deg,
    #8e9497 0%,
    #d7dada 18%,
    #aeb3b6 42%,
    #e5e7e7 62%,
    #8a9093 86%,
    #c8cccd 100%
  );
  box-shadow:
    0 1px 0 rgba(0, 0, 0, 0.35),
    inset 0 1px 0 rgba(255, 255, 255, 0.7);
  pointer-events: none;
}

/* Period gray-green LCD */
.cd-lcd {
  position: absolute;
  z-index: 2;
  left: 10px;
  top: 8px;
  width: 104px;
  height: 30px;
  padding: 4px 6px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1px;
  overflow: hidden;
  border-radius: 4px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.32) 0%, rgba(255, 255, 255, 0) 28%),
    linear-gradient(160deg, #cfd5c5 0%, #b7c0ad 42%, #919c89 100%);
  box-shadow:
    inset 0 2px 4px rgba(0, 0, 0, 0.5),
    inset 0 -1px 2px rgba(255, 255, 255, 0.32),
    0 0 0 1.5px #0c0e0f,
    0 0 0 2.5px #4b5053,
    0 1px 0 rgba(255, 255, 255, 0.18);
  color: #27312a;
  font-family: var(--font-mono);
  font-variant-numeric: tabular-nums;
  pointer-events: none;
}

.cd-lcd::after {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 3;
  border-radius: inherit;
  background: linear-gradient(
    114deg,
    rgba(255, 255, 255, 0.22) 0%,
    rgba(255, 255, 255, 0.05) 20%,
    rgba(255, 255, 255, 0) 34%,
    rgba(255, 255, 255, 0) 78%,
    rgba(255, 255, 255, 0.06) 100%
  );
  pointer-events: none;
}

.cd-lcd-top {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
  min-height: 7px;
  line-height: 1;
}

.cd-lcd-mode {
  font-size: 6.5px;
  font-weight: 700;
  line-height: 1;
  letter-spacing: 0.1em;
  color: #394336;
  white-space: nowrap;
}

.cd-lcd-mode.is-blinking {
  animation: cd-lcd-blink 1.25s linear infinite;
}

.cd-lcd.is-error .cd-lcd-mode {
  color: #7a241b;
}

.cd-lcd-track {
  font-size: 6.5px;
  font-weight: 700;
  line-height: 1;
  letter-spacing: 0.03em;
  color: #3a4438;
  white-space: nowrap;
}

.cd-lcd-time {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 4px;
}

.cd-lcd-elapsed {
  font-size: 16px;
  font-weight: 600;
  line-height: 0.82;
  letter-spacing: 0.01em;
  color: #1f2821;
  text-shadow: 0 1px 0 rgba(255, 255, 255, 0.22);
  white-space: nowrap;
}

.cd-lcd-elapsed.is-long {
  font-size: 11.5px;
  line-height: 1;
}

.cd-lcd-total {
  flex: none;
  font-size: 6.5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.02em;
  color: rgba(31, 40, 33, 0.8);
  white-space: nowrap;
}

.cd-lcd-sep {
  margin-right: 1.5px;
  opacity: 0.55;
}

.cd-lcd.is-empty .cd-lcd-elapsed,
.cd-lcd.is-empty .cd-lcd-total,
.cd-lcd.is-empty .cd-lcd-track {
  opacity: 0.45;
  text-shadow: none;
}

/* Silver transport keys on the front edge */
.cd-keys {
  position: absolute;
  z-index: 2;
  left: 121px;
  top: 8px;
  width: 121px;
  height: 30px;
  display: flex;
  align-items: stretch;
  gap: 5px;
  pointer-events: none;
}

.cd-key-pair {
  display: flex;
  flex: 1 1 0;
  gap: 3px;
  min-width: 0;
}

.cd-key {
  position: relative;
  display: flex;
  flex: 1 1 0;
  align-items: center;
  justify-content: center;
  min-width: 0;
  height: 30px;
  margin: 0;
  padding: 0;
  appearance: none;
  -webkit-appearance: none;
  border: 1px solid #5a5f62;
  border-radius: 4px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.6) 0%, rgba(255, 255, 255, 0) 40%),
    linear-gradient(180deg, #d8dbda 0%, #bcc1c2 38%, #9ba1a4 76%, #888e91 100%);
  color: #181c1e;
  font: inherit;
  cursor: pointer;
  pointer-events: auto;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.85),
    inset 0 -1px 0 rgba(255, 255, 255, 0.25),
    inset 0 -3px 3px rgba(0, 0, 0, 0.18),
    0 1px 0 #0a0c0d,
    0 2px 3px rgba(0, 0, 0, 0.4);
  touch-action: manipulation;
  user-select: none;
  -webkit-user-select: none;
  -webkit-tap-highlight-color: transparent;
  transition:
    transform 0.11s ease,
    box-shadow 0.11s ease,
    filter 0.15s ease,
    opacity 0.2s ease;
}

.cd-key:hover:not(:disabled) {
  filter: brightness(1.12);
}

.cd-key:active:not(:disabled) {
  transform: translateY(1.2px);
  box-shadow:
    inset 0 2px 3px rgba(0, 0, 0, 0.38),
    inset 0 -1px 0 rgba(255, 255, 255, 0.15),
    0 0 0 rgba(0, 0, 0, 0);
}

.cd-key:disabled {
  cursor: default;
  opacity: 0.4;
  filter: saturate(0.55);
}

.cd-key-icon {
  display: block;
  flex: none;
  width: 11px;
  height: 11px;
  fill: currentColor;
}

/* ------------------------------------------------------------------ */
/* Motion                                                              */
/* ------------------------------------------------------------------ */

@keyframes cd-lcd-blink {
  0%,
  58% {
    opacity: 1;
  }
  59%,
  100% {
    opacity: 0.3;
  }
}

@media (prefers-reduced-motion: reduce) {
  .cd-lid {
    transition-duration: 1ms;
  }

  .cd-clamp {
    transition: none;
  }

  .classic-cd.is-open .cd-clamp {
    transition: none;
  }

  .cd-lcd-mode.is-blinking {
    animation: none;
  }
}
</style>
