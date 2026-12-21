<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { DeckModel, EngineStatus, ScanDirection } from '../../../core/types';
import type { DeckEmits } from '../../types';

/**
 * CLASSIC CASSETTE — an original, close-reading of the 1979 portable
 * cassette-player family: portrait/near-square body, deep blue metal front,
 * brushed silver side strip, dark front door/window, two top headphone jacks
 * and a small orange "hotline"-style tab. No brand marks or model badges.
 *
 * Geometry (CSS px, centred in the 400×240 stage):
 *   230 × 224 object
 *   front plate   186 × 210 at (0, 14)
 *   silver strip   44 × 222 at (186, 2)   — five transport keys stacked in it
 *   door/window   170 × 134 at (7, 56)    — bay 162 × 126; lid left-hinged
 *   top surface   186 × 22  at (0, 2)     — jacks, hotline tab, small print
 *
 * The deck is a pure view of `DeckModel`: it emits intents and never touches
 * the engine, bridge, audio or network. The tinted lid is a real button that
 * swings open on its left hinge; EJECT/OPEN toggles the same bay. Reels only
 * turn when the model reports `playing` or `scanning`, never when media is
 * inserted with autoPlay off.
 */
const props = withDefaults(
  defineProps<{
    model: DeckModel;
    doorOpen?: boolean;
    interactive?: boolean;
  }>(),
  { doorOpen: false, interactive: true },
);

const emit = defineEmits<DeckEmits>();

/* ------------------------------------------------------------------ */
/* Model mirror                                                        */
/* ------------------------------------------------------------------ */

const status = computed<EngineStatus>(() => props.model.status);
const release = computed(() => props.model.release);
const hasRelease = computed(() => release.value !== null);
const lidOpen = computed(() => props.doorOpen === true);
const isStatic = computed(() => props.interactive === false);

const isPlaying = computed(() => status.value === 'playing');
const isScanning = computed(() => status.value === 'scanning');
const isLoading = computed(() => status.value === 'loading');
const isError = computed(() => status.value === 'error');
const pilotLit = computed(() => isPlaying.value || isScanning.value || isLoading.value);

const releaseTitle = computed(() => release.value?.title?.trim() || 'Untitled tape');
const releaseArtist = computed(() => release.value?.artist?.trim() || 'Unknown artist');
const coverSource = computed(() => release.value?.coverUrl || release.value?.coverRemote || '');

const trackCount = computed(() => Math.max(0, Math.floor(props.model.trackCount)));
const trackNumber = computed(() => {
  if (trackCount.value <= 0) return 0;
  return Math.min(trackCount.value, Math.max(0, Math.floor(props.model.trackIndex)) + 1);
});
const trackMeta = computed(() => {
  if (trackCount.value <= 0) return '—';
  return `${String(trackNumber.value).padStart(2, '0')}/${String(trackCount.value).padStart(2, '0')}`;
});

const volumePercent = computed(() => Math.round(clampUnit(props.model.volume) * 100));

function clampUnit(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.min(1, Math.max(0, value));
}

const programProgress = computed(() => {
  const total = props.model.programDurationMs;
  if (!hasRelease.value || !Number.isFinite(total) || total <= 0) return 0;
  return clampUnit(props.model.programPositionMs / total);
});

/** The supply pack empties while the take-up pack grows. */
const packStyle = computed<Record<string, string>>(() => {
  const progress = programProgress.value;
  return {
    '--pack-left': `${(88 - progress * 40).toFixed(2)}%`,
    '--pack-right': `${(48 + progress * 40).toFixed(2)}%`,
  };
});

const progressWidth = computed(() => `${(programProgress.value * 100).toFixed(2)}%`);

/* ------------------------------------------------------------------ */
/* Transport availability                                              */
/* ------------------------------------------------------------------ */

const canPlay = computed(
  () =>
    !isStatic.value &&
    hasRelease.value &&
    !lidOpen.value &&
    !isLoading.value &&
    !isError.value,
);
const canScan = computed(() => canPlay.value);
const canPause = computed(() => canPlay.value);
const doorDisabled = computed(() => isStatic.value);

const bayHint = computed(() => (lidOpen.value ? 'DROP A CASSETTE' : 'NO TAPE'));

const playAriaLabel = computed(() => {
  switch (status.value) {
    case 'playing':
      return '暂停 / Pause';
    case 'scanning':
      return '结束扫描并继续 / Stop scanning and play';
    case 'ended':
      return '从头重播 / Replay from the start';
    default:
      return '播放 / Play';
  }
});

const doorAriaLabel = computed(() =>
  lidOpen.value ? '关闭舱门 / Close cassette door' : '打开舱门 / Open cassette door',
);

const STATUS_WORDS: Record<EngineStatus, string> = {
  idle: '待机',
  loading: '载入中',
  paused: '已暂停',
  playing: '正在播放',
  scanning: '正在搜索',
  ended: '播放结束',
  error: '发生错误',
};

const playerLabel = computed(() => {
  const tape = hasRelease.value ? `磁带《${releaseTitle.value}》` : '舱内没有磁带';
  return `经典便携磁带机，${tape}，音量 ${volumePercent.value}%`;
});

const liveStatus = computed(() => {
  const parts = [STATUS_WORDS[status.value]];
  if (hasRelease.value && trackCount.value > 0) {
    parts.push(`曲目 ${trackNumber.value} / ${trackCount.value}`);
  }
  if (props.model.error) parts.push(`错误：${props.model.error}`);
  return parts.join('，');
});

/* ------------------------------------------------------------------ */
/* Hold-to-scan transport                                              */
/* ------------------------------------------------------------------ */

const KEYBOARD_HOLD_ID = -1_000_000;
const holds = new Map<number, -1 | 1>();
const heldDirection = ref<ScanDirection>(0);
let holdListenersBound = false;

function isHoldKey(key: string): boolean {
  return key === ' ' || key === 'Spacebar' || key === 'Enter';
}

function lastHeldDirection(): ScanDirection {
  let direction: ScanDirection = 0;
  for (const value of holds.values()) direction = value;
  return direction;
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

function endHold(id: number): void {
  if (!holds.delete(id)) return;
  if (holds.size === 0) {
    heldDirection.value = 0;
    unbindHoldListeners();
    emit('scan-end');
    return;
  }
  const next = lastHeldDirection();
  if (next !== 0 && next !== heldDirection.value) {
    heldDirection.value = next;
    emit('scan-start', next);
  }
}

function endAllHolds(notify: boolean): void {
  const hadHolds = holds.size > 0;
  holds.clear();
  heldDirection.value = 0;
  unbindHoldListeners();
  if (hadHolds && notify) emit('scan-end');
}

function onGlobalPointerEnd(event: PointerEvent): void {
  endHold(event.pointerId);
}

function onGlobalKeyUp(event: KeyboardEvent): void {
  if (!isHoldKey(event.key)) return;
  endHold(KEYBOARD_HOLD_ID);
}

function onGlobalBlur(): void {
  endAllHolds(true);
}

function beginHold(direction: -1 | 1, event: PointerEvent): void {
  if (!canScan.value) return;
  if (event.pointerType === 'mouse' && event.button !== 0) return;
  const id = event.pointerId;
  if (holds.get(id) === direction) return;
  event.preventDefault();
  holds.set(id, direction);
  heldDirection.value = direction;
  bindHoldListeners();
  emit('scan-start', direction);
  if (event.currentTarget instanceof HTMLElement) {
    try {
      event.currentTarget.setPointerCapture(id);
    } catch {
      /* Pointer capture is best-effort; the window listeners do the real work. */
    }
  }
}

function onScanKeyDown(direction: -1 | 1, event: KeyboardEvent): void {
  if (!isHoldKey(event.key)) return;
  event.preventDefault();
  if (event.repeat || !canScan.value) return;
  if (holds.get(KEYBOARD_HOLD_ID) === direction) {
    return;
  }
  holds.set(KEYBOARD_HOLD_ID, direction);
  heldDirection.value = direction;
  bindHoldListeners();
  emit('scan-start', direction);
}

function pressPlay(): void {
  if (canPlay.value) emit('toggle');
}

function pressStop(): void {
  if (canPause.value) emit('pause');
}

function pressDoor(): void {
  if (!doorDisabled.value) emit('toggle-door');
}

const scanLatched = computed<ScanDirection>(() => {
  if (status.value !== 'scanning') return 0;
  if (props.model.scanDirection !== 0) return props.model.scanDirection;
  if (heldDirection.value !== 0) return heldDirection.value;
  return 1;
});

/** Visual latch may react to the local hold before the engine round-trips. */
const scanPressed = computed<ScanDirection>(() => {
  if (heldDirection.value !== 0) return heldDirection.value;
  return scanLatched.value;
});

// If a hold becomes invalid (door opens, media leaves, loading starts, preview
// mode) let go and tell the engine, so no stale key stays latched.
watch(canScan, (allowed) => {
  if (!allowed) endAllHolds(true);
});

/* ------------------------------------------------------------------ */
/* Reel animation (rAF)                                                */
/* ------------------------------------------------------------------ */

const PLAY_LEFT_SPEED = 138; // degrees / second at the supply hub
const PLAY_RIGHT_SPEED = 168; // take-up hub turns a little faster
const SCAN_SPEED = 860; // fast wind

const leftReel = ref<HTMLElement | null>(null);
const rightReel = ref<HTMLElement | null>(null);
let leftAngle = 0;
let rightAngle = 0;
let reelFrame = 0;
let reelLast = 0;
let alive = false;

function scanDirectionForReels(): -1 | 0 | 1 {
  if (props.model.scanDirection !== 0) return props.model.scanDirection;
  if (heldDirection.value !== 0) return heldDirection.value;
  return 1;
}

function targetReelSpeeds(): [number, number] {
  if (lidOpen.value) return [0, 0];
  if (isPlaying.value) return [PLAY_LEFT_SPEED, PLAY_RIGHT_SPEED];
  if (isScanning.value) {
    const direction = scanDirectionForReels();
    return [direction * SCAN_SPEED, direction * SCAN_SPEED * 1.12];
  }
  return [0, 0];
}

function applyReelAngles(): void {
  if (leftReel.value) leftReel.value.style.transform = `rotate(${leftAngle.toFixed(2)}deg)`;
  if (rightReel.value) rightReel.value.style.transform = `rotate(${rightAngle.toFixed(2)}deg)`;
}

function stopReelLoop(): void {
  if (reelFrame !== 0) {
    cancelAnimationFrame(reelFrame);
    reelFrame = 0;
  }
  reelLast = 0;
}

function stepReels(now: number): void {
  reelFrame = 0;
  if (!alive) return;
  const [leftSpeed, rightSpeed] = targetReelSpeeds();
  if (leftSpeed === 0 && rightSpeed === 0) {
    reelLast = 0;
    return;
  }
  const delta =
    reelLast === 0 ? 0 : Math.min(Math.max((now - reelLast) / 1000, 0), 0.05);
  reelLast = now;
  if (delta > 0) {
    leftAngle = (leftAngle + leftSpeed * delta) % 360;
    rightAngle = (rightAngle + rightSpeed * delta) % 360;
    applyReelAngles();
  }
  reelFrame = requestAnimationFrame(stepReels);
}

function syncReelLoop(): void {
  if (!alive) return;
  const [leftSpeed, rightSpeed] = targetReelSpeeds();
  if (leftSpeed === 0 && rightSpeed === 0) {
    stopReelLoop();
    return;
  }
  if (reelFrame === 0) {
    reelLast = 0;
    reelFrame = requestAnimationFrame(stepReels);
  }
}

watch([isPlaying, isScanning, () => props.model.scanDirection, heldDirection, lidOpen], syncReelLoop);

onMounted(() => {
  alive = true;
  syncReelLoop();
});

onBeforeUnmount(() => {
  alive = false;
  stopReelLoop();
  const midScan = holds.size > 0 || status.value === 'scanning';
  holds.clear();
  heldDirection.value = 0;
  unbindHoldListeners();
  if (midScan) emit('scan-end');
});
</script>

<template>
  <div class="classic-root">
    <div
      class="player"
      :class="{ 'is-open': lidOpen, 'is-static': isStatic, 'is-awake': pilotLit }"
      role="group"
      :aria-label="playerLabel"
    >
      <!-- Exposed top surface: two headphone jacks and the orange hotline tab -->
      <div class="top-edge" aria-hidden="true">
        <span class="jack jack--a"></span>
        <span class="jack jack--b"></span>
        <span class="top-print top-print--phones">PHONES</span>
        <span class="top-print top-print--auto">AUTO SHUT-OFF</span>
      </div>
      <span class="hotline" aria-hidden="true"></span>

      <!-- Deep blue front plate -->
      <div class="front">
        <span class="front-line" aria-hidden="true">STEREO CASSETTE PLAYER</span>
        <span class="front-stereo" aria-hidden="true">STEREO</span>
        <span class="front-foot" aria-hidden="true">DC 3V</span>

        <div class="window">
          <span class="window-frame" aria-hidden="true"></span>

          <div class="bay">
            <div v-if="release" class="bay-cassette">
              <div class="cassette" :style="packStyle">
                <span class="cassette-screw cassette-screw--tl" aria-hidden="true"></span>
                <span class="cassette-screw cassette-screw--tr" aria-hidden="true"></span>
                <span class="cassette-screw cassette-screw--bl" aria-hidden="true"></span>
                <span class="cassette-screw cassette-screw--br" aria-hidden="true"></span>

                <div class="cassette-label">
                  <div class="label-head" aria-hidden="true">
                    <span>SIDE A</span>
                    <span>{{ trackMeta }}</span>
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
                      <strong class="label-title" :title="releaseTitle">{{ releaseTitle }}</strong>
                      <span class="label-artist">{{ releaseArtist }}</span>
                    </div>
                  </div>
                  <span class="label-progress" aria-hidden="true">
                    <i :style="{ width: progressWidth }"></i>
                  </span>
                </div>

                <div class="reel-window" aria-hidden="true">
                  <span class="reel reel--left">
                    <span ref="leftReel" class="reel-spin">
                      <span class="reel-pack"></span>
                      <span class="reel-hub"></span>
                    </span>
                  </span>
                  <span class="reel reel--right">
                    <span ref="rightReel" class="reel-spin">
                      <span class="reel-pack"></span>
                      <span class="reel-hub"></span>
                    </span>
                  </span>
                </div>
              </div>
            </div>

            <div v-else class="bay-empty">
              <span class="bay-hint">{{ bayHint }}</span>
              <span class="bay-capstan bay-capstan--left" aria-hidden="true"></span>
              <span class="bay-capstan bay-capstan--right" aria-hidden="true"></span>
            </div>
          </div>

          <!-- The tinted front lid: a real button, hinged on its left edge. -->
          <button
            type="button"
            class="door"
            :class="{ 'is-open': lidOpen }"
            :disabled="doorDisabled"
            :aria-label="doorAriaLabel"
            :title="doorAriaLabel"
            :aria-pressed="lidOpen ? 'true' : 'false'"
            @click="pressDoor"
          >
            <span class="door-face door-face--front" aria-hidden="true">
              <span class="door-pull"></span>
              <span class="door-glare"></span>
            </span>
            <span class="door-face door-face--back" aria-hidden="true">
              <span class="door-back-well"></span>
            </span>
          </button>

          <span class="window-hinge window-hinge--top" aria-hidden="true"></span>
          <span class="window-hinge window-hinge--bottom" aria-hidden="true"></span>
        </div>
      </div>

      <!-- Brushed silver side strip: the five mechanical transport keys -->
      <div class="strip">
        <span class="strip-screw strip-screw--top" aria-hidden="true"></span>
        <span class="strip-screw strip-screw--bottom" aria-hidden="true"></span>
        <span class="pilot" aria-hidden="true"></span>

        <div class="key-bank" role="group" aria-label="Transport controls">
          <button
            type="button"
            class="key key--scan"
            :class="{ 'is-latched': scanPressed === -1 }"
            :disabled="!canScan"
            aria-label="快退，按住扫描 / Rewind — hold to scan"
            title="Rewind — hold to scan"
            :aria-pressed="scanLatched === -1 ? 'true' : 'false'"
            @pointerdown="beginHold(-1, $event)"
            @keydown="onScanKeyDown(-1, $event)"
            @contextmenu.prevent
          >
            <span class="key-cap">
              <svg class="key-icon" viewBox="0 0 18 12" aria-hidden="true" focusable="false">
                <path d="M9 1.5 1.5 6 9 10.5Zm8 0L9.5 6 17 10.5Z" />
              </svg>
              <span class="key-legend" aria-hidden="true">REW</span>
            </span>
          </button>

          <button
            type="button"
            class="key key--play"
            :class="{ 'is-latched': isPlaying }"
            :disabled="!canPlay"
            :aria-label="playAriaLabel"
            :title="playAriaLabel"
            :aria-pressed="isPlaying ? 'true' : 'false'"
            @click="pressPlay"
          >
            <span class="key-cap">
              <svg class="key-icon" viewBox="0 0 18 12" aria-hidden="true" focusable="false">
                <path d="M3.2 1.2 15.8 6 3.2 10.8Z" />
              </svg>
              <span class="key-legend" aria-hidden="true">PLAY</span>
            </span>
          </button>

          <button
            type="button"
            class="key key--scan"
            :class="{ 'is-latched': scanPressed === 1 }"
            :disabled="!canScan"
            aria-label="快进，按住扫描 / Fast forward — hold to scan"
            title="Fast forward — hold to scan"
            :aria-pressed="scanLatched === 1 ? 'true' : 'false'"
            @pointerdown="beginHold(1, $event)"
            @keydown="onScanKeyDown(1, $event)"
            @contextmenu.prevent
          >
            <span class="key-cap">
              <svg class="key-icon" viewBox="0 0 18 12" aria-hidden="true" focusable="false">
                <path d="M1 1.5 8.5 6 1 10.5Zm8 0L16.5 6 9 10.5Z" />
              </svg>
              <span class="key-legend" aria-hidden="true">FF</span>
            </span>
          </button>

          <button
            type="button"
            class="key"
            :class="{ 'is-latched': status === 'paused' || status === 'ended' }"
            :disabled="!canPause"
            aria-label="停止 / Stop"
            title="Stop"
            :aria-pressed="status === 'paused' || status === 'ended' ? 'true' : 'false'"
            @click="pressStop"
          >
            <span class="key-cap">
              <svg class="key-icon" viewBox="0 0 18 12" aria-hidden="true" focusable="false">
                <rect x="4" y="2.2" width="10" height="7.6" rx="1" />
              </svg>
              <span class="key-legend" aria-hidden="true">STOP</span>
            </span>
          </button>

          <button
            type="button"
            class="key"
            :class="{ 'is-latched': lidOpen }"
            :disabled="doorDisabled"
            aria-label="弹出并开关舱门 / Eject — open or close the cassette door"
            title="Eject / Open — cassette door"
            :aria-pressed="lidOpen ? 'true' : 'false'"
            @click="pressDoor"
          >
            <span class="key-cap">
              <svg class="key-icon" viewBox="0 0 18 12" aria-hidden="true" focusable="false">
                <path d="M9 1 1.8 6.9h14.4ZM2.6 8.4h12.8v2.1H2.6Z" />
              </svg>
              <span class="key-legend" aria-hidden="true">EJECT</span>
            </span>
          </button>
        </div>
      </div>

      <p class="sr-only" role="status">{{ liveStatus }}</p>
    </div>
  </div>
</template>

<style scoped>
/* ------------------------------------------------------------------ */
/* Stage and object                                                    */
/* ------------------------------------------------------------------ */

.classic-root {
  position: relative;
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  background: transparent;
  color: #ecf4fb;
  font-family: var(--font-sans);
  pointer-events: none;
}

.player {
  position: relative;
  width: 230px;
  height: 224px;
  isolation: isolate;
  pointer-events: none;
}

/* Soft contact shadow under the body. */
.player::after {
  content: '';
  position: absolute;
  z-index: 0;
  right: 10px;
  bottom: -6px;
  left: 10px;
  height: 18px;
  background: radial-gradient(
    ellipse at 50% 45%,
    rgba(0, 0, 0, 0.56) 0%,
    rgba(0, 0, 0, 0.25) 44%,
    rgba(0, 0, 0, 0) 72%
  );
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Top surface: headphone jacks, hotline tab, period print             */
/* ------------------------------------------------------------------ */

.top-edge {
  position: absolute;
  z-index: 4;
  top: 2px;
  left: 0;
  width: 186px;
  height: 22px;
  border-radius: 9px 3px 0 0;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.3) 0%,
      rgba(255, 255, 255, 0.06) 34%,
      rgba(0, 0, 0, 0.12) 72%,
      rgba(0, 0, 0, 0.32) 100%
    ),
    linear-gradient(180deg, #4c79bd 0%, #345fa2 48%, #254886 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.42),
    inset 0 -1px 0 rgba(0, 0, 0, 0.38),
    0 0 0 1px rgba(5, 12, 24, 0.45),
    0 3px 5px rgba(0, 0, 0, 0.32);
  pointer-events: none;
}

.top-edge::after {
  content: '';
  position: absolute;
  right: 0;
  bottom: -2px;
  left: 0;
  height: 3px;
  background: linear-gradient(to bottom, rgba(0, 0, 0, 0.38), transparent);
  pointer-events: none;
}

.jack {
  position: absolute;
  top: 8px;
  width: 13px;
  height: 7px;
  border-radius: 50%;
  background: radial-gradient(
    ellipse at 50% 42%,
    #020304 0 30%,
    #1c2825 35% 50%,
    #7cb58f 54% 68%,
    #c9d1ca 72% 84%,
    #28323a 88% 100%
  );
  box-shadow:
    inset 0 1px 1px rgba(0, 0, 0, 0.85),
    0 1px 0 rgba(255, 255, 255, 0.28);
}

.jack--a {
  left: 10px;
}

.jack--b {
  left: 26px;
}

.top-print {
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
  font-family: var(--font-mono);
  font-size: 4.4px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.15em;
  color: rgba(233, 243, 252, 0.68);
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.35);
  text-transform: uppercase;
  white-space: nowrap;
  pointer-events: none;
}

.top-print--phones {
  left: 43px;
}

.top-print--auto {
  left: 74px;
}

.hotline {
  position: absolute;
  z-index: 6;
  top: 0;
  left: 151px;
  width: 26px;
  height: 14px;
  border-radius: 4px 4px 2px 2px;
  background: linear-gradient(180deg, #ffbe55 0%, #f39a1f 38%, #d47a0c 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.55),
    inset 0 -1px 0 rgba(80, 35, 0, 0.45),
    0 2px 3px rgba(0, 0, 0, 0.45);
  pointer-events: none;
}

.hotline::after {
  content: '';
  position: absolute;
  top: 3px;
  right: 4px;
  left: 4px;
  height: 1px;
  border-radius: 1px;
  background: rgba(255, 255, 255, 0.36);
}

/* ------------------------------------------------------------------ */
/* Deep blue front plate                                               */
/* ------------------------------------------------------------------ */

.front {
  position: absolute;
  z-index: 2;
  top: 14px;
  left: 0;
  width: 186px;
  height: 210px;
  border-radius: 2px 0 0 13px / 2px 0 0 13px;
  background:
    radial-gradient(110% 80% at 12% -8%, rgba(140, 190, 245, 0.36), transparent 55%),
    linear-gradient(
      178deg,
      rgba(255, 255, 255, 0.18) 0%,
      rgba(255, 255, 255, 0.03) 16%,
      rgba(0, 0, 0, 0.1) 72%,
      rgba(0, 0, 0, 0.3) 100%
    ),
    linear-gradient(165deg, #2f59a0 0%, #274c8c 32%, #1b3970 62%, #112852 86%, #0c1f40 100%);
  box-shadow:
    inset 0 0 0 1px rgba(180, 210, 245, 0.18),
    inset 0 1px 0 rgba(255, 255, 255, 0.28),
    inset 0 -2px 3px rgba(0, 0, 0, 0.45),
    0 7px 12px rgba(0, 0, 0, 0.34);
}

.front::before {
  content: '';
  position: absolute;
  z-index: 0;
  inset: 0;
  border-radius: inherit;
  background: url('/textures/brushed.png') center / cover;
  opacity: 0.32;
  mix-blend-mode: soft-light;
  pointer-events: none;
}

.front-line {
  position: absolute;
  z-index: 2;
  top: 11px;
  left: 9px;
  font-family: var(--font-mono);
  font-size: 4.8px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.17em;
  color: rgba(235, 244, 253, 0.6);
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.3);
  text-transform: uppercase;
  white-space: nowrap;
  pointer-events: none;
}

.front-stereo {
  position: absolute;
  z-index: 2;
  top: 17px;
  left: 8px;
  padding-left: 0.22em;
  font-family: var(--font-sans);
  font-size: 17px;
  font-weight: 700;
  line-height: 0.95;
  letter-spacing: 0.22em;
  color: transparent;
  -webkit-text-stroke: 0.7px rgba(232, 242, 252, 0.78);
  white-space: nowrap;
  pointer-events: none;
}

@supports not (-webkit-text-stroke: 1px #000) {
  .front-stereo {
    color: rgba(232, 242, 252, 0.78);
  }
}

.front-foot {
  position: absolute;
  z-index: 2;
  right: 0;
  bottom: 9px;
  left: 0;
  font-family: var(--font-mono);
  font-size: 5px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.22em;
  color: rgba(235, 244, 253, 0.55);
  text-align: center;
  text-transform: uppercase;
  white-space: nowrap;
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Front window, bay and left-hinged tinted lid                        */
/* ------------------------------------------------------------------ */

.window {
  position: absolute;
  z-index: 3;
  top: 42px;
  left: 7px;
  width: 170px;
  height: 134px;
  perspective: 900px;
  perspective-origin: 50% 50%;
}

.window-frame {
  position: absolute;
  z-index: 1;
  inset: 0;
  border-radius: 9px;
  background:
    linear-gradient(
      158deg,
      #37495c 0%,
      #16232f 32%,
      #070d14 70%,
      #03070b 100%
    );
  box-shadow:
    inset 0 1px 0 rgba(224, 240, 252, 0.3),
    inset 0 0 0 1px rgba(0, 0, 0, 0.55),
    inset 0 0 0 2px rgba(255, 255, 255, 0.04),
    0 0 0 1px rgba(4, 9, 15, 0.9),
    0 3px 6px rgba(0, 0, 0, 0.45);
}

.bay {
  position: absolute;
  z-index: 2;
  inset: 4px;
  overflow: hidden;
  border-radius: 6px;
  background:
    radial-gradient(ellipse at 50% 38%, #2b3946 0%, #131c24 52%, #070c11 100%);
  box-shadow:
    inset 0 2px 8px rgba(0, 0, 0, 0.86),
    inset 0 0 0 1px rgba(201, 226, 246, 0.11),
    inset 0 -1px 0 rgba(255, 255, 255, 0.05);
}

.bay::after {
  content: '';
  position: absolute;
  z-index: 3;
  inset: 0;
  border-radius: inherit;
  background:
    linear-gradient(to bottom, rgba(0, 0, 0, 0.4), transparent 22%, transparent 78%, rgba(0, 0, 0, 0.3)),
    linear-gradient(112deg, rgba(255, 255, 255, 0.05) 0%, transparent 26%, transparent 76%, rgba(0, 0, 0, 0.1) 100%);
  pointer-events: none;
}

.bay-empty {
  position: absolute;
  z-index: 1;
  inset: 0;
}

.bay-hint {
  position: absolute;
  top: 37%;
  left: 50%;
  transform: translateX(-50%);
  font-family: var(--font-mono);
  font-size: 6.6px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.2em;
  color: rgba(224, 238, 249, 0.52);
  text-align: center;
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.55);
  white-space: nowrap;
  transition: color 0.25s ease;
}

.player.is-open .bay-hint {
  color: rgba(240, 248, 254, 0.8);
}

.bay-capstan {
  position: absolute;
  top: 67.4%;
  width: 11px;
  height: 11px;
  margin-top: -5.5px;
  border-radius: 50%;
  background: radial-gradient(
    circle at 38% 32%,
    #d8dfe3 0%,
    #a2acb2 28%,
    #5d6971 55%,
    #1a2229 78%,
    #05090d 100%
  );
  box-shadow:
    0 2px 3px rgba(0, 0, 0, 0.62),
    inset 0 1px 0 rgba(255, 255, 255, 0.36);
  opacity: 0.86;
}

.bay-capstan--left {
  left: 30.9%;
  transform: translateX(-50%);
}

.bay-capstan--right {
  left: 69.1%;
  transform: translateX(-50%);
}

/* The lid: a real button, hinged along its left edge. */
.door {
  position: absolute;
  z-index: 3;
  inset: 4px;
  width: auto;
  height: auto;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: transparent;
  font: inherit;
  cursor: pointer;
  pointer-events: auto;
  touch-action: manipulation;
  -webkit-appearance: none;
  appearance: none;
  transform-origin: 0% 50%;
  transform-style: preserve-3d;
  transform: rotateY(0deg);
  transition: transform 540ms cubic-bezier(0.22, 0.72, 0.18, 1);
}

.door.is-open {
  transform: rotateY(-98deg);
}

.door:disabled {
  cursor: default;
  pointer-events: none;
}

.door-face {
  position: absolute;
  inset: 0;
  display: block;
  overflow: hidden;
  border-radius: inherit;
  backface-visibility: hidden;
  -webkit-backface-visibility: hidden;
}

.door-face--front {
  background:
    linear-gradient(
      118deg,
      rgba(255, 255, 255, 0.16) 0%,
      rgba(255, 255, 255, 0.04) 16%,
      transparent 32%,
      transparent 72%,
      rgba(255, 255, 255, 0.05) 100%
    ),
    linear-gradient(
      155deg,
      rgba(38, 70, 100, 0.34) 0%,
      rgba(20, 41, 63, 0.4) 42%,
      rgba(6, 14, 24, 0.62) 100%
    );
  box-shadow:
    inset 0 0 0 1px rgba(211, 234, 252, 0.42),
    inset 0 0 0 2.5px rgba(5, 11, 18, 0.6),
    inset 0 2px 8px rgba(0, 0, 0, 0.34);
}

.door-pull {
  position: absolute;
  top: 50%;
  right: 5px;
  width: 3px;
  height: 18px;
  transform: translateY(-50%);
  border-radius: 2px;
  background: linear-gradient(180deg, rgba(7, 14, 22, 0.72), rgba(32, 51, 70, 0.55));
  box-shadow:
    inset 0 1px 1px rgba(0, 0, 0, 0.55),
    0 1px 0 rgba(255, 255, 255, 0.14);
  pointer-events: none;
}

.door-glare {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    108deg,
    transparent 0%,
    rgba(255, 255, 255, 0.06) 23%,
    rgba(255, 255, 255, 0.2) 34%,
    rgba(255, 255, 255, 0.04) 42%,
    transparent 55%
  );
  opacity: 0.85;
  transition: opacity 0.2s ease;
  pointer-events: none;
}

.door:not(:disabled):hover .door-glare {
  opacity: 1;
}

.door-face--back {
  transform: rotateY(180deg);
  background:
    linear-gradient(
      135deg,
      rgba(255, 255, 255, 0.1) 0%,
      transparent 30%,
      transparent 70%,
      rgba(0, 0, 0, 0.3) 100%
    ),
    linear-gradient(160deg, #35495c 0%, #111b25 52%, #1c2b39 100%);
  box-shadow:
    inset 0 0 0 1.5px rgba(214, 232, 246, 0.42),
    inset 0 0 0 3px rgba(6, 12, 18, 0.6),
    inset 0 0 20px rgba(0, 0, 0, 0.6);
}

.door-back-well {
  position: absolute;
  inset: 12% 16%;
  border-radius: 5px;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.08), transparent 45%),
    rgba(4, 8, 12, 0.46);
  box-shadow:
    inset 0 2px 8px rgba(0, 0, 0, 0.66),
    0 0 0 1px rgba(255, 255, 255, 0.08),
    0 1px 0 rgba(255, 255, 255, 0.05);
}

.window-hinge {
  position: absolute;
  z-index: 4;
  left: -2px;
  width: 4px;
  height: 17px;
  border-radius: 2px;
  background: linear-gradient(90deg, #f2f6f8, #aeb7bc 45%, #5f6a70 100%);
  box-shadow:
    inset 0 0 0 1px rgba(255, 255, 255, 0.25),
    0 1px 2px rgba(0, 0, 0, 0.5),
    0 0 0 1px rgba(8, 16, 24, 0.5);
  pointer-events: none;
}

.window-hinge--top {
  top: 28%;
}

.window-hinge--bottom {
  bottom: 22%;
}

/* ------------------------------------------------------------------ */
/* Brushed silver side strip and key rail                              */
/* ------------------------------------------------------------------ */

.strip {
  position: absolute;
  z-index: 5;
  top: 2px;
  left: 186px;
  width: 44px;
  height: 222px;
  border-radius: 2px 10px 13px 0 / 2px 10px 13px 0;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.52) 0%,
      rgba(255, 255, 255, 0.08) 14%,
      rgba(0, 0, 0, 0.03) 50%,
      rgba(0, 0, 0, 0.26) 100%
    ),
    linear-gradient(
      90deg,
      rgba(228, 235, 238, 0.92) 0%,
      rgba(198, 206, 211, 0.9) 12%,
      rgba(167, 177, 183, 0.92) 42%,
      rgba(199, 207, 211, 0.9) 80%,
      rgba(155, 166, 173, 0.94) 100%
    ),
    url('/textures/brushed.png') center / cover,
    #aab3b8;
  box-shadow:
    inset 1px 0 0 rgba(255, 255, 255, 0.7),
    inset -1px 0 0 rgba(0, 0, 0, 0.38),
    0 0 0 1px rgba(5, 11, 20, 0.55),
    0 6px 10px rgba(0, 0, 0, 0.32);
}

.strip-screw {
  position: absolute;
  left: 50%;
  width: 5px;
  height: 5px;
  transform: translateX(-50%);
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f4f7f6, #b1babd 48%, #5e696f 100%);
  box-shadow:
    0 0 0 0.7px rgba(5, 10, 15, 0.55),
    0 0.5px 1px rgba(0, 0, 0, 0.4);
}

.strip-screw::after {
  content: '';
  position: absolute;
  top: 50%;
  right: 20%;
  left: 20%;
  height: 0.6px;
  background: #222b31;
  transform: translateY(-50%) rotate(34deg);
}

.strip-screw--top {
  top: 9px;
}

.strip-screw--bottom {
  bottom: 8px;
  transform: translateX(-50%) rotate(20deg);
}

.pilot {
  position: absolute;
  right: 50%;
  bottom: 22px;
  width: 7px;
  height: 7px;
  transform: translateX(50%);
  border-radius: 50%;
  background: radial-gradient(circle at 38% 32%, #3c4a3f 0%, #14201a 55%, #060a08 100%);
  box-shadow:
    inset 0 1px 1px rgba(0, 0, 0, 0.6),
    0 0 0 1px rgba(10, 18, 14, 0.65),
    0 1px 0 rgba(255, 255, 255, 0.35);
  transition:
    background 0.2s ease,
    box-shadow 0.2s ease;
}

.player.is-awake .pilot {
  background: radial-gradient(circle at 38% 32%, #d8ffe5 0%, #78d49a 35%, #2f8d54 70%, #0c2a19 100%);
  box-shadow:
    0 0 6px rgba(120, 220, 160, 0.55),
    inset 0 1px 1px rgba(255, 255, 255, 0.5),
    0 0 0 1px rgba(9, 20, 14, 0.65);
}

.key-bank {
  position: absolute;
  z-index: 2;
  top: 34px;
  left: 2px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  align-items: center;
  width: 40px;
  height: 142px;
  padding: 3px 1px;
  border-radius: 4px;
  background: linear-gradient(180deg, rgba(9, 17, 28, 0.85), rgba(5, 10, 17, 0.92));
  box-shadow:
    inset 0 2px 5px rgba(0, 0, 0, 0.75),
    inset 0 0 0 1px rgba(255, 255, 255, 0.08),
    0 1px 0 rgba(255, 255, 255, 0.35);
}

.key {
  position: relative;
  display: block;
  flex: none;
  width: 38px;
  height: 24px;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 4px;
  background: transparent;
  color: #e5edf2;
  font: inherit;
  cursor: pointer;
  pointer-events: auto;
  touch-action: manipulation;
  -webkit-appearance: none;
  appearance: none;
}

.key--scan {
  touch-action: none;
}

.key:disabled {
  cursor: default;
  pointer-events: none;
}

.key-cap {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 1px;
  width: 100%;
  height: 100%;
  border-radius: 4px 4px 5px 5px;
  color: #e5edf2;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.26) 0%,
      rgba(255, 255, 255, 0.04) 36%,
      rgba(0, 0, 0, 0.24) 100%
    ),
    repeating-linear-gradient(90deg, rgba(255, 255, 255, 0.035) 0 1px, transparent 1px 3px),
    linear-gradient(180deg, #2a5373 0%, #17364f 54%, #0d2235 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.34),
    inset 0 -1px 0 rgba(0, 0, 0, 0.45),
    0 2px 0 #081623,
    0 3px 4px rgba(0, 0, 0, 0.34);
  transition:
    transform 70ms ease,
    box-shadow 70ms ease,
    filter 120ms ease;
}

.key--play .key-cap {
  color: var(--orange-glow);
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.3) 0%,
      rgba(255, 255, 255, 0.05) 36%,
      rgba(0, 0, 0, 0.24) 100%
    ),
    repeating-linear-gradient(90deg, rgba(255, 255, 255, 0.04) 0 1px, transparent 1px 3px),
    linear-gradient(180deg, #2f5f84 0%, #1b405f 54%, #0e263b 100%);
}

.key-icon {
  display: block;
  width: 15px;
  height: 9px;
  fill: currentColor;
}

.key-legend {
  display: block;
  font-family: var(--font-mono);
  font-size: 5.2px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.06em;
  pointer-events: none;
}

.key:not(:disabled):hover .key-cap {
  filter: brightness(1.1);
}

.key:not(:disabled):active .key-cap,
.key.is-latched .key-cap {
  transform: translateY(2px);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.18),
    inset 0 3px 5px rgba(0, 0, 0, 0.46),
    0 0 0 #081623;
}

.key:disabled .key-cap {
  opacity: 0.52;
  filter: saturate(0.5) brightness(0.9);
}

/* ------------------------------------------------------------------ */
/* Cassette inside the bay                                             */
/* ------------------------------------------------------------------ */

.bay-cassette {
  position: absolute;
  z-index: 1;
  top: 50%;
  left: 50%;
  width: 158px;
  aspect-ratio: 1.58;
  transform: translate(-50%, -50%);
  container-type: inline-size;
}

.cassette {
  position: absolute;
  inset: 0;
  overflow: hidden;
  border-radius: 4.4cqw 4.4cqw 6.2cqw 6.2cqw / 3.6cqw 3.6cqw 7.4cqw 7.4cqw;
  background:
    linear-gradient(
      140deg,
      rgba(255, 255, 255, 0.17) 0%,
      transparent 28%,
      transparent 72%,
      rgba(0, 0, 0, 0.3) 100%
    ),
    linear-gradient(160deg, #4b545c 0%, #2c3238 42%, #191e23 70%, #0e1114 100%);
  box-shadow:
    inset 0 0.3cqw 0 rgba(255, 255, 255, 0.2),
    inset 0 0 0 0.35cqw rgba(255, 255, 255, 0.09),
    inset 0 0 0 0.9cqw rgba(0, 0, 0, 0.26),
    inset 0 -0.8cqw 1.6cqw rgba(0, 0, 0, 0.42),
    0 1.6cqw 2.8cqw rgba(0, 0, 0, 0.5);
}

.cassette::before {
  content: '';
  position: absolute;
  z-index: 4;
  inset: 1.6cqw;
  border-radius: 2.8cqw;
  box-shadow:
    inset 0 0 0 0.22cqw rgba(255, 255, 255, 0.09),
    inset 0 0.6cqw 1.2cqw rgba(0, 0, 0, 0.34);
  pointer-events: none;
}

.cassette::after {
  content: '';
  position: absolute;
  z-index: 5;
  inset: 0;
  border-radius: inherit;
  background: linear-gradient(
    118deg,
    rgba(255, 255, 255, 0.11) 0%,
    transparent 24%,
    transparent 78%,
    rgba(0, 0, 0, 0.16) 100%
  );
  pointer-events: none;
}

.cassette-screw {
  position: absolute;
  z-index: 3;
  width: 1.35cqw;
  height: 1.35cqw;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #eef2f1, #aab3b7 48%, #586268 100%);
  box-shadow:
    0 0 0 0.2cqw rgba(5, 10, 15, 0.52),
    0 0.2cqw 0.3cqw rgba(0, 0, 0, 0.4);
}

.cassette-screw::after {
  content: '';
  position: absolute;
  top: 50%;
  right: 20%;
  left: 20%;
  height: 0.15cqw;
  background: #222b31;
  transform: translateY(-50%) rotate(34deg);
}

.cassette-screw--tl {
  top: 1.7cqw;
  left: 2.5cqw;
}

.cassette-screw--tr {
  top: 1.7cqw;
  right: 2.5cqw;
}

.cassette-screw--br::after {
  transform: translateY(-50%) rotate(-30deg);
}

.cassette-screw--bl {
  bottom: 1.6cqw;
  left: 2.7cqw;
}

.cassette-screw--bl::after {
  transform: translateY(-50%) rotate(-30deg);
}

.cassette-screw--br {
  right: 2.7cqw;
  bottom: 1.6cqw;
}

/* Paper label --------------------------------------------------------- */

.cassette-label {
  position: absolute;
  z-index: 2;
  top: 4.6cqw;
  right: 10cqw;
  left: 10cqw;
  display: flex;
  flex-direction: column;
  height: 30.2cqw;
  overflow: hidden;
  border-radius: 0.9cqw;
  color: #241a11;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.2), transparent 46%),
    url('/textures/paper.png') center / cover,
    #e9dcc4;
  box-shadow:
    0 0.5cqw 1.1cqw rgba(0, 0, 0, 0.42),
    0.15cqw 0.35cqw 0 rgba(255, 255, 255, 0.12),
    inset 0 0 0 0.22cqw rgba(72, 48, 24, 0.16);
}

.label-head {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: space-between;
  gap: 1cqw;
  height: 5.8cqw;
  padding: 0 2.2cqw;
  overflow: hidden;
  background: linear-gradient(90deg, #17344e 0%, #265474 55%, #1a3d5a 100%);
  color: rgba(248, 238, 223, 0.92);
  font-family: var(--font-mono);
  font-size: 1.9cqw;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.14em;
  white-space: nowrap;
  box-shadow: inset 0 -0.3cqw 0 rgba(255, 154, 105, 0.5);
}

.label-main {
  display: flex;
  flex: 1;
  gap: 2.6cqw;
  min-height: 0;
  align-items: flex-start;
  padding: 1.8cqw 2.2cqw 1.2cqw;
}

.label-cover {
  flex: none;
  width: 18.2cqw;
  height: 18.2cqw;
  overflow: hidden;
  border-radius: 0.7cqw;
  background: #17120e;
  box-shadow:
    0 0.5cqw 1cqw rgba(0, 0, 0, 0.36),
    0 0 0 0.22cqw rgba(48, 32, 18, 0.42);
}

/* These covers are thumbnails; keep CoverArt's fallback graphic-only. */
.label-cover :deep(.cover-fallback .fallback-copy),
.label-cover :deep(.cover-fallback .fallback-subtitle) {
  display: none;
}

.label-copy {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}

.label-title {
  display: -webkit-box;
  overflow: hidden;
  color: #221810;
  font-family: var(--font-display);
  font-size: 5.8cqw;
  font-weight: 600;
  line-height: 1.02;
  letter-spacing: -0.015em;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  text-wrap: balance;
}

.label-artist {
  margin-top: 1cqw;
  overflow: hidden;
  color: #5d4834;
  font-family: var(--font-mono);
  font-size: 2.15cqw;
  line-height: 1.15;
  letter-spacing: 0.07em;
  text-transform: uppercase;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.label-progress {
  display: block;
  flex: none;
  height: 0.65cqw;
  margin: 0 2.2cqw 1.25cqw;
  background: rgba(48, 30, 14, 0.18);
}

.label-progress > i {
  display: block;
  height: 100%;
  background: linear-gradient(90deg, var(--orange-deep), var(--orange));
  transition: width 0.35s linear;
}

/* Reel window --------------------------------------------------------- */

.reel-window {
  position: absolute;
  z-index: 2;
  right: 20%;
  bottom: 8.2cqw;
  left: 20%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 19.2cqw;
  padding: 0 2.4cqw;
  overflow: hidden;
  border-radius: 2.1cqw;
  background:
    radial-gradient(ellipse at 50% 36%, rgba(95, 84, 68, 0.38), transparent 62%),
    #080c11;
  box-shadow:
    inset 0 1cqw 2cqw rgba(0, 0, 0, 0.86),
    0 0 0 0.3cqw rgba(255, 255, 255, 0.08),
    0 0.4cqw 0.8cqw rgba(0, 0, 0, 0.35);
}

.reel {
  position: relative;
  flex: none;
  width: 16cqw;
  aspect-ratio: 1;
  overflow: hidden;
  border-radius: 50%;
  background: radial-gradient(circle at 42% 36%, #2c241b 0%, #100c09 62%, #060504 100%);
  box-shadow:
    inset 0 0.7cqw 1.3cqw rgba(0, 0, 0, 0.75),
    0 0 0 0.22cqw rgba(226, 210, 184, 0.15);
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
  width: var(--pack, 80%);
  aspect-ratio: 1;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background: repeating-radial-gradient(
    circle at 50% 50%,
    #4b2e1c 0 0.3cqw,
    #5e3a22 0.3cqw 0.62cqw,
    #2e1b10 0.62cqw 0.92cqw
  );
  box-shadow:
    inset 0 0.4cqw 0.9cqw rgba(0, 0, 0, 0.44),
    inset 0.4cqw 0.2cqw 0.3cqw rgba(255, 202, 152, 0.1),
    0 0 0 0.15cqw rgba(0, 0, 0, 0.5);
  transition: width 0.35s linear;
}

.reel-pack::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: conic-gradient(
    from 20deg,
    transparent 0deg 40deg,
    rgba(255, 222, 188, 0.18) 58deg,
    transparent 84deg,
    transparent 200deg,
    rgba(255, 222, 188, 0.1) 230deg,
    transparent 260deg
  );
}

.reel--left .reel-spin {
  --pack: var(--pack-left, 88%);
}

.reel--right .reel-spin {
  --pack: var(--pack-right, 48%);
}

.reel-hub {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 46%;
  aspect-ratio: 1;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background:
    radial-gradient(
      circle at 50% 50%,
      #090605 0 26%,
      #e8dcc5 26% 39%,
      #b3a185 39% 48%,
      transparent 48%
    ),
    repeating-conic-gradient(from 0deg, #e7dac2 0deg 16deg, #1c120b 16deg 32deg);
  box-shadow:
    0 0 0 0.2cqw rgba(10, 7, 4, 0.7),
    0 0.3cqw 0.5cqw rgba(0, 0, 0, 0.5);
}

/* ------------------------------------------------------------------ */
/* Accessibility and motion                                            */
/* ------------------------------------------------------------------ */

.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
  border: 0;
}

@media (prefers-reduced-motion: reduce) {
  .door,
  .key-cap,
  .door-glare,
  .bay-hint,
  .label-progress > i,
  .reel-pack,
  .pilot {
    transition: none;
  }
}
</style>
