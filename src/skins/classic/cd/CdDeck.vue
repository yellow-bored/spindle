<script setup lang="ts">
/**
 * Classic CD — a compact early-1990s portable CD player.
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
const progressWidth = computed(() => {
  const duration = props.model.trackDurationMs;
  if (!hasRelease.value || !Number.isFinite(duration) || duration <= 0) return '0%';
  const position = Number.isFinite(props.model.trackPositionMs) ? props.model.trackPositionMs : 0;
  const percent = Math.min(100, Math.max(0, (position / duration) * 100));
  return `${percent.toFixed(1)}%`;
});
const lcdLabel = computed(() => {
  if (!release.value) {
    return lidOpen.value ? '舱盖打开，托盘空着，请放入光盘。' : '未放入光盘，舱盖关闭。';
  }
  const mode = MODE_SPEECH[modeText.value] ?? modeText.value;
  return `${release.value.title}，${release.value.artist}；${mode}，曲目 ${trackText.value}，${elapsedText.value} / ${totalText.value}。`;
});
const ledClass = computed(() => {
  if (isError.value) return 'is-error';
  if (isPlaying.value) return 'is-active';
  if (isLoading.value || isScanning.value) return 'is-busy';
  if (lidOpen.value) return 'is-open';
  return 'is-off';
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
      'is-playing': isPlaying,
      'is-static': !interactive,
    }"
  >
    <div class="cd-player" role="group" aria-label="便携式 CD 播放器">
      <div class="cd-shadow" aria-hidden="true"></div>

      <div class="cd-body">
        <span class="cd-fx cd-fx--brushed" aria-hidden="true"></span>
        <span class="cd-fx cd-fx--grain" aria-hidden="true"></span>

        <!-- Round lid over the disc bay. -->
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

            <span class="cd-spindle"></span>
            <span class="cd-bay-glare"></span>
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
            <span class="cd-lid-rim" aria-hidden="true"></span>
            <span class="cd-lid-grip" aria-hidden="true"></span>
          </button>

          <span class="cd-hinge cd-hinge--left" aria-hidden="true"></span>
          <span class="cd-hinge cd-hinge--right" aria-hidden="true"></span>
        </div>

        <!-- Display and keys. -->
        <div class="cd-controls">
          <div class="cd-brand-row" aria-hidden="true">
            <span class="cd-brand">
              <span class="cd-brand-mark"></span>
              <span class="cd-brand-name">SPINDLE</span>
            </span>
            <span class="cd-led" :class="ledClass"></span>
          </div>

          <div class="cd-lcd" :class="{ 'is-empty': !hasRelease, 'is-error': isError }" role="img" :aria-label="lcdLabel">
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
            <span class="cd-lcd-meter" aria-hidden="true">
              <i :style="{ width: progressWidth }"></i>
            </span>
          </div>

          <div class="cd-keys" role="group" aria-label="播放控制">
            <button
              type="button"
              class="cd-key cd-key--open"
              :disabled="!canDoor"
              :aria-pressed="lidOpen"
              aria-label="打开或合上舱盖"
              @click="onToggleDoor"
            >
              <svg class="cd-key-icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M2.6 12.4h10.8v1.4H2.6z" />
                <path d="M4.1 11.4 8 3.1l3.9 8.3H4.1z" />
              </svg>
              <span class="cd-key-label">OPEN</span>
            </button>

            <button
              type="button"
              class="cd-key"
              :disabled="!canSkip"
              aria-label="上一曲"
              @click="onPrevious"
            >
              <svg class="cd-key-icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M2.9 3.1h1.7v9.8H2.9zM12.9 3.1 5.8 8l7.1 5z" />
              </svg>
              <span class="cd-key-label">PREV</span>
            </button>

            <button
              type="button"
              class="cd-key cd-key--play"
              :disabled="!canToggle"
              :aria-pressed="isPlaying"
              aria-label="播放或暂停"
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
                <path d="M4.5 2.7v10.6L13.7 8z" />
              </svg>
              <span class="cd-key-label">{{ isPlaying ? 'PAUSE' : 'PLAY' }}</span>
            </button>

            <button
              type="button"
              class="cd-key"
              :disabled="!canSkip"
              aria-label="下一曲"
              @click="onNext"
            >
              <svg class="cd-key-icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M11.4 3.1h1.7v9.8h-1.7zM3.1 3.1 10.2 8l-7.1 5z" />
              </svg>
              <span class="cd-key-label">NEXT</span>
            </button>

            <button
              type="button"
              class="cd-key"
              :disabled="!canStop"
              aria-label="停止（暂停）"
              @click="onStop"
            >
              <svg class="cd-key-icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M3.7 3.7h8.6v8.6H3.7z" />
              </svg>
              <span class="cd-key-label">STOP</span>
            </button>
          </div>
        </div>

        <span class="cd-bevel" aria-hidden="true"></span>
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
  color: #263038;
  font-family: var(--font-sans);
}

.cd-player {
  position: relative;
  flex: none;
  width: 356px;
  height: 228px;
}

.cd-shadow {
  position: absolute;
  z-index: 0;
  left: 16px;
  right: 4px;
  top: 120px;
  bottom: 2px;
  border-radius: 50%;
  background: radial-gradient(ellipse at 50% 55%, rgba(0, 0, 0, 0.4) 0%, rgba(0, 0, 0, 0.2) 46%, rgba(0, 0, 0, 0) 72%);
  filter: blur(6px);
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Body                                                                */
/* ------------------------------------------------------------------ */

.cd-body {
  position: absolute;
  z-index: 1;
  left: 0;
  top: 4px;
  width: 356px;
  height: 212px;
  border-radius: 42px;
  background:
    radial-gradient(120% 95% at 16% -4%, #ffffff 0%, rgba(255, 255, 255, 0) 46%),
    linear-gradient(140deg, #f7f7f4 0%, #e4e6e6 22%, #c3c7c9 48%, #d2d5d6 64%, #9aa0a4 100%);
  box-shadow:
    inset 0 1.6px 0 rgba(255, 255, 255, 0.95),
    inset 2px 0 3px rgba(255, 255, 255, 0.45),
    inset -4px 0 5px rgba(36, 41, 45, 0.2),
    inset 0 -6px 8px rgba(30, 35, 39, 0.26),
    0 0 0 1px rgba(255, 255, 255, 0.35),
    0 5px 0 -1px #343a3f,
    0 7px 0 -2px #1a1e21,
    0 13px 12px -6px rgba(0, 0, 0, 0.5),
    0 3px 5px rgba(0, 0, 0, 0.22);
}

.cd-fx {
  position: absolute;
  inset: 0;
  z-index: 0;
  border-radius: inherit;
  pointer-events: none;
}

.cd-fx--brushed {
  background: url('/textures/brushed.png') center / 100% 100% no-repeat;
  mix-blend-mode: multiply;
  opacity: 0.16;
}

.cd-fx--grain {
  background: url('/textures/grain.png') center / 150px 150px repeat;
  mix-blend-mode: soft-light;
  opacity: 0.38;
}

.cd-bevel {
  position: absolute;
  z-index: 5;
  inset: 5px;
  border: 1px solid rgba(255, 255, 255, 0.4);
  border-right-color: rgba(40, 45, 49, 0.16);
  border-bottom-color: rgba(40, 45, 49, 0.28);
  border-radius: 37px;
  box-shadow: inset 0 0 0 1px rgba(40, 45, 49, 0.05);
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Lid + bay (perspective stage)                                       */
/* ------------------------------------------------------------------ */

.cd-lid-bay {
  position: absolute;
  z-index: 2;
  left: 10px;
  top: 8px;
  width: 192px;
  height: 192px;
  perspective: 780px;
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
    linear-gradient(145deg, rgba(255, 255, 255, 0.85) 0%, rgba(255, 255, 255, 0) 28%, rgba(0, 0, 0, 0.16) 68%, rgba(255, 255, 255, 0.3) 100%),
    repeating-conic-gradient(from 6deg, #d9dcdd 0deg 6deg, #b1b6ba 6deg 12deg, #e3e5e6 12deg 18deg, #a9aeb2 18deg 24deg);
  box-shadow:
    inset 0 2px 3px rgba(255, 255, 255, 0.6),
    inset 0 -3px 5px rgba(0, 0, 0, 0.38),
    0 2px 5px rgba(0, 0, 0, 0.35);
}

.cd-bay-well {
  position: absolute;
  inset: 9px;
  border-radius: 50%;
  background:
    repeating-radial-gradient(
      circle at 50% 50%,
      rgba(255, 255, 255, 0.035) 0 1px,
      rgba(0, 0, 0, 0.12) 1px 2px,
      transparent 2px 7px
    ),
    radial-gradient(circle at 50% 44%, #3f474c 0%, #272d31 38%, #151a1d 68%, #101417 100%);
  box-shadow:
    inset 0 9px 16px rgba(0, 0, 0, 0.9),
    inset 0 -3px 5px rgba(255, 255, 255, 0.07),
    0 0 0 2px rgba(0, 0, 0, 0.5),
    0 0 0 3px rgba(255, 255, 255, 0.18);
}

.cd-bay-lens {
  position: absolute;
  z-index: 1;
  left: 67%;
  top: 70%;
  width: 21px;
  height: 21px;
  margin: -10.5px 0 0 -10.5px;
  border-radius: 50%;
  background: radial-gradient(circle at 38% 32%, #a9c8df 0%, #45677f 32%, #14222d 64%, #060a0e 100%);
  box-shadow:
    0 0 0 2px rgba(5, 8, 10, 0.72),
    0 0 9px rgba(95, 160, 210, 0.28),
    inset 0 0 5px rgba(170, 215, 255, 0.28);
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
  width: 108px;
  height: 108px;
  border: 1px dashed rgba(238, 243, 245, 0.36);
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 255, 255, 0.05) 0 32%, transparent 33%);
  box-shadow: inset 0 0 16px rgba(0, 0, 0, 0.35);
}

.cd-bay-hint-text {
  padding-left: 0.24em;
  font-family: var(--font-mono);
  font-size: 5.5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.24em;
  color: rgba(236, 241, 243, 0.62);
  text-shadow: 0 1px 1px rgba(0, 0, 0, 0.8);
}

/* ------------------------------------------------------------------ */
/* Disc                                                                */
/* ------------------------------------------------------------------ */

.cd-disc {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 3;
  width: 156px;
  height: 156px;
  margin: -78px 0 0 -78px;
  overflow: hidden;
  border-radius: 50%;
  box-shadow:
    0 3px 8px rgba(0, 0, 0, 0.5),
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
      transparent 2px 3.2px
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
  opacity: 0.6;
  filter: saturate(1.08);
}

.cd-disc-label {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 63%;
  height: 63%;
  overflow: hidden;
  border-radius: 50%;
  background: #e6e2d8;
  box-shadow:
    0 0 0 2px rgba(250, 249, 245, 0.92),
    0 0 0 3.5px rgba(36, 42, 46, 0.32),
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
    linear-gradient(118deg, rgba(255, 255, 255, 0.36) 0%, rgba(255, 255, 255, 0.08) 15%, transparent 30%, transparent 72%, rgba(255, 255, 255, 0.12) 90%, transparent 100%);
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
  width: 34px;
  height: 34px;
  margin: -17px 0 0 -17px;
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

.cd-bay-glare {
  position: absolute;
  inset: 0;
  z-index: 5;
  border-radius: 50%;
  background: linear-gradient(120deg, rgba(255, 255, 255, 0.16) 0%, rgba(255, 255, 255, 0.03) 18%, transparent 34%, transparent 100%);
  mix-blend-mode: screen;
  opacity: 0.8;
  pointer-events: none;
}

.cd-bay-shade {
  position: absolute;
  inset: 0;
  z-index: 2;
  border-radius: 50%;
  background: linear-gradient(180deg, rgba(0, 0, 0, 0.62) 0%, rgba(0, 0, 0, 0.2) 20%, rgba(0, 0, 0, 0) 46%);
  opacity: 0;
  transition: opacity 0.42s ease;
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
  transform: rotateX(0deg);
  transform-origin: 50% 4%;
  pointer-events: auto;
  transition:
    transform 540ms cubic-bezier(0.36, 0.06, 0.2, 1),
    filter 220ms ease;
  will-change: transform;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}

.cd-lid:hover:not(:disabled) {
  filter: brightness(1.05);
}

.cd-lid:active:not(:disabled) {
  filter: brightness(0.98);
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
    radial-gradient(circle at 34% 26%, rgba(255, 255, 255, 0.5) 0%, rgba(255, 255, 255, 0) 42%),
    repeating-conic-gradient(from 0deg, rgba(255, 255, 255, 0.06) 0deg 2.5deg, rgba(0, 0, 0, 0.022) 2.5deg 5deg),
    linear-gradient(135deg, #e9ebeb 0%, #c3c7c9 30%, #a4a9ad 55%, #cdd0d2 76%, #979da1 100%);
  -webkit-mask: radial-gradient(circle at 50% 50%, transparent 0 70px, #000 71px);
  mask: radial-gradient(circle at 50% 50%, transparent 0 70px, #000 71px);
  pointer-events: none;
}

.cd-lid-window {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 142px;
  height: 142px;
  border-radius: 50%;
  background:
    radial-gradient(circle at 34% 26%, rgba(255, 255, 255, 0.08) 0%, rgba(255, 255, 255, 0.015) 32%, rgba(255, 255, 255, 0) 54%),
    linear-gradient(155deg, rgba(30, 40, 46, 0.36) 0%, rgba(8, 12, 15, 0.5) 58%, rgba(20, 28, 34, 0.56) 100%);
  box-shadow:
    inset 0 2px 5px rgba(0, 0, 0, 0.5),
    inset 0 -2px 3px rgba(255, 255, 255, 0.16),
    0 0 0 2px rgba(238, 241, 242, 0.55),
    0 0 0 4px rgba(52, 58, 62, 0.58),
    0 0 0 5px rgba(255, 255, 255, 0.22);
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.cd-lid-glare {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 142px;
  height: 142px;
  border-radius: 50%;
  background: linear-gradient(
    118deg,
    rgba(255, 255, 255, 0.26) 0%,
    rgba(255, 255, 255, 0.06) 16%,
    transparent 32%,
    transparent 74%,
    rgba(255, 255, 255, 0.08) 90%,
    transparent 100%
  );
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.cd-lid-rim {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  box-shadow:
    inset 0 2px 2px rgba(255, 255, 255, 0.85),
    inset 2px 0 2px rgba(255, 255, 255, 0.4),
    inset -2px 0 3px rgba(32, 36, 40, 0.36),
    inset 0 -3px 4px rgba(32, 36, 40, 0.42),
    0 2px 4px rgba(0, 0, 0, 0.28);
  pointer-events: none;
}

.cd-lid-grip {
  position: absolute;
  left: 50%;
  bottom: 10px;
  width: 36px;
  height: 6px;
  border-radius: 3px;
  background: repeating-linear-gradient(
    90deg,
    rgba(40, 45, 49, 0.62) 0 1px,
    rgba(255, 255, 255, 0.28) 1px 2px,
    transparent 2px 4px
  );
  opacity: 0.66;
  transform: translateX(-50%);
  pointer-events: none;
}

.cd-hinge {
  position: absolute;
  z-index: 4;
  top: 3px;
  width: 36px;
  height: 9px;
  border-radius: 5px;
  background: linear-gradient(180deg, #f6f7f7 0%, #c3c7c9 30%, #7e8589 62%, #40464a 100%);
  box-shadow:
    0 2px 3px rgba(0, 0, 0, 0.45),
    inset 0 1px 0 rgba(255, 255, 255, 0.8);
  pointer-events: none;
}

.cd-hinge::before,
.cd-hinge::after {
  content: '';
  position: absolute;
  top: 1px;
  bottom: 1px;
  width: 4px;
  border-radius: 2px;
  background: linear-gradient(180deg, #dfe2e3 0%, #6d7478 100%);
}

.cd-hinge::before {
  left: 3px;
}

.cd-hinge::after {
  right: 3px;
}

.cd-hinge--left {
  left: 44px;
}

.cd-hinge--right {
  right: 44px;
}

/* ------------------------------------------------------------------ */
/* Right column: wordmark, LED, LCD, keys                              */
/* ------------------------------------------------------------------ */

.cd-controls {
  position: absolute;
  z-index: 2;
  left: 208px;
  top: 20px;
  width: 138px;
  height: 178px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  pointer-events: none;
}

.cd-brand-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 14px;
  padding: 0 3px 0 4px;
  pointer-events: none;
}

.cd-brand {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  line-height: 1;
}

.cd-brand-mark {
  position: relative;
  flex: none;
  width: 8px;
  height: 8px;
  border: 1.4px solid #58646c;
  border-radius: 50%;
}

.cd-brand-mark::before {
  content: '';
  position: absolute;
  inset: 1.7px;
  border-radius: 50%;
  background: #58646c;
}

.cd-brand-mark::after {
  content: '';
  position: absolute;
  left: 50%;
  top: 50%;
  width: 1.4px;
  height: 1.4px;
  margin: -0.7px 0 0 -0.7px;
  border-radius: 50%;
  background: #e9ebeb;
}

.cd-brand-name {
  font-family: var(--font-mono);
  font-size: 8px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.26em;
  color: #3d484f;
  text-shadow: 0 1px 0 rgba(255, 255, 255, 0.55);
  white-space: nowrap;
}

.cd-led {
  flex: none;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: linear-gradient(180deg, #5c6260, #2c3231);
  box-shadow:
    inset 0 1px 1px rgba(255, 255, 255, 0.18),
    0 0 0 1px rgba(50, 55, 58, 0.7),
    0 1px 0 rgba(255, 255, 255, 0.4);
  transition:
    background 0.25s ease,
    box-shadow 0.25s ease;
}

.cd-led.is-active {
  background: radial-gradient(circle at 35% 30%, #f6ffe9 0%, #93dd7b 42%, #34752b 100%);
  box-shadow:
    0 0 0 1px rgba(42, 48, 44, 0.8),
    0 0 7px rgba(146, 224, 116, 0.85),
    inset 0 1px 1px rgba(255, 255, 255, 0.5);
}

.cd-led.is-busy {
  background: radial-gradient(circle at 35% 30%, #fff4dd 0%, #ffb64c 45%, #8e4b12 100%);
  box-shadow:
    0 0 0 1px rgba(42, 48, 44, 0.8),
    0 0 8px rgba(255, 174, 74, 0.9),
    inset 0 1px 1px rgba(255, 255, 255, 0.5);
  animation: cd-led-pulse 0.8s ease-in-out infinite alternate;
}

.cd-led.is-open {
  background: radial-gradient(circle at 35% 30%, #ffe8c4 0%, #e9a34d 45%, #7a4a15 100%);
  box-shadow:
    0 0 0 1px rgba(42, 48, 44, 0.8),
    0 0 6px rgba(255, 184, 96, 0.8),
    inset 0 1px 1px rgba(255, 255, 255, 0.45);
}

.cd-led.is-error {
  background: radial-gradient(circle at 35% 30%, #ffe3d6 0%, #f2634b 48%, #7c2217 100%);
  box-shadow:
    0 0 0 1px rgba(42, 48, 44, 0.8),
    0 0 8px rgba(246, 99, 75, 0.85);
}

/* LCD */
.cd-lcd {
  position: relative;
  height: 62px;
  padding: 7px 9px 7px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 3px;
  overflow: hidden;
  border-radius: 7px;
  background:
    radial-gradient(120% 100% at 28% 0%, rgba(255, 190, 100, 0.16) 0%, rgba(255, 190, 100, 0) 56%),
    linear-gradient(158deg, #282a24 0%, #151812 40%, #0a0d0a 100%);
  box-shadow:
    inset 0 2px 6px rgba(0, 0, 0, 0.9),
    inset 0 -1px 2px rgba(255, 196, 110, 0.09),
    0 0 0 2px #5a5d5b,
    0 0 0 3px rgba(30, 34, 36, 0.7),
    0 2px 4px rgba(0, 0, 0, 0.4),
    0 1px 0 rgba(255, 255, 255, 0.55);
  color: #ffc678;
  font-family: var(--font-mono);
  font-variant-numeric: tabular-nums;
  text-shadow: 0 0 6px rgba(255, 170, 80, 0.32);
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
    rgba(255, 255, 255, 0.15) 0%,
    rgba(255, 255, 255, 0.04) 20%,
    rgba(255, 255, 255, 0) 34%,
    rgba(255, 255, 255, 0) 76%,
    rgba(255, 255, 255, 0.05) 100%
  );
  mix-blend-mode: screen;
  pointer-events: none;
}

.cd-lcd-top {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  min-height: 9px;
  line-height: 1;
}

.cd-lcd-mode {
  font-size: 8px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.16em;
  color: #ffb45c;
  white-space: nowrap;
}

.cd-lcd-mode.is-blinking {
  animation: cd-lcd-blink 1.25s linear infinite;
}

.cd-lcd.is-error .cd-lcd-mode {
  color: #ff9277;
  text-shadow: 0 0 7px rgba(255, 110, 80, 0.5);
}

.cd-lcd-track {
  font-size: 8.5px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.04em;
  color: #f0d3a0;
  white-space: nowrap;
}

.cd-lcd-time {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 6px;
}

.cd-lcd-elapsed {
  font-size: 24px;
  font-weight: 500;
  line-height: 0.88;
  letter-spacing: 0.01em;
  color: #ffd08a;
  text-shadow: 0 0 9px rgba(255, 178, 92, 0.36);
  white-space: nowrap;
}

.cd-lcd-elapsed.is-long {
  font-size: 18px;
  line-height: 1.05;
}

.cd-lcd-total {
  flex: none;
  font-size: 8.5px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.04em;
  color: rgba(255, 214, 166, 0.8);
  white-space: nowrap;
}

.cd-lcd-sep {
  margin-right: 2px;
  opacity: 0.5;
}

.cd-lcd.is-empty .cd-lcd-elapsed,
.cd-lcd.is-empty .cd-lcd-total,
.cd-lcd.is-empty .cd-lcd-track {
  opacity: 0.42;
  text-shadow: none;
}

.cd-lcd-meter {
  position: relative;
  z-index: 1;
  display: block;
  flex: none;
  height: 3px;
  overflow: hidden;
  border-radius: 1px;
  background: rgba(255, 193, 110, 0.14);
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.55);
  -webkit-mask-image: repeating-linear-gradient(90deg, #000 0 4px, transparent 4px 5px);
  mask-image: repeating-linear-gradient(90deg, #000 0 4px, transparent 4px 5px);
}

.cd-lcd-meter i {
  display: block;
  height: 100%;
  background: linear-gradient(90deg, #d98f3c 0%, #ffc26c 55%, #ffe1aa 100%);
  box-shadow: 0 0 6px rgba(255, 188, 102, 0.35);
  transition: width 0.24s linear;
}

/* Keys */
.cd-keys {
  display: flex;
  align-items: stretch;
  gap: 4px;
  width: 100%;
  height: 36px;
}

.cd-key {
  position: relative;
  display: flex;
  flex: 1 1 0;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
  min-width: 0;
  height: 36px;
  margin: 0;
  padding: 0 1px 1px;
  appearance: none;
  -webkit-appearance: none;
  border: 1px solid #15191c;
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.24) 0%, rgba(255, 255, 255, 0) 42%),
    linear-gradient(180deg, #5a6269 0%, #3b434a 46%, #252b30 100%);
  color: #eef1f0;
  font: inherit;
  cursor: pointer;
  pointer-events: auto;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.32),
    inset 0 -2px 2px rgba(0, 0, 0, 0.38),
    0 1px 0 #14181b,
    0 3px 4px rgba(0, 0, 0, 0.32);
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
  transform: translateY(1.5px);
  box-shadow:
    inset 0 2px 3px rgba(0, 0, 0, 0.5),
    inset 0 -1px 0 rgba(255, 255, 255, 0.12),
    0 0 0 rgba(0, 0, 0, 0);
}

.cd-key:disabled {
  cursor: default;
  opacity: 0.42;
  filter: saturate(0.6);
}

.cd-key-icon {
  display: block;
  flex: none;
  width: 10px;
  height: 10px;
  fill: currentColor;
}

.cd-key-label {
  padding-left: 0.06em;
  font-family: var(--font-mono);
  font-size: 6px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  white-space: nowrap;
  opacity: 0.88;
}

.cd-key--play {
  color: #ffd28e;
}

.cd-key--open[aria-pressed='true'] {
  color: #ffd28e;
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
    opacity: 0.25;
  }
}

@keyframes cd-led-pulse {
  from {
    opacity: 0.55;
  }
  to {
    opacity: 1;
  }
}

@media (prefers-reduced-motion: reduce) {
  .cd-lid {
    transition-duration: 1ms;
  }

  .cd-lcd-mode.is-blinking,
  .cd-led.is-busy {
    animation: none;
  }

  .cd-lcd-meter i {
    transition: none;
  }
}
</style>
