<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { DeckModel, EngineStatus, ScanDirection } from '../../../core/types';
import type { DeckEmits } from '../../types';

/**
 * POCKET ONE — a portable personal cassette player.
 *
 * The deck is a pure view of `DeckModel`. It emits intents and never touches
 * the engine, the bridge or the DOM owned by the shell. Reel motion is driven
 * by requestAnimationFrame and accumulates its own angle, so pausing keeps the
 * hubs where they were instead of snapping them to the model clock.
 */
const props = withDefaults(defineProps<{ model: DeckModel; interactive?: boolean }>(), {
  interactive: true,
});

const emit = defineEmits<DeckEmits>();

/* ------------------------------------------------------------------ */
/* Model mirror                                                        */
/* ------------------------------------------------------------------ */

const release = computed(() => props.model.release);
const hasRelease = computed(() => release.value !== null);
const isPlaying = computed(() => props.model.status === 'playing');
const isScanning = computed(() => props.model.status === 'scanning');
const isLoading = computed(() => props.model.status === 'loading');
const isPaused = computed(() => props.model.status === 'paused');
const isEnded = computed(() => props.model.status === 'ended');
const isError = computed(() => props.model.status === 'error');
const isStatic = computed(() => props.interactive === false);

const canScan = computed(() => {
  if (isStatic.value || !hasRelease.value) return false;
  return (
    props.model.status === 'playing' ||
    props.model.status === 'paused' ||
    props.model.status === 'scanning' ||
    props.model.status === 'ended'
  );
});

const canPlay = computed(() => {
  if (isStatic.value || !hasRelease.value) return false;
  return props.model.status !== 'loading' && props.model.status !== 'idle';
});

const canEject = computed(() => !isStatic.value && hasRelease.value);
const canIndex = computed(() => !isStatic.value);

/* ------------------------------------------------------------------ */
/* Copy, labels and counters                                           */
/* ------------------------------------------------------------------ */

const releaseTitle = computed(() => release.value?.title?.trim() || 'Untitled tape');
const releaseArtist = computed(() => release.value?.artist?.trim() || 'Unknown artist');
const coverSource = computed(() => release.value?.coverUrl || release.value?.coverRemote || '');

const trackNumber = computed(() => {
  const count = props.model.trackCount;
  if (count <= 0) return 0;
  return Math.min(count, Math.max(0, Math.floor(props.model.trackIndex)) + 1);
});

const trackCounter = computed(() => {
  const count = props.model.trackCount;
  if (count <= 0) return '--/--';
  return `${String(trackNumber.value).padStart(2, '0')}/${String(count).padStart(2, '0')}`;
});

const currentTrackTitle = computed(() => props.model.track?.title?.trim() || '—');

function clampUnit(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.min(1, Math.max(0, value));
}

function secondsToCells(ms: number): number[] {
  const safeMs = Number.isFinite(ms) ? ms : 0;
  const totalSeconds = Math.min(99 * 60 + 59, Math.floor(Math.max(0, safeMs) / 1000));
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return [Math.floor(minutes / 10), minutes % 10, Math.floor(seconds / 10), seconds % 10];
}

function clockFromMs(ms: number): string {
  const cells = secondsToCells(ms);
  return `${cells[0]}${cells[1]}:${cells[2]}${cells[3]}`;
}

const timeDigits = computed(() => secondsToCells(props.model.trackPositionMs));
const elapsedClock = computed(() => clockFromMs(props.model.trackPositionMs));
const durationClock = computed(() => clockFromMs(props.model.trackDurationMs));
const counterLabel = computed(() => `磁带时间 ${elapsedClock.value} / ${durationClock.value}`);

function readoutFor(state: EngineStatus, direction: ScanDirection, tapeLoaded: boolean): string {
  switch (state) {
    case 'playing':
      return 'PLAY';
    case 'paused':
      return 'PAUSE';
    case 'scanning':
      return direction > 0 ? 'SEARCH FF' : direction < 0 ? 'SEARCH REW' : 'SEARCH';
    case 'loading':
      return 'SEARCHING';
    case 'ended':
      return 'END';
    case 'error':
      return 'NO SIGNAL';
    case 'idle':
      return tapeLoaded ? 'STANDBY' : 'NO TAPE';
    default:
      return 'READY';
  }
}

const readoutWord = computed(() =>
  readoutFor(props.model.status, scanDirection.value, hasRelease.value),
);

const playAriaLabel = computed(() => {
  switch (props.model.status) {
    case 'playing':
      return '暂停 / Pause';
    case 'loading':
      return '载入中 / Loading';
    case 'ended':
      return '从头重播 / Replay from the start';
    default:
      return '播放 / Play';
  }
});

const playHint = computed(() => {
  switch (props.model.status) {
    case 'playing':
      return '暂停 (Pause)';
    case 'loading':
      return '载入中…';
    case 'ended':
      return '从头重播 (Replay)';
    default:
      return '播放 (Play)';
  }
});

const pauseLed = computed(() => isPaused.value || isEnded.value);
const searchLed = computed(() => isScanning.value || isLoading.value || isError.value);
const searchPulse = computed(() => isScanning.value || isLoading.value);
const playPulse = computed(() => isPlaying.value && props.model.buffering);

const volumePercent = computed(() => Math.round(clampUnit(props.model.volume) * 100));
const volumeAngle = computed(() => -130 + clampUnit(props.model.volume) * 260);
const volumeLabel = computed(() => `VOL ${volumePercent.value}%`);

/* ------------------------------------------------------------------ */
/* Tape pack progress (program position -> supply / take-up radii)      */
/* ------------------------------------------------------------------ */

const programProgress = computed(() => {
  const total = props.model.programDurationMs;
  if (!hasRelease.value || !Number.isFinite(total) || total <= 0) return 0;
  return clampUnit(props.model.programPositionMs / total);
});

const packVars = computed(() => {
  const progress = programProgress.value;
  const left = 92 - progress * 46;
  const right = 46 + progress * 46;
  return `--pack-left: ${left.toFixed(1)}%; --pack-right: ${right.toFixed(1)}%;`;
});

const progressWidth = computed(() => `${(programProgress.value * 100).toFixed(1)}%`);

/* ------------------------------------------------------------------ */
/* Hold-to-scan                                                        */
/* ------------------------------------------------------------------ */

const KEYBOARD_HOLD_ID = -1;
const holds = new Map<number, -1 | 1>();
const heldDirection = ref<ScanDirection>(0);
let holdListenersBound = false;

function pointerKey(event: PointerEvent): number {
  return typeof event.pointerId === 'number' ? event.pointerId : 1;
}

function endHold(id: number): void {
  if (!holds.has(id)) return;
  holds.delete(id);
  if (holds.size === 0) {
    unbindHoldListeners();
    heldDirection.value = 0;
    emit('scan-end');
    return;
  }
  const remaining = Array.from(holds.values());
  const next = remaining[remaining.length - 1];
  if (next !== undefined && next !== heldDirection.value) {
    heldDirection.value = next;
    emit('scan-start', next);
  }
}

function onGlobalPointerEnd(event: PointerEvent): void {
  endHold(pointerKey(event));
}

function onGlobalKeyUp(event: KeyboardEvent): void {
  if (event.key === ' ' || event.key === 'Spacebar' || event.key === 'Enter') {
    endHold(KEYBOARD_HOLD_ID);
  }
}

function onGlobalBlur(): void {
  endAllHolds(true);
}

function bindHoldListeners(): void {
  if (holdListenersBound) return;
  window.addEventListener('pointerup', onGlobalPointerEnd, true);
  window.addEventListener('pointercancel', onGlobalPointerEnd, true);
  window.addEventListener('keyup', onGlobalKeyUp, true);
  window.addEventListener('blur', onGlobalBlur);
  holdListenersBound = true;
}

function unbindHoldListeners(): void {
  if (!holdListenersBound) return;
  window.removeEventListener('pointerup', onGlobalPointerEnd, true);
  window.removeEventListener('pointercancel', onGlobalPointerEnd, true);
  window.removeEventListener('keyup', onGlobalKeyUp, true);
  window.removeEventListener('blur', onGlobalBlur);
  holdListenersBound = false;
}

function endAllHolds(shouldEmit: boolean): void {
  const wasHolding = holds.size > 0;
  holds.clear();
  unbindHoldListeners();
  heldDirection.value = 0;
  if (wasHolding && shouldEmit) emit('scan-end');
}

function beginHold(direction: -1 | 1, event: PointerEvent): void {
  if (!canScan.value) return;
  if (event.pointerType === 'mouse' && event.button !== 0) return;
  const id = pointerKey(event);
  const previous = holds.get(id);
  if (previous === direction) return;
  holds.set(id, direction);
  bindHoldListeners();
  heldDirection.value = direction;
  emit('scan-start', direction);
  const target = event.currentTarget;
  if (target instanceof HTMLElement) {
    // Keep receiving pointerup even if the finger leaves the window. The
    // window-level listeners still emit scan-end for every pointer.
    try {
      target.setPointerCapture(id);
    } catch {
      /* Pointer capture is best-effort; the window listeners do the real work. */
    }
  }
}

function beginKeyboardHold(direction: -1 | 1, event: KeyboardEvent): void {
  if (event.repeat) return;
  if (event.key !== ' ' && event.key !== 'Spacebar' && event.key !== 'Enter') return;
  if (!canScan.value) return;
  if (holds.has(KEYBOARD_HOLD_ID)) return;
  holds.set(KEYBOARD_HOLD_ID, direction);
  bindHoldListeners();
  heldDirection.value = direction;
  emit('scan-start', direction);
}

/** Direction the transport shows as pressed: local hold or engine scan. */
const scanPressed = computed<ScanDirection>(() => {
  if (heldDirection.value !== 0) return heldDirection.value;
  if (isScanning.value) return props.model.scanDirection;
  return 0;
});

/** Direction the reels should use while scanning. */
const scanDirection = computed<ScanDirection>(() => {
  if (!isScanning.value) return 0;
  return props.model.scanDirection !== 0 ? props.model.scanDirection : heldDirection.value;
});

// If a hold becomes invalid (release ejected, new track loading, preview mode),
// let go and tell the engine to stop scanning so no stale key stays latched.
watch(canScan, (allowed) => {
  if (!allowed) endAllHolds(true);
});

/* ------------------------------------------------------------------ */
/* Reel animation (rAF)                                                */
/* ------------------------------------------------------------------ */

const PLAY_REEL_SPEED = 150; // degrees / second, forward
const SCAN_REEL_SPEED = 700; // degrees / second, fast wind
const leftReel = ref<HTMLElement | null>(null);
const rightReel = ref<HTMLElement | null>(null);
let reelFrame = 0;
let lastFrame = 0;
let reelAngle = 0;
let reelVelocity = 0;
let alive = false;

function targetReelVelocity(): number {
  if (isPlaying.value) return PLAY_REEL_SPEED;
  if (isScanning.value) {
    return (scanDirection.value !== 0 ? scanDirection.value : 1) * SCAN_REEL_SPEED;
  }
  return 0;
}

function applyReelAngle(): void {
  const transform = `rotate(${reelAngle.toFixed(2)}deg)`;
  if (leftReel.value) leftReel.value.style.transform = transform;
  if (rightReel.value) rightReel.value.style.transform = transform;
}

function stepReels(now: number): void {
  reelFrame = 0;
  if (!alive) return;
  const delta = lastFrame === 0 ? 0 : Math.min(Math.max((now - lastFrame) / 1000, 0), 0.05);
  lastFrame = now;
  const target = targetReelVelocity();
  // Paused and ended may spin down; while loading, idle or failed the capstan
  // is simply not turning, so the reels must not coast or start spinning.
  const mayCoast = props.model.status === 'paused' || props.model.status === 'ended';
  if (target === 0 && !mayCoast) {
    reelVelocity = 0;
  } else if (delta > 0) {
    reelVelocity += (target - reelVelocity) * (1 - Math.exp(-delta * 9));
    if (Math.abs(reelVelocity - target) < 0.6) reelVelocity = target;
  }
  if (reelVelocity !== 0 && delta > 0) {
    reelAngle = (reelAngle + reelVelocity * delta) % 360;
    applyReelAngle();
  }
  if (reelVelocity !== 0 || target !== 0) {
    reelFrame = requestAnimationFrame(stepReels);
  }
}

function ensureReelLoop(): void {
  if (!alive || reelFrame !== 0) return;
  lastFrame = 0;
  reelFrame = requestAnimationFrame(stepReels);
}

watch([() => props.model.status, () => props.model.scanDirection, heldDirection], () => {
  ensureReelLoop();
});

onMounted(() => {
  alive = true;
  ensureReelLoop();
});

onBeforeUnmount(() => {
  alive = false;
  if (reelFrame !== 0) {
    cancelAnimationFrame(reelFrame);
    reelFrame = 0;
  }
  endAllHolds(true);
});
</script>

<template>
  <div class="pocket-root" :class="{ 'is-static': isStatic }">
    <div class="rig">
      <!-- Static desk detail: a foam earcup and coiled orange headphone cable. -->
      <div class="earcup-shadow" aria-hidden="true"></div>
      <div class="earcup" aria-hidden="true">
        <span class="earcup-shine"></span>
        <span class="earcup-hole"></span>
      </div>
      <svg class="cable" viewBox="0 0 190 352" aria-hidden="true" focusable="false">
        <defs>
          <linearGradient id="pocket-cable-ink" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0" stop-color="#ffa577" />
            <stop offset="0.48" stop-color="#ec6a39" />
            <stop offset="1" stop-color="#ad3c16" />
          </linearGradient>
          <g id="pocket-cable-coil">
            <ellipse cx="102.7" cy="73.4" rx="15" ry="6.6" transform="rotate(160.3 102.7 73.4)" />
            <ellipse cx="107.1" cy="80.1" rx="15" ry="6.6" transform="rotate(168 107.1 80.1)" />
            <ellipse cx="110.6" cy="87.6" rx="15" ry="6.6" transform="rotate(175.2 110.6 87.6)" />
            <ellipse cx="113.2" cy="95.4" rx="15" ry="6.6" transform="rotate(181.5 113.2 95.4)" />
            <ellipse cx="115" cy="103.3" rx="15" ry="6.6" transform="rotate(186.5 115 103.3)" />
            <ellipse cx="116.2" cy="111.4" rx="15" ry="6.6" transform="rotate(190.6 116.2 111.4)" />
            <ellipse cx="116.9" cy="119.6" rx="15" ry="6.6" transform="rotate(193.8 116.9 119.6)" />
            <ellipse cx="117.2" cy="127.9" rx="15" ry="6.6" transform="rotate(196.3 117.2 127.9)" />
            <ellipse cx="117.2" cy="135.9" rx="15" ry="6.6" transform="rotate(198 117.2 135.9)" />
            <ellipse cx="116.9" cy="144.3" rx="15" ry="6.6" transform="rotate(199.3 116.9 144.3)" />
            <ellipse cx="116.5" cy="152.5" rx="15" ry="6.6" transform="rotate(200 116.5 152.5)" />
            <ellipse cx="116.1" cy="160.7" rx="15" ry="6.6" transform="rotate(200.3 116.1 160.7)" />
            <ellipse cx="115.6" cy="168.7" rx="15" ry="6.6" transform="rotate(200.2 115.6 168.7)" />
            <ellipse cx="115.2" cy="176.9" rx="15" ry="6.6" transform="rotate(199.6 115.2 176.9)" />
            <ellipse cx="114.9" cy="185.2" rx="15" ry="6.6" transform="rotate(198.4 114.9 185.2)" />
            <ellipse cx="114.8" cy="193.4" rx="15" ry="6.6" transform="rotate(196.7 114.8 193.4)" />
            <ellipse cx="115" cy="201.5" rx="15" ry="6.6" transform="rotate(194.5 115 201.5)" />
            <ellipse cx="115.6" cy="209.8" rx="15" ry="6.6" transform="rotate(191.3 115.6 209.8)" />
            <ellipse cx="116.7" cy="217.9" rx="15" ry="6.6" transform="rotate(187.3 116.7 217.9)" />
            <ellipse cx="118.4" cy="225.9" rx="15" ry="6.6" transform="rotate(182.2 118.4 225.9)" />
            <ellipse cx="120.9" cy="233.6" rx="15" ry="6.6" transform="rotate(176 120.9 233.6)" />
            <ellipse cx="124.3" cy="241.1" rx="15" ry="6.6" transform="rotate(168.5 124.3 241.1)" />
            <ellipse cx="128.8" cy="248.1" rx="15" ry="6.6" transform="rotate(160.1 128.8 248.1)" />
          </g>
        </defs>
        <g fill="none" stroke-linecap="round" stroke-linejoin="round">
          <path
            d="M 0 0 C 18 -9 44 -8 64 14 C 80 32 86 50 100 70"
            stroke="#7c2a11"
            stroke-width="5.6"
          />
          <path
            d="M 0 0 C 18 -9 44 -8 64 14 C 80 32 86 50 100 70"
            stroke="#e45f2f"
            stroke-width="3.4"
          />
          <path
            d="M 132 252 C 138 284 126 312 104 330"
            stroke="#7c2a11"
            stroke-width="5.6"
          />
          <path
            d="M 132 252 C 138 284 126 312 104 330"
            stroke="#e45f2f"
            stroke-width="3.4"
          />
          <use href="#pocket-cable-coil" fill="none" stroke="#7c2a11" stroke-width="5.4" />
          <use
            href="#pocket-cable-coil"
            fill="none"
            stroke="url(#pocket-cable-ink)"
            stroke-width="3.5"
          />
        </g>
        <circle cx="0" cy="0" r="5.2" fill="#17120f" />
        <circle cx="0" cy="0" r="2.2" fill="#c9cdce" />
        <g transform="translate(99 326) rotate(28)">
          <rect x="-2" y="-5" width="15" height="10" rx="3" fill="#151210" />
          <rect x="-2" y="-5" width="5" height="10" rx="1.8" fill="#c9cdce" />
          <rect x="9" y="-3.2" width="9" height="6.4" rx="3" fill="#151210" />
        </g>
      </svg>

      <div class="device">
        <span class="foot foot--l" aria-hidden="true"></span>
        <span class="foot foot--c" aria-hidden="true"></span>
        <span class="foot foot--r" aria-hidden="true"></span>

        <!-- Top-edge transport rail -->
        <div class="rail">
          <div class="rail-brand" aria-hidden="true"><i></i>SPINDLE</div>

          <div class="keys" role="group" aria-label="Transport controls">
            <button
              type="button"
              class="transport-key transport-key--scan"
              :disabled="!canScan"
              aria-label="快退搜索 — 按住扫描 / Rewind — hold to scan"
              title="按住快退扫描 (hold to scan)"
              @pointerdown="beginHold(-1, $event)"
              @keydown="beginKeyboardHold(-1, $event)"
            >
              <span class="keycap" :class="{ 'is-latched': scanPressed === -1 }">
                <svg viewBox="0 0 24 16" aria-hidden="true">
                  <path d="M11 1.5 2 8l9 6.5Z" />
                  <path d="M22 1.5 13 8l9 6.5Z" />
                </svg>
              </span>
              <span class="key-legend" aria-hidden="true">REW</span>
            </button>

            <button
              type="button"
              class="transport-key transport-key--scan"
              :disabled="!canScan"
              aria-label="快进搜索 — 按住扫描 / Fast forward — hold to scan"
              title="按住快进扫描 (hold to scan)"
              @pointerdown="beginHold(1, $event)"
              @keydown="beginKeyboardHold(1, $event)"
            >
              <span class="keycap" :class="{ 'is-latched': scanPressed === 1 }">
                <svg viewBox="0 0 24 16" aria-hidden="true">
                  <path d="M2 1.5 11 8l-9 6.5Z" />
                  <path d="M13 1.5 22 8l-9 6.5Z" />
                </svg>
              </span>
              <span class="key-legend" aria-hidden="true">FF</span>
            </button>

            <button
              type="button"
              class="transport-key transport-key--play"
              :disabled="!canPlay"
              :aria-label="playAriaLabel"
              :aria-pressed="isPlaying ? 'true' : 'false'"
              :title="playHint"
              @click="emit('toggle')"
            >
              <span
                class="keycap keycap--play"
                :class="{ 'is-latched': isPlaying, 'is-half': isPaused }"
              >
                <svg viewBox="0 0 24 16" aria-hidden="true">
                  <path d="M6 1.5 20 8 6 14.5Z" />
                </svg>
              </span>
              <span class="key-legend" aria-hidden="true">PLAY</span>
            </button>

            <button
              type="button"
              class="transport-key"
              :disabled="!canEject"
              aria-label="弹出磁带 / Eject tape"
              title="弹出磁带 (Eject)"
              @click="emit('eject')"
            >
              <span class="keycap">
                <svg viewBox="0 0 24 16" aria-hidden="true">
                  <path d="M12 2.4 3.4 10.4h17.2Z" />
                  <rect x="4.2" y="12" width="15.6" height="2.6" rx="0.9" />
                </svg>
              </span>
              <span class="key-legend" aria-hidden="true">EJECT</span>
            </button>
          </div>

          <div class="jack" aria-hidden="true">
            <span class="jack-ring"><i></i></span>
            <span class="jack-label">PHONES</span>
          </div>
        </div>

        <!-- Anodized chassis -->
        <div class="chassis">
          <div class="face">
            <span class="screw screw--tl" aria-hidden="true"></span>
            <span class="screw screw--tr" aria-hidden="true"></span>
            <span class="screw screw--bl" aria-hidden="true"></span>
            <span class="screw screw--br" aria-hidden="true"></span>

            <div class="brand">
              <div class="brand-lockup">
                <span class="brand-name">POCKET <em>ONE</em></span>
                <span class="brand-sub">PORTABLE STEREO CASSETTE PLAYER</span>
              </div>
              <div class="brand-maker" aria-hidden="true">
                <span class="maker-word">SPINDLE</span>
                <span class="maker-series">SERIES 01</span>
              </div>
            </div>

            <!-- Cassette window -->
            <div class="window">
              <div class="glass" :class="{ 'is-loading': isLoading }">
                <div v-if="release" class="tape" :style="packVars">
                  <span class="tape-screw tape-screw--tl" aria-hidden="true"></span>
                  <span class="tape-screw tape-screw--tr" aria-hidden="true"></span>
                  <span class="tape-screw tape-screw--bl" aria-hidden="true"></span>
                  <span class="tape-screw tape-screw--br" aria-hidden="true"></span>

                  <div class="tape-label">
                    <div class="label-head">
                      <span>SPINDLE · TYPE I · HIGH BIAS</span>
                      <span>SIDE A</span>
                    </div>
                    <div class="label-main">
                      <div class="label-cover">
                        <CoverArt
                          :src="coverSource"
                          :title="releaseTitle"
                          :artist="releaseArtist"
                          subtitle="SIDE A"
                        />
                      </div>
                      <div class="label-copy">
                        <span class="label-title">{{ releaseTitle }}</span>
                        <span class="label-artist">{{ releaseArtist }}</span>
                        <span class="label-foot">
                          <span class="label-track">TRACK {{ trackCounter }}</span>
                          <span class="label-now" :title="currentTrackTitle">
                            <i aria-hidden="true"></i>
                            <span class="label-now-text">{{ currentTrackTitle }}</span>
                          </span>
                        </span>
                      </div>
                    </div>
                    <span class="label-progress" aria-hidden="true">
                      <i :style="{ width: progressWidth }"></i>
                    </span>
                  </div>

                  <div class="reel-bank" aria-hidden="true">
                    <div class="reel-well">
                      <div ref="leftReel" class="reel-spin reel-spin--left">
                        <span class="reel-pack"></span>
                        <span class="reel-hub"></span>
                      </div>
                    </div>
                    <div class="reel-mark">
                      <span class="reel-mark-line"></span>
                      <span class="reel-mark-text">SPINDLE</span>
                      <span class="reel-mark-line reel-mark-line--flip"></span>
                    </div>
                    <div class="reel-well">
                      <div ref="rightReel" class="reel-spin reel-spin--right">
                        <span class="reel-pack"></span>
                        <span class="reel-hub"></span>
                      </div>
                    </div>
                  </div>

                  <span class="tape-cut" aria-hidden="true"></span>
                </div>

                <div v-else class="empty-bay">
                  <div class="bay-hint">
                    <span class="bay-mark" aria-hidden="true">+</span>
                    <strong>把一盘磁带拖进来</strong>
                    <span>DROP A TAPE · OR PICK ONE FROM THE SHELF</span>
                  </div>
                  <span class="bay-spindle bay-spindle--l" aria-hidden="true"></span>
                  <span class="bay-spindle bay-spindle--r" aria-hidden="true"></span>
                  <span class="bay-guide" aria-hidden="true"></span>
                </div>

                <div v-if="isLoading" class="search-sweep" aria-hidden="true"></div>
                <div class="glass-glare" aria-hidden="true"></div>
              </div>
            </div>

            <!-- Readout, index and volume -->
            <div class="console">
              <div class="readout">
                <div class="status">
                  <div class="leds" aria-hidden="true">
                    <span class="led-item">
                      <i
                        class="led led--play"
                        :class="{ 'is-lit': isPlaying, 'is-pulsing': playPulse }"
                      ></i>
                      <em>PLAY</em>
                    </span>
                    <span class="led-item">
                      <i class="led led--pause" :class="{ 'is-lit': pauseLed }"></i>
                      <em>PAUSE</em>
                    </span>
                    <span class="led-item">
                      <i
                        class="led led--search"
                        :class="{
                          'is-lit': searchLed,
                          'is-error': isError,
                          'is-pulsing': searchPulse,
                        }"
                      ></i>
                      <em>SEARCH</em>
                    </span>
                  </div>
                  <div
                    class="readout-word"
                    :class="{
                      'is-active': isPlaying || isScanning,
                      'is-muted': props.model.status === 'idle',
                      'is-error': isError,
                    }"
                    :title="props.model.error ?? undefined"
                  >
                    {{ readoutWord }}
                  </div>
                </div>

                <div class="counter" role="img" :aria-label="counterLabel">
                  <div class="counter-head" aria-hidden="true">
                    <span>TAPE TIME</span>
                    <span>{{ durationClock }}</span>
                  </div>
                  <div class="odometer" aria-hidden="true">
                    <template v-for="(digit, index) in timeDigits" :key="index">
                      <span v-if="index === 2" class="odo-colon" :class="{ 'is-blink': isPlaying }"
                        >:</span
                      >
                      <span class="odo-cell">
                        <span class="odo-strip" :style="{ transform: `translateY(${-digit * 26}px)` }">
                          <span v-for="n in 10" :key="n">{{ n - 1 }}</span>
                        </span>
                      </span>
                    </template>
                  </div>
                </div>
              </div>

              <button
                type="button"
                class="index-key"
                :disabled="!canIndex"
                aria-label="曲目索引 / Tracks and index"
                title="曲目索引 (Tracks / Index)"
                @click="emit('open-tracks')"
              >
                <svg class="index-icon" viewBox="0 0 20 20" aria-hidden="true">
                  <path d="M3 4.2h9.2M3 8.2h13.4M3 12.2h10.6M3 16.2h7.2" />
                </svg>
                <span class="index-copy">
                  <strong>TRACKS</strong>
                  <em>INDEX</em>
                </span>
                <i class="index-pip" aria-hidden="true"></i>
              </button>

              <div class="volume-block" role="img" :aria-label="volumeLabel" :title="volumeLabel">
                <span class="volume-label" aria-hidden="true">VOL</span>
                <span class="volume-well" aria-hidden="true">
                  <span
                    class="volume-wheel"
                    :style="{ transform: `rotate(${volumeAngle}deg)` }"
                  >
                    <i class="volume-notch"></i>
                  </span>
                </span>
                <span class="volume-scale" aria-hidden="true">
                  <i>−</i>
                  <i>+</i>
                </span>
              </div>
            </div>

            <div class="micro" aria-hidden="true">
              <span class="micro-print">AUTO STOP · HIGH BIAS · DC 3V</span>
              <span class="micro-maker">SPINDLE<i></i>POCKET ONE</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* ------------------------------------------------------------------ */
/* Stage                                                               */
/* ------------------------------------------------------------------ */

.pocket-root {
  --p-blue-hi: #4c90c6;
  --p-blue: #2c6ca3;
  --p-blue-deep: #173c60;
  --p-blue-ink: #0c2137;
  --p-print: rgba(238, 244, 250, 0.86);
  --p-micro: rgba(232, 242, 250, 0.58);
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  position: relative;
  background: transparent;
  font-family: var(--font-sans);
  color: var(--p-print);
}

.rig {
  position: relative;
  width: 462px;
  height: 450px;
  isolation: isolate;
}

/* ------------------------------------------------------------------ */
/* Static desk detail: earcup + coiled cable                           */
/* ------------------------------------------------------------------ */

.earcup-shadow {
  position: absolute;
  z-index: 0;
  left: 438px;
  top: 438px;
  width: 132px;
  height: 34px;
  border-radius: 50%;
  background: radial-gradient(
    ellipse at center,
    rgba(0, 0, 0, 0.55) 0%,
    rgba(0, 0, 0, 0.28) 45%,
    transparent 72%
  );
  filter: blur(9px);
  transform: rotate(-6deg);
  pointer-events: none;
}

.earcup {
  position: absolute;
  z-index: 1;
  left: 444px;
  top: 350px;
  width: 110px;
  height: 110px;
  border-radius: 50%;
  transform: rotate(-14deg);
  pointer-events: none;
  background:
    radial-gradient(circle at 34% 28%, rgba(255, 214, 180, 0.55) 0%, rgba(255, 214, 180, 0) 32%),
    radial-gradient(circle at 50% 48%, #f1905d 0%, #e46c39 38%, #c14d21 66%, #8c3212 100%);
  box-shadow:
    0 0 0 5px #17130f,
    0 0 0 7px #6e7579,
    0 0 0 8px #0d0b09,
    0 18px 22px rgba(0, 0, 0, 0.5),
    inset 0 2px 5px rgba(255, 210, 175, 0.4),
    inset -6px -10px 18px rgba(66, 17, 3, 0.5);
}

.earcup::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background-image: radial-gradient(rgba(70, 22, 6, 0.5) 0.9px, transparent 1.1px);
  background-size: 3.4px 3.4px;
  opacity: 0.45;
  mix-blend-mode: multiply;
  pointer-events: none;
}

.earcup-shine {
  position: absolute;
  left: 18%;
  top: 14%;
  width: 34%;
  height: 18%;
  border-radius: 50%;
  background: linear-gradient(120deg, rgba(255, 235, 215, 0.5), rgba(255, 235, 215, 0));
  filter: blur(1px);
  transform: rotate(-25deg);
  pointer-events: none;
}

.earcup-hole {
  position: absolute;
  inset: 30%;
  border-radius: 50%;
  background: radial-gradient(
    circle at 50% 48%,
    #090807 0 38%,
    #1a1512 56%,
    #2b231d 80%,
    #3a2d25 100%
  );
  box-shadow:
    inset 0 5px 9px rgba(0, 0, 0, 0.95),
    0 0 0 3px rgba(22, 15, 11, 0.9),
    0 0 0 5px rgba(255, 180, 135, 0.28),
    0 4px 6px rgba(0, 0, 0, 0.35);
}

.earcup-hole::after {
  content: '';
  position: absolute;
  inset: 18%;
  border-radius: 50%;
  background: repeating-radial-gradient(
    circle at 50% 50%,
    rgba(255, 255, 255, 0.06) 0 1px,
    transparent 1px 3px
  );
  opacity: 0.7;
}

.cable {
  position: absolute;
  z-index: 3;
  left: 397px;
  top: 16px;
  width: 190px;
  height: 352px;
  overflow: visible;
  pointer-events: none;
  filter: drop-shadow(0 5px 4px rgba(0, 0, 0, 0.28));
}

/* ------------------------------------------------------------------ */
/* Device shell                                                        */
/* ------------------------------------------------------------------ */

.device {
  position: relative;
  z-index: 2;
  width: 462px;
}

.foot {
  position: absolute;
  bottom: -5px;
  z-index: 0;
  width: 46px;
  height: 10px;
  border-radius: 5px;
  background: linear-gradient(180deg, #34373a 0%, #17191b 55%, #060708 100%);
  box-shadow:
    0 4px 6px rgba(0, 0, 0, 0.5),
    inset 0 1px 0 rgba(255, 255, 255, 0.14);
}

.foot--l {
  left: 62px;
}

.foot--c {
  left: 50%;
  margin-left: -23px;
}

.foot--r {
  right: 62px;
}

/* Brushed silver top rail ------------------------------------------- */

.rail {
  position: relative;
  z-index: 3;
  width: 372px;
  height: 56px;
  margin: 0 auto;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 18px;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.55) 0%,
      rgba(255, 255, 255, 0.05) 28%,
      rgba(0, 0, 0, 0.12) 72%,
      rgba(0, 0, 0, 0.3) 100%
    ),
    linear-gradient(
      180deg,
      rgba(227, 233, 235, 0.82) 0%,
      rgba(172, 181, 187, 0.78) 45%,
      rgba(139, 150, 157, 0.8) 68%,
      rgba(196, 203, 207, 0.74) 100%
    ),
    url('/textures/brushed.png') center / cover,
    #aeb6ba;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.9),
    inset 0 -1px 0 rgba(0, 0, 0, 0.35),
    0 0 0 1px rgba(8, 16, 26, 0.6),
    0 7px 12px rgba(0, 0, 0, 0.4);
}

.rail::after {
  content: '';
  position: absolute;
  left: 16px;
  right: 16px;
  bottom: -17px;
  height: 16px;
  border-radius: 0 0 12px 12px;
  background: linear-gradient(to bottom, rgba(0, 0, 0, 0.42), transparent);
  filter: blur(3px);
  pointer-events: none;
}

.rail-brand {
  position: absolute;
  left: 14px;
  top: 50%;
  transform: translateY(-50%);
  display: flex;
  align-items: center;
  gap: 5px;
  font-family: var(--font-mono);
  font-size: 6.5px;
  font-weight: 500;
  letter-spacing: 0.22em;
  color: rgba(20, 30, 38, 0.72);
  pointer-events: none;
}

.rail-brand i {
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: var(--orange);
  box-shadow: 0 0 0 1px rgba(80, 25, 10, 0.25);
}

.keys {
  display: flex;
  align-items: center;
  gap: 7px;
}

.transport-key {
  position: relative;
  appearance: none;
  -webkit-appearance: none;
  width: 44px;
  height: 46px;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 7px;
  background: transparent;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: flex-start;
  gap: 3px;
  color: #1a242c;
  font: inherit;
  cursor: pointer;
  touch-action: manipulation;
}

.transport-key--scan {
  touch-action: none;
}

.transport-key:disabled {
  cursor: default;
}

.keycap {
  display: grid;
  place-items: center;
  width: 44px;
  height: 32px;
  border-radius: 6px;
  color: #1b2329;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.8) 0%,
      rgba(255, 255, 255, 0.1) 36%,
      rgba(0, 0, 0, 0.2) 100%
    ),
    url('/textures/brushed.png') center / cover,
    linear-gradient(180deg, #cfd6d9 0%, #aab4b9 55%, #8e989e 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.9),
    inset 0 -2px 0 rgba(0, 0, 0, 0.32),
    0 2px 0 #5f6a71,
    0 4px 7px rgba(0, 0, 0, 0.42);
  transition:
    transform 0.07s ease,
    box-shadow 0.07s ease,
    filter 0.12s ease,
    opacity 0.12s ease;
}

.keycap svg {
  width: 21px;
  height: 14px;
  fill: currentColor;
  filter: drop-shadow(0 1px 0 rgba(255, 255, 255, 0.3));
}

.keycap--play {
  color: #2b1306;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.55) 0%,
      rgba(255, 255, 255, 0.06) 36%,
      rgba(70, 16, 2, 0.3) 100%
    ),
    repeating-linear-gradient(90deg, rgba(255, 255, 255, 0.05) 0 1px, transparent 1px 3px),
    linear-gradient(180deg, #f18a58 0%, #e46031 55%, #bd431e 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 235, 220, 0.7),
    inset 0 -2px 0 rgba(80, 20, 0, 0.4),
    0 2px 0 #8a3416,
    0 4px 7px rgba(0, 0, 0, 0.42);
}

.key-legend {
  font-family: var(--font-mono);
  font-size: 6.5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.06em;
  color: rgba(15, 25, 35, 0.8);
  pointer-events: none;
}

.keycap.is-latched,
.keycap.is-half {
  transform: translateY(3px);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.28),
    inset 0 -1px 0 rgba(0, 0, 0, 0.28),
    inset 0 4px 7px rgba(0, 0, 0, 0.38);
}

.keycap.is-half {
  transform: translateY(1.5px);
}

.transport-key:disabled .keycap {
  opacity: 0.55;
  filter: saturate(0.45) brightness(0.85);
}

.transport-key:disabled .key-legend {
  opacity: 0.55;
}

/* Headphone jack on the rail */
.jack {
  position: absolute;
  right: 12px;
  top: 8px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
  pointer-events: none;
}

.jack-ring {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  background: radial-gradient(circle at 35% 30%, #ffffff 0%, #c5ccd0 38%, #7f8b92 72%, #4f5b62 100%);
  box-shadow:
    0 0 0 1px rgba(8, 14, 20, 0.65),
    0 2px 3px rgba(0, 0, 0, 0.35),
    inset 0 1px 1px rgba(255, 255, 255, 0.6);
}

.jack-ring i {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: radial-gradient(circle at 40% 35%, #26313a, #05080b 75%);
  box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.9);
}

.jack-label {
  font-family: var(--font-mono);
  font-size: 5.2px;
  font-weight: 600;
  letter-spacing: 0.16em;
  color: rgba(15, 25, 35, 0.76);
}

/* Silver chamfer chassis -------------------------------------------- */

.chassis {
  position: relative;
  z-index: 1;
  margin-top: -12px;
  padding: 5px;
  border-radius: 30px;
  background:
    linear-gradient(
      165deg,
      rgba(255, 255, 255, 0.5) 0%,
      rgba(255, 255, 255, 0) 22%,
      rgba(0, 0, 0, 0.18) 72%,
      rgba(0, 0, 0, 0.34) 100%
    ),
    linear-gradient(
      180deg,
      rgba(224, 230, 233, 0.72) 0%,
      rgba(158, 168, 175, 0.6) 40%,
      rgba(205, 212, 215, 0.55) 62%,
      rgba(108, 118, 125, 0.78) 100%
    ),
    url('/textures/brushed.png') center / cover,
    #aab3b8;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.85),
    inset 0 -2px 2px rgba(0, 0, 0, 0.35),
    0 0 0 1px rgba(8, 14, 20, 0.55),
    0 2px 2px rgba(0, 0, 0, 0.42),
    0 18px 28px rgba(0, 0, 0, 0.38),
    0 40px 60px -20px rgba(0, 0, 0, 0.5);
}

.face {
  position: relative;
  isolation: isolate;
  overflow: hidden;
  padding: 24px 26px 16px;
  border-radius: 24px;
  background:
    linear-gradient(
      122deg,
      transparent 0 58%,
      rgba(255, 255, 255, 0.07) 58.4%,
      transparent 59%
    ),
    linear-gradient(
      122deg,
      transparent 0 72%,
      rgba(255, 255, 255, 0.045) 72.3%,
      transparent 73%
    ),
    radial-gradient(130% 90% at 18% 0%, rgba(140, 205, 250, 0.35), rgba(140, 205, 250, 0) 55%),
    linear-gradient(158deg, #3f86be 0%, #2c6ba1 26%, #1f507e 54%, #163b5f 78%, #0e2944 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.38),
    inset 0 -2px 3px rgba(4, 14, 26, 0.55),
    inset 0 12px 26px rgba(7, 22, 40, 0.3);
}

.face::before {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 0;
  background: url('/textures/brushed.png') center / cover;
  mix-blend-mode: soft-light;
  opacity: 0.4;
  pointer-events: none;
}

.face::after {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 0;
  background: url('/textures/grain.png') center / 240px;
  mix-blend-mode: overlay;
  opacity: 0.16;
  pointer-events: none;
}

.brand,
.window,
.console,
.micro {
  position: relative;
  z-index: 1;
}

.screw {
  position: absolute;
  z-index: 3;
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f5f7f5, #b8bfc2 45%, #6a7378 100%);
  box-shadow:
    0 0 0 1px rgba(4, 12, 20, 0.55),
    inset 0 0 1px rgba(255, 255, 255, 0.6),
    0 1px 1px rgba(0, 0, 0, 0.4);
}

.screw::after {
  content: '';
  position: absolute;
  left: 1.6px;
  right: 1.6px;
  top: 50%;
  height: 1.2px;
  border-radius: 1px;
  background: #2b3338;
  transform: translateY(-50%) rotate(38deg);
}

.screw--tr::after,
.screw--bl::after {
  transform: translateY(-50%) rotate(-28deg);
}

.screw--tl {
  top: 10px;
  left: 10px;
}

.screw--tr {
  top: 10px;
  right: 10px;
}

.screw--bl {
  bottom: 8px;
  left: 10px;
}

.screw--br {
  bottom: 8px;
  right: 10px;
}

/* Brand print -------------------------------------------------------- */

.brand {
  height: 24px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.brand-lockup {
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 2px;
  min-width: 0;
}

.brand-name {
  font-family: var(--font-sans);
  font-weight: 700;
  font-size: 15px;
  line-height: 1;
  letter-spacing: 0.2em;
  color: var(--cream-strong);
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.35);
  white-space: nowrap;
}

.brand-name em {
  font-style: normal;
  color: var(--orange-glow);
}

.brand-sub {
  font-family: var(--font-mono);
  font-size: 5.6px;
  line-height: 1.2;
  letter-spacing: 0.18em;
  color: rgba(240, 247, 252, 0.62);
  white-space: nowrap;
}

.brand-maker {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 2px;
  flex: none;
}

.maker-word {
  font-family: var(--font-display);
  font-weight: 600;
  font-size: 11px;
  line-height: 1;
  letter-spacing: 0.3em;
  padding-left: 0.3em;
  color: var(--cream);
}

.maker-series {
  font-family: var(--font-mono);
  font-size: 5.4px;
  line-height: 1.2;
  letter-spacing: 0.2em;
  color: rgba(240, 247, 252, 0.52);
}

/* Cassette window ---------------------------------------------------- */

.window {
  height: 210px;
  margin-top: 8px;
  padding: 7px;
  border-radius: 15px;
  background: linear-gradient(160deg, #122a42 0%, #0a1c2f 55%, #071522 100%);
  box-shadow:
    0 0 0 1px rgba(8, 18, 29, 0.9),
    inset 0 1px 0 rgba(200, 230, 250, 0.22),
    inset 0 -1px 0 rgba(0, 0, 0, 0.5),
    0 7px 14px rgba(0, 0, 0, 0.42);
}

.glass {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
  border-radius: 9px;
  background: #07111b;
  box-shadow:
    inset 0 2px 6px rgba(0, 0, 0, 0.8),
    inset 0 0 0 1px rgba(150, 200, 240, 0.16);
}

.tape {
  position: absolute;
  inset: 4px 3px;
  overflow: hidden;
  border-radius: 8px;
  color: var(--ink);
  background:
    radial-gradient(120% 140% at 18% 0%, rgba(130, 190, 235, 0.22), transparent 45%),
    linear-gradient(160deg, #1c2a38 0%, #101a26 40%, #0a121b 100%);
  box-shadow:
    inset 0 0 0 1px rgba(170, 215, 250, 0.2),
    inset 0 8px 18px rgba(0, 0, 0, 0.45);
}

.tape::before {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 1;
  background:
    linear-gradient(112deg, rgba(255, 255, 255, 0.1) 0%, transparent 22%, transparent 74%, rgba(255, 255, 255, 0.05) 100%),
    linear-gradient(to bottom, rgba(120, 180, 230, 0.08), transparent 30%);
  pointer-events: none;
}

.tape-screw {
  position: absolute;
  z-index: 4;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #eef2f2, #9aa5ab 50%, #556169 100%);
  box-shadow:
    0 0 0 1px rgba(3, 8, 13, 0.65),
    0 1px 1px rgba(0, 0, 0, 0.5);
}

.tape-screw::after {
  content: '';
  position: absolute;
  left: 1px;
  right: 1px;
  top: 50%;
  height: 1px;
  background: #1e282f;
  transform: translateY(-50%) rotate(32deg);
}

.tape-screw--tl {
  top: 3px;
  left: 3px;
}

.tape-screw--tr {
  top: 3px;
  right: 3px;
}

.tape-screw--bl {
  bottom: 3px;
  left: 3px;
}

.tape-screw--br {
  bottom: 3px;
  right: 3px;
}

/* Paper label -------------------------------------------------------- */

.tape-label {
  position: absolute;
  z-index: 2;
  top: 10px;
  left: 12px;
  right: 12px;
  height: 102px;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border-radius: 3px;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.18), transparent 45%),
    url('/textures/paper.png') center / cover,
    #e9dcc4;
  box-shadow:
    0 2px 5px rgba(0, 0, 0, 0.5),
    inset 0 0 0 1px rgba(60, 40, 20, 0.18);
}

.label-head {
  flex: none;
  height: 13px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 8px;
  background: linear-gradient(90deg, #1b344a 0%, #274862 58%, #1d3a52 100%);
  color: rgba(247, 237, 220, 0.9);
  font-family: var(--font-mono);
  font-size: 5.4px;
  font-weight: 500;
  letter-spacing: 0.16em;
  line-height: 1;
  white-space: nowrap;
}

.label-head > span:first-child {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.label-head > span:last-child {
  flex: none;
  color: var(--orange-glow);
}

.label-main {
  flex: 1;
  min-height: 0;
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 6px 8px;
}

.label-cover {
  flex: none;
  width: 66px;
  height: 66px;
  overflow: hidden;
  border-radius: 2px;
  background: #181310;
  box-shadow:
    0 2px 5px rgba(20, 12, 5, 0.42),
    0 0 0 1px rgba(35, 25, 15, 0.42);
}

.label-copy {
  flex: 1;
  min-width: 0;
  height: 66px;
  display: flex;
  flex-direction: column;
}

.label-title {
  font-family: var(--font-display);
  font-weight: 600;
  font-size: 15px;
  line-height: 1.02;
  letter-spacing: -0.01em;
  color: #221812;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
  text-wrap: balance;
}

.label-artist {
  margin-top: 2px;
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 5.8px;
  line-height: 1.2;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: #5b4633;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.label-foot {
  min-width: 0;
  margin-top: auto;
  display: flex;
  align-items: center;
  gap: 6px;
}

.label-track {
  flex: none;
  padding: 1.5px 4px;
  border-radius: 999px;
  background: var(--orange);
  color: #fbf1e2;
  font-family: var(--font-mono);
  font-size: 5.4px;
  font-weight: 600;
  letter-spacing: 0.06em;
  line-height: 1.1;
  white-space: nowrap;
  box-shadow: 0 1px 1px rgba(80, 30, 10, 0.35);
}

.label-now {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 3px;
}

.label-now > i {
  flex: none;
  width: 0;
  height: 0;
  border-top: 2.6px solid transparent;
  border-bottom: 2.6px solid transparent;
  border-left: 4px solid var(--orange-deep);
}

.label-now-text {
  min-width: 0;
  overflow: hidden;
  font-family: var(--font-sans);
  font-size: 8px;
  font-weight: 600;
  line-height: 1.2;
  color: #2b1e14;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.label-progress {
  flex: none;
  display: block;
  height: 2px;
  background: rgba(40, 25, 12, 0.18);
}

.label-progress > i {
  display: block;
  height: 100%;
  background: linear-gradient(90deg, var(--orange-deep), var(--orange));
  transition: width 0.35s linear;
}

/* Reels -------------------------------------------------------------- */

.reel-bank {
  position: absolute;
  z-index: 3;
  left: 0;
  right: 0;
  top: 116px;
  height: 60px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 72px;
}

.reel-well {
  position: relative;
  flex: none;
  width: 58px;
  height: 58px;
  overflow: hidden;
  border-radius: 50%;
  background: radial-gradient(circle at 50% 45%, #0c141d, #05090e 72%);
  box-shadow:
    inset 0 2px 5px #000,
    0 0 0 1px rgba(176, 214, 240, 0.25),
    0 1px 0 rgba(255, 255, 255, 0.1);
}

.reel-spin {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  transform-origin: 50% 50%;
  will-change: transform;
}

.reel-pack {
  position: absolute;
  top: 50%;
  left: 50%;
  width: var(--pack, 60%);
  height: var(--pack, 60%);
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background: repeating-radial-gradient(
    circle at 50% 50%,
    #2c1a10 0 1.6px,
    #3d2516 1.6px 3.2px,
    #24150c 3.2px 4.6px
  );
  box-shadow:
    0 0 0 1px rgba(0, 0, 0, 0.6),
    inset 0 2px 4px rgba(0, 0, 0, 0.45);
}

.reel-spin--left .reel-pack {
  --pack: var(--pack-left, 84%);
}

.reel-spin--right .reel-pack {
  --pack: var(--pack-right, 60%);
}

.reel-pack::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: conic-gradient(
    from 20deg,
    transparent 0deg,
    rgba(255, 220, 190, 0.16) 26deg,
    transparent 62deg,
    transparent 180deg,
    rgba(255, 220, 190, 0.1) 210deg,
    transparent 250deg
  );
}

.reel-hub {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 27px;
  height: 27px;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background:
    radial-gradient(
      circle at 50% 50%,
      #0c0907 0 18%,
      #e9dec8 18% 28%,
      #b9a98c 28% 34%,
      transparent 34%
    ),
    repeating-conic-gradient(from 0deg, #efe4cd 0deg 15deg, #20160e 15deg 30deg);
  box-shadow:
    0 1px 2px rgba(0, 0, 0, 0.65),
    inset 0 0 0 1px rgba(24, 15, 9, 0.6);
}

.reel-mark {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  padding: 0 4px;
  color: rgba(222, 236, 248, 0.44);
}

.reel-mark-line {
  flex: none;
  width: 16px;
  height: 1px;
  background: linear-gradient(90deg, transparent, rgba(190, 220, 245, 0.32));
}

.reel-mark-line--flip {
  background: linear-gradient(90deg, rgba(190, 220, 245, 0.32), transparent);
}

.reel-mark-text {
  font-family: var(--font-mono);
  font-size: 5.4px;
  font-weight: 500;
  letter-spacing: 0.18em;
  white-space: nowrap;
}

.tape-cut {
  position: absolute;
  z-index: 3;
  left: 50%;
  bottom: 4px;
  width: 44px;
  height: 8px;
  margin-left: -22px;
  background:
    radial-gradient(circle at 28% 50%, rgba(228, 222, 208, 0.7) 0 1.4px, transparent 1.7px),
    radial-gradient(circle at 72% 50%, rgba(228, 222, 208, 0.7) 0 1.4px, transparent 1.7px),
    #05090e;
  clip-path: polygon(10% 0, 90% 0, 100% 100%, 0 100%);
  box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.9);
}

/* Empty bay ---------------------------------------------------------- */

.empty-bay {
  position: absolute;
  inset: 0;
  overflow: hidden;
  border-radius: inherit;
  background: radial-gradient(120% 100% at 50% 20%, #13283b 0%, #0a1725 45%, #050c14 100%);
}

.bay-guide {
  position: absolute;
  inset: 12px 16px;
  border-radius: 8px;
  border: 1px dashed rgba(160, 205, 240, 0.22);
  box-shadow: inset 0 0 22px rgba(0, 0, 0, 0.5);
  pointer-events: none;
}

.bay-hint {
  position: absolute;
  left: 16px;
  right: 16px;
  top: 36px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  text-align: center;
}

.bay-mark {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  margin-bottom: 2px;
  border: 1px dashed rgba(180, 220, 248, 0.4);
  border-radius: 50%;
  color: rgba(255, 170, 125, 0.85);
  font-family: var(--font-sans);
  font-size: 14px;
  line-height: 1;
  background: rgba(8, 18, 29, 0.45);
}

.bay-hint strong {
  font-family: var(--font-sans);
  font-weight: 600;
  font-size: 14px;
  letter-spacing: 0.05em;
  line-height: 1.2;
  color: var(--cream);
  text-shadow: 0 1px 5px rgba(0, 0, 0, 0.6);
}

.bay-hint > span:last-child {
  font-family: var(--font-mono);
  font-size: 5.4px;
  letter-spacing: 0.2em;
  color: rgba(200, 225, 245, 0.55);
}

.bay-spindle {
  position: absolute;
  top: 126px;
  width: 34px;
  height: 34px;
  border-radius: 50%;
  background:
    radial-gradient(
      circle at 50% 50%,
      #0a0907 0 20%,
      #d9cdb6 20% 32%,
      #7f7059 32% 40%,
      #1c1510 40% 100%
    ),
    repeating-conic-gradient(from 0deg, rgba(233, 222, 200, 0.75) 0deg 18deg, #1a130e 18deg 36deg);
  box-shadow:
    0 0 0 4px rgba(4, 9, 14, 0.85),
    0 0 0 5px rgba(164, 203, 235, 0.18),
    inset 0 2px 4px rgba(0, 0, 0, 0.7),
    0 4px 7px rgba(0, 0, 0, 0.5);
}

.bay-spindle--l {
  left: 89px;
}

.bay-spindle--r {
  right: 89px;
}

/* Glass overlay and loading sweep ------------------------------------ */

.glass-glare {
  position: absolute;
  inset: 0;
  z-index: 6;
  border-radius: inherit;
  pointer-events: none;
  background:
    linear-gradient(
      112deg,
      rgba(255, 255, 255, 0.16) 0%,
      rgba(255, 255, 255, 0.04) 14%,
      transparent 26%,
      transparent 68%,
      rgba(255, 255, 255, 0.05) 80%,
      transparent 92%
    ),
    linear-gradient(to bottom, rgba(160, 215, 255, 0.1), transparent 22%, transparent 78%, rgba(3, 10, 18, 0.34));
  box-shadow:
    inset 0 2px 6px rgba(0, 0, 0, 0.55),
    inset 0 0 24px rgba(2, 8, 14, 0.5);
}

.search-sweep {
  position: absolute;
  top: 0;
  bottom: 0;
  left: -90px;
  z-index: 5;
  width: 90px;
  pointer-events: none;
  background: linear-gradient(
    100deg,
    transparent 0%,
    rgba(255, 170, 110, 0.14) 42%,
    rgba(255, 220, 190, 0.22) 50%,
    transparent 100%
  );
  animation: pocket-search-sweep 1.15s linear infinite;
}

/* Console ------------------------------------------------------------ */

.console {
  height: 80px;
  margin-top: 12px;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 104px 42px;
  gap: 9px;
  align-items: stretch;
}

.readout {
  position: relative;
  min-width: 0;
  height: 80px;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 92px;
  gap: 9px;
  align-items: stretch;
  padding: 8px 10px;
  overflow: hidden;
  border-radius: 10px;
  background: linear-gradient(180deg, #0b1927 0%, #07121d 55%, #050d16 100%);
  box-shadow:
    inset 0 2px 4px rgba(0, 0, 0, 0.85),
    inset 0 0 0 1px rgba(160, 205, 240, 0.14),
    0 1px 0 rgba(255, 255, 255, 0.2),
    0 4px 8px rgba(0, 0, 0, 0.35);
}

.status {
  min-width: 0;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 4px;
}

.leds {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.led-item {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  white-space: nowrap;
}

.led-item em {
  font-style: normal;
  font-family: var(--font-mono);
  font-size: 5.4px;
  letter-spacing: 0.1em;
  color: rgba(224, 238, 247, 0.55);
}

.led {
  flex: none;
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: #1c2833;
  box-shadow:
    inset 0 1px 1px rgba(0, 0, 0, 0.85),
    0 0 0 1px rgba(0, 0, 0, 0.55);
}

.led--play.is-lit {
  background: var(--orange-glow);
  box-shadow:
    0 0 6px rgba(255, 154, 105, 0.85),
    0 0 2px rgba(255, 154, 105, 0.9),
    inset 0 0 1px rgba(255, 255, 255, 0.7);
}

.led--pause.is-lit {
  background: var(--brass-bright);
  box-shadow:
    0 0 5px rgba(236, 211, 154, 0.6),
    inset 0 0 1px rgba(255, 255, 255, 0.6);
}

.led--search.is-lit {
  background: var(--orange);
  box-shadow:
    0 0 6px rgba(230, 91, 51, 0.8),
    inset 0 0 1px rgba(255, 255, 255, 0.5);
}

.led--search.is-error {
  background: var(--danger);
  box-shadow:
    0 0 6px rgba(213, 86, 63, 0.85),
    inset 0 0 1px rgba(255, 255, 255, 0.5);
}

.led.is-pulsing {
  animation: pocket-led-pulse 1.15s ease-in-out infinite;
}

.readout-word {
  min-width: 0;
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.1em;
  line-height: 1;
  color: rgba(243, 234, 219, 0.9);
  white-space: nowrap;
  text-overflow: ellipsis;
}

.readout-word.is-active {
  color: var(--orange-glow);
  text-shadow: 0 0 8px rgba(255, 140, 90, 0.35);
}

.readout-word.is-muted {
  color: rgba(226, 238, 247, 0.42);
}

.readout-word.is-error {
  color: #ff8a75;
  text-shadow: 0 0 8px rgba(213, 86, 63, 0.4);
}

.counter {
  min-width: 0;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 4px;
  padding-left: 9px;
  border-left: 1px solid rgba(150, 195, 230, 0.14);
}

.counter-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
  font-family: var(--font-mono);
  font-size: 5.4px;
  line-height: 1;
  letter-spacing: 0.1em;
  color: rgba(224, 238, 247, 0.52);
  white-space: nowrap;
}

.odometer {
  height: 26px;
  display: flex;
  align-items: center;
  justify-content: flex-start;
  gap: 2px;
}

.odo-cell {
  position: relative;
  width: 15px;
  height: 26px;
  flex: none;
  overflow: hidden;
  border-radius: 2px;
  background: linear-gradient(180deg, #191512 0%, #2e251d 48%, #120f0d 100%);
  box-shadow:
    inset 0 2px 3px rgba(0, 0, 0, 0.85),
    inset 0 -1px 1px rgba(255, 255, 255, 0.06),
    0 1px 0 rgba(255, 255, 255, 0.12);
  color: #f2e5cb;
  font-family: var(--font-mono);
  font-size: 20px;
  font-weight: 500;
  line-height: 26px;
  text-align: center;
  font-variant-numeric: tabular-nums;
}

.odo-cell::after {
  content: '';
  position: absolute;
  inset: 0;
  pointer-events: none;
  background: linear-gradient(
    180deg,
    rgba(0, 0, 0, 0.62) 0%,
    rgba(0, 0, 0, 0) 34%,
    rgba(0, 0, 0, 0) 62%,
    rgba(0, 0, 0, 0.55) 100%
  );
}

.odo-strip {
  display: block;
  will-change: transform;
  transition: transform 0.32s cubic-bezier(0.2, 0.7, 0.2, 1);
}

.odo-strip > span {
  display: block;
  height: 26px;
  line-height: 26px;
}

.odo-colon {
  width: 5px;
  flex: none;
  font-family: var(--font-mono);
  font-size: 16px;
  font-weight: 500;
  line-height: 26px;
  text-align: center;
  color: var(--orange-glow);
  text-shadow: 0 0 6px rgba(255, 140, 90, 0.5);
}

.odo-colon.is-blink {
  animation: pocket-colon-blink 1s steps(2, end) infinite;
}

/* TRACKS / INDEX key -------------------------------------------------- */

.index-key {
  position: relative;
  appearance: none;
  -webkit-appearance: none;
  height: 80px;
  margin: 0;
  padding: 0 10px 0 12px;
  border: 0;
  border-radius: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  color: #16222d;
  font: inherit;
  cursor: pointer;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.68) 0%,
      rgba(255, 255, 255, 0.08) 36%,
      rgba(0, 0, 0, 0.2) 100%
    ),
    url('/textures/brushed.png') center / cover,
    linear-gradient(180deg, #dfe4e6 0%, #a7b1b6 58%, #c6cdd0 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.9),
    inset 0 -2px 0 rgba(0, 0, 0, 0.35),
    0 3px 0 #59646b,
    0 8px 11px rgba(0, 0, 0, 0.42);
  touch-action: manipulation;
}

.index-key::before {
  content: '';
  position: absolute;
  left: 6px;
  top: 9px;
  bottom: 9px;
  width: 3px;
  border-radius: 2px;
  background: var(--orange);
  box-shadow: 0 0 6px rgba(230, 91, 51, 0.55);
}

.index-key:active:not(:disabled) {
  transform: translateY(2px);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.5),
    inset 0 -1px 0 rgba(0, 0, 0, 0.3),
    0 1px 0 #59646b,
    0 3px 5px rgba(0, 0, 0, 0.35);
}

.index-key:disabled {
  cursor: default;
  opacity: 0.55;
  filter: saturate(0.5);
}

.index-icon {
  flex: none;
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.9;
  stroke-linecap: round;
  opacity: 0.8;
}

.index-copy {
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
}

.index-copy strong {
  font-family: var(--font-sans);
  font-weight: 700;
  font-size: 10px;
  line-height: 1;
  letter-spacing: 0.13em;
}

.index-copy em {
  font-style: normal;
  font-family: var(--font-mono);
  font-size: 5.6px;
  line-height: 1;
  letter-spacing: 0.2em;
  opacity: 0.66;
}

.index-pip {
  position: absolute;
  top: 7px;
  right: 8px;
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: var(--orange-deep);
  box-shadow: 0 0 4px rgba(230, 91, 51, 0.45);
}

/* Volume thumbwheel --------------------------------------------------- */

.volume-block {
  height: 80px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  color: rgba(238, 244, 250, 0.6);
}

.volume-label {
  font-family: var(--font-mono);
  font-size: 5.6px;
  line-height: 1;
  letter-spacing: 0.16em;
}

.volume-well {
  position: relative;
  display: grid;
  place-items: center;
  width: 38px;
  height: 38px;
  border-radius: 50%;
  background: radial-gradient(circle at 50% 40%, #0c1620, #050a10 75%);
  box-shadow:
    inset 0 2px 4px rgba(0, 0, 0, 0.9),
    0 0 0 1px rgba(180, 210, 235, 0.25),
    0 1px 0 rgba(255, 255, 255, 0.14);
}

.volume-wheel {
  position: relative;
  display: block;
  width: 30px;
  height: 30px;
  border-radius: 50%;
  background:
    radial-gradient(circle at 36% 28%, rgba(255, 255, 255, 0.55), rgba(255, 255, 255, 0) 42%),
    repeating-conic-gradient(#aab2b7 0deg 7deg, #6d777d 7deg 14deg);
  box-shadow:
    inset 0 0 0 1px rgba(0, 0, 0, 0.5),
    0 2px 3px rgba(0, 0, 0, 0.6);
  will-change: transform;
  transition: transform 0.25s ease;
}

.volume-notch {
  position: absolute;
  left: 50%;
  top: 4px;
  width: 2px;
  height: 10px;
  margin-left: -1px;
  border-radius: 1px;
  background: var(--orange);
  box-shadow: 0 0 4px rgba(230, 91, 51, 0.6);
}

.volume-scale {
  display: flex;
  justify-content: space-between;
  width: 34px;
  font-family: var(--font-mono);
  font-size: 6px;
  line-height: 1;
  color: rgba(238, 244, 250, 0.5);
}

.volume-scale i {
  font-style: normal;
}

/* Micro print --------------------------------------------------------- */

.micro {
  height: 12px;
  margin-top: 10px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 5.6px;
  line-height: 12px;
  letter-spacing: 0.14em;
  color: rgba(236, 244, 251, 0.55);
  white-space: nowrap;
}

.micro-print {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.micro-maker {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.micro-maker i {
  display: inline-block;
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: var(--orange);
}

/* ------------------------------------------------------------------ */
/* Motion                                                              */
/* ------------------------------------------------------------------ */

@keyframes pocket-led-pulse {
  0%,
  100% {
    opacity: 1;
  }
  50% {
    opacity: 0.22;
  }
}

@keyframes pocket-colon-blink {
  0%,
  49% {
    opacity: 1;
  }
  50%,
  100% {
    opacity: 0.2;
  }
}

@keyframes pocket-search-sweep {
  from {
    transform: translateX(0);
  }
  to {
    transform: translateX(520px);
  }
}

@media (prefers-reduced-motion: reduce) {
  .search-sweep {
    animation: none;
    opacity: 0.35;
    left: 50%;
  }

  .led.is-pulsing,
  .odo-colon.is-blink {
    animation: none;
  }
}
</style>
