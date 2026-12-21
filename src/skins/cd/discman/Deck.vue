<script setup lang="ts">
/**
 * Discman One — a pearl-ivory portable CD player, circa 1990.
 *
 * The deck is a pure skin: it reads `model`, emits intents, never touches the
 * engine, bridge, audio or network. REW / FF are hold-to-scan: pointerdown
 * starts a scan, and a window-level pointerup / pointercancel (or unmount)
 * ends it so the gesture keeps working when the pointer leaves the key.
 */
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import { formatTime, padNumber } from '../../../core/palette';
import type { DeckModel, EngineStatus } from '../../../core/types';
import type { DeckEmits } from '../../types';

const props = defineProps<{ model: DeckModel; interactive?: boolean }>();
const emit = defineEmits<DeckEmits>();

type LedState = 'off' | 'active' | 'busy' | 'error';

const STATUS_TEXT: Record<EngineStatus, string> = {
  idle: 'OPEN',
  loading: 'LOAD',
  paused: 'PAUSE',
  playing: 'PLAY',
  scanning: 'SCAN',
  ended: 'END',
  error: 'ERR',
};

const TOGGLEABLE: readonly EngineStatus[] = ['playing', 'paused', 'scanning', 'ended', 'error'];
const SCANNABLE: readonly EngineStatus[] = ['playing', 'paused', 'scanning', 'ended'];

/** Degrees per second at the centre of the ramp. */
const SPIN_PLAYING = 96;
const SPIN_SCANNING = 640;

const ejecting = ref(false);
/** Which scan key is being held locally (0 = none). */
const scanHeld = ref<-1 | 1 | 0>(0);
const discAngle = ref(0);

let ejectTimer: number | null = null;
let scanPointerId: number | null = null;
let scanFromKeyboard = false;
let mounted = false;
let spinFrame = 0;
let spinLast = 0;
let spinSpeed = 0;

const interactive = computed(() => props.interactive !== false);
const status = computed(() => props.model.status);
const release = computed(() => props.model.release);
const hasRelease = computed(() => release.value !== null);
const isPlaying = computed(() => status.value === 'playing');
const isScanning = computed(() => status.value === 'scanning');
const isLoading = computed(() => status.value === 'loading');

const lidOpen = computed(() => !hasRelease.value || ejecting.value);
const scanBackwards = computed(() => props.model.scanDirection === -1);

const canToggle = computed(
  () => interactive.value && hasRelease.value && TOGGLEABLE.includes(status.value),
);
const canSkip = computed(
  () => interactive.value && hasRelease.value && !isLoading.value && status.value !== 'idle',
);
const canScan = computed(
  () => interactive.value && hasRelease.value && SCANNABLE.includes(status.value),
);
const canTracks = computed(() => interactive.value && hasRelease.value);
const canEject = computed(() => interactive.value && hasRelease.value && !ejecting.value);

const statusText = computed(() =>
  status.value === 'idle' && hasRelease.value ? 'STOP' : STATUS_TEXT[status.value],
);
const elapsedText = computed(() => formatTime(props.model.trackPositionMs));
const totalText = computed(() => formatTime(props.model.trackDurationMs));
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
  if (!hasRelease.value) return `状态 ${statusText.value}，尚未放入光盘。`;
  return `状态 ${statusText.value}，曲目 ${trackText.value}，${elapsedText.value} / ${totalText.value}，${release.value?.title ?? ''}`;
});
const ledState = computed<LedState>(() => {
  if (status.value === 'playing') return 'active';
  if (status.value === 'loading' || status.value === 'scanning') return 'busy';
  if (status.value === 'error') return 'error';
  return 'off';
});
const ledClass = computed(() => `is-${ledState.value}`);
const statusClass = computed(() => `is-${status.value}`);
const toggleIsPause = computed(() => isPlaying.value);
const toggleLabel = computed(() => {
  if (status.value === 'playing') return '暂停（PAUSE）';
  if (status.value === 'scanning') return '结束扫描并继续播放（PLAY）';
  return '播放（PLAY）';
});
const discStyle = computed(() => ({ transform: `rotate(${discAngle.value.toFixed(2)}deg)` }));
const playerClass = computed(() => ({
  'is-open': lidOpen.value,
  'is-loading': isLoading.value,
  'is-playing': isPlaying.value,
  'is-scanning': isScanning.value,
  'is-paused': status.value === 'paused',
  'is-empty': !hasRelease.value,
  'is-static': !interactive.value,
}));

/* ------------------------------------------------------------------ */
/* Hold-to-scan transport                                              */
/* ------------------------------------------------------------------ */

function beginScan(direction: -1 | 1, pointerId: number | null, fromKeyboard: boolean): void {
  if (scanHeld.value !== 0 || !canScan.value) return;
  scanHeld.value = direction;
  scanPointerId = pointerId;
  scanFromKeyboard = fromKeyboard;
  emit('scan-start', direction);
}

function stopScan(emitEnd: boolean): void {
  if (scanHeld.value === 0) return;
  scanHeld.value = 0;
  scanPointerId = null;
  scanFromKeyboard = false;
  if (emitEnd) emit('scan-end');
}

function onScanPointerDown(event: PointerEvent, direction: -1 | 1): void {
  if (!canScan.value || scanHeld.value !== 0) return;
  if (!event.isPrimary) return;
  if (event.pointerType === 'mouse' && event.button !== 0) return;
  event.preventDefault();
  beginScan(direction, event.pointerId, false);
}

function onScanKeyDown(event: KeyboardEvent, direction: -1 | 1): void {
  if (event.key !== ' ' && event.key !== 'Enter') return;
  event.preventDefault();
  if (event.repeat) return;
  beginScan(direction, null, true);
}

/** Window-level release: the pointer may have drifted off the key. */
function onWindowPointerRelease(event: PointerEvent): void {
  if (scanHeld.value === 0 || scanPointerId === null) return;
  if (event.pointerId !== scanPointerId) return;
  stopScan(true);
}

function onWindowKeyUp(event: KeyboardEvent): void {
  if (scanHeld.value === 0 || !scanFromKeyboard || scanPointerId !== null) return;
  if (event.key !== ' ' && event.key !== 'Enter') return;
  event.preventDefault();
  stopScan(true);
}

function onWindowBlur(): void {
  if (scanHeld.value !== 0) stopScan(true);
}

/* ------------------------------------------------------------------ */
/* Transport intents                                                   */
/* ------------------------------------------------------------------ */

function onToggle(): void {
  if (canToggle.value) emit('toggle');
}

function onPrevious(): void {
  if (canSkip.value) emit('previous');
}

function onNext(): void {
  if (canSkip.value) emit('next');
}

function onOpenTracks(): void {
  if (canTracks.value) emit('open-tracks');
}

function onEject(): void {
  if (!canEject.value) return;
  ejecting.value = true;
  emit('eject');
  if (ejectTimer !== null) window.clearTimeout(ejectTimer);
  // The engine normally clears the release immediately; this is a safety net
  // so a missed eject can never leave the lid visually open forever.
  ejectTimer = window.setTimeout(() => {
    ejecting.value = false;
    ejectTimer = null;
  }, 900);
}

/* ------------------------------------------------------------------ */
/* Disc spin (rAF, independent from model time)                        */
/* ------------------------------------------------------------------ */

function spinTarget(): number {
  if (status.value === 'playing') return SPIN_PLAYING;
  if (status.value === 'scanning') return SPIN_SCANNING;
  return 0;
}

function spinTick(now: number): void {
  spinFrame = 0;
  if (!mounted) return;
  if (spinLast === 0) spinLast = now;
  const elapsed = Math.min(Math.max(now - spinLast, 0), 80) / 1000;
  spinLast = now;

  const target = spinTarget();
  const response = target > spinSpeed ? 8 : 14;
  spinSpeed += (target - spinSpeed) * (1 - Math.exp(-response * elapsed));
  if (Math.abs(target - spinSpeed) < 0.5) spinSpeed = target;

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
  if (spinSpeed === 0 && spinTarget() === 0) return;
  spinLast = 0;
  spinFrame = requestAnimationFrame(spinTick);
}

watch(status, () => kickSpin());

// A changed (or cleared) release always means the lid should settle.
watch(
  () => props.model.release?.id ?? null,
  () => {
    ejecting.value = false;
  },
);

onMounted(() => {
  mounted = true;
  window.addEventListener('pointerup', onWindowPointerRelease, true);
  window.addEventListener('pointercancel', onWindowPointerRelease, true);
  window.addEventListener('keyup', onWindowKeyUp, true);
  window.addEventListener('blur', onWindowBlur);
  kickSpin();
});

onBeforeUnmount(() => {
  mounted = false;
  window.removeEventListener('pointerup', onWindowPointerRelease, true);
  window.removeEventListener('pointercancel', onWindowPointerRelease, true);
  window.removeEventListener('keyup', onWindowKeyUp, true);
  window.removeEventListener('blur', onWindowBlur);
  if (spinFrame !== 0) {
    cancelAnimationFrame(spinFrame);
    spinFrame = 0;
  }
  if (ejectTimer !== null) {
    window.clearTimeout(ejectTimer);
    ejectTimer = null;
  }
  // Leaving the deck mid-hold must release the engine's scan state.
  stopScan(true);
});
</script>

<template>
  <div class="discman" :class="{ 'is-static': !interactive }">
    <div class="stage">
      <div class="desk-shadow" aria-hidden="true"></div>

      <!-- Static desk detail: a slim pair of earpieces and their cable. -->
      <svg class="earbuds" viewBox="0 0 620 466" aria-hidden="true" focusable="false">
        <defs>
          <linearGradient id="discman-one-cable" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#4a535a" />
            <stop offset="0.55" stop-color="#252c31" />
            <stop offset="1" stop-color="#0b0f11" />
          </linearGradient>
          <linearGradient id="discman-one-bud" x1="0.1" y1="0" x2="0.9" y2="1">
            <stop offset="0" stop-color="#fbf8f0" />
            <stop offset="0.5" stop-color="#c6c8c3" />
            <stop offset="1" stop-color="#757c81" />
          </linearGradient>
          <radialGradient id="discman-one-mesh" cx="0.4" cy="0.35" r="0.75">
            <stop offset="0" stop-color="#556169" />
            <stop offset="0.6" stop-color="#222a30" />
            <stop offset="1" stop-color="#0c1014" />
          </radialGradient>
        </defs>
        <g
          fill="none"
          stroke="url(#discman-one-cable)"
          stroke-width="3.4"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M 36 356 C 2 370 -2 404 16 424 C 44 452 140 446 270 444 C 370 442 440 447 482 443" />
          <path d="M 483 441 C 496 438 510 439 523 442" />
          <path d="M 485 445 C 510 454 542 456 571 454" />
        </g>
        <rect
          x="473"
          y="437"
          width="15"
          height="10"
          rx="4.5"
          fill="#232b30"
          stroke="#0a0e10"
          stroke-width="0.8"
        />
        <g transform="translate(543 428) rotate(55)">
          <rect
            x="-3.6"
            y="2"
            width="7.2"
            height="23"
            rx="3.6"
            fill="url(#discman-one-bud)"
            stroke="#5d656a"
            stroke-width="0.7"
          />
          <ellipse
            cx="0"
            cy="0"
            rx="11"
            ry="8.6"
            fill="url(#discman-one-bud)"
            stroke="#666e72"
            stroke-width="0.8"
          />
          <ellipse cx="0" cy="0" rx="6.4" ry="4.9" fill="url(#discman-one-mesh)" />
          <ellipse
            cx="-3.2"
            cy="-2.9"
            rx="2.5"
            ry="1.2"
            transform="rotate(-28 -3.2 -2.9)"
            fill="rgba(255, 255, 255, 0.6)"
          />
        </g>
        <g transform="translate(594 444) rotate(65)">
          <rect
            x="-3.6"
            y="2"
            width="7.2"
            height="23"
            rx="3.6"
            fill="url(#discman-one-bud)"
            stroke="#5d656a"
            stroke-width="0.7"
          />
          <ellipse
            cx="0"
            cy="0"
            rx="11"
            ry="8.6"
            fill="url(#discman-one-bud)"
            stroke="#666e72"
            stroke-width="0.8"
          />
          <ellipse cx="0" cy="0" rx="6.4" ry="4.9" fill="url(#discman-one-mesh)" />
          <ellipse
            cx="-3.2"
            cy="-2.9"
            rx="2.5"
            ry="1.2"
            transform="rotate(-28 -3.2 -2.9)"
            fill="rgba(255, 255, 255, 0.6)"
          />
        </g>
      </svg>

      <div class="player" :class="playerClass">
        <div class="player-depth" aria-hidden="true"></div>

        <div class="player-body">
          <span class="face-brushed" aria-hidden="true"></span>
          <span class="face-grain" aria-hidden="true"></span>

          <header class="brand-row">
            <div class="brand-left">
              <span class="brand-kicker">
                <span class="brand-mark" aria-hidden="true"></span>
                <span class="brand-kicker-text">SPINDLE</span>
              </span>
              <span class="brand-name">DISCMAN ONE</span>
            </div>
            <div class="brand-right" aria-hidden="true">
              <span class="brand-print">PORTABLE COMPACT DISC PLAYER</span>
              <span class="brand-print brand-print--audio">DIGITAL AUDIO</span>
            </div>
          </header>

          <span class="hinge hinge--left" aria-hidden="true"></span>
          <span class="hinge hinge--right" aria-hidden="true"></span>

          <div class="bay">
            <div class="tray">
              <span class="tray-well" aria-hidden="true">
                <span class="tray-lens"></span>
              </span>
              <div v-if="!hasRelease" class="tray-hint">
                <span class="tray-hint-cn">放入一张光盘</span>
                <span class="tray-hint-en">INSERT DISC</span>
              </div>
            </div>

            <div v-if="release" class="disc" :style="discStyle" aria-hidden="true">
              <span class="disc-base"></span>
              <span class="disc-iris"></span>
              <span class="disc-clamp"></span>
              <span class="disc-label">
                <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
              </span>
            </div>

            <div v-if="isLoading" class="laser" aria-hidden="true">
              <span class="laser-core"></span>
              <span class="laser-sweep"></span>
            </div>

            <span class="spindle" aria-hidden="true"></span>

            <div class="lid" aria-hidden="true">
              <span class="lid-ring"></span>
              <span class="lid-window"><span class="lid-glare"></span></span>
              <span class="lid-grip"></span>
            </div>
          </div>

          <aside class="side">
            <div
              class="lcd"
              :class="[statusClass, { 'is-empty': !hasRelease }]"
              role="img"
              :aria-label="lcdLabel"
            >
              <div class="lcd-top">
                <span class="lcd-status">{{ statusText }}</span>
                <span class="lcd-flags" aria-hidden="true">
                  <span v-show="isScanning" class="lcd-scan" :class="{ 'is-back': scanBackwards }">
                    <i></i><i></i>
                  </span>
                  <span class="lcd-cd" :class="{ 'is-on': hasRelease }">CD</span>
                </span>
              </div>
              <div class="lcd-main">
                <span class="lcd-time" :class="{ 'is-long': elapsedText.length > 5 }">
                  {{ elapsedText }}
                </span>
                <span class="lcd-track">
                  <span class="lcd-track-label">TRACK</span>
                  <span class="lcd-track-value">{{ trackText }}</span>
                </span>
              </div>
              <div class="lcd-bottom">
                <span class="lcd-meter" aria-hidden="true">
                  <span class="lcd-meter-fill" :style="{ width: progressWidth }"></span>
                </span>
                <span class="lcd-total"><b>TTL</b>{{ totalText }}</span>
              </div>
            </div>

            <div class="side-indicators" aria-hidden="true">
              <span class="indicator">
                <span class="led" :class="ledClass"></span>
                <span class="print">ACCESS</span>
              </span>
              <span class="indicator">
                <span class="led"></span>
                <span class="print">ESP</span>
              </span>
            </div>

            <div class="side-switches" aria-hidden="true">
              <span class="jack">
                <span class="jack-socket"><span class="jack-hole"></span></span>
                <span class="print">PHONES</span>
              </span>
              <span class="toggle">
                <span class="toggle-track"><span class="toggle-knob"></span></span>
                <span class="print">HOLD<small>OFF</small></span>
              </span>
            </div>

            <div class="side-tone" aria-hidden="true">
              <span class="print">BASS BOOST</span>
              <span class="toggle-track"><span class="toggle-knob"></span></span>
            </div>

            <div class="side-serial" aria-hidden="true">
              <span>MODEL SD-01</span>
              <span>DC IN 4.5V</span>
            </div>
          </aside>

          <div class="keys" role="group" aria-label="播放控制">
            <button
              type="button"
              class="key key--open"
              :class="{ 'is-held': ejecting }"
              :disabled="!canEject"
              aria-label="打开舱盖并弹出光盘（OPEN / EJECT）"
              @click="onEject"
            >
              <svg class="icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M8 2.3 13.5 9H2.5z" />
                <path d="M2.7 10.6h10.6V13H2.7z" />
              </svg>
              <span class="key-label">OPEN</span>
            </button>

            <button
              type="button"
              class="key key--prev"
              :disabled="!canSkip"
              aria-label="上一曲（PREV）"
              @click="onPrevious"
            >
              <svg class="icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M3 3h1.9v10H3zM12.8 3 6.1 8l6.7 5z" />
              </svg>
              <span class="key-label">PREV</span>
            </button>

            <button
              type="button"
              class="key key--rew"
              :class="{ 'is-held': scanHeld === -1 }"
              :disabled="!canScan"
              aria-label="按住快退扫描（REW）"
              @pointerdown="onScanPointerDown($event, -1)"
              @keydown="onScanKeyDown($event, -1)"
              @contextmenu.prevent
            >
              <svg class="icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M7.7 3 1.5 8l6.2 5zM14.1 3 7.9 8l6.2 5z" />
              </svg>
              <span class="key-label">REW</span>
            </button>

            <button
              type="button"
              class="key key--play"
              :disabled="!canToggle"
              :aria-label="toggleLabel"
              @click="onToggle"
            >
              <svg
                v-if="toggleIsPause"
                class="icon"
                viewBox="0 0 16 16"
                aria-hidden="true"
                focusable="false"
              >
                <path d="M4.4 3h2.8v10H4.4zM8.8 3h2.8v10H8.8z" />
              </svg>
              <svg
                v-else
                class="icon"
                viewBox="0 0 16 16"
                aria-hidden="true"
                focusable="false"
              >
                <path d="M4.6 2.6v10.8L13.5 8z" />
              </svg>
              <span class="key-label">{{ toggleIsPause ? 'PAUSE' : 'PLAY' }}</span>
            </button>

            <button
              type="button"
              class="key key--ff"
              :class="{ 'is-held': scanHeld === 1 }"
              :disabled="!canScan"
              aria-label="按住快进扫描（FF）"
              @pointerdown="onScanPointerDown($event, 1)"
              @keydown="onScanKeyDown($event, 1)"
              @contextmenu.prevent
            >
              <svg class="icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M1.9 3l6.2 5-6.2 5zM8.3 3l6.2 5-6.2 5z" />
              </svg>
              <span class="key-label">FF</span>
            </button>

            <button
              type="button"
              class="key key--next"
              :disabled="!canSkip"
              aria-label="下一曲（NEXT）"
              @click="onNext"
            >
              <svg class="icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path d="M11.1 3H13v10h-1.9zM3.2 3l6.7 5-6.7 5z" />
              </svg>
              <span class="key-label">NEXT</span>
            </button>

            <button
              type="button"
              class="key key--tracks"
              :disabled="!canTracks"
              aria-label="打开曲目列表（TRACKS）"
              @click="onOpenTracks"
            >
              <svg class="icon" viewBox="0 0 16 16" aria-hidden="true" focusable="false">
                <path
                  d="M2.5 3.6H4v1.5H2.5zM5.7 3.6h7.8v1.5H5.7zM2.5 7.25H4v1.5H2.5zM5.7 7.25h7.8v1.5H5.7zM2.5 10.9H4v1.5H2.5zM5.7 10.9h7.8v1.5H5.7z"
                />
              </svg>
              <span class="key-label">TRACKS</span>
            </button>
          </div>

          <span class="screw screw--tl" aria-hidden="true"></span>
          <span class="screw screw--tr" aria-hidden="true"></span>
          <span class="screw screw--bl" aria-hidden="true"></span>
          <span class="screw screw--br" aria-hidden="true"></span>

          <span class="face-gloss" aria-hidden="true"></span>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* ------------------------------------------------------------------ */
/* Host + stage                                                        */
/* ------------------------------------------------------------------ */

.discman {
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  background: transparent;
  color: #2c3944;
  font-family: var(--font-sans);
}

.stage {
  position: relative;
  flex: none;
  width: 620px;
  height: 466px;
  isolation: isolate;
}

.desk-shadow {
  position: absolute;
  z-index: 0;
  left: 0;
  top: 2px;
  width: 620px;
  height: 464px;
  background: url('/textures/contact-shadow.png') center / 100% 100% no-repeat;
  opacity: 0.9;
  filter: blur(3px);
  transform: translateY(8px);
  pointer-events: none;
}

.earbuds {
  position: absolute;
  inset: 0;
  z-index: 1;
  width: 100%;
  height: 100%;
  pointer-events: none;
  filter: drop-shadow(0 4px 4px rgba(0, 0, 0, 0.35));
}

/* ------------------------------------------------------------------ */
/* Body                                                                */
/* ------------------------------------------------------------------ */

.player {
  position: absolute;
  z-index: 2;
  left: 30px;
  top: 4px;
  width: 560px;
  height: 392px;
}

.player-depth {
  position: absolute;
  z-index: 0;
  inset: 10px 3px -11px 3px;
  border-radius: 35px;
  background:
    linear-gradient(
      90deg,
      rgba(255, 255, 255, 0.28) 0%,
      rgba(255, 255, 255, 0) 4%,
      rgba(0, 0, 0, 0) 96%,
      rgba(0, 0, 0, 0.35) 100%
    ),
    linear-gradient(180deg, #aaa79f 0%, #858683 18%, #585e62 48%, #2e3439 80%, #1e2327 100%);
  box-shadow:
    0 22px 28px rgba(6, 8, 10, 0.45),
    0 5px 10px rgba(6, 8, 10, 0.3);
}

.player-body {
  position: absolute;
  inset: 0;
  z-index: 1;
  isolation: isolate;
  overflow: hidden;
  border-radius: 34px;
  background:
    radial-gradient(115% 90% at 18% -4%, #fdfaf3 0%, rgba(253, 250, 243, 0) 42%),
    linear-gradient(118deg, #f2eee4 0%, #e6e0d2 28%, #dad4c4 55%, #cbc5b5 80%, #bfb8a8 100%);
  box-shadow:
    inset 0 1.5px 0 rgba(255, 255, 255, 0.95),
    inset 2px 0 2px rgba(255, 255, 255, 0.4),
    inset -2px 0 3px rgba(64, 58, 47, 0.18),
    inset 0 -3px 4px rgba(58, 52, 42, 0.28),
    0 0 0 1px rgba(255, 255, 255, 0.3);
}

/* Chamfered inner rim. */
.player-body::before {
  content: '';
  position: absolute;
  inset: 4px;
  z-index: 1;
  border: 1px solid rgba(255, 255, 255, 0.3);
  border-right-color: rgba(64, 58, 47, 0.16);
  border-bottom-color: rgba(64, 58, 47, 0.24);
  border-radius: 30px;
  box-shadow: inset 0 0 0 1px rgba(72, 66, 54, 0.07);
  pointer-events: none;
}

.face-brushed,
.face-grain {
  position: absolute;
  inset: 0;
  z-index: 0;
  pointer-events: none;
}

.face-brushed {
  background: url('/textures/brushed.png') center / 100% 100% no-repeat;
  mix-blend-mode: multiply;
  opacity: 0.2;
}

.face-grain {
  background: url('/textures/grain.png') center / 170px 170px repeat;
  mix-blend-mode: soft-light;
  opacity: 0.4;
}

.face-gloss {
  position: absolute;
  inset: 0;
  z-index: 4;
  pointer-events: none;
  background: linear-gradient(
    114deg,
    rgba(255, 255, 255, 0.32) 0%,
    rgba(255, 255, 255, 0.08) 15%,
    rgba(255, 255, 255, 0) 30%,
    rgba(255, 255, 255, 0) 72%,
    rgba(255, 255, 255, 0.06) 88%,
    rgba(255, 255, 255, 0) 100%
  );
  opacity: 0.72;
}

/* ------------------------------------------------------------------ */
/* Printed branding                                                    */
/* ------------------------------------------------------------------ */

.brand-row {
  position: absolute;
  z-index: 2;
  left: 27px;
  right: 27px;
  top: 12px;
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  pointer-events: none;
}

.brand-left {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.brand-kicker {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  line-height: 1;
}

.brand-mark {
  position: relative;
  flex: none;
  width: 10px;
  height: 10px;
  border: 1.6px solid #4d6272;
  border-radius: 50%;
}

.brand-mark::before {
  content: '';
  position: absolute;
  inset: 2px;
  border-radius: 50%;
  background: #4d6272;
}

.brand-mark::after {
  content: '';
  position: absolute;
  left: 50%;
  top: 50%;
  width: 1.6px;
  height: 1.6px;
  margin: -0.8px 0 0 -0.8px;
  border-radius: 50%;
  background: #f4efe3;
}

.brand-kicker-text {
  font-family: var(--font-mono);
  font-size: 8px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.32em;
  color: #4c606f;
  white-space: nowrap;
}

.brand-name {
  font-family: var(--font-sans);
  font-size: 18px;
  font-weight: 700;
  line-height: 1;
  letter-spacing: 0.13em;
  color: #2c3b47;
  text-shadow: 0 1px 0 rgba(255, 255, 255, 0.55);
  white-space: nowrap;
}

.brand-right {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 4px;
  padding-top: 1px;
}

.brand-print {
  font-family: var(--font-mono);
  font-size: 7px;
  font-weight: 500;
  line-height: 1.1;
  letter-spacing: 0.17em;
  color: #4f5f6b;
  white-space: nowrap;
}

.brand-print--audio {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-weight: 600;
  letter-spacing: 0.22em;
  color: #3e4f5c;
}

.brand-print--audio::before {
  content: '';
  width: 18px;
  height: 1px;
  background: #7b8a94;
  opacity: 0.7;
}

/* ------------------------------------------------------------------ */
/* Hinges + screws                                                     */
/* ------------------------------------------------------------------ */

.hinge {
  position: absolute;
  z-index: 3;
  top: 46px;
  width: 42px;
  height: 13px;
  border-radius: 6px;
  background: linear-gradient(180deg, #f4f1e9 0%, #bdb9ae 38%, #6d6f70 68%, #3e4346 100%);
  box-shadow:
    0 2px 3px rgba(0, 0, 0, 0.42),
    inset 0 1px 0 rgba(255, 255, 255, 0.8);
}

.hinge::before,
.hinge::after {
  content: '';
  position: absolute;
  top: 1px;
  bottom: 1px;
  width: 5px;
  border-radius: 3px;
  background: linear-gradient(180deg, #dbd7cd 0%, #77797a 100%);
}

.hinge::before {
  left: 2px;
}

.hinge::after {
  right: 2px;
}

.hinge--left {
  left: 83px;
}

.hinge--right {
  left: 233px;
}

.screw {
  position: absolute;
  z-index: 3;
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f8f5ed 0%, #c3c0b6 42%, #85847f 70%, #56595c 100%);
  box-shadow:
    inset 0 0 0 1px rgba(60, 60, 58, 0.35),
    0 1px 1px rgba(255, 255, 255, 0.5),
    0 1px 2px rgba(0, 0, 0, 0.35);
}

.screw::before,
.screw::after {
  content: '';
  position: absolute;
  left: 50%;
  top: 50%;
  border-radius: 1px;
  background: rgba(44, 48, 51, 0.8);
}

.screw::before {
  width: 6px;
  height: 1.15px;
  transform: translate(-50%, -50%) rotate(35deg);
}

.screw::after {
  width: 1.15px;
  height: 6px;
  transform: translate(-50%, -50%) rotate(35deg);
}

.screw--tl {
  left: 13px;
  top: 13px;
}

.screw--tr {
  left: 538px;
  top: 13px;
}

.screw--bl {
  left: 13px;
  top: 373px;
}

.screw--br {
  left: 538px;
  top: 373px;
}

/* ------------------------------------------------------------------ */
/* Disc bay / tray                                                     */
/* ------------------------------------------------------------------ */

.bay {
  position: absolute;
  z-index: 2;
  left: 24px;
  top: 52px;
  width: 310px;
  height: 260px;
  perspective: 900px;
  perspective-origin: 50% 44%;
}

.tray {
  position: absolute;
  inset: 0;
  z-index: 1;
  overflow: hidden;
  border-radius: 27px;
  background: radial-gradient(90% 75% at 30% 10%, #3c4246 0%, #24292c 36%, #15191b 72%, #0c0f11 100%);
  box-shadow:
    0 0 0 1px rgba(24, 28, 30, 0.85),
    inset 0 4px 9px rgba(0, 0, 0, 0.85),
    inset 0 -2px 2px rgba(255, 255, 255, 0.07),
    0 1px 0 rgba(255, 255, 255, 0.55);
}

.tray-well {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 252px;
  height: 252px;
  margin: -126px 0 0 -126px;
  border-radius: 50%;
  background:
    repeating-radial-gradient(
      circle at 50% 50%,
      rgba(255, 255, 255, 0.03) 0 1px,
      rgba(0, 0, 0, 0.1) 1px 2px,
      transparent 2px 6px
    ),
    radial-gradient(circle at 50% 46%, #343a3e 0%, #1c2023 46%, #0d1012 76%, #171b1e 100%);
  box-shadow:
    inset 0 12px 20px rgba(0, 0, 0, 0.85),
    inset 0 -3px 4px rgba(255, 255, 255, 0.05),
    0 0 0 2px rgba(0, 0, 0, 0.55),
    0 0 0 3px rgba(255, 255, 255, 0.07);
}

.tray-lens {
  position: absolute;
  left: 160px;
  top: 172px;
  width: 26px;
  height: 26px;
  border-radius: 50%;
  background: radial-gradient(circle at 38% 32%, #a7c2d8 0%, #46647b 30%, #14212c 62%, #05090d 100%);
  box-shadow:
    0 0 0 3px rgba(4, 7, 9, 0.7),
    0 0 12px rgba(95, 160, 210, 0.3),
    inset 0 0 6px rgba(170, 215, 255, 0.3);
}

.tray-hint {
  position: absolute;
  z-index: 3;
  left: 0;
  right: 0;
  top: 63%;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  text-align: center;
  pointer-events: none;
}

.tray-hint-cn {
  font-size: 14px;
  font-weight: 600;
  line-height: 1.2;
  letter-spacing: 0.16em;
  color: rgba(232, 238, 240, 0.9);
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.8);
}

.tray-hint-en {
  font-family: var(--font-mono);
  font-size: 7px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.26em;
  color: rgba(178, 194, 204, 0.55);
}

/* ------------------------------------------------------------------ */
/* Disc                                                                */
/* ------------------------------------------------------------------ */

.disc {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 2;
  width: 234px;
  height: 234px;
  margin: -117px 0 0 -117px;
  overflow: hidden;
  border-radius: 50%;
  box-shadow:
    0 3px 9px rgba(0, 0, 0, 0.55),
    0 0 0 1px rgba(255, 255, 255, 0.35);
  will-change: transform;
}

.disc-base,
.disc-iris {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  pointer-events: none;
}

.disc-base {
  background:
    repeating-radial-gradient(
      circle at 50% 50%,
      rgba(255, 255, 255, 0.1) 0 1px,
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

.disc-iris {
  background: url('/textures/cd-iridescence.png') center / 100% 100% no-repeat;
  mix-blend-mode: screen;
  opacity: 0.92;
  filter: saturate(1.12);
}

.disc-clamp {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 1;
  width: 112px;
  height: 112px;
  margin: -56px 0 0 -56px;
  border: 1px solid rgba(20, 26, 30, 0.22);
  border-radius: 50%;
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.18);
  pointer-events: none;
}

.disc-label {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 2;
  width: 43%;
  height: 43%;
  overflow: hidden;
  border-radius: 50%;
  background: #e6e2d8;
  box-shadow:
    0 0 0 2px rgba(250, 249, 245, 0.95),
    0 0 0 3.5px rgba(36, 42, 46, 0.35),
    0 2px 7px rgba(0, 0, 0, 0.3);
  transform: translate(-50%, -50%);
}

.spindle {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 4;
  width: 38px;
  height: 38px;
  margin: -19px 0 0 -19px;
  border-radius: 50%;
  background:
    repeating-conic-gradient(
      from 0deg,
      rgba(255, 255, 255, 0.28) 0deg 6deg,
      rgba(40, 45, 48, 0.28) 6deg 12deg
    ),
    radial-gradient(
      circle at 50% 50%,
      #0b0d0f 0 15%,
      #5b6266 16% 21%,
      #e8eaeb 22% 34%,
      #a5abb0 35% 48%,
      #f5f6f6 49% 58%,
      #767d82 59% 70%,
      #c8ccce 71% 86%,
      #5f676c 87% 100%
    );
  box-shadow:
    0 2px 4px rgba(0, 0, 0, 0.6),
    inset 0 1px 1px rgba(255, 255, 255, 0.85),
    inset 0 -1px 2px rgba(0, 0, 0, 0.45);
}

/* ------------------------------------------------------------------ */
/* Laser focus while loading                                           */
/* ------------------------------------------------------------------ */

.laser {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 3;
  width: 214px;
  height: 214px;
  margin: -107px 0 0 -107px;
  overflow: hidden;
  border-radius: 50%;
  mix-blend-mode: screen;
  pointer-events: none;
}

.laser-core {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 82px;
  height: 82px;
  margin: -41px 0 0 -41px;
  border-radius: 50%;
  background: radial-gradient(
    circle,
    rgba(224, 243, 255, 0.95) 0%,
    rgba(124, 186, 255, 0.55) 28%,
    rgba(62, 112, 255, 0.2) 55%,
    rgba(40, 70, 200, 0) 74%
  );
  animation: discman-laser-core 1.15s ease-in-out infinite;
}

.laser-sweep {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 190px;
  height: 190px;
  margin: -95px 0 0 -95px;
  border-radius: 50%;
  background: conic-gradient(
    from 0deg,
    transparent 0deg 254deg,
    rgba(160, 210, 255, 0.38) 300deg,
    transparent 348deg
  );
  -webkit-mask: radial-gradient(circle, transparent 0 38%, #000 46% 88%, transparent 95%);
  mask: radial-gradient(circle, transparent 0 38%, #000 46% 88%, transparent 95%);
  animation: discman-laser-sweep 2.4s linear infinite;
}

/* ------------------------------------------------------------------ */
/* Smoke lid                                                           */
/* ------------------------------------------------------------------ */

.lid {
  position: absolute;
  inset: 0;
  z-index: 5;
  border-radius: 27px;
  background: linear-gradient(
    146deg,
    rgba(128, 141, 147, 0.52) 0%,
    rgba(72, 83, 89, 0.58) 38%,
    rgba(32, 39, 43, 0.68) 100%
  );
  box-shadow:
    inset 0 1.5px 0 rgba(224, 236, 241, 0.35),
    inset 0 -2px 3px rgba(0, 0, 0, 0.5),
    0 2px 5px rgba(0, 0, 0, 0.35),
    0 0 0 1px rgba(18, 23, 26, 0.55);
  transform: rotateX(0deg);
  transform-origin: 50% 0%;
  transition:
    transform 0.62s cubic-bezier(0.3, 0.68, 0.22, 1),
    box-shadow 0.5s ease;
  pointer-events: none;
  will-change: transform;
}

/* Open state is a single CSS transform — it never blocks transport keys. */
.player.is-open .lid {
  transform: rotateX(-84deg);
  box-shadow:
    inset 0 1.5px 0 rgba(224, 236, 241, 0.4),
    0 20px 26px rgba(0, 0, 0, 0.38),
    0 0 0 1px rgba(18, 23, 26, 0.55);
}

.lid-ring {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 236px;
  height: 236px;
  margin: -118px 0 0 -118px;
  border-radius: 50%;
  background: repeating-conic-gradient(
    from 0deg,
    rgba(226, 238, 243, 0.22) 0deg 0.6deg,
    transparent 0.6deg 7.5deg
  );
  -webkit-mask: radial-gradient(circle, transparent 0 47.5%, #000 47.8% 49.5%, transparent 49.8%);
  mask: radial-gradient(circle, transparent 0 47.5%, #000 47.8% 49.5%, transparent 49.8%);
  opacity: 0.8;
  pointer-events: none;
}

.lid-window {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 214px;
  height: 214px;
  margin: -107px 0 0 -107px;
  overflow: hidden;
  border-radius: 50%;
  background:
    radial-gradient(
      circle at 30% 22%,
      rgba(255, 255, 255, 0.22) 0%,
      rgba(255, 255, 255, 0.05) 28%,
      transparent 52%
    ),
    radial-gradient(
      circle at 50% 50%,
      rgba(22, 29, 33, 0.12) 0%,
      rgba(22, 29, 33, 0.28) 72%,
      rgba(10, 14, 16, 0.5) 100%
    );
  box-shadow:
    inset 0 2px 8px rgba(0, 0, 0, 0.55),
    inset 0 -2px 3px rgba(255, 255, 255, 0.12),
    0 0 0 2px rgba(175, 190, 198, 0.3),
    0 0 0 4px rgba(12, 16, 18, 0.55),
    0 1px 2px rgba(255, 255, 255, 0.12);
}

.lid-glare {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: linear-gradient(
    118deg,
    rgba(255, 255, 255, 0.22) 0%,
    rgba(255, 255, 255, 0.04) 22%,
    transparent 36%,
    transparent 72%,
    rgba(255, 255, 255, 0.08) 88%,
    transparent 100%
  );
  pointer-events: none;
}

.lid-grip {
  position: absolute;
  left: 50%;
  bottom: 8px;
  width: 46px;
  height: 7px;
  margin-left: -23px;
  border-radius: 4px;
  background: repeating-linear-gradient(
    90deg,
    rgba(215, 228, 234, 0.32) 0 2px,
    rgba(0, 0, 0, 0.24) 2px 5px,
    transparent 5px 7px
  );
  opacity: 0.7;
}

/* ------------------------------------------------------------------ */
/* Right column: LCD + hardware print                                  */
/* ------------------------------------------------------------------ */

.side {
  position: absolute;
  z-index: 2;
  left: 356px;
  top: 52px;
  width: 178px;
  height: 260px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}

.lcd {
  position: relative;
  flex: none;
  height: 112px;
  padding: 9px 10px 8px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  overflow: hidden;
  border-radius: 9px;
  background:
    radial-gradient(120% 95% at 30% 0%, rgba(150, 178, 96, 0.22) 0%, rgba(150, 178, 96, 0) 58%),
    linear-gradient(158deg, #2a3120 0%, #161b12 40%, #0b0f0a 100%);
  box-shadow:
    inset 0 2px 6px rgba(0, 0, 0, 0.9),
    inset 0 -1px 2px rgba(190, 215, 150, 0.08),
    0 0 0 2px #5d6059,
    0 0 0 3px rgba(28, 32, 34, 0.65),
    0 2px 4px rgba(0, 0, 0, 0.4),
    0 1px 0 rgba(255, 255, 255, 0.5);
  color: #d6e49c;
  font-family: var(--font-mono);
  font-variant-numeric: tabular-nums;
  text-shadow: 0 0 6px rgba(186, 214, 112, 0.35);
}

/* Glass reflection over the printed segments. */
.lcd::after {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 3;
  border-radius: inherit;
  background: linear-gradient(
    114deg,
    rgba(255, 255, 255, 0.16) 0%,
    rgba(255, 255, 255, 0.04) 20%,
    rgba(255, 255, 255, 0) 34%,
    rgba(255, 255, 255, 0) 76%,
    rgba(255, 255, 255, 0.05) 100%
  );
  mix-blend-mode: screen;
  pointer-events: none;
}

.lcd-top {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  min-height: 12px;
  line-height: 1;
}

.lcd-status {
  font-size: 10px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.16em;
  color: #ffbe6d;
  text-shadow: 0 0 7px rgba(255, 172, 84, 0.42);
}

.lcd.is-paused .lcd-status,
.lcd.is-idle .lcd-status {
  animation: discman-lcd-blink 1.4s steps(1) infinite;
}

.lcd.is-error .lcd-status {
  color: #ff8f70;
  text-shadow: 0 0 7px rgba(255, 110, 80, 0.5);
}

.lcd-flags {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex: none;
}

.lcd-scan {
  display: inline-flex;
  gap: 2px;
  color: #ffb35c;
  filter: drop-shadow(0 0 4px rgba(255, 168, 72, 0.45));
}

.lcd-scan i {
  display: block;
  width: 0;
  height: 0;
  border-top: 3px solid transparent;
  border-bottom: 3px solid transparent;
  border-left: 4.5px solid currentColor;
}

.lcd-scan.is-back {
  transform: scaleX(-1);
}

.lcd-cd {
  padding: 1.5px 4px;
  border: 1px solid rgba(214, 231, 160, 0.22);
  border-radius: 3px;
  font-size: 7px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.12em;
  color: rgba(214, 231, 160, 0.24);
  transition:
    color 0.3s ease,
    border-color 0.3s ease,
    text-shadow 0.3s ease;
}

.lcd-cd.is-on {
  color: #dceba4;
  border-color: rgba(214, 231, 160, 0.55);
  text-shadow: 0 0 6px rgba(196, 224, 124, 0.5);
}

.lcd-main {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 6px;
}

.lcd-time {
  font-size: 34px;
  font-weight: 500;
  line-height: 0.86;
  letter-spacing: 0.01em;
  color: #deeca8;
  text-shadow: 0 0 9px rgba(196, 226, 122, 0.38);
  white-space: nowrap;
}

.lcd-time.is-long {
  font-size: 23px;
  line-height: 1.1;
}

.lcd-track {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 3px;
  flex: none;
  padding-bottom: 2px;
}

.lcd-track-label {
  font-size: 5.8px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.2em;
  color: rgba(255, 188, 100, 0.7);
  text-shadow: none;
}

.lcd-track-value {
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.04em;
  color: #dbe9a2;
  white-space: nowrap;
}

.lcd-bottom {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  gap: 8px;
}

.lcd-meter {
  position: relative;
  flex: 1 1 auto;
  height: 4px;
  overflow: hidden;
  border-radius: 1px;
  background: rgba(205, 224, 150, 0.13);
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.55);
}

.lcd-meter-fill {
  display: block;
  height: 100%;
  border-radius: 1px;
  background: linear-gradient(90deg, #9fc37a 0%, #d7e48f 55%, #ffbe6b 100%);
  box-shadow: 0 0 6px rgba(255, 188, 102, 0.35);
  transition: width 0.22s linear;
}

.lcd-meter::after {
  content: '';
  position: absolute;
  inset: 0;
  background: repeating-linear-gradient(
    90deg,
    rgba(10, 14, 10, 0.95) 0 1px,
    rgba(10, 14, 10, 0) 1px 4px
  );
}

.lcd-total {
  flex: none;
  font-size: 7.5px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.04em;
  color: rgba(219, 233, 162, 0.78);
  white-space: nowrap;
  text-align: right;
}

.lcd-total b {
  margin-right: 3px;
  font-size: 5.8px;
  font-weight: 600;
  letter-spacing: 0.14em;
  color: rgba(255, 188, 100, 0.7);
  text-shadow: none;
}

.lcd.is-empty .lcd-time,
.lcd.is-empty .lcd-track-value,
.lcd.is-empty .lcd-total {
  opacity: 0.42;
  text-shadow: none;
}

.lcd.is-empty .lcd-status {
  color: rgba(255, 190, 109, 0.75);
}

/* Indicator LEDs */
.side-indicators {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 5px;
}

.indicator {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.print {
  font-family: var(--font-mono);
  font-size: 6.5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.16em;
  color: #4e5e6a;
  text-transform: uppercase;
  white-space: nowrap;
}

.print small {
  margin-left: 3px;
  font-size: 5.8px;
  letter-spacing: 0.1em;
  color: #75828b;
}

.led {
  flex: none;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: linear-gradient(180deg, #575e5c, #2c3231);
  box-shadow:
    inset 0 1px 1px rgba(255, 255, 255, 0.14),
    0 0 0 1px rgba(48, 53, 55, 0.7),
    0 1px 0 rgba(255, 255, 255, 0.35);
}

.led.is-active {
  background: radial-gradient(circle at 35% 30%, #f8ffe6 0%, #a6e07f 42%, #3e7a30 100%);
  box-shadow:
    0 0 0 1px rgba(42, 48, 44, 0.8),
    0 0 7px rgba(146, 224, 116, 0.85),
    inset 0 1px 1px rgba(255, 255, 255, 0.5);
}

.led.is-busy {
  background: radial-gradient(circle at 35% 30%, #fff6df 0%, #ffb64c 45%, #8e4b12 100%);
  box-shadow:
    0 0 0 1px rgba(42, 48, 44, 0.8),
    0 0 8px rgba(255, 174, 74, 0.9),
    inset 0 1px 1px rgba(255, 255, 255, 0.5);
  animation: discman-led-pulse 0.72s ease-in-out infinite alternate;
}

.led.is-error {
  background: radial-gradient(circle at 35% 30%, #ffe3d6 0%, #f2634b 48%, #7c2217 100%);
  box-shadow:
    0 0 0 1px rgba(42, 48, 44, 0.8),
    0 0 8px rgba(246, 99, 75, 0.85);
}

/* Static jack + slider hardware */
.side-switches {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px;
}

.jack,
.toggle {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
}

.jack-socket {
  position: relative;
  display: block;
  width: 30px;
  height: 30px;
  border-radius: 50%;
  background: radial-gradient(circle at 38% 32%, #f0eee7 0%, #b9b7b0 38%, #6e7173 70%, #383d40 100%);
  box-shadow:
    inset 0 1px 1px rgba(255, 255, 255, 0.7),
    inset 0 -2px 3px rgba(0, 0, 0, 0.6),
    0 0 0 1.5px rgba(255, 255, 255, 0.35),
    0 2px 3px rgba(0, 0, 0, 0.35);
}

.jack-hole {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 13px;
  height: 13px;
  margin: -6.5px 0 0 -6.5px;
  border-radius: 50%;
  background: radial-gradient(circle at 50% 45%, #050607 0%, #10161b 55%, #2a3338 100%);
  box-shadow:
    0 0 0 2px rgba(20, 24, 27, 0.75),
    inset 0 1px 1px rgba(180, 205, 220, 0.25);
}

.toggle-track {
  position: relative;
  display: block;
  width: 36px;
  height: 14px;
  border-radius: 7px;
  background: linear-gradient(180deg, #8d8a82 0%, #62625e 100%);
  box-shadow:
    inset 0 2px 3px rgba(0, 0, 0, 0.55),
    inset 0 -1px 1px rgba(255, 255, 255, 0.2),
    0 1px 0 rgba(255, 255, 255, 0.5);
}

.toggle-knob {
  position: absolute;
  left: 2px;
  top: 2px;
  width: 15px;
  height: 10px;
  border-radius: 5px;
  background: linear-gradient(180deg, #fbf8ef 0%, #c4c0b6 55%, #8a8b87 100%);
  box-shadow:
    0 1px 2px rgba(0, 0, 0, 0.5),
    inset 0 1px 0 rgba(255, 255, 255, 0.85);
}

.side-tone {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px 0 11px;
}

.side-serial {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 3px;
  font-family: var(--font-mono);
  font-size: 5.8px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.13em;
  color: #6e7b85;
  text-transform: uppercase;
  white-space: nowrap;
}

/* ------------------------------------------------------------------ */
/* Transport keys                                                      */
/* ------------------------------------------------------------------ */

.keys {
  position: absolute;
  z-index: 2;
  left: 24px;
  top: 320px;
  width: 512px;
  height: 46px;
  display: flex;
  gap: 7px;
}

.key {
  position: relative;
  display: flex;
  flex: 1 1 0;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 3px;
  min-width: 0;
  height: 46px;
  margin: 0;
  padding: 0 3px 2px;
  appearance: none;
  -webkit-appearance: none;
  border: 1px solid rgba(92, 86, 72, 0.42);
  border-radius: 13px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.55) 0%, rgba(255, 255, 255, 0) 38%),
    linear-gradient(180deg, #f5f1e7 0%, #e4ded1 50%, #c9c3b5 100%);
  color: #33434f;
  font: inherit;
  cursor: pointer;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.95),
    inset 0 -2px 1px rgba(94, 88, 74, 0.28),
    0 2px 0 #a9a496,
    0 4px 7px rgba(22, 22, 20, 0.22);
  touch-action: manipulation;
  user-select: none;
  -webkit-user-select: none;
  -webkit-tap-highlight-color: transparent;
  transition:
    transform 0.13s ease,
    box-shadow 0.13s ease,
    filter 0.16s ease,
    background 0.16s ease,
    opacity 0.2s ease;
}

.key .icon {
  display: block;
  flex: none;
  width: 13px;
  height: 13px;
  fill: currentColor;
}

.key-label {
  padding-left: 0.12em;
  font-family: var(--font-mono);
  font-size: 7px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  white-space: nowrap;
  opacity: 0.86;
}

.key:hover:not(:disabled) {
  transform: translateY(-1px);
  filter: brightness(1.035);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.95),
    inset 0 -2px 1px rgba(94, 88, 74, 0.24),
    0 3px 0 #a9a496,
    0 6px 9px rgba(22, 22, 20, 0.24);
}

.key:active:not(:disabled),
.key.is-held {
  transform: translateY(2px);
  filter: brightness(0.985);
  box-shadow:
    inset 0 2px 3px rgba(50, 46, 38, 0.32),
    inset 0 -1px 0 rgba(255, 255, 255, 0.35),
    0 0 0 #a9a496,
    0 1px 1px rgba(22, 22, 20, 0.2);
}

.key--rew,
.key--ff {
  touch-action: none;
}

.key--rew.is-held .icon,
.key--ff.is-held .icon {
  color: #b8721f;
}

.key--play {
  flex: 1.32 1 0;
}

.key--play,
.key--open {
  border-color: rgba(20, 28, 35, 0.65);
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.22) 0%, rgba(255, 255, 255, 0) 40%),
    linear-gradient(180deg, #5d778b 0%, #40596d 48%, #2c3f4e 100%);
  color: #f7f1e4;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.32),
    inset 0 -2px 2px rgba(10, 15, 20, 0.45),
    0 2px 0 #1f2c36,
    0 5px 8px rgba(18, 22, 26, 0.32);
  text-shadow: 0 1px 1px rgba(8, 12, 16, 0.35);
}

.key--play:hover:not(:disabled),
.key--open:hover:not(:disabled) {
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.26) 0%, rgba(255, 255, 255, 0) 40%),
    linear-gradient(180deg, #67849a 0%, #476278 48%, #304456 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.36),
    inset 0 -2px 2px rgba(10, 15, 20, 0.42),
    0 3px 0 #1f2c36,
    0 7px 10px rgba(18, 22, 26, 0.34);
}

.key--play:active:not(:disabled),
.key--open:active:not(:disabled),
.key--play.is-held,
.key--open.is-held {
  box-shadow:
    inset 0 3px 4px rgba(5, 8, 12, 0.55),
    inset 0 -1px 0 rgba(255, 255, 255, 0.18),
    0 0 0 #1f2c36,
    0 1px 1px rgba(18, 22, 26, 0.25);
}

.key:disabled {
  cursor: default;
  opacity: 0.42;
  filter: saturate(0.45);
  transform: none;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.6),
    inset 0 -1px 1px rgba(94, 88, 74, 0.16),
    0 1px 0 rgba(169, 164, 150, 0.6),
    0 1px 2px rgba(22, 22, 20, 0.12);
}

.key--play:disabled,
.key--open:disabled {
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.16),
    inset 0 -1px 1px rgba(4, 8, 11, 0.35),
    0 1px 0 rgba(31, 44, 54, 0.6),
    0 1px 2px rgba(18, 22, 26, 0.16);
}

.player.is-playing .key--play .key-label {
  color: #ffd596;
}

/* ------------------------------------------------------------------ */
/* Animations                                                          */
/* ------------------------------------------------------------------ */

@keyframes discman-lcd-blink {
  0%,
  61% {
    opacity: 1;
  }
  62%,
  100% {
    opacity: 0.34;
  }
}

@keyframes discman-led-pulse {
  from {
    opacity: 0.45;
  }
  to {
    opacity: 1;
  }
}

@keyframes discman-laser-core {
  0%,
  100% {
    opacity: 0.65;
    transform: scale(0.86);
  }
  50% {
    opacity: 1;
    transform: scale(1.12);
  }
}

@keyframes discman-laser-sweep {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .lid {
    transition-duration: 0.18s;
  }

  .lcd.is-paused .lcd-status,
  .lcd.is-idle .lcd-status,
  .led.is-busy,
  .laser-core,
  .laser-sweep {
    animation: none;
  }

  .lcd-meter-fill,
  .lcd-cd,
  .key {
    transition: none;
  }
}
</style>
