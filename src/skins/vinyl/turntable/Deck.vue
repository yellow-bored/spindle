<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { DeckModel, EngineStatus } from '../../../core/types';
import type { DeckEmits } from '../../../skins/types';

const props = defineProps<{ model: DeckModel; interactive?: boolean }>();
const emit = defineEmits<DeckEmits>();

/*
 * Turntable geometry, in plinth pixels.
 *   record centre  (280, 286), playable groove radius 150 -> 59
 *   arm pivot      (480, 148), effective arm length 258
 * With D = |pivot -> centre|, the arm angle for a groove radius r is
 *   centreAngle - acos((D^2 + L^2 - r^2) / (2 * D * L))
 * which gives 110.71deg at the outer groove and 132.31deg at the label edge.
 * Keep these constants in sync with the SVG overlay coordinates below.
 */
const ARM_REST_ANGLE = 15;
const ARM_PLAY_START = 110.71;
const ARM_PLAY_END = 132.31;
const ARM_TRACK_SPAN = ARM_PLAY_END - ARM_PLAY_START;

const uid = useId();
const tubeFill = `url(#${uid}-tube)`;
const baseFill = `url(#${uid}-base)`;
const hubFill = `url(#${uid}-hub)`;
const weightFill = `url(#${uid}-weight)`;
const headFill = `url(#${uid}-head)`;
const chromeFill = `url(#${uid}-chrome)`;
const labelTopArcId = `${uid}-label-top`;
const labelBottomArcId = `${uid}-label-bottom`;

/* ---------- status and control availability ---------- */

const status = computed<EngineStatus>(() => props.model.status);
const hasRelease = computed(() => props.model.release !== null);
const hasTracks = computed(() => (props.model.release?.tracks.length ?? 0) > 0);
const canInteract = computed(() => props.interactive !== false);
const isLoading = computed(() => status.value === 'loading');
const isPlaying = computed(() => status.value === 'playing' || status.value === 'scanning');

const hardwareDisabled = computed(() => !canInteract.value || !hasRelease.value);
const transportDisabled = computed(
  () => !canInteract.value || !hasRelease.value || !hasTracks.value || isLoading.value,
);
const ejectDisabled = computed(() => !canInteract.value || !hasRelease.value);
const tracksDisabled = computed(() => !canInteract.value || !hasRelease.value);

const statusWord = computed(() => {
  if (!hasRelease.value) return 'STANDBY';
  switch (status.value) {
    case 'loading':
      return 'CUEING';
    case 'playing':
      return 'PLAYING';
    case 'paused':
      return 'PAUSED';
    case 'scanning':
      return 'CUEING';
    case 'ended':
      return 'ENDED';
    case 'error':
      return 'CHECK DISC';
    case 'idle':
    default:
      return 'STANDBY';
  }
});

const statusTone = computed(() => {
  if (!hasRelease.value) return 'off';
  switch (status.value) {
    case 'playing':
      return 'hot';
    case 'loading':
    case 'scanning':
      return 'blink';
    case 'error':
      return 'red';
    case 'paused':
    case 'ended':
      return 'dim';
    case 'idle':
    default:
      return 'off';
  }
});

const indexText = computed(() => {
  if (!hasRelease.value || props.model.trackCount <= 0) return '--';
  return String(Math.min(props.model.trackIndex + 1, props.model.trackCount)).padStart(2, '0');
});

const countText = computed(() => {
  if (!hasRelease.value || props.model.trackCount <= 0) return '--';
  return String(props.model.trackCount).padStart(2, '0');
});

const displayTitle = computed(() => {
  if (!hasRelease.value) return 'NO RECORD';
  return props.model.track?.title || props.model.release?.title || 'UNTITLED';
});

const releaseTitle = computed(() => props.model.release?.title ?? '');
const releaseArtist = computed(() => props.model.release?.artist ?? '');

function ellipsize(value: string, max: number): string {
  const clean = value.replace(/\s+/g, ' ').trim();
  if (clean.length <= max) return clean;
  return `${clean.slice(0, Math.max(1, max - 1)).trimEnd()}…`;
}

const labelArcTitle = computed(() => ellipsize(releaseTitle.value || 'SPINDLE', 32));
const labelArcFooter = computed(() => {
  const artist = releaseArtist.value.trim();
  return ellipsize(artist ? `${artist} · SPINDLE` : 'SPINDLE · 33⅓ RPM', 32);
});

const cueLabel = computed(() => {
  if (!hasRelease.value) return 'No record loaded / 未放入唱片';
  if (isLoading.value) return `Cueing ${releaseTitle.value} / 正在读取唱片`;
  if (isPlaying.value) return `Lift the needle and pause ${releaseTitle.value} / 抬起唱针并暂停`;
  return `Drop the needle and play ${releaseTitle.value} / 放下唱针，开始播放`;
});

const transportLabel = computed(() =>
  isPlaying.value ? 'Stop the platter / 暂停转盘' : 'Start the platter / 启动转盘',
);

/* ---------- tonearm position ---------- */

/* True once the arm has been lowered onto the current record. A freshly
   loaded, never-started record stays parked at the arm rest; pausing once
   playback has begun keeps the needle over the groove it was reading. */
const startedOnRelease = ref(false);
watch(
  () => [props.model.release?.id ?? null, props.model.status] as const,
  (next, previous) => {
    const [releaseId, nextStatus] = next;
    const prevReleaseId = previous ? previous[0] : null;
    if (releaseId !== prevReleaseId) {
      startedOnRelease.value = nextStatus === 'playing' || nextStatus === 'scanning';
      return;
    }
    if (nextStatus === 'playing' || nextStatus === 'scanning') {
      startedOnRelease.value = true;
    } else if (
      nextStatus === 'idle' ||
      nextStatus === 'loading' ||
      nextStatus === 'ended' ||
      nextStatus === 'error'
    ) {
      startedOnRelease.value = false;
    }
  },
  { immediate: true },
);

const programProgress = computed(() => {
  const useProgram = props.model.programDurationMs > 0;
  const total = useProgram ? props.model.programDurationMs : props.model.trackDurationMs;
  const position = useProgram ? props.model.programPositionMs : props.model.trackPositionMs;
  if (!Number.isFinite(total) || total <= 0) return 0;
  return Math.min(1, Math.max(0, position / total));
});

const armOnRecord = computed(() => {
  if (!hasRelease.value) return false;
  if (status.value === 'playing' || status.value === 'scanning') return true;
  if (status.value === 'paused') {
    return startedOnRelease.value || props.model.programPositionMs > 1500;
  }
  return false;
});

const armAngle = computed(() =>
  armOnRecord.value ? ARM_PLAY_START + ARM_TRACK_SPAN * programProgress.value : ARM_REST_ANGLE,
);

const needleLifted = computed(() => !isPlaying.value);

/* ---------- platter spin: rAF, no FF/REW transport ---------- */

const speedMode = ref<'33' | '45'>('33');
const pitch = ref(0);
const spinAngle = ref(0);

const platterRpm = computed(() => {
  const base = speedMode.value === '33' ? 100 / 3 : 45;
  return base * (1 + pitch.value / 100);
});

const pitchText = computed(() => {
  if (pitch.value === 0) return '0.0%';
  return `${pitch.value > 0 ? '+' : '−'}${Math.abs(pitch.value).toFixed(1)}%`;
});

/* rpm -> degrees per second is rpm * 6. 33 1/3 rpm = 200 deg/s. */
const targetVelocity = computed(() =>
  isPlaying.value && hasRelease.value ? platterRpm.value * 6 : 0,
);

let rafId: number | null = null;
let lastFrameTs = 0;
let angularVelocity = 0;

function frame(timestamp: number): void {
  rafId = null;
  const dt = lastFrameTs === 0 ? 0 : Math.min((timestamp - lastFrameTs) / 1000, 0.05);
  lastFrameTs = timestamp;

  const target = targetVelocity.value;
  /* Belt-drive inertia: the platter eases up to speed and coasts to rest. */
  const tau = target > angularVelocity ? 0.42 : 0.18;
  const blend = 1 - Math.exp(-dt / tau);
  angularVelocity += (target - angularVelocity) * blend;
  if (target === 0 && Math.abs(angularVelocity) < 0.75) angularVelocity = 0;

  if (angularVelocity !== 0) {
    spinAngle.value = (spinAngle.value + angularVelocity * dt) % 360;
  }

  if (target > 0 || angularVelocity !== 0) {
    rafId = requestAnimationFrame(frame);
  } else {
    lastFrameTs = 0;
  }
}

function ensureSpinLoop(): void {
  if (rafId !== null) return;
  lastFrameTs = 0;
  rafId = requestAnimationFrame(frame);
}

watch(targetVelocity, (next) => {
  if (next > 0) ensureSpinLoop();
});

onMounted(() => {
  if (targetVelocity.value > 0) ensureSpinLoop();
});

onBeforeUnmount(() => {
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
});
</script>

<template>
  <div class="turntable-stage" :class="{ 'is-static': !canInteract }">
    <div class="turntable-machine">
      <span class="hinge hinge-left" aria-hidden="true"></span>
      <span class="hinge hinge-right" aria-hidden="true"></span>
      <span class="ground-shadow" aria-hidden="true"></span>

      <div class="plinth" role="group" aria-label="TURNTABLE 33 record player" :aria-busy="isLoading">
        <!-- engraved manufacturer's plate -->
        <div class="brand-plate" aria-hidden="true">
          <span class="brand-copy">
            <strong>TURNTABLE 33</strong>
            <span>BELT DRIVE · STEREO</span>
          </span>
          <span class="brand-maker">
            <span>SPINDLE</span>
            <small>33⅓ / 45 RPM</small>
          </span>
        </div>

        <!-- strobe lamp: halo, hood and lamp word -->
        <div
          class="strobe-lamp"
          :class="{ 'is-lit': isPlaying, 'is-cueing': isLoading }"
          aria-hidden="true"
        >
          <span class="strobe-halo"></span>
          <span class="strobe-hood"><i class="strobe-lens"></i></span>
          <span class="strobe-word">STROBE</span>
        </div>

        <!-- taped paper readout: track index / title / transport state -->
        <div
          class="info-card"
          :class="`tone-${statusTone}`"
          aria-live="polite"
          aria-atomic="true"
          :title="model.error ?? undefined"
        >
          <div class="info-head">
            <span>SPINDLE</span>
            <span>SIDE A</span>
          </div>
          <div class="info-count">
            <b>{{ indexText }}</b>
            <i>/</i>
            <span>{{ countText }}</span>
          </div>
          <div class="info-title">{{ displayTitle }}</div>
          <div class="info-foot">
            <i class="info-dot" aria-hidden="true"></i>
            <span>{{ statusWord }}</span>
          </div>
        </div>

        <!-- machined strobe collar, platter and record -->
        <div
          class="platter-wrap"
          :class="{ 'is-lit': isPlaying, 'is-cueing': isLoading }"
        >
          <span class="strobe-dots" aria-hidden="true"></span>

          <div class="platter-disc">
            <button
              v-if="hasRelease"
              type="button"
              class="record-cue"
              :disabled="transportDisabled"
              :aria-label="cueLabel"
              :title="cueLabel"
              @click="emit('toggle')"
            >
              <span
                class="record-spin"
                :style="{ transform: `rotate(${spinAngle.toFixed(2)}deg)` }"
                aria-hidden="true"
              >
                <span class="record-grooves"></span>
                <span class="record-glint"></span>
                <span class="record-label">
                  <svg class="label-arcs" viewBox="0 0 118 118" aria-hidden="true" focusable="false">
                    <defs>
                      <path :id="labelTopArcId" d="M 9 59 A 50 50 0 0 1 109 59" fill="none" />
                      <path :id="labelBottomArcId" d="M 9 59 A 50 50 0 0 0 109 59" fill="none" />
                    </defs>
                    <text class="label-arc-text">
                      <textPath :href="`#${labelTopArcId}`" startOffset="50%" text-anchor="middle">{{
                        labelArcTitle
                      }}</textPath>
                    </text>
                    <text class="label-arc-text">
                      <textPath :href="`#${labelBottomArcId}`" startOffset="50%" text-anchor="middle">{{
                        labelArcFooter
                      }}</textPath>
                    </text>
                  </svg>
                  <CoverArt
                    class="label-cover"
                    :src="model.release?.coverUrl ?? ''"
                    :title="releaseTitle"
                    :artist="releaseArtist"
                  />
                </span>
              </span>
            </button>

            <div v-else class="empty-mat" aria-hidden="true">
              <span class="empty-felt"></span>
              <span class="empty-label">
                <span class="empty-kicker">SPINDLE · 33⅓ RPM</span>
                <strong class="empty-hint">放上一张唱片</strong>
                <span class="empty-sub">PICK A SLEEVE FROM THE CRATE</span>
              </span>
            </div>

            <span class="spindle-pin" aria-hidden="true"></span>
          </div>
        </div>

        <!-- tonearm, pivot mount and arm rest; all coordinates are pivot-local -->
        <svg class="tonearm-layer" viewBox="0 0 360 260" aria-hidden="true" focusable="false">
          <defs>
            <linearGradient :id="`${uid}-tube`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#fbf8f0" />
              <stop offset="0.3" stop-color="#cdc9be" />
              <stop offset="0.55" stop-color="#7e7c76" />
              <stop offset="0.78" stop-color="#c7c3b7" />
              <stop offset="1" stop-color="#5f5d57" />
            </linearGradient>
            <radialGradient :id="`${uid}-base`" cx="0.35" cy="0.28" r="0.85">
              <stop offset="0" stop-color="#ddd8cc" />
              <stop offset="0.4" stop-color="#918e86" />
              <stop offset="0.75" stop-color="#4b4944" />
              <stop offset="1" stop-color="#1c1a17" />
            </radialGradient>
            <radialGradient :id="`${uid}-hub`" cx="0.35" cy="0.28" r="0.8">
              <stop offset="0" stop-color="#f0ece1" />
              <stop offset="0.45" stop-color="#a9a59b" />
              <stop offset="0.8" stop-color="#5d5b55" />
              <stop offset="1" stop-color="#2d2b27" />
            </radialGradient>
            <linearGradient :id="`${uid}-weight`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#56514b" />
              <stop offset="0.18" stop-color="#3b3632" />
              <stop offset="0.55" stop-color="#1d1a18" />
              <stop offset="0.82" stop-color="#2e2a26" />
              <stop offset="1" stop-color="#0d0c0b" />
            </linearGradient>
            <linearGradient :id="`${uid}-head`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#e6e1d5" />
              <stop offset="0.4" stop-color="#a3a097" />
              <stop offset="0.7" stop-color="#66645f" />
              <stop offset="1" stop-color="#8d8a82" />
            </linearGradient>
            <linearGradient :id="`${uid}-chrome`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#fbf8f0" />
              <stop offset="0.45" stop-color="#b6b2a7" />
              <stop offset="0.6" stop-color="#66655f" />
              <stop offset="1" stop-color="#cdc9bd" />
            </linearGradient>
          </defs>

          <g class="arm-mount">
            <ellipse class="arm-mount-shadow" cx="4" cy="7" rx="37" ry="33" />
            <circle cx="0" cy="0" r="31" :fill="baseFill" />
            <circle cx="0" cy="0" r="31" fill="none" stroke="rgba(12, 9, 7, 0.6)" stroke-width="1.4" />
            <circle
              cx="0"
              cy="0"
              r="26.5"
              fill="none"
              stroke="rgba(20, 16, 12, 0.5)"
              stroke-width="1"
              stroke-dasharray="1.5 4.1"
            />
            <circle cx="0" cy="0" r="23" fill="none" stroke="rgba(255, 255, 255, 0.14)" stroke-width="1" />
            <g class="anti-skate" transform="translate(38 38)">
              <circle r="12" fill="rgba(0, 0, 0, 0.35)" />
              <circle r="11" :fill="baseFill" />
              <circle r="11" fill="none" stroke="rgba(10, 8, 6, 0.55)" stroke-width="1" />
              <circle r="6.4" fill="#1f1c19" />
              <g stroke="rgba(236, 226, 206, 0.65)" stroke-width="1.1" stroke-linecap="round">
                <line x1="0" y1="-9.5" x2="0" y2="-6.5" />
                <line x1="8.2" y1="4.75" x2="5.6" y2="3.25" />
                <line x1="-8.2" y1="4.75" x2="-5.6" y2="3.25" />
              </g>
              <line x1="0" y1="0" x2="2.8" y2="-4.2" stroke="#f1e7d2" stroke-width="1.5" stroke-linecap="round" />
              <circle r="1.4" fill="#c9c3b6" />
            </g>
            <text class="arm-label" x="38" y="62" text-anchor="middle">ANTI-SKATE</text>
          </g>

          <g :transform="`rotate(${ARM_REST_ANGLE} 0 0)`" class="arm-rest">
            <ellipse cx="208" cy="7" rx="21" ry="9" fill="rgba(0, 0, 0, 0.35)" />
            <rect x="196" y="-2.2" width="28" height="4.4" rx="2.2" fill="rgba(18, 14, 11, 0.4)" />
            <path
              d="M188 -9.5 Q 224 -9.5 224 0 Q 224 9.5 188 9.5"
              fill="none"
              :stroke="chromeFill"
              stroke-width="4.2"
              stroke-linecap="round"
            />
            <circle cx="188" cy="-9.5" r="3.1" fill="#dad6cc" />
            <circle cx="188" cy="9.5" r="3.1" fill="#8f8d87" />
          </g>

          <g
            class="arm-rotor"
            :class="{ 'is-lifted': needleLifted }"
            :style="{ transform: `rotate(${armAngle.toFixed(3)}deg)` }"
          >
            <!-- counterweight on its stub -->
            <rect x="-63" y="-4.4" width="66" height="8.8" rx="4.4" :fill="tubeFill" />
            <rect x="-112" y="-15" width="52" height="30" rx="9" :fill="weightFill" />
            <g stroke="rgba(255, 255, 255, 0.12)" stroke-width="1">
              <line x1="-103" y1="-14" x2="-103" y2="14" />
              <line x1="-97" y1="-15" x2="-97" y2="15" />
              <line x1="-91" y1="-15" x2="-91" y2="15" />
              <line x1="-85" y1="-15" x2="-85" y2="15" />
              <line x1="-79" y1="-14" x2="-79" y2="14" />
            </g>
            <rect x="-76" y="-15" width="12" height="30" fill="rgba(224, 215, 197, 0.16)" />
            <ellipse cx="-111" cy="0" rx="3.5" ry="14" fill="#121110" />
            <ellipse cx="-112" cy="-4" rx="1.4" ry="6" fill="rgba(255, 255, 255, 0.18)" />

            <!-- tube and specular line -->
            <rect x="0" y="-3.4" width="222" height="6.8" rx="3.4" :fill="tubeFill" />
            <rect x="12" y="-1.6" width="196" height="1.1" rx="0.55" fill="rgba(255, 255, 255, 0.6)" />

            <!-- pivot hub -->
            <circle cx="0" cy="0" r="20" :fill="hubFill" />
            <circle cx="0" cy="0" r="20" fill="none" stroke="rgba(0, 0, 0, 0.5)" stroke-width="1" />
            <circle cx="0" cy="0" r="7" fill="#1a1714" />
            <circle cx="0" cy="0" r="3" fill="#cfcac0" />
            <path
              d="M-13 -11 A 17 17 0 0 1 7 -17"
              fill="none"
              stroke="rgba(255, 255, 255, 0.5)"
              stroke-width="1.4"
              stroke-linecap="round"
            />

            <!-- headshell, cartridge and stylus; lifted 3px off the groove on pause -->
            <g class="arm-front">
              <circle cx="221" cy="0" r="6.2" :fill="hubFill" />
              <circle cx="221" cy="0" r="6.2" fill="none" stroke="rgba(0, 0, 0, 0.4)" stroke-width="0.8" />
              <g transform="rotate(18 224 0)">
                <rect x="220" y="-10" width="34" height="20" rx="5" :fill="headFill" />
                <rect x="223" y="-7" width="27" height="2.2" rx="1.1" fill="rgba(255, 255, 255, 0.55)" />
                <rect x="223" y="5.5" width="27" height="2" rx="1" fill="rgba(0, 0, 0, 0.32)" />
                <path
                  d="M246 -10 L 258 -24"
                  fill="none"
                  :stroke="chromeFill"
                  stroke-width="3.2"
                  stroke-linecap="round"
                />
                <circle cx="259" cy="-25" r="2.3" fill="#e9e3d7" />
                <rect x="235" y="5" width="14" height="9" rx="2" fill="#171512" />
                <circle cx="240" cy="-3" r="1.5" fill="#26231f" />
                <circle cx="252" cy="-3" r="1.5" fill="#26231f" />
              </g>
              <line x1="251" y1="11" x2="258" y2="0" stroke="rgba(236, 228, 212, 0.8)" stroke-width="1.2" stroke-linecap="round" />
              <circle cx="258" cy="0" r="1.8" fill="#f4ecdc" />
              <circle cx="258" cy="0" r="3.4" fill="none" stroke="rgba(244, 236, 220, 0.3)" stroke-width="0.7" />
            </g>
          </g>
        </svg>

        <!-- brushed control plate -->
        <section class="control-panel" aria-label="Turntable controls">
          <div class="panel-top">
            <div class="speed-bank">
              <span class="panel-label">SPEED <i>RPM</i></span>
              <div class="speed-keys" role="group" aria-label="Platter speed">
                <button
                  type="button"
                  class="speed-key"
                  :class="{ 'is-on': speedMode === '33' }"
                  :aria-pressed="speedMode === '33'"
                  :disabled="hardwareDisabled"
                  aria-label="Set platter speed to 33⅓ RPM"
                  @click="speedMode = '33'"
                >
                  33
                </button>
                <button
                  type="button"
                  class="speed-key"
                  :class="{ 'is-on': speedMode === '45' }"
                  :aria-pressed="speedMode === '45'"
                  :disabled="hardwareDisabled"
                  aria-label="Set platter speed to 45 RPM"
                  @click="speedMode = '45'"
                >
                  45
                </button>
              </div>
            </div>
            <div class="power-lamp">
              <span
                class="power-led"
                :class="{ 'is-hot': isPlaying, 'is-blink': isLoading }"
                aria-hidden="true"
              ></span>
              <span class="power-word">POWER</span>
            </div>
          </div>

          <div class="panel-main">
            <div class="transport-bank">
              <button
                type="button"
                class="start-stop"
                :class="{ 'is-on': isPlaying, 'is-busy': isLoading }"
                :disabled="transportDisabled"
                :aria-label="transportLabel"
                :title="transportLabel"
                @click="emit('toggle')"
              >
                <span class="start-inner" aria-hidden="true">
                  <span class="start-text">START<i>/</i>STOP</span>
                </span>
              </button>
              <button
                type="button"
                class="eject-key"
                :disabled="ejectDisabled"
                aria-label="Eject the record / 弹出唱片"
                title="Eject the record / 弹出唱片"
                @click="emit('eject')"
              >
                <svg class="eject-icon" viewBox="0 0 14 12" aria-hidden="true" focusable="false">
                  <path d="M2.2 6.8 7 2.2l4.8 4.6Z" />
                  <rect x="2.2" y="8.4" width="9.6" height="1.5" rx="0.6" />
                </svg>
                <span>EJECT</span>
              </button>
            </div>

            <div class="pitch-bank">
              <span class="panel-label">PITCH</span>
              <div class="pitch-rail">
                <span class="pitch-sign plus" aria-hidden="true">+</span>
                <span class="pitch-sign minus" aria-hidden="true">−</span>
                <input
                  v-model.number="pitch"
                  class="pitch-input"
                  type="range"
                  min="-8"
                  max="8"
                  step="0.5"
                  :disabled="hardwareDisabled"
                  aria-label="Pitch: trims the platter speed by plus or minus 8 percent"
                  :aria-valuetext="pitchText"
                />
              </div>
              <span class="pitch-value" aria-hidden="true">{{ pitchText }}</span>
            </div>
          </div>

          <div class="panel-code" aria-hidden="true">
            <span>SERIES 33</span>
            <span>BELT DRIVE</span>
          </div>
        </section>

        <!-- liner-notes card tucked under the control plate -->
        <button
          type="button"
          class="track-tab"
          :disabled="tracksDisabled"
          aria-label="Open track list and liner notes / 打开曲目单"
          title="Track list / 曲目单"
          @click="emit('open-tracks')"
        >
          <span class="tab-copy" aria-hidden="true">
            <span class="tab-kicker">SIDE A</span>
            <strong class="tab-title">TRACK<br />LIST</strong>
            <span class="tab-foot">
              <span>LINER NOTES</span>
              <svg class="tab-arrow" viewBox="0 0 16 10" focusable="false">
                <path d="M1 5h13M10.5 1.5 14 5l-3.5 3.5" />
              </svg>
            </span>
          </span>
        </button>

        <span class="plinth-code" aria-hidden="true">SERIES 33 · BELT DRIVE · STEREO</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.turntable-stage {
  position: relative;
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  overflow: visible;
  color: #221810;
  font-family: var(--font-sans);
  user-select: none;
  -webkit-user-select: none;
}

.turntable-stage button {
  font: inherit;
}

.turntable-stage button:focus-visible {
  outline: 2px solid var(--orange-glow);
  outline-offset: 3px;
}

.turntable-machine {
  position: relative;
  width: 760px;
  height: 530px;
  flex: none;
}

/* ---------- dust-cover hinges and desk shadow ---------- */

.hinge {
  position: absolute;
  top: -6px;
  z-index: 0;
  width: 46px;
  height: 16px;
  border-radius: 6px 6px 3px 3px;
  background: linear-gradient(180deg, #85827b, #45433e 45%, #1c1b19);
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.55), inset 0 1px 0 rgba(255, 255, 255, 0.28);
}

.hinge::after {
  content: '';
  position: absolute;
  top: 3px;
  bottom: 3px;
  left: 50%;
  width: 1px;
  background: rgba(0, 0, 0, 0.58);
  box-shadow: 1px 0 0 rgba(255, 255, 255, 0.12);
}

.hinge-left {
  left: 64px;
}

.hinge-right {
  left: 650px;
}

.ground-shadow {
  position: absolute;
  left: 8px;
  right: 8px;
  bottom: -26px;
  z-index: 0;
  height: 92px;
  pointer-events: none;
  opacity: 0.9;
  background: url('/textures/contact-shadow.png') center / 100% 100% no-repeat;
}

/* ---------- walnut plinth ---------- */

.plinth {
  position: absolute;
  left: 0;
  top: 0;
  z-index: 1;
  width: 760px;
  height: 506px;
  border-radius: 16px;
  background:
    radial-gradient(120% 90% at 12% 0%, rgba(255, 220, 186, 0.1), transparent 55%),
    linear-gradient(155deg, rgba(24, 13, 7, 0.08), rgba(8, 5, 3, 0.44)),
    url('/textures/wood.png') center / cover no-repeat,
    #33200f;
  box-shadow:
    inset 0 2px 0 rgba(255, 224, 186, 0.16),
    inset 0 0 0 1px rgba(0, 0, 0, 0.42),
    inset 0 -4px 8px rgba(0, 0, 0, 0.46),
    0 26px 42px -14px rgba(0, 0, 0, 0.72),
    0 10px 20px rgba(0, 0, 0, 0.36),
    0 2px 0 rgba(76, 44, 23, 0.9);
}

.plinth::before {
  content: '';
  position: absolute;
  inset: 6px;
  z-index: 0;
  border-radius: 11px;
  border: 1px solid rgba(0, 0, 0, 0.26);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.06), 0 1px 0 rgba(255, 255, 255, 0.07);
  pointer-events: none;
}

.plinth-code {
  position: absolute;
  left: 26px;
  top: 486px;
  z-index: 1;
  display: flex;
  align-items: center;
  gap: 7px;
  font-family: var(--font-mono);
  font-size: 5.6px;
  letter-spacing: 0.2em;
  color: rgba(242, 231, 213, 0.35);
  pointer-events: none;
}

.plinth-code::before {
  content: '';
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: var(--orange);
  opacity: 0.7;
}

/* ---------- engraved brand plate ---------- */

.brand-plate {
  position: absolute;
  left: 24px;
  top: 16px;
  z-index: 7;
  width: 252px;
  height: 48px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 19px;
  border-radius: 4px;
  color: #2a2018;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.34), rgba(255, 255, 255, 0) 34%, rgba(0, 0, 0, 0.2) 100%),
    url('/textures/brushed.png') center / cover,
    linear-gradient(90deg, #c9c4b8, #9d9a92 50%, #c4bfb3);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.55),
    inset 0 -1px 0 rgba(0, 0, 0, 0.35),
    0 0 0 1px rgba(24, 16, 10, 0.5),
    0 4px 7px rgba(0, 0, 0, 0.4);
  transform: rotate(-0.35deg);
}

.brand-plate::before,
.brand-plate::after {
  content: '';
  position: absolute;
  top: 50%;
  width: 7px;
  height: 7px;
  margin-top: -3.5px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f5f1e8, #8b8780 45%, #35322e 100%);
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.45), inset 0 -1px 1px rgba(0, 0, 0, 0.4);
}

.brand-plate::before {
  left: 7px;
}

.brand-plate::after {
  right: 7px;
}

.brand-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.brand-copy strong {
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.025em;
  white-space: nowrap;
  text-shadow: 0 1px 0 rgba(255, 255, 255, 0.32);
}

.brand-copy span {
  font-family: var(--font-mono);
  font-size: 5.4px;
  letter-spacing: 0.22em;
  color: rgba(40, 29, 20, 0.64);
  white-space: nowrap;
}

.brand-maker {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 3px;
  text-align: right;
}

.brand-maker span {
  font-family: var(--font-mono);
  font-size: 7px;
  font-weight: 700;
  letter-spacing: 0.22em;
  line-height: 1;
}

.brand-maker small {
  font-family: var(--font-mono);
  font-size: 5px;
  letter-spacing: 0.12em;
  color: rgba(40, 29, 20, 0.6);
  white-space: nowrap;
}

/* ---------- strobe lamp ---------- */

.strobe-lamp {
  position: absolute;
  left: 330px;
  top: 18px;
  z-index: 4;
  width: 140px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  pointer-events: none;
}

.strobe-halo {
  position: absolute;
  left: 50%;
  top: 14px;
  z-index: -1;
  width: 238px;
  height: 196px;
  transform: translateX(-50%);
  border-radius: 50%;
  background: radial-gradient(
    ellipse at 50% 22%,
    rgba(255, 168, 95, 0.34),
    rgba(255, 120, 55, 0.1) 42%,
    transparent 68%
  );
  mix-blend-mode: screen;
  opacity: 0;
  transition: opacity 0.6s ease;
}

.strobe-lamp.is-lit .strobe-halo {
  opacity: 1;
}

.strobe-lamp.is-cueing .strobe-halo {
  opacity: 0.45;
  animation: spindle-light-breathe 0.85s ease-in-out infinite;
}

.strobe-hood {
  position: relative;
  display: block;
  width: 104px;
  height: 16px;
  padding: 3px 5px;
  border-radius: 9px;
  background: linear-gradient(180deg, #f0ece3, #9c9991 42%, #57554f 62%, #c6c2b8);
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.45), inset 0 0 0 1px rgba(0, 0, 0, 0.25);
}

.strobe-lens {
  display: block;
  width: 100%;
  height: 10px;
  border-radius: 6px;
  background: linear-gradient(180deg, #4a1d0c, #8e3a16 50%, #3a170a);
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.5);
  transition: background 0.35s ease, box-shadow 0.35s ease;
}

.strobe-lamp.is-lit .strobe-lens {
  background: linear-gradient(180deg, #ffd59a, #ff8b45 45%, #e0521f);
  box-shadow: 0 0 12px rgba(255, 138, 70, 0.85), inset 0 1px 1px rgba(255, 255, 255, 0.5);
}

.strobe-lamp.is-cueing .strobe-lens {
  background: linear-gradient(180deg, #ffc889, #f79548 50%, #c65a24);
  animation: spindle-light-breathe 0.85s ease-in-out infinite;
}

.strobe-word {
  font-family: var(--font-mono);
  font-size: 5.4px;
  letter-spacing: 0.24em;
  text-indent: 0.24em;
  color: rgba(242, 231, 213, 0.48);
}

/* ---------- paper readout card ---------- */

.info-card {
  position: absolute;
  left: 590px;
  top: 12px;
  z-index: 7;
  width: 146px;
  height: 82px;
  padding: 7px 9px 6px;
  color: #30231a;
  border-radius: 2px 2px 4px 2px;
  background:
    linear-gradient(160deg, rgba(255, 255, 255, 0.35), transparent 38%),
    url('/textures/paper.png') center / cover no-repeat,
    linear-gradient(180deg, #f0e2c8, #d5c2a2);
  box-shadow:
    0 5px 9px rgba(0, 0, 0, 0.4),
    inset 0 1px 0 rgba(255, 255, 255, 0.55),
    0 0 0 1px rgba(70, 48, 28, 0.35);
  transform: rotate(0.7deg);
  transform-origin: 50% 100%;
}

.info-card::before {
  content: '';
  position: absolute;
  left: 50%;
  top: -7px;
  width: 46px;
  height: 14px;
  transform: translateX(-50%) rotate(-2deg);
  background: linear-gradient(180deg, rgba(246, 236, 208, 0.72), rgba(226, 210, 176, 0.5));
  border-left: 1px solid rgba(255, 255, 255, 0.25);
  border-right: 1px solid rgba(255, 255, 255, 0.25);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
  opacity: 0.85;
  pointer-events: none;
}

.info-head {
  display: flex;
  justify-content: space-between;
  font-family: var(--font-mono);
  font-size: 5.4px;
  font-weight: 600;
  letter-spacing: 0.18em;
  color: rgba(48, 35, 26, 0.58);
}

.info-count {
  display: flex;
  align-items: baseline;
  gap: 4px;
  margin-top: 1px;
  line-height: 1;
}

.info-count b {
  font-family: var(--font-mono);
  font-size: 22px;
  font-weight: 600;
  letter-spacing: -0.03em;
  color: #2a1d14;
}

.info-count i {
  font-family: var(--font-mono);
  font-size: 9px;
  font-style: normal;
  color: rgba(48, 35, 26, 0.45);
}

.info-count span {
  font-family: var(--font-mono);
  font-size: 9px;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: rgba(48, 35, 26, 0.7);
}

.info-title {
  margin-top: 1px;
  font-family: var(--font-display);
  font-size: 11px;
  font-weight: 600;
  line-height: 1.1;
  letter-spacing: -0.01em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.info-foot {
  margin-top: 3px;
  display: flex;
  align-items: center;
  gap: 5px;
  font-family: var(--font-mono);
  font-size: 5.6px;
  font-weight: 600;
  letter-spacing: 0.18em;
  color: rgba(48, 35, 26, 0.62);
}

.info-dot {
  flex: none;
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: rgba(48, 35, 26, 0.3);
}

.info-card.tone-hot .info-dot {
  background: var(--orange);
  box-shadow: 0 0 5px rgba(230, 91, 51, 0.8);
}

.info-card.tone-blink .info-dot {
  background: #d99a3f;
  animation: spindle-light-breathe 0.85s ease-in-out infinite;
}

.info-card.tone-red .info-dot {
  background: var(--danger);
  box-shadow: 0 0 5px rgba(213, 86, 63, 0.8);
}

.info-card.tone-dim .info-dot {
  background: rgba(48, 35, 26, 0.48);
}

/* ---------- strobe collar, platter and record ---------- */

.platter-wrap {
  position: absolute;
  left: 86px;
  top: 92px;
  z-index: 2;
  width: 388px;
  height: 388px;
  border-radius: 50%;
  background: linear-gradient(145deg, #d2cec4, #8d8b85 30%, #595752 58%, #2e2d2a 100%);
  box-shadow:
    0 0 0 1px rgba(8, 6, 4, 0.75),
    0 10px 18px rgba(0, 0, 0, 0.5),
    inset 0 2px 2px rgba(255, 255, 255, 0.28),
    inset 0 -3px 6px rgba(0, 0, 0, 0.55);
}

.strobe-dots {
  position: absolute;
  inset: 4px;
  border-radius: 50%;
  pointer-events: none;
  opacity: 0.62;
  transition: opacity 0.4s ease;
  background: repeating-conic-gradient(
    from 0deg,
    rgba(248, 236, 214, 0.78) 0deg 1.05deg,
    transparent 1.05deg 2.35deg
  );
  -webkit-mask: radial-gradient(
    farthest-side,
    transparent calc(100% - 10px),
    #000 calc(100% - 10px) calc(100% - 1.5px),
    transparent calc(100% - 1.5px)
  );
  mask: radial-gradient(
    farthest-side,
    transparent calc(100% - 10px),
    #000 calc(100% - 10px) calc(100% - 1.5px),
    transparent calc(100% - 1.5px)
  );
}

.platter-wrap.is-lit .strobe-dots {
  opacity: 1;
  filter: drop-shadow(0 0 2.5px rgba(255, 160, 92, 0.9));
}

.platter-wrap.is-cueing .strobe-dots {
  opacity: 0.9;
  animation: spindle-light-breathe 0.85s ease-in-out infinite;
}

.platter-disc {
  position: absolute;
  inset: 16px;
  border-radius: 50%;
  background:
    repeating-radial-gradient(
      circle at 50% 50%,
      rgba(255, 255, 255, 0.1) 0 0.8px,
      rgba(0, 0, 0, 0.1) 0.8px 2.6px
    ),
    conic-gradient(
      from 32deg at 50% 50%,
      #c5c1b6,
      #85837d 12%,
      #b9b5aa 25%,
      #7e7c77 40%,
      #cbc7bc 55%,
      #8d8b85 70%,
      #b3afa4 85%,
      #787670 100%
    ),
    url('/textures/brushed.png') center / cover;
  box-shadow:
    inset 0 3px 5px rgba(255, 255, 255, 0.25),
    inset 0 -5px 12px rgba(0, 0, 0, 0.55),
    0 0 0 1px rgba(14, 11, 8, 0.65),
    0 10px 20px rgba(0, 0, 0, 0.45);
}

.record-cue {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 3;
  width: 316px;
  height: 316px;
  margin: -158px 0 0 -158px;
  padding: 0;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: inherit;
  cursor: pointer;
  -webkit-appearance: none;
  appearance: none;
  transition: filter 0.25s ease;
}

.record-cue:disabled {
  cursor: default;
}

.record-cue:not(:disabled):hover {
  filter: brightness(1.07);
}

.record-cue:not(:disabled):active {
  filter: brightness(0.95);
}

.record-spin {
  position: absolute;
  inset: 0;
  display: block;
  border-radius: 50%;
  pointer-events: none;
  will-change: transform;
  background: radial-gradient(
    circle at 50% 50%,
    #221d19 0%,
    #16120f 24%,
    #0a0908 54%,
    #15120f 77%,
    #050505 100%
  );
  box-shadow:
    0 0 0 1px rgba(255, 255, 255, 0.06),
    0 12px 22px rgba(0, 0, 0, 0.55),
    inset 0 0 30px rgba(0, 0, 0, 0.6);
}

.record-spin::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.08), inset 0 0 34px rgba(0, 0, 0, 0.55);
  pointer-events: none;
}

.record-grooves {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  pointer-events: none;
  background: url('/textures/vinyl-grooves.png') center / cover no-repeat;
  opacity: 0.92;
}

.record-glint {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  pointer-events: none;
  background: conic-gradient(
    from 20deg,
    transparent 0deg,
    rgba(255, 255, 255, 0.11) 22deg,
    transparent 52deg,
    transparent 150deg,
    rgba(255, 255, 255, 0.08) 178deg,
    transparent 210deg,
    transparent 360deg
  );
  mix-blend-mode: screen;
}

.record-label {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 118px;
  height: 118px;
  margin: -59px 0 0 -59px;
  border-radius: 50%;
  pointer-events: none;
  color: #3a2b1d;
  background:
    linear-gradient(150deg, rgba(255, 255, 255, 0.4), transparent 40%),
    url('/textures/paper.png') center / cover no-repeat,
    #e7d8bd;
  box-shadow:
    0 0 0 1px rgba(36, 24, 14, 0.6),
    0 0 0 2px rgba(244, 236, 220, 0.32),
    0 2px 4px rgba(0, 0, 0, 0.55),
    inset 0 0 0 1px rgba(255, 255, 255, 0.2);
}

.label-arcs {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  overflow: visible;
  pointer-events: none;
}

.label-arc-text {
  font-family: var(--font-mono);
  font-size: 5.4px;
  font-weight: 600;
  letter-spacing: 0.14em;
  fill: #423121;
}

.label-cover {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 82px;
  height: 82px;
  margin: -41px 0 0 -41px;
  border-radius: 50%;
  overflow: hidden;
  box-shadow:
    0 0 0 1px rgba(45, 30, 18, 0.55),
    0 0 0 2px rgba(246, 238, 222, 0.75),
    0 1px 3px rgba(0, 0, 0, 0.4);
}

.spindle-pin {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 6;
  width: 16px;
  height: 16px;
  margin: -8px 0 0 -8px;
  border-radius: 50%;
  pointer-events: none;
  background: radial-gradient(
    circle at 36% 30%,
    #fffdf7 0 12%,
    #c9c4b8 35%,
    #6d6b65 68%,
    #262421 100%
  );
  box-shadow:
    0 1px 2px rgba(0, 0, 0, 0.65),
    0 0 0 1px rgba(255, 255, 255, 0.25),
    0 0 0 3px rgba(20, 15, 11, 0.28);
}

/* ---------- empty platter invitation ---------- */

.empty-mat {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 316px;
  height: 316px;
  margin: -158px 0 0 -158px;
  border-radius: 50%;
}

.empty-felt {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background:
    url('/textures/grain.png') center / 256px 256px repeat,
    radial-gradient(circle at 38% 30%, #44443e, #2a2a26 55%, #171715 100%);
  box-shadow:
    0 6px 14px rgba(0, 0, 0, 0.5),
    inset 0 0 0 1px rgba(255, 255, 255, 0.05),
    inset 0 0 40px rgba(0, 0, 0, 0.45);
}

.empty-felt::before {
  content: '';
  position: absolute;
  inset: 20px;
  border-radius: 50%;
  border: 1px dashed rgba(242, 231, 213, 0.14);
}

.empty-label {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 168px;
  height: 168px;
  margin: -84px 0 0 -84px;
  display: block;
  border-radius: 50%;
  text-align: center;
  color: #30231a;
  background:
    linear-gradient(150deg, rgba(255, 255, 255, 0.4), transparent 40%),
    url('/textures/paper.png') center / cover no-repeat,
    #e7d8bd;
  box-shadow:
    0 0 0 1px rgba(38, 26, 16, 0.55),
    0 3px 6px rgba(0, 0, 0, 0.5),
    inset 0 0 0 1px rgba(255, 255, 255, 0.2);
}

.empty-label::before {
  content: '';
  position: absolute;
  inset: 12px;
  border-radius: 50%;
  border: 1px solid rgba(58, 43, 29, 0.22);
}

.empty-kicker {
  position: absolute;
  left: 0;
  right: 0;
  top: 31px;
  font-family: var(--font-mono);
  font-size: 5.4px;
  font-weight: 600;
  letter-spacing: 0.18em;
  color: rgba(48, 35, 26, 0.58);
}

.empty-hint {
  position: absolute;
  left: 0;
  right: 0;
  top: 46px;
  font-family: var(--font-sans);
  font-size: 15px;
  font-weight: 500;
  line-height: 1.2;
  letter-spacing: 0.02em;
  color: #2c1e15;
  white-space: nowrap;
}

.empty-sub {
  position: absolute;
  left: 22px;
  right: 22px;
  bottom: 30px;
  font-family: var(--font-mono);
  font-size: 5px;
  font-weight: 600;
  line-height: 1.6;
  letter-spacing: 0.12em;
  color: rgba(48, 35, 26, 0.55);
}

/* ---------- tonearm overlay ---------- */

.tonearm-layer {
  position: absolute;
  left: 480px;
  top: 148px;
  z-index: 8;
  width: 360px;
  height: 260px;
  overflow: visible;
  pointer-events: none;
}

.arm-mount-shadow {
  fill: rgba(0, 0, 0, 0.32);
}

.arm-label {
  font-family: var(--font-mono);
  font-size: 4.2px;
  font-weight: 600;
  letter-spacing: 0.12em;
  fill: rgba(242, 231, 213, 0.5);
}

.arm-rotor {
  transform-box: view-box;
  transform-origin: 0 0;
  transition: transform 1.05s cubic-bezier(0.33, 0, 0.2, 1);
  will-change: transform;
  filter: drop-shadow(0 2px 2px rgba(0, 0, 0, 0.3));
}

.arm-front {
  transition: transform 0.3s ease;
}

.arm-rotor.is-lifted .arm-front {
  transform: translateY(-3px);
}

/* ---------- control plate ---------- */

.control-panel {
  position: absolute;
  left: 548px;
  top: 232px;
  z-index: 6;
  width: 194px;
  height: 256px;
  display: flex;
  flex-direction: column;
  padding: 10px 12px 0;
  border-radius: 10px;
  color: #241c14;
  background:
    radial-gradient(circle at 8px 8px, #e4e0d6 0 2px, #3f3d39 2.4px 3.4px, transparent 3.6px),
    radial-gradient(circle at calc(100% - 8px) 8px, #e4e0d6 0 2px, #3f3d39 2.4px 3.4px, transparent 3.6px),
    radial-gradient(circle at 8px calc(100% - 8px), #e4e0d6 0 2px, #3f3d39 2.4px 3.4px, transparent 3.6px),
    radial-gradient(circle at calc(100% - 8px) calc(100% - 8px), #e4e0d6 0 2px, #3f3d39 2.4px 3.4px, transparent 3.6px),
    linear-gradient(155deg, rgba(255, 255, 255, 0.24), transparent 42%, rgba(0, 0, 0, 0.26)),
    url('/textures/brushed.png') center / cover,
    linear-gradient(180deg, #8f8c85, #5e5c57);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.35),
    inset 0 -2px 0 rgba(0, 0, 0, 0.28),
    0 0 0 1px rgba(0, 0, 0, 0.5),
    0 12px 20px rgba(0, 0, 0, 0.45);
  isolation: isolate;
}

.panel-top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  height: 42px;
  flex: none;
}

.speed-bank {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.panel-label {
  display: flex;
  align-items: baseline;
  gap: 4px;
  font-family: var(--font-mono);
  font-size: 6.2px;
  font-weight: 600;
  letter-spacing: 0.18em;
  line-height: 1;
  color: rgba(28, 22, 16, 0.72);
}

.panel-label i {
  font-style: normal;
  font-size: 5px;
  letter-spacing: 0.12em;
  color: rgba(28, 22, 16, 0.5);
}

.speed-keys {
  display: flex;
  gap: 3px;
}

.speed-key {
  width: 39px;
  height: 26px;
  padding: 0;
  border: 1px solid rgba(255, 255, 255, 0.2);
  border-radius: 4px;
  color: rgba(242, 231, 213, 0.66);
  font-family: var(--font-mono);
  font-size: 9px;
  font-weight: 600;
  letter-spacing: 0.05em;
  cursor: pointer;
  background: linear-gradient(180deg, #4a4036, #2b241e);
  box-shadow: 0 2px 0 rgba(0, 0, 0, 0.45), inset 0 1px 0 rgba(255, 255, 255, 0.18);
  transition: transform 0.16s ease, box-shadow 0.16s ease, background 0.16s ease, color 0.16s ease;
}

.speed-key:hover:not(:disabled):not(.is-on) {
  color: var(--cream-strong);
  background: linear-gradient(180deg, #574b40, #332b24);
}

.speed-key.is-on {
  color: #23140c;
  background: linear-gradient(180deg, #ff9a6c, #d9552e);
  box-shadow:
    inset 0 1px 2px rgba(0, 0, 0, 0.32),
    0 0 0 1px rgba(255, 214, 190, 0.5),
    0 0 10px rgba(230, 91, 51, 0.45);
  transform: translateY(1px);
}

.speed-key:disabled {
  opacity: 0.45;
  cursor: default;
}

.power-lamp {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  margin-top: 2px;
}

.power-led {
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #ffe2bd 0 12%, #ff7b3a 32%, #8a2d0a 65%, #3a1406 100%);
  box-shadow: 0 0 7px rgba(255, 120, 60, 0.65), inset 0 0 1px rgba(0, 0, 0, 0.6);
}

.power-led.is-hot {
  box-shadow:
    0 0 10px rgba(255, 140, 75, 0.95),
    0 0 18px rgba(255, 100, 40, 0.35),
    inset 0 0 1px rgba(0, 0, 0, 0.6);
}

.power-led.is-blink {
  animation: spindle-light-breathe 0.85s ease-in-out infinite;
}

.power-word {
  font-family: var(--font-mono);
  font-size: 5.6px;
  font-weight: 600;
  letter-spacing: 0.16em;
  color: rgba(28, 22, 16, 0.6);
}

.panel-main {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  height: 128px;
  margin-top: 8px;
  flex: none;
}

.transport-bank {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  width: 84px;
}

.start-stop {
  position: relative;
  width: 82px;
  height: 82px;
  padding: 0;
  border: 1px solid rgba(255, 255, 255, 0.22);
  border-radius: 50%;
  color: var(--cream);
  cursor: pointer;
  background:
    radial-gradient(circle at 34% 26%, rgba(255, 255, 255, 0.18), transparent 34%),
    radial-gradient(circle at 50% 50%, #3c3833 0 52%, #211e1b 62%, #131110 100%);
  box-shadow:
    0 4px 0 #0c0907,
    0 8px 12px rgba(0, 0, 0, 0.45),
    inset 0 1px 1px rgba(255, 255, 255, 0.25);
  transition: transform 0.14s ease, box-shadow 0.14s ease, filter 0.2s ease;
}

.start-stop:hover:not(:disabled) {
  filter: brightness(1.12);
}

.start-stop:active:not(:disabled) {
  transform: translateY(2px);
  box-shadow:
    0 2px 0 #0c0907,
    0 4px 7px rgba(0, 0, 0, 0.45),
    inset 0 1px 1px rgba(255, 255, 255, 0.2);
}

.start-stop:disabled {
  opacity: 0.5;
  cursor: default;
  filter: saturate(0.65);
}

.start-inner {
  position: absolute;
  inset: 7px;
  display: grid;
  place-items: center;
  border-radius: 50%;
  border: 1px solid rgba(236, 211, 154, 0.32);
  box-shadow: inset 0 0 12px rgba(0, 0, 0, 0.55);
  transition: border-color 0.3s ease, box-shadow 0.3s ease;
}

.start-stop.is-on .start-inner {
  border-color: rgba(255, 154, 105, 0.85);
  box-shadow:
    inset 0 0 12px rgba(0, 0, 0, 0.55),
    0 0 12px 1px rgba(255, 140, 80, 0.45);
}

.start-stop.is-busy .start-inner {
  border-style: dashed;
  animation: spindle-light-breathe 0.85s ease-in-out infinite;
}

.start-text {
  display: flex;
  align-items: center;
  gap: 3px;
  font-family: var(--font-mono);
  font-size: 6.6px;
  font-weight: 600;
  letter-spacing: 0.12em;
  line-height: 1;
  text-indent: 0.12em;
  color: rgba(242, 231, 213, 0.86);
}

.start-text i {
  font-style: normal;
  color: var(--orange);
  opacity: 0.9;
}

.start-stop.is-on .start-text {
  color: var(--cream-strong);
}

.eject-key {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  width: 84px;
  height: 27px;
  padding: 0;
  border: 1px solid rgba(255, 255, 255, 0.18);
  border-radius: 6px;
  color: rgba(242, 231, 213, 0.78);
  font-family: var(--font-mono);
  font-size: 6.6px;
  font-weight: 600;
  letter-spacing: 0.14em;
  cursor: pointer;
  background: linear-gradient(180deg, #4a4036, #2b241e);
  box-shadow: 0 3px 0 rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.18);
  transition: transform 0.14s ease, box-shadow 0.14s ease, color 0.14s ease;
}

.eject-key:hover:not(:disabled) {
  color: var(--cream-strong);
}

.eject-key:active:not(:disabled) {
  transform: translateY(1px);
  box-shadow: 0 2px 0 rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.14);
}

.eject-key:disabled {
  opacity: 0.45;
  cursor: default;
}

.eject-icon {
  width: 12px;
  height: 10px;
  flex: none;
  fill: currentColor;
}

.pitch-bank {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  width: 52px;
}

.pitch-rail {
  position: relative;
  width: 52px;
  height: 98px;
}

.pitch-sign {
  position: absolute;
  right: 0;
  font-family: var(--font-mono);
  font-size: 7px;
  font-weight: 600;
  line-height: 1;
  color: rgba(28, 22, 16, 0.5);
  pointer-events: none;
}

.pitch-sign.plus {
  top: 0;
}

.pitch-sign.minus {
  bottom: 0;
}

.pitch-input {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 98px;
  height: 24px;
  margin: 0;
  transform: translate(-50%, -50%) rotate(-90deg);
  -webkit-appearance: none;
  appearance: none;
  background: transparent;
  cursor: ew-resize;
}

.pitch-input:disabled {
  opacity: 0.45;
  cursor: default;
}

.pitch-input::-webkit-slider-runnable-track {
  height: 4px;
  border-radius: 2px;
  background: linear-gradient(90deg, #3f3832, #6c6258 50%, #3f3832);
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.6), 0 1px 0 rgba(255, 255, 255, 0.2);
}

.pitch-input::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 16px;
  height: 22px;
  margin-top: -9px;
  border: 1px solid rgba(30, 22, 16, 0.7);
  border-radius: 3px;
  background: linear-gradient(180deg, #f2e9d8, #b9ad99 45%, #8e8373);
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.5), inset 0 1px 0 rgba(255, 255, 255, 0.6);
  cursor: grab;
}

.pitch-input::-moz-range-track {
  height: 4px;
  border-radius: 2px;
  background: linear-gradient(90deg, #3f3832, #6c6258 50%, #3f3832);
  box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.6);
}

.pitch-input::-moz-range-thumb {
  width: 16px;
  height: 22px;
  border: 1px solid rgba(30, 22, 16, 0.7);
  border-radius: 3px;
  background: linear-gradient(180deg, #f2e9d8, #b9ad99 45%, #8e8373);
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.5), inset 0 1px 0 rgba(255, 255, 255, 0.6);
}

.pitch-value {
  font-family: var(--font-mono);
  font-size: 6px;
  font-weight: 600;
  letter-spacing: 0.08em;
  line-height: 1;
  color: rgba(28, 22, 16, 0.62);
}

.panel-code {
  display: flex;
  justify-content: space-between;
  margin-top: 6px;
  font-family: var(--font-mono);
  font-size: 5.4px;
  font-weight: 600;
  letter-spacing: 0.16em;
  color: rgba(28, 22, 16, 0.48);
  flex: none;
  pointer-events: none;
}

/* ---------- paper liner-notes tab ---------- */

.track-tab {
  position: absolute;
  left: 486px;
  top: 372px;
  z-index: 3;
  width: 74px;
  height: 110px;
  padding: 10px 8px 8px 10px;
  border: 0;
  border-radius: 2px 3px 4px 2px;
  color: #33261b;
  text-align: left;
  cursor: pointer;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.35), transparent 34%),
    repeating-linear-gradient(
      180deg,
      transparent 0 13px,
      rgba(72, 50, 30, 0.1) 13px 14px
    ),
    url('/textures/paper.png') center / cover no-repeat,
    #e4d4b8;
  box-shadow:
    0 5px 10px rgba(0, 0, 0, 0.45),
    inset 0 0 0 1px rgba(86, 58, 32, 0.28),
    0 1px 0 rgba(255, 255, 255, 0.55) inset;
  transform: rotate(-1.5deg);
  transform-origin: 50% 100%;
  transition: transform 0.2s ease, box-shadow 0.2s ease, filter 0.2s ease;
}

.track-tab:hover:not(:disabled) {
  transform: translateX(-4px) rotate(-2.1deg) translateY(-1px);
  box-shadow:
    0 9px 15px rgba(0, 0, 0, 0.5),
    inset 0 0 0 1px rgba(86, 58, 32, 0.28),
    0 1px 0 rgba(255, 255, 255, 0.55) inset;
}

.track-tab:active:not(:disabled) {
  transform: translateX(-2px) rotate(-1.7deg);
}

.track-tab:disabled {
  opacity: 0.5;
  cursor: default;
  filter: saturate(0.6);
}

.tab-copy {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.tab-kicker {
  font-family: var(--font-mono);
  font-size: 5.4px;
  font-weight: 600;
  letter-spacing: 0.18em;
  color: rgba(51, 38, 27, 0.56);
}

.tab-title {
  margin-top: 5px;
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 700;
  line-height: 1.18;
  letter-spacing: 0.14em;
  color: #2a1d14;
}

.tab-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
  margin-top: auto;
  font-family: var(--font-mono);
  font-size: 4.8px;
  font-weight: 600;
  letter-spacing: 0.12em;
  color: rgba(51, 38, 27, 0.6);
}

.tab-arrow {
  width: 13px;
  height: 8px;
  flex: none;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.4;
  stroke-linecap: round;
  stroke-linejoin: round;
  transition: transform 0.2s ease;
}

.track-tab:hover:not(:disabled) .tab-arrow {
  transform: translateX(2px);
}

@media (prefers-reduced-motion: reduce) {
  .arm-rotor,
  .arm-front,
  .start-stop,
  .track-tab,
  .speed-key,
  .eject-key {
    transition-duration: 0.01ms;
  }
}
</style>
