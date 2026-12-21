<script setup lang="ts">
import { computed } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import { coverPalette } from '../../../core/palette';
import type { Release } from '../../../core/types';

const props = withDefaults(
  defineProps<{
    release: Release;
    active?: boolean;
    ghost?: boolean;
  }>(),
  { active: false, ghost: false },
);

const title = computed(() => props.release.title.trim() || 'Untitled record');
const artist = computed(() => props.release.artist.trim() || 'Unknown artist');
const palette = computed(() => coverPalette(props.release.title, props.release.artist));
const trackCount = computed(() => props.release.tracks.length);
const sleeveStyle = computed(() => ({
  '--sleeve-accent': palette.value.accent,
  '--sleeve-ink': palette.value.ink,
  '--sleeve-glow': palette.value.glow,
}));
</script>

<template>
  <div class="vinyl-rack-item" :class="{ 'is-active': active, 'is-ghost': ghost }">
    <div class="record" aria-hidden="true">
      <div class="record-grooves"></div>
      <div class="record-sheen"></div>
      <div class="record-label">
        <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
        <span class="record-hole"></span>
      </div>
    </div>

    <div class="sleeve" :style="sleeveStyle">
      <div class="sleeve-cover">
        <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
      </div>
      <div class="sleeve-spine">
        <span class="spine-brand">SPINDLE</span>
        <strong class="spine-title">{{ title }}</strong>
        <span class="spine-artist">{{ artist }}</span>
      </div>
      <span class="sleeve-edge" aria-hidden="true"></span>
      <span class="sleeve-sheen" aria-hidden="true"></span>
      <span class="sleeve-wear sleeve-wear-a" aria-hidden="true"></span>
      <span class="sleeve-wear sleeve-wear-b" aria-hidden="true"></span>
      <span class="sleeve-print" aria-hidden="true">33⅓ RPM · STEREO · {{ trackCount }} TRACK{{ trackCount === 1 ? '' : 'S' }}</span>
    </div>

    <div class="sleeve-shadow" aria-hidden="true"></div>
    <span v-if="active" class="vinyl-on-platter">
      <i aria-hidden="true"></i>
      ON PLATTER
    </span>
  </div>
</template>

<style scoped>
.vinyl-rack-item {
  position: relative;
  width: 100%;
  aspect-ratio: 1.08;
  container-type: inline-size;
  filter: drop-shadow(0 10px 8px rgba(0, 0, 0, 0.32));
  transition: filter 180ms ease, transform 180ms ease;
}

.vinyl-rack-item.is-active {
  filter: drop-shadow(0 11px 10px rgba(0, 0, 0, 0.32)) drop-shadow(0 0 14px rgba(230, 91, 51, 0.22));
}

.vinyl-rack-item.is-ghost {
  transform: rotate(-2.4deg) scale(1.03);
  filter: drop-shadow(0 28px 24px rgba(0, 0, 0, 0.45));
}

.sleeve {
  position: absolute;
  z-index: 2;
  left: 0;
  top: 12.5%;
  width: 86%;
  aspect-ratio: 1;
  overflow: hidden;
  border-radius: 1.2cqw;
  color: var(--sleeve-ink);
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.16), transparent 30%, transparent 78%, rgba(0, 0, 0, 0.22)),
    url('/textures/paper.png') center / cover,
    #d7c4a4;
  box-shadow:
    0 1.6cqw 3.2cqw rgba(0, 0, 0, 0.38),
    0 0.2cqw 0.4cqw rgba(0, 0, 0, 0.35),
    inset 0 0 0 0.25cqw rgba(255, 255, 255, 0.14);
}

.sleeve-cover {
  position: absolute;
  top: 4.4%;
  right: 4.4%;
  bottom: 4.4%;
  left: 14%;
  overflow: hidden;
  background: #1b1511;
  box-shadow: 0 0.5cqw 1cqw rgba(0, 0, 0, 0.28);
}

.sleeve-cover :deep(.cover-art) {
  width: 100%;
  height: 100%;
}

.sleeve-spine {
  position: absolute;
  top: 0;
  bottom: 0;
  left: 0;
  z-index: 3;
  width: 11.7%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  padding: 4% 0 6%;
  color: var(--sleeve-ink);
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.12), transparent 18%, transparent 82%, rgba(0, 0, 0, 0.2)),
    var(--sleeve-accent);
  box-shadow: inset -0.35cqw 0 rgba(0, 0, 0, 0.18), 0.4cqw 0 0.7cqw rgba(0, 0, 0, 0.24);
  text-shadow: 0 0.1cqw 0.1cqw rgba(0, 0, 0, 0.35);
}

.spine-brand {
  font-family: var(--font-mono);
  font-size: 1.15cqw;
  letter-spacing: 0.16em;
  writing-mode: vertical-rl;
  opacity: 0.8;
}

.spine-title {
  font-family: var(--font-display);
  font-size: 2.35cqw;
  font-weight: 600;
  line-height: 1;
  writing-mode: vertical-rl;
  text-orientation: mixed;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-height: 55%;
}

.spine-artist {
  font-family: var(--font-mono);
  font-size: 1.15cqw;
  letter-spacing: 0.05em;
  writing-mode: vertical-rl;
  opacity: 0.72;
  max-height: 26%;
  overflow: hidden;
  white-space: nowrap;
}

.sleeve-edge {
  position: absolute;
  z-index: 4;
  top: 0;
  bottom: 0;
  right: 0;
  width: 1.6%;
  background: linear-gradient(90deg, rgba(255, 255, 255, 0.15), rgba(35, 22, 13, 0.55));
  box-shadow: -0.2cqw 0 0.5cqw rgba(0, 0, 0, 0.2);
}

.sleeve-sheen {
  position: absolute;
  z-index: 5;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(112deg, rgba(255, 255, 255, 0.14), transparent 24%, transparent 70%, rgba(0, 0, 0, 0.15)),
    linear-gradient(to bottom, rgba(255, 255, 255, 0.05), transparent 20%);
  mix-blend-mode: soft-light;
}

.sleeve-wear {
  position: absolute;
  z-index: 6;
  width: 1.2cqw;
  height: 1.2cqw;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #fff5df, rgba(95, 68, 40, 0.3));
  opacity: 0.45;
}

.sleeve-wear-a {
  top: 4%;
  right: 6%;
}

.sleeve-wear-b {
  bottom: 5%;
  right: 6%;
}

.sleeve-print {
  position: absolute;
  z-index: 6;
  right: 6%;
  bottom: 1.4%;
  color: rgba(33, 22, 13, 0.5);
  font-family: var(--font-mono);
  font-size: 0.85cqw;
  letter-spacing: 0.05em;
  text-align: right;
}

.record {
  position: absolute;
  z-index: 1;
  top: 0;
  right: 0;
  width: 84%;
  aspect-ratio: 1;
  border-radius: 50%;
  overflow: hidden;
  background:
    radial-gradient(circle at 50% 50%, transparent 0 30%, rgba(255, 255, 255, 0.035) 31% 32%, transparent 33% 100%),
    radial-gradient(circle at 30% 28%, #2e2a25, #11100e 38%, #191613 58%, #0c0b0a 100%);
  box-shadow:
    0 1.6cqw 3cqw rgba(0, 0, 0, 0.4),
    inset 0 0 0 0.25cqw rgba(255, 255, 255, 0.08),
    inset 0 0 3cqw rgba(0, 0, 0, 0.65);
}

.record-grooves {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: url('/textures/vinyl-grooves.png') center / cover;
  opacity: 0.88;
  mix-blend-mode: screen;
  pointer-events: none;
}

.record::before {
  content: '';
  position: absolute;
  inset: 6%;
  border-radius: 50%;
  background: repeating-radial-gradient(circle at 50% 50%, transparent 0 2.2px, rgba(242, 231, 213, 0.05) 2.2px 2.6px);
  opacity: 0.8;
}

.record-sheen {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: conic-gradient(from 320deg, transparent 0 26%, rgba(255, 241, 217, 0.16) 32%, transparent 39% 72%, rgba(255, 241, 217, 0.07) 79%, transparent 86%);
  filter: blur(0.4px);
  mix-blend-mode: screen;
}

.record-label {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 31%;
  aspect-ratio: 1;
  transform: translate(-50%, -50%);
  overflow: hidden;
  border-radius: 50%;
  background: var(--sleeve-accent, #d9b27a);
  box-shadow:
    0 0 0 0.35cqw rgba(25, 18, 13, 0.5),
    0 0 0 0.55cqw rgba(235, 212, 170, 0.25),
    inset 0 0 1.2cqw rgba(0, 0, 0, 0.35);
}

.record-label :deep(.cover-art) {
  width: 100%;
  height: 100%;
  border-radius: 50%;
  transform: scale(1.35);
}

.record-label :deep(.cover-art .cover-fallback) {
  border-radius: 50%;
}

.record-hole {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 11%;
  aspect-ratio: 1;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background: #14100d;
  box-shadow: 0 0 0 0.25cqw rgba(242, 231, 213, 0.45);
}

.sleeve-shadow {
  position: absolute;
  z-index: 0;
  left: 8%;
  right: 8%;
  bottom: 2%;
  height: 15%;
  border-radius: 50%;
  background: rgba(0, 0, 0, 0.42);
  filter: blur(1.2cqw);
}

.vinyl-on-platter {
  position: absolute;
  z-index: 8;
  top: 7%;
  right: 1.5%;
  display: inline-flex;
  align-items: center;
  gap: 0.6cqw;
  padding: 0.7cqw 1cqw 0.6cqw;
  color: #1c110a;
  background: var(--orange);
  border-radius: 0.4cqw;
  box-shadow: 0 0.4cqw 0.8cqw rgba(0, 0, 0, 0.35);
  font-family: var(--font-mono);
  font-size: 0.9cqw;
  font-weight: 600;
  letter-spacing: 0.1em;
  pointer-events: none;
}

.vinyl-on-platter i {
  width: 0.6cqw;
  height: 0.6cqw;
  border-radius: 50%;
  background: #2a1308;
}
</style>
