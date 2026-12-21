<script setup lang="ts">
/**
 * Classic CD — a compact dark top-loading portable CD player, early 1990s.
 *
 * The deck is a pure skin: it reads `model` and emits intents only. The lid is
 * driven by the application through `doorOpen`; opening/closing the lid never
 * emits `toggle`, so media can be inserted with the transport still stopped.
 *
 * Opening ritual: the triangular OPEN key unlatches the lid, and only while the
 * lid is closed. The closed lid is not an opening control. Once the lid is open
 * the OPEN key is disabled, and pressing/clicking the raised lid closes it.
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
/** OPEN only unlatches a closed lid. */
const canOpenDoor = computed(() => interactive.value && !lidOpen.value);
/** The lid is only a close control once it is raised. */
const canCloseLid = computed(() => interactive.value && lidOpen.value);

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

function onOpenClick(): void {
  if (canOpenDoor.value) emit('toggle-door');
}

/** A raised lid can be pressed shut; the closed lid is not an opening control. */
function onLidClick(): void {
  if (canCloseLid.value) emit('toggle-door');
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

      <!-- Near-square top face with the large circular lid. -->
      <div class="cd-top">
        <span class="cd-top-grain" aria-hidden="true"></span>

        <span class="cd-model-print" aria-hidden="true">D-50</span>
        <span class="cd-bass" aria-hidden="true">BASS</span>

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

          <!-- Closed: disabled. Open: pressing the raised lid closes it. -->
          <button
            type="button"
            class="cd-lid"
            :class="{ 'is-open': lidOpen }"
            :disabled="!canCloseLid"
            :aria-label="lidOpen ? '合上舱盖' : '舱盖已关闭，按 OPEN 键打开'"
            @click="onLidClick"
          >
            <span class="cd-lid-face" aria-hidden="true"></span>
            <span class="cd-lid-glass" aria-hidden="true"></span>

            <span class="cd-lid-print cd-lid-print--player" aria-hidden="true">
              <span class="cd-print-cd">CD</span>
              <span class="cd-print-player">COMPACT PLAYER</span>
            </span>

            <span class="cd-lid-print cd-lid-print--logo" aria-hidden="true">
              <span class="cd-logo-top">COMPACT</span>
              <span class="cd-logo-main">DISC</span>
              <span class="cd-logo-sub">DIGITAL AUDIO</span>
            </span>

            <span class="cd-lid-inner" aria-hidden="true">
              <span class="cd-lid-inner-label"></span>
            </span>

            <span class="cd-lid-ring" aria-hidden="true"></span>
          </button>

          <span class="cd-hinge cd-hinge--left" aria-hidden="true"></span>
          <span class="cd-hinge cd-hinge--right" aria-hidden="true"></span>
        </div>

        <button
          type="button"
          class="cd-open-key"
          :disabled="!canOpenDoor"
          :aria-label="lidOpen ? '舱盖已打开' : '打开舱盖'"
          title="OPEN"
          @click="onOpenClick"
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

/*
 * 210 x 240 wrapper in a 400 x 240 stage -> x = 95..305.
 * Closed body: 210 x 234, y = 4..238 (top face 194 tall, front edge 42 tall,
 * 2 px seam overlap).
 */
.cd-player {
  position: relative;
  flex: none;
  width: 210px;
  height: 240px;
}

.cd-shadow {
  position: absolute;
  z-index: 0;
  left: 10px;
  right: 10px;
  top: 194px;
  bottom: 0;
  border-radius: 50%;
  background: radial-gradient(ellipse at 50% 32%, rgba(0, 0, 0, 0.55) 0%, rgba(0, 0, 0, 0.26) 46%, rgba(0, 0, 0, 0) 74%);
  filter: blur(4px);
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Top face                                                            */
/* ------------------------------------------------------------------ */

.cd-top {
  position: absolute;
  z-index: 1;
  left: 0;
  top: 4px;
  width: 210px;
  height: 194px;
  border-radius: 15px 15px 5px 5px;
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

/* Generic top-face period prints (no brand marks). */
.cd-model-print {
  position: absolute;
  z-index: 4;
  left: 9px;
  top: 9px;
  font-family: var(--font-mono);
  font-size: 5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.24em;
  color: rgba(226, 230, 230, 0.5);
  text-shadow: 0 1px 1px rgba(0, 0, 0, 0.4);
  white-space: nowrap;
  pointer-events: none;
}

/* Red dot-matrix indicator in the upper-right corner. */
.cd-bass {
  position: absolute;
  z-index: 4;
  right: 8px;
  top: 9px;
  font-family: var(--font-mono);
  font-size: 5.5px;
  font-weight: 700;
  line-height: 1;
  letter-spacing: 0.16em;
  color: transparent;
  background-image: radial-gradient(circle, #ff5a48 0 0.8px, transparent 1.2px);
  background-size: 2px 2px;
  -webkit-background-clip: text;
  background-clip: text;
  -webkit-text-fill-color: transparent;
  filter: drop-shadow(0 0 2px rgba(255, 80, 60, 0.5));
  white-space: nowrap;
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Lid bay (perspective stage)                                         */
/* ------------------------------------------------------------------ */

.cd-lid-bay {
  position: absolute;
  z-index: 3;
  left: 6px;
  top: 6px;
  width: 178px;
  height: 178px;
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
  inset: 10px;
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
  width: 18px;
  height: 18px;
  margin: -9px 0 0 -9px;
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
  width: 144px;
  height: 144px;
  margin: -72px 0 0 -72px;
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
  width: 66%;
  height: 66%;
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
  opacity: 0.7;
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
  width: 89px;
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
  left: 73px;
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
  transform-origin: 50% 0%;
  transition:
    transform 560ms cubic-bezier(0.36, 0.06, 0.2, 1),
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

/* Closed lid is not an opening control: it is disabled, transparent to hits. */
.cd-lid:disabled {
  cursor: default;
  pointer-events: none;
}

/*
 * 84 degrees stands the lid up and back at the rear edge: its projected top
 * stays at the hinge (does not rise above the stage) and ends before the disc
 * rim, so the bay and disc are exposed. The inner face takes over while open.
 */
.cd-lid.is-open {
  transform: rotateX(-84deg);
}

/* Dark opaque lid with a lower-left clear wedge cut out. */
.cd-lid-face {
  position: absolute;
  inset: 0;
  z-index: 0;
  border-radius: 50%;
  background:
    radial-gradient(circle at 32% 25%, rgba(255, 255, 255, 0.2) 0%, rgba(255, 255, 255, 0) 44%),
    linear-gradient(135deg, #484c50 0%, #33373b 34%, #232629 62%, #3a3e42 82%, #1c1f21 100%);
  -webkit-mask-image:
    radial-gradient(circle at 50% 50%, #000 0 88px, transparent 89px),
    conic-gradient(from 149deg at 50% 50%, #000 0deg, #000 0.2deg, transparent 1deg, transparent 122deg, #000 122.8deg, #000 360deg);
  -webkit-mask-composite: source-in;
  mask-image:
    radial-gradient(circle at 50% 50%, #000 0 88px, transparent 89px),
    conic-gradient(from 149deg at 50% 50%, #000 0deg, #000 0.2deg, transparent 1deg, transparent 122deg, #000 122.8deg, #000 360deg);
  mask-composite: intersect;
  pointer-events: none;
}

/* Slight smoke tint and reflection over the clear wedge only. */
.cd-lid-glass {
  position: absolute;
  inset: 0;
  z-index: 1;
  border-radius: 50%;
  background:
    linear-gradient(118deg, rgba(255, 255, 255, 0.2) 0%, rgba(255, 255, 255, 0.05) 14%, transparent 30%, transparent 72%, rgba(255, 255, 255, 0.07) 88%, transparent 100%),
    linear-gradient(150deg, rgba(22, 28, 33, 0.12) 0%, rgba(8, 10, 13, 0.22) 58%, rgba(18, 24, 28, 0.26) 100%);
  -webkit-mask-image: conic-gradient(from 149deg at 50% 50%, #000 0deg 123.4deg, transparent 124.2deg);
  mask-image: conic-gradient(from 149deg at 50% 50%, #000 0deg 123.4deg, transparent 124.2deg);
  pointer-events: none;
}

/* Period lid prints. */
.cd-lid-print {
  position: absolute;
  z-index: 2;
  pointer-events: none;
}

.cd-lid-print--player {
  left: 9px;
  top: 60px;
  display: flex;
  align-items: baseline;
  gap: 3px;
  white-space: nowrap;
}

.cd-print-cd {
  font-family: var(--font-sans);
  font-size: 10px;
  font-weight: 800;
  line-height: 0.8;
  letter-spacing: 0.01em;
  color: rgba(238, 240, 240, 0.9);
  text-shadow: 0 1px 1px rgba(0, 0, 0, 0.5);
}

.cd-print-player {
  padding-bottom: 1px;
  font-family: var(--font-sans);
  font-size: 4.9px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.15em;
  color: rgba(226, 230, 230, 0.78);
  white-space: nowrap;
}

.cd-lid-print--logo {
  left: 102px;
  top: 58px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  white-space: nowrap;
}

.cd-logo-top {
  padding-left: 0.2em;
  font-family: var(--font-sans);
  font-size: 4.5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.16em;
  color: rgba(226, 230, 230, 0.76);
}

.cd-logo-main {
  margin-top: 1px;
  font-family: var(--font-sans);
  font-size: 13px;
  font-weight: 800;
  line-height: 0.86;
  letter-spacing: 0.02em;
  color: rgba(238, 241, 241, 0.92);
  text-shadow: 0 1px 1px rgba(0, 0, 0, 0.5);
}

.cd-logo-sub {
  margin-top: 1px;
  padding-left: 0.15em;
  font-family: var(--font-sans);
  font-size: 4.5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.15em;
  color: rgba(226, 230, 230, 0.76);
}

/*
 * Underside of the lid. It fades in only while the lid is open, covering the
 * printed top face so the raised panel reads as the dark inner shell with its
 * small white label, like the open reference. Closed appearance is unchanged.
 */
.cd-lid-inner {
  position: absolute;
  inset: 0;
  z-index: 3;
  border-radius: 50%;
  background:
    radial-gradient(circle at 38% 28%, rgba(255, 255, 255, 0.07) 0%, rgba(255, 255, 255, 0) 48%),
    linear-gradient(150deg, #17191b 0%, #0c0d0e 46%, #050606 100%);
  box-shadow:
    inset 0 0 0 1px rgba(190, 196, 198, 0.18),
    inset 0 0 0 3px rgba(0, 0, 0, 0.65),
    inset 0 4px 8px rgba(0, 0, 0, 0.6);
  overflow: hidden;
  opacity: 0;
  transition: opacity 0.14s ease;
  pointer-events: none;
}

.classic-cd.is-open .cd-lid-inner {
  opacity: 1;
  transition: opacity 0.2s ease 0.24s;
}

/*
 * Local height is intentionally tall: at 84 degrees the whole lid is squashed
 * to ~15 px, so this rectangle lands as a legible white sticker on the band.
 * It sits between the two hinge knuckles (local x 48-74 and 104-130).
 */
.cd-lid-inner-label {
  position: absolute;
  left: 77px;
  top: 24px;
  width: 26px;
  height: 72px;
  border-radius: 1.5px;
  background: linear-gradient(180deg, #dcddda 0%, #b8bab6 100%);
  box-shadow:
    inset 0 0 0 1px rgba(255, 255, 255, 0.55),
    0 1px 2px rgba(0, 0, 0, 0.65);
}

.cd-lid-ring {
  position: absolute;
  inset: 0;
  z-index: 4;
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

.cd-hinge {
  position: absolute;
  z-index: 5;
  top: 1px;
  width: 26px;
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
/* Triangular OPEN key on the top face, right-front corner             */
/* ------------------------------------------------------------------ */

.cd-open-key {
  position: absolute;
  z-index: 4;
  left: 162px;
  top: 150px;
  width: 42px;
  height: 40px;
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

/* ------------------------------------------------------------------ */
/* Front edge: trim, LCD, keys                                         */
/* ------------------------------------------------------------------ */

.cd-front {
  position: absolute;
  z-index: 2;
  left: 0;
  top: 196px;
  width: 210px;
  height: 42px;
  overflow: hidden;
  border-radius: 4px 4px 14px 14px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.07) 0%, rgba(255, 255, 255, 0) 26%),
    linear-gradient(180deg, #2c3033 0%, #222628 52%, #141719 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.2),
    inset 0 2px 4px rgba(0, 0, 0, 0.25),
    0 0 0 1px rgba(4, 5, 6, 0.7),
    0 4px 8px -2px rgba(0, 0, 0, 0.5);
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
  left: 6px;
  top: 6px;
  width: 96px;
  height: 30px;
  padding: 3px 5px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1px;
  overflow: hidden;
  border-radius: 3.5px;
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
  font-size: 6px;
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
  font-size: 6px;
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
  font-size: 15.5px;
  font-weight: 600;
  line-height: 0.82;
  letter-spacing: 0.01em;
  color: #1f2821;
  text-shadow: 0 1px 0 rgba(255, 255, 255, 0.22);
  white-space: nowrap;
}

.cd-lcd-elapsed.is-long {
  font-size: 11px;
  line-height: 1;
}

.cd-lcd-total {
  flex: none;
  font-size: 6px;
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

/* Silver transport keys, in the reference's two-pair layout. */
.cd-keys {
  position: absolute;
  z-index: 2;
  left: 106px;
  top: 6px;
  width: 98px;
  height: 30px;
  display: flex;
  align-items: stretch;
  gap: 4px;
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
  width: 10px;
  height: 10px;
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

  .cd-lid-inner,
  .classic-cd.is-open .cd-lid-inner {
    transition: none;
  }

  .cd-lcd-mode.is-blinking {
    animation: none;
  }
}
</style>
