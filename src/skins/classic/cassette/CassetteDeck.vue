<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { DeckModel, EngineStatus } from '../../../core/types';
import type { DeckEmits } from '../../types';

/**
 * CLASSIC CASSETTE — portrait portable player modelled on the reference
 * hardware: 88 × 133.5 × 29 mm, rendered here in the 400×240 stage at
 * 170 × 224 CSS px, with the closed body at x = 146..316, y = 8..232.
 *
 * Layout (player-local CSS px):
 *   top cap       146 × 24   at (0, 0)     jacks, orange tab, PHONES / AUTO SHUT-OFF
 *   blue lid      146 × 200  at (0, 24)    the entire front panel; left hinge
 *     window       40 × 130  at (53, 40)   cut through the lid, tinted glass only
 *     white arrow  16 × 52   at (100, 79)  direction mark beside the window
 *   bay/body      146 × 200  at (0, 24)    revealed when the lid swings open
 *     upright tape 100 × 158 centred       hubs stacked vertically
 *     vertical label 36 × 56 centred       cover + release title
 *   silver strip   24 × 224  at (146, 0)   four transport keys, top to bottom
 *
 * The lid rotates -104° about its left edge with perspective 2800px, which
 * keeps the open lid inside the stage (x 105..146 in player terms, y 27..237
 * in stage terms). There is no separate glass door: the front panel is the
 * door, and the narrow window is a cut-out in it.
 *
 * The deck is a pure view of `DeckModel`; it never touches the engine, bridge,
 * audio or network. REW/FF are click-latched (one click starts, the same key
 * again ends; the other direction reverses). STOP/EJECT stops an active
 * transport, or opens the lid when stopped; when the lid is open it closes it.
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

/** Upright tape: the top supply pack empties while the bottom pack grows. */
const packStyle = computed<Record<string, string>>(() => {
  const progress = programProgress.value;
  return {
    '--pack-top': `${(86 - progress * 38).toFixed(2)}%`,
    '--pack-bottom': `${(48 + progress * 38).toFixed(2)}%`,
  };
});

const progressWidth = computed(() => `${(programProgress.value * 100).toFixed(2)}%`);

/* ------------------------------------------------------------------ */
/* Transport availability                                              */
/* ------------------------------------------------------------------ */

/** Playing, scanning and scanning-again all need a closed lid and settled media. */
const transportReady = computed(
  () =>
    !isStatic.value &&
    hasRelease.value &&
    !lidOpen.value &&
    !isLoading.value &&
    !isError.value,
);
const canPlay = computed(() => transportReady.value);
const canScan = computed(() => transportReady.value);
const canStopEject = computed(() => !isStatic.value);
const canLid = computed(() => !isStatic.value);

const rewLatched = computed(
  () => status.value === 'scanning' && props.model.scanDirection === -1,
);
const ffLatched = computed(() => status.value === 'scanning' && props.model.scanDirection === 1);
const stopEjectLatched = computed(
  () => lidOpen.value || status.value === 'paused' || status.value === 'ended',
);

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

const stopEjectAriaLabel = computed(() => {
  if (lidOpen.value) return '关闭舱盖 / Close cassette lid';
  if (isPlaying.value || isScanning.value) return '停止 / Stop';
  return '停止并弹出 / Stop / Eject — open the cassette lid';
});

const lidAriaLabel = computed(() =>
  lidOpen.value ? '关闭舱盖 / Close cassette lid' : '打开舱盖 / Open cassette lid',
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
/* Transport intents                                                   */
/* ------------------------------------------------------------------ */

/**
 * Click-latched scan transport. A second click on the same direction ends
 * the scan; clicking the other direction reverses it (the engine's scan-start
 * handles a direction change while already scanning).
 */
function toggleScan(direction: -1 | 1): void {
  if (!canScan.value) return;
  if (status.value === 'scanning' && props.model.scanDirection === direction) {
    emit('scan-end');
    return;
  }
  emit('scan-start', direction);
}

function pressPlay(): void {
  if (canPlay.value) emit('toggle');
}

/**
 * Period Stop/Eject key. Playing or scanning: stop. Already stopped, empty
 * or open: the key acts as the lid release instead of inventing an extra key.
 */
function pressStopEject(): void {
  if (!canStopEject.value) return;
  if (lidOpen.value) {
    emit('toggle-door');
    return;
  }
  if (isPlaying.value || isScanning.value) {
    emit('pause');
    return;
  }
  emit('toggle-door');
}

function pressLid(): void {
  if (!canLid.value) return;
  emit('toggle-door');
}

/* ------------------------------------------------------------------ */
/* Reel animation (rAF)                                                */
/* ------------------------------------------------------------------ */

const PLAY_TOP_SPEED = 138; // degrees / second, supply hub
const PLAY_BOTTOM_SPEED = 168; // take-up hub turns a little faster
const SCAN_SPEED = 860; // fast wind

const topReel = ref<HTMLElement | null>(null);
const bottomReel = ref<HTMLElement | null>(null);
let topAngle = 0;
let bottomAngle = 0;
let reelFrame = 0;
let reelLast = 0;
let alive = false;

function scanDirectionForReels(): -1 | 1 {
  return props.model.scanDirection === 0 ? 1 : props.model.scanDirection;
}

function targetReelSpeeds(): [number, number] {
  if (lidOpen.value) return [0, 0];
  if (isPlaying.value) return [PLAY_TOP_SPEED, PLAY_BOTTOM_SPEED];
  if (isScanning.value) {
    const direction = scanDirectionForReels();
    return [direction * SCAN_SPEED, direction * SCAN_SPEED * 1.12];
  }
  return [0, 0];
}

function applyReelAngles(): void {
  if (topReel.value) topReel.value.style.transform = `rotate(${topAngle.toFixed(2)}deg)`;
  if (bottomReel.value) bottomReel.value.style.transform = `rotate(${bottomAngle.toFixed(2)}deg)`;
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
  const [topSpeed, bottomSpeed] = targetReelSpeeds();
  if (topSpeed === 0 && bottomSpeed === 0) {
    reelLast = 0;
    return;
  }
  const delta =
    reelLast === 0 ? 0 : Math.min(Math.max((now - reelLast) / 1000, 0), 0.05);
  reelLast = now;
  if (delta > 0) {
    topAngle = (topAngle + topSpeed * delta) % 360;
    bottomAngle = (bottomAngle + bottomSpeed * delta) % 360;
    applyReelAngles();
  }
  reelFrame = requestAnimationFrame(stepReels);
}

function syncReelLoop(): void {
  if (!alive) return;
  const [topSpeed, bottomSpeed] = targetReelSpeeds();
  if (topSpeed === 0 && bottomSpeed === 0) {
    stopReelLoop();
    return;
  }
  if (reelFrame === 0) {
    reelLast = 0;
    reelFrame = requestAnimationFrame(stepReels);
  }
}

watch([isPlaying, isScanning, () => props.model.scanDirection, lidOpen], syncReelLoop);

onMounted(() => {
  alive = true;
  syncReelLoop();
});

onBeforeUnmount(() => {
  alive = false;
  stopReelLoop();
  // A latched scan belongs to the engine; if the deck is replaced mid-scan,
  // hand the stop back so the transport cannot remain latched without a view.
  if (status.value === 'scanning') emit('scan-end');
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
      <!-- Fixed top surface: two headphone jacks and the orange hotline tab -->
      <div class="top-cap" aria-hidden="true">
        <span class="jack jack--a"></span>
        <span class="jack jack--b"></span>
        <span class="top-print top-print--phones">PHONES</span>
        <span class="top-print top-print--auto">AUTO SHUT-OFF</span>
      </div>
      <span class="hotline" aria-hidden="true"></span>

      <!-- Fixed body and cassette bay behind the front lid -->
      <div class="body-shell">
        <div class="bay">
          <div v-if="release" class="bay-cassette">
            <div class="upright" :style="packStyle">
              <span class="upright-screw upright-screw--tl" aria-hidden="true"></span>
              <span class="upright-screw upright-screw--tr" aria-hidden="true"></span>
              <span class="upright-screw upright-screw--bl" aria-hidden="true"></span>
              <span class="upright-screw upright-screw--br" aria-hidden="true"></span>

              <span class="upright-reel upright-reel--top" aria-hidden="true">
                <span ref="topReel" class="upright-reel-spin">
                  <span class="upright-reel-pack"></span>
                  <span class="upright-reel-hub"></span>
                </span>
              </span>

              <span class="upright-reel upright-reel--bottom" aria-hidden="true">
                <span ref="bottomReel" class="upright-reel-spin">
                  <span class="upright-reel-pack"></span>
                  <span class="upright-reel-hub"></span>
                </span>
              </span>

              <div class="upright-label">
                <div class="upright-label-head" aria-hidden="true">SIDE A</div>
                <div class="upright-label-main">
                  <div class="upright-cover">
                    <CoverArt
                      :src="coverSource"
                      :title="releaseTitle"
                      :artist="releaseArtist"
                      subtitle="SIDE A"
                    />
                  </div>
                  <strong class="upright-title" :title="releaseTitle">{{ releaseTitle }}</strong>
                  <span class="upright-artist">{{ releaseArtist }}</span>
                </div>
                <span class="upright-progress" aria-hidden="true">
                  <i :style="{ width: progressWidth }"></i>
                </span>
              </div>
            </div>
          </div>

          <div v-else class="bay-empty">
            <span class="bay-hint" :class="{ 'is-wide': lidOpen }">{{ bayHint }}</span>
            <span class="bay-capstan bay-capstan--top" aria-hidden="true"></span>
            <span class="bay-capstan bay-capstan--bottom" aria-hidden="true"></span>
          </div>
        </div>
      </div>

      <!-- The entire blue front panel is the lid, hinged on its left long edge -->
      <div class="lid-stage">
        <button
          type="button"
          class="lid"
          :class="{ 'is-open': lidOpen }"
          :disabled="!canLid"
          :aria-label="lidAriaLabel"
          :title="lidAriaLabel"
          :aria-pressed="lidOpen ? 'true' : 'false'"
          @click="pressLid"
        >
          <span class="lid-face lid-face--front" aria-hidden="true">
            <svg
              class="lid-plate"
              viewBox="0 0 146 200"
              preserveAspectRatio="none"
              aria-hidden="true"
              focusable="false"
            >
              <defs>
                <linearGradient id="classic-lid-blue" x1="0" y1="0" x2="0.9" y2="1">
                  <stop offset="0" stop-color="#3e69af" />
                  <stop offset="0.32" stop-color="#2b5192" />
                  <stop offset="0.66" stop-color="#1c3a70" />
                  <stop offset="1" stop-color="#0f2447" />
                </linearGradient>
                <radialGradient id="classic-lid-sheen" cx="0.16" cy="0" r="1">
                  <stop offset="0" stop-color="#b8d4f5" stop-opacity="0.34" />
                  <stop offset="0.55" stop-color="#9bc0ec" stop-opacity="0.08" />
                  <stop offset="1" stop-color="#9bc0ec" stop-opacity="0" />
                </radialGradient>
              </defs>
              <path
                fill-rule="evenodd"
                clip-rule="evenodd"
                d="M 8 0 H 144 Q 146 0 146 2 V 198 Q 146 200 144 200 H 10 Q 0 200 0 190 V 8 Q 0 0 8 0 Z M 55 40 H 91 Q 93 40 93 42 V 168 Q 93 170 91 170 H 55 Q 53 170 53 168 V 42 Q 53 40 55 40 Z"
                fill="url(#classic-lid-blue)"
              />
              <path
                fill-rule="evenodd"
                clip-rule="evenodd"
                d="M 8 0 H 144 Q 146 0 146 2 V 198 Q 146 200 144 200 H 10 Q 0 200 0 190 V 8 Q 0 0 8 0 Z M 55 40 H 91 Q 93 40 93 42 V 168 Q 93 170 91 170 H 55 Q 53 170 53 168 V 42 Q 53 40 55 40 Z"
                fill="url(#classic-lid-sheen)"
              />
            </svg>

            <span class="lid-print">STEREO CASSETTE PLAYER</span>
            <span class="lid-model">TPS-L2</span>
            <span class="lid-stereo">STEREO</span>

            <span class="lid-glass">
              <span class="lid-glare"></span>
            </span>
            <span class="lid-bezel"></span>

            <svg
              class="lid-arrow"
              viewBox="0 0 18 56"
              preserveAspectRatio="xMidYMid meet"
              aria-hidden="true"
              focusable="false"
            >
              <path
                d="M9 2 16 16H12V54H6V16H2Z"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linejoin="round"
              />
            </svg>

            <span class="lid-foot">DC 3V</span>
          </span>

          <span class="lid-face lid-face--back" aria-hidden="true">
            <svg
              class="lid-plate"
              viewBox="0 0 146 200"
              preserveAspectRatio="none"
              aria-hidden="true"
              focusable="false"
            >
              <defs>
                <linearGradient id="classic-lid-back" x1="0" y1="0" x2="0.8" y2="1">
                  <stop offset="0" stop-color="#22354d" />
                  <stop offset="0.45" stop-color="#0d1723" />
                  <stop offset="1" stop-color="#060b12" />
                </linearGradient>
              </defs>
              <path
                fill-rule="evenodd"
                clip-rule="evenodd"
                d="M 8 0 H 144 Q 146 0 146 2 V 198 Q 146 200 144 200 H 10 Q 0 200 0 190 V 8 Q 0 0 8 0 Z M 55 40 H 91 Q 93 40 93 42 V 168 Q 93 170 91 170 H 55 Q 53 170 53 168 V 42 Q 53 40 55 40 Z"
                fill="url(#classic-lid-back)"
              />
            </svg>
            <span class="lid-back-frame"></span>
          </span>
        </button>
      </div>

      <span class="hinge hinge--top" aria-hidden="true"></span>
      <span class="hinge hinge--bottom" aria-hidden="true"></span>

      <!-- Brushed silver side strip: four transport keys, top to bottom -->
      <div class="strip">
        <span class="strip-screw strip-screw--top" aria-hidden="true"></span>
        <span class="strip-screw strip-screw--bottom" aria-hidden="true"></span>
        <span class="pilot" aria-hidden="true"></span>

        <div class="key-bank" role="group" aria-label="Transport controls">
          <button
            type="button"
            class="key key--scan"
            :class="{ 'is-latched': rewLatched }"
            :disabled="!canScan"
            aria-label="快退 / Rewind"
            title="Rewind"
            :aria-pressed="rewLatched ? 'true' : 'false'"
            @click="toggleScan(-1)"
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
                <path d="M3.2 1.2 16.8 6 3.2 10.8Z" />
              </svg>
              <span class="key-legend" aria-hidden="true">PLAY</span>
            </span>
          </button>

          <button
            type="button"
            class="key key--scan"
            :class="{ 'is-latched': ffLatched }"
            :disabled="!canScan"
            aria-label="快进 / Fast forward"
            title="Fast forward"
            :aria-pressed="ffLatched ? 'true' : 'false'"
            @click="toggleScan(1)"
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
            class="key key--stop-eject"
            :class="{ 'is-latched': stopEjectLatched }"
            :disabled="!canStopEject"
            :aria-label="stopEjectAriaLabel"
            :title="stopEjectAriaLabel"
            :aria-pressed="stopEjectLatched ? 'true' : 'false'"
            @click="pressStopEject"
          >
            <span class="key-cap">
              <svg class="key-icon" viewBox="0 0 18 12" aria-hidden="true" focusable="false">
                <path d="M9 0.8 3.4 5.4h11.2Z" />
                <rect x="5.2" y="6.4" width="7.6" height="4.4" rx="0.8" />
              </svg>
              <span class="key-legend key-legend--stack" aria-hidden="true">
                <span>STOP</span>
                <span>EJECT</span>
              </span>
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
  background: transparent;
  color: #ecf4fb;
  font-family: var(--font-sans);
  pointer-events: none;
}

.player {
  position: absolute;
  top: 8px;
  left: 146px;
  width: 170px;
  height: 224px;
  isolation: isolate;
  pointer-events: none;
}

/* Soft contact shadow under the lower edge. */
.player::after {
  content: '';
  position: absolute;
  z-index: 0;
  right: 6px;
  bottom: -5px;
  left: 6px;
  height: 16px;
  background: radial-gradient(
    ellipse at 50% 45%,
    rgba(0, 0, 0, 0.55) 0%,
    rgba(0, 0, 0, 0.24) 44%,
    rgba(0, 0, 0, 0) 72%
  );
  pointer-events: none;
}

/* ------------------------------------------------------------------ */
/* Fixed top surface                                                   */
/* ------------------------------------------------------------------ */

.top-cap {
  position: absolute;
  z-index: 5;
  top: 0;
  left: 0;
  width: 146px;
  height: 24px;
  border-radius: 8px 2px 0 0;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.3) 0%,
      rgba(255, 255, 255, 0.06) 34%,
      rgba(0, 0, 0, 0.12) 72%,
      rgba(0, 0, 0, 0.34) 100%
    ),
    linear-gradient(180deg, #4a76b9 0%, #335a9f 48%, #23417c 100%);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.42),
    inset 0 -1px 0 rgba(0, 0, 0, 0.38),
    0 0 0 1px rgba(5, 12, 24, 0.45),
    0 3px 5px rgba(0, 0, 0, 0.32);
  pointer-events: none;
}

.top-cap::after {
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
  top: 6px;
  width: 12px;
  height: 6.5px;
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
  left: 8px;
}

.jack--b {
  left: 22px;
}

.top-print {
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
  font-family: var(--font-mono);
  font-size: 3.8px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.12em;
  color: rgba(233, 243, 252, 0.7);
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.35);
  text-transform: uppercase;
  white-space: nowrap;
  pointer-events: none;
}

.top-print--phones {
  left: 38px;
}

.top-print--auto {
  left: 64px;
}

.hotline {
  position: absolute;
  z-index: 7;
  top: -4px;
  left: 111px;
  width: 28px;
  height: 13px;
  border-radius: 3px 3px 1px 1px;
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
/* Fixed body and bay (revealed by the lid)                            */
/* ------------------------------------------------------------------ */

.body-shell {
  position: absolute;
  z-index: 1;
  top: 24px;
  left: 0;
  width: 146px;
  height: 200px;
  border-radius: 0 0 0 10px;
  background: linear-gradient(160deg, #1a2c48 0%, #0d1a2d 45%, #060c15 100%);
  box-shadow:
    inset 0 0 0 1px rgba(159, 195, 235, 0.12),
    inset 0 2px 6px rgba(0, 0, 0, 0.5),
    0 8px 14px rgba(0, 0, 0, 0.3);
  pointer-events: none;
}

.bay {
  position: absolute;
  inset: 3px;
  overflow: hidden;
  border-radius: 0 0 0 8px;
  background: radial-gradient(ellipse at 50% 45%, #182433 0%, #0b1119 56%, #05080d 100%);
  box-shadow:
    inset 0 3px 9px rgba(0, 0, 0, 0.85),
    inset 0 0 0 1px rgba(200, 225, 250, 0.08);
}

.bay-empty {
  position: absolute;
  inset: 0;
}

.bay-hint {
  position: absolute;
  top: 46%;
  left: 50%;
  transform: translateX(-50%);
  font-family: var(--font-mono);
  font-size: 4.8px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.12em;
  color: rgba(224, 238, 249, 0.58);
  text-align: center;
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.55);
  white-space: nowrap;
  transition:
    font-size 0.2s ease,
    letter-spacing 0.2s ease,
    color 0.2s ease;
}

.bay-hint.is-wide {
  font-size: 6.5px;
  letter-spacing: 0.17em;
  color: rgba(240, 248, 254, 0.82);
}

.bay-capstan {
  position: absolute;
  left: 50%;
  width: 10px;
  height: 10px;
  margin-left: -5px;
  transform: translateY(-50%);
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

.bay-capstan--top {
  top: 24.7%;
}

.bay-capstan--bottom {
  top: 75.3%;
}

/* ------------------------------------------------------------------ */
/* Upright cassette inside the bay                                     */
/* ------------------------------------------------------------------ */

.bay-cassette {
  position: absolute;
  z-index: 1;
  top: 50%;
  left: 50%;
  width: 100px;
  aspect-ratio: 1 / 1.58;
  transform: translate(-50%, -50%);
  container-type: inline-size;
}

.upright {
  position: absolute;
  inset: 0;
  overflow: hidden;
  border-radius: 5cqw 5cqw 6.5cqw 6.5cqw / 4cqw 4cqw 8cqw 8cqw;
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

.upright::before {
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

.upright::after {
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

.upright-screw {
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

.upright-screw::after {
  content: '';
  position: absolute;
  top: 50%;
  right: 22%;
  left: 22%;
  height: 0.15cqw;
  background: #222b31;
  transform: translateY(-50%) rotate(34deg);
}

.upright-screw--tl {
  top: 1.7cqw;
  left: 2.2cqw;
}

.upright-screw--tr {
  top: 1.7cqw;
  right: 2.2cqw;
}

.upright-screw--bl {
  bottom: 1.6cqw;
  left: 2.2cqw;
}

.upright-screw--br {
  right: 2.2cqw;
  bottom: 1.6cqw;
}

.upright-reel {
  position: absolute;
  z-index: 1;
  left: 50%;
  width: 32cqw;
  height: 32cqw;
  margin-left: -16cqw;
  overflow: hidden;
  border-radius: 50%;
  background: radial-gradient(circle at 42% 36%, #2c241b 0%, #100c09 62%, #060504 100%);
  box-shadow:
    inset 0 0.7cqw 1.3cqw rgba(0, 0, 0, 0.75),
    0 0 0 0.22cqw rgba(226, 210, 184, 0.15);
}

.upright-reel--top {
  top: 14cqw;
}

.upright-reel--bottom {
  top: 112cqw;
}

.upright-reel-spin {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  transform-origin: 50% 50%;
  will-change: transform;
}

.upright-reel-pack {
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

.upright-reel-pack::after {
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

.upright-reel--top .upright-reel-spin {
  --pack: var(--pack-top, 86%);
}

.upright-reel--bottom .upright-reel-spin {
  --pack: var(--pack-bottom, 48%);
}

.upright-reel-hub {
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

/* Vertical paper label between the two hubs. */
.upright-label {
  position: absolute;
  z-index: 2;
  top: 52cqw;
  left: 31cqw;
  display: flex;
  flex-direction: column;
  width: 38cqw;
  height: 56cqw;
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

.upright-label-head {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: center;
  height: 5.2cqw;
  overflow: hidden;
  background: linear-gradient(90deg, #17344e 0%, #265474 55%, #1a3d5a 100%);
  color: rgba(248, 238, 223, 0.92);
  font-family: var(--font-mono);
  font-size: 1.7cqw;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.14em;
  white-space: nowrap;
  box-shadow: inset 0 -0.3cqw 0 rgba(255, 154, 105, 0.5);
}

.upright-label-main {
  display: flex;
  flex: 1;
  flex-direction: column;
  align-items: center;
  gap: 1cqw;
  min-height: 0;
  padding: 1.6cqw 2cqw 1cqw;
  text-align: center;
}

.upright-cover {
  flex: none;
  width: 20cqw;
  height: 20cqw;
  overflow: hidden;
  border-radius: 0.7cqw;
  background: #17120e;
  box-shadow:
    0 0.5cqw 1cqw rgba(0, 0, 0, 0.36),
    0 0 0 0.22cqw rgba(48, 32, 18, 0.42);
}

/* These covers are thumbnails; keep CoverArt's fallback graphic-only. */
.upright-cover :deep(.cover-fallback .fallback-copy),
.upright-cover :deep(.cover-fallback .fallback-subtitle) {
  display: none;
}

.upright-title {
  display: -webkit-box;
  overflow: hidden;
  width: 100%;
  color: #221810;
  font-family: var(--font-display);
  font-size: 6.2cqw;
  font-weight: 600;
  line-height: 1.02;
  letter-spacing: -0.015em;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 3;
  text-wrap: balance;
}

.upright-artist {
  display: block;
  overflow: hidden;
  width: 100%;
  color: #5d4834;
  font-family: var(--font-mono);
  font-size: 2.15cqw;
  line-height: 1.15;
  letter-spacing: 0.07em;
  text-transform: uppercase;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.upright-progress {
  display: block;
  flex: none;
  height: 0.6cqw;
  margin: 0 2cqw 1.1cqw;
  background: rgba(48, 30, 14, 0.18);
}

.upright-progress > i {
  display: block;
  height: 100%;
  background: linear-gradient(90deg, var(--orange-deep), var(--orange));
  transition: width 0.35s linear;
}

/* ------------------------------------------------------------------ */
/* The blue front lid                                                  */
/* ------------------------------------------------------------------ */

.lid-stage {
  position: absolute;
  z-index: 4;
  top: 24px;
  left: 0;
  width: 146px;
  height: 200px;
  perspective: 2800px;
  perspective-origin: 50% 50%;
  pointer-events: none;
}

.lid {
  position: absolute;
  inset: 0;
  display: block;
  width: 146px;
  height: 200px;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 0;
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
  transition: transform 560ms cubic-bezier(0.22, 0.72, 0.18, 1);
}

.lid.is-open {
  transform: rotateY(-104deg);
}

.lid:disabled {
  cursor: default;
  pointer-events: none;
}

.lid-face {
  position: absolute;
  inset: 0;
  display: block;
  overflow: hidden;
  backface-visibility: hidden;
  -webkit-backface-visibility: hidden;
  pointer-events: none;
}

.lid-face--back {
  transform: rotateY(180deg);
}

.lid-plate {
  position: absolute;
  inset: 0;
  display: block;
  width: 100%;
  height: 100%;
  pointer-events: none;
}

.lid-print {
  position: absolute;
  top: 7px;
  left: 9px;
  font-family: var(--font-mono);
  font-size: 4.2px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.14em;
  color: rgba(235, 244, 253, 0.62);
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.34);
  text-transform: uppercase;
  white-space: nowrap;
}

.lid-model {
  position: absolute;
  top: 7px;
  right: 9px;
  color: rgba(244, 249, 255, 0.82);
  font-family: var(--font-mono);
  font-size: 4.4px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.12em;
  text-shadow: 0 1px 0 rgba(0, 0, 0, 0.34);
  white-space: nowrap;
}

.lid-stereo {
  position: absolute;
  top: 14px;
  right: 0;
  left: 0;
  padding-left: 0.2em;
  color: transparent;
  font-family: var(--font-sans);
  font-size: 18px;
  font-weight: 700;
  line-height: 0.95;
  letter-spacing: 0.2em;
  text-align: center;
  white-space: nowrap;
  -webkit-text-stroke: 0.65px rgba(232, 242, 252, 0.8);
}

@supports not (-webkit-text-stroke: 1px #000) {
  .lid-stereo {
    color: rgba(232, 242, 252, 0.8);
  }
}

.lid-glass {
  position: absolute;
  top: 40px;
  left: 53px;
  display: block;
  width: 40px;
  height: 130px;
  overflow: hidden;
  border-radius: 2px;
  background:
    linear-gradient(
      155deg,
      rgba(38, 70, 100, 0.26) 0%,
      rgba(20, 41, 63, 0.14) 40%,
      rgba(6, 14, 24, 0.3) 100%
    ),
    linear-gradient(
      180deg,
      rgba(22, 40, 64, 0.2) 0%,
      rgba(10, 20, 32, 0.05) 26%,
      rgba(4, 10, 16, 0.14) 74%,
      rgba(0, 0, 0, 0.34) 100%
    );
  box-shadow:
    inset 0 0 0 1px rgba(207, 233, 255, 0.3),
    inset 0 2px 7px rgba(0, 0, 0, 0.35),
    0 0 0 1px rgba(2, 6, 10, 0.55);
  pointer-events: none;
}

.lid-glare {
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
}

.lid-bezel {
  position: absolute;
  top: 38px;
  left: 51px;
  display: block;
  width: 44px;
  height: 134px;
  border: 1.5px solid rgba(4, 10, 17, 0.9);
  border-radius: 4px;
  box-shadow:
    0 0 0 1px rgba(255, 255, 255, 0.06),
    inset 0 0 0 1px rgba(0, 0, 0, 0.4);
  pointer-events: none;
}

.lid-arrow {
  position: absolute;
  top: 79px;
  left: 100px;
  display: block;
  width: 16px;
  height: 52px;
  color: rgba(222, 236, 250, 0.84);
  transition: color 0.2s ease;
  pointer-events: none;
}

.lid:not(:disabled):hover .lid-arrow {
  color: rgba(255, 255, 255, 0.98);
}

.lid:not(:disabled):hover .lid-glare {
  opacity: 1;
}

.lid-foot {
  position: absolute;
  right: 0;
  bottom: 7px;
  left: 0;
  color: rgba(235, 244, 253, 0.55);
  font-family: var(--font-mono);
  font-size: 4.4px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.18em;
  text-align: center;
  text-transform: uppercase;
  white-space: nowrap;
}

.lid-back-frame {
  position: absolute;
  top: 38px;
  left: 51px;
  display: block;
  width: 44px;
  height: 134px;
  border: 1.5px solid rgba(164, 190, 217, 0.28);
  border-radius: 4px;
  box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.45);
  pointer-events: none;
}

/* Hinge barrels on the fixed left long edge. */
.hinge {
  position: absolute;
  z-index: 7;
  left: -2px;
  width: 4px;
  height: 16px;
  border-radius: 2px;
  background: linear-gradient(90deg, #f0f4f6, #a6b0b6 45%, #5d686f 100%);
  box-shadow:
    inset 0 0 0 1px rgba(255, 255, 255, 0.25),
    0 1px 2px rgba(0, 0, 0, 0.5),
    0 0 0 1px rgba(8, 16, 24, 0.5);
  pointer-events: none;
}

.hinge--top {
  top: 62px;
}

.hinge--bottom {
  top: 172px;
}

/* ------------------------------------------------------------------ */
/* Silver side strip and four transport keys                           */
/* ------------------------------------------------------------------ */

.strip {
  position: absolute;
  z-index: 6;
  top: 0;
  left: 146px;
  width: 24px;
  height: 224px;
  border-radius: 0 8px 9px 0;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.52) 0%,
      rgba(255, 255, 255, 0.08) 12%,
      rgba(0, 0, 0, 0.03) 50%,
      rgba(0, 0, 0, 0.26) 100%
    ),
    linear-gradient(
      90deg,
      rgba(228, 235, 238, 0.92) 0%,
      rgba(198, 206, 211, 0.9) 14%,
      rgba(167, 177, 183, 0.92) 44%,
      rgba(199, 207, 211, 0.9) 80%,
      rgba(155, 166, 173, 0.94) 100%
    ),
    url('/textures/brushed.png') center / cover,
    #aab3b8;
  box-shadow:
    inset 1px 0 0 rgba(255, 255, 255, 0.72),
    inset -1px 0 0 rgba(0, 0, 0, 0.38),
    0 0 0 1px rgba(5, 11, 20, 0.55),
    0 6px 10px rgba(0, 0, 0, 0.32);
  pointer-events: none;
}

.strip-screw {
  position: absolute;
  left: 50%;
  width: 4px;
  height: 4px;
  transform: translateX(-50%);
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f4f7f6, #b1babd 48%, #5e696f 100%);
  box-shadow:
    0 0 0 0.6px rgba(5, 10, 15, 0.55),
    0 0.5px 1px rgba(0, 0, 0, 0.4);
}

.strip-screw::after {
  content: '';
  position: absolute;
  top: 50%;
  right: 20%;
  left: 20%;
  height: 0.5px;
  background: #222b31;
  transform: translateY(-50%) rotate(34deg);
}

.strip-screw--top {
  top: 8px;
}

.strip-screw--bottom {
  bottom: 8px;
  transform: translateX(-50%) rotate(20deg);
}

.pilot {
  position: absolute;
  right: 50%;
  bottom: 22px;
  width: 6px;
  height: 6px;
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
    0 0 5px rgba(120, 220, 160, 0.55),
    inset 0 1px 1px rgba(255, 255, 255, 0.5),
    0 0 0 1px rgba(9, 20, 14, 0.65);
}

.key-bank {
  position: absolute;
  z-index: 2;
  top: 32px;
  left: 1px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  align-items: center;
  width: 22px;
  height: 114px;
  padding: 3px 1px;
  border-radius: 3px;
  background: linear-gradient(180deg, rgba(9, 17, 28, 0.86), rgba(5, 10, 17, 0.93));
  box-shadow:
    inset 0 2px 4px rgba(0, 0, 0, 0.75),
    inset 0 0 0 1px rgba(255, 255, 255, 0.08),
    0 1px 0 rgba(255, 255, 255, 0.35);
  pointer-events: none;
}

.key {
  position: relative;
  display: block;
  flex: none;
  width: 20px;
  height: 24px;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 3px;
  background: transparent;
  color: #e5edf2;
  font: inherit;
  cursor: pointer;
  pointer-events: auto;
  touch-action: manipulation;
  -webkit-appearance: none;
  appearance: none;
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
  gap: 0.7px;
  width: 100%;
  height: 100%;
  border-radius: 3px 3px 4px 4px;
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
    0 2.5px 3px rgba(0, 0, 0, 0.34);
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
  width: 12px;
  height: 8px;
  fill: currentColor;
}

.key-legend {
  display: block;
  font-family: var(--font-mono);
  font-size: 4.2px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.04em;
  pointer-events: none;
}

.key-legend--stack {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5px;
  font-size: 3.1px;
  line-height: 1;
  letter-spacing: 0.03em;
}

.key:not(:disabled):hover .key-cap {
  filter: brightness(1.1);
}

.key:not(:disabled):active .key-cap,
.key.is-latched .key-cap {
  transform: translateY(1.5px);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.18),
    inset 0 3px 5px rgba(0, 0, 0, 0.46),
    0 0 0 #081623;
}

.key:disabled .key-cap {
  opacity: 0.5;
  filter: saturate(0.45) brightness(0.9);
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
  .lid,
  .key-cap,
  .lid-glare,
  .lid-arrow,
  .bay-hint,
  .upright-progress > i,
  .upright-reel-pack,
  .pilot {
    transition: none;
  }
}
</style>
