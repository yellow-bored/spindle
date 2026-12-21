<script setup lang="ts">
import { computed } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { Release, Track } from '../../../core/types';

const props = withDefaults(
  defineProps<{
    release: Release;
    track?: Track | null;
    trackIndex?: number;
    angleLeft?: number;
    angleRight?: number;
    theme?: 'field' | 'studio';
  }>(),
  { track: null, trackIndex: 0, angleLeft: 0, angleRight: 0, theme: 'field' },
);

const trackLine = computed(() => {
  if (props.track) {
    return `A${props.trackIndex + 1} · ${props.track.title}`;
  }
  return `${props.release.tracks.length} ${props.release.tracks.length === 1 ? 'TRACK' : 'TRACKS'}`;
});
const labelCode = computed(() => (props.theme === 'studio' ? 'STUDIO 77' : 'K7 · TYPE I'));
const shellMark = computed(() => (props.theme === 'studio' ? 'STUDIO' : 'SPINDLE'));
</script>

<template>
  <div
    class="field-cassette"
    :class="{ 'theme-studio': theme === 'studio' }"
    :style="{ '--reel-left': `${angleLeft}deg`, '--reel-right': `${angleRight}deg` }"
  >
    <div class="shell">
      <div class="shell-gloss" aria-hidden="true"></div>
      <span class="screw screw-tl" aria-hidden="true"></span>
      <span class="screw screw-tr" aria-hidden="true"></span>
      <span class="screw screw-bl" aria-hidden="true"></span>
      <span class="screw screw-br" aria-hidden="true"></span>

      <div class="label">
        <div class="label-art">
          <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
        </div>
        <div class="label-copy">
          <div class="label-topline">
            <span>SIDE A</span>
            <span class="label-code">{{ labelCode }}</span>
          </div>
          <strong class="label-title">{{ release.title }}</strong>
          <span class="label-artist">{{ release.artist }}</span>
          <span class="label-track">{{ trackLine }}</span>
        </div>
      </div>

      <div class="tape-window">
        <div class="reel">
          <div class="reel-spin" :style="{ transform: `rotate(${angleLeft}deg)` }">
            <i v-for="n in 6" :key="`l-${n}`" class="spoke" :style="{ transform: `rotate(${n * 60}deg)` }"></i>
          </div>
          <span class="reel-hub"></span>
        </div>
        <div class="window-gap" aria-hidden="true"></div>
        <div class="reel">
          <div class="reel-spin" :style="{ transform: `rotate(${angleRight}deg)` }">
            <i v-for="n in 6" :key="`r-${n}`" class="spoke" :style="{ transform: `rotate(${n * 60}deg)` }"></i>
          </div>
          <span class="reel-hub"></span>
        </div>
        <span class="window-sheen" aria-hidden="true"></span>
      </div>

      <div class="head-cutout" aria-hidden="true"></div>
      <div class="shell-mark" aria-hidden="true">{{ shellMark }}</div>
    </div>
  </div>
</template>

<style scoped>
.field-cassette {
  width: 100%;
  aspect-ratio: 1.58;
  container-type: inline-size;
  position: relative;
}

.shell {
  position: absolute;
  inset: 0;
  overflow: hidden;
  border-radius: 3.7cqw;
  background:
    radial-gradient(120% 150% at 12% 0%, rgba(255, 255, 255, 0.18), transparent 40%),
    linear-gradient(140deg, #3d3329 0%, #201811 32%, #17110d 63%, #2c2118 100%);
  border: 0.5cqw solid rgba(242, 231, 213, 0.13);
  box-shadow:
    inset 0 0.6cqw 0 rgba(255, 255, 255, 0.1),
    inset 0 -1.2cqw 2.4cqw rgba(0, 0, 0, 0.48),
    0 2.8cqw 4.5cqw rgba(0, 0, 0, 0.38);
}

.shell-gloss {
  position: absolute;
  inset: 0;
  pointer-events: none;
  z-index: 6;
  border-radius: inherit;
  background:
    linear-gradient(116deg, rgba(255, 255, 255, 0.14), transparent 22%, transparent 72%, rgba(0, 0, 0, 0.15)),
    linear-gradient(to bottom, rgba(255, 255, 255, 0.04), transparent 32%);
  mix-blend-mode: soft-light;
}

.screw {
  position: absolute;
  z-index: 5;
  width: 1.7cqw;
  height: 1.7cqw;
  border-radius: 50%;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.48), rgba(0, 0, 0, 0.6)),
    radial-gradient(circle, #8d7a61 0 35%, #31261c 40% 100%);
  box-shadow: inset 0 0 0 0.3cqw rgba(0, 0, 0, 0.22);
}

.screw-tl {
  top: 3.7%;
  left: 5.2%;
}

.screw-tr {
  top: 3.7%;
  right: 5.2%;
}

.screw-bl {
  bottom: 7%;
  left: 5.2%;
}

.screw-br {
  right: 5.2%;
  bottom: 7%;
}

.label {
  position: absolute;
  z-index: 2;
  top: 8.5%;
  left: 7.6%;
  right: 7.6%;
  height: 52%;
  display: flex;
  gap: 2.6cqw;
  padding: 2.3cqw;
  overflow: hidden;
  border-radius: 1.5cqw;
  color: #2d2117;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.2), transparent 40%),
    url('/textures/paper.png') center / cover,
    #eee2cc;
  box-shadow:
    inset 0 0 0 0.35cqw rgba(102, 70, 38, 0.13),
    inset 0 -1.2cqw 1.6cqw rgba(101, 74, 43, 0.16),
    0 0.5cqw 0.9cqw rgba(0, 0, 0, 0.3);
}

.label-art {
  width: 33%;
  flex: none;
  aspect-ratio: 1;
  align-self: center;
  overflow: hidden;
  border-radius: 1.1cqw;
  box-shadow: 0 0.6cqw 1.2cqw rgba(0, 0, 0, 0.28);
}

.label-copy {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
  padding-top: 0.4cqw;
}

.label-topline {
  display: flex;
  justify-content: space-between;
  gap: 1cqw;
  font-family: var(--font-mono);
  font-size: 1.65cqw;
  letter-spacing: 0.12em;
  opacity: 0.6;
}

.label-code {
  white-space: nowrap;
}

.label-title {
  margin-top: 1.2cqw;
  font-family: var(--font-display);
  font-size: 5.8cqw;
  font-weight: 600;
  line-height: 0.95;
  letter-spacing: -0.03em;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
  text-wrap: balance;
}

.label-artist {
  margin-top: 1.4cqw;
  font-family: var(--font-mono);
  font-size: 2.15cqw;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  opacity: 0.76;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.label-track {
  margin-top: auto;
  font-family: var(--font-mono);
  font-size: 1.8cqw;
  letter-spacing: 0.01em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  opacity: 0.72;
}

.tape-window {
  position: absolute;
  z-index: 2;
  top: 64.8%;
  left: 13.5%;
  right: 13.5%;
  height: 24.5%;
  display: flex;
  align-items: center;
  justify-content: space-around;
  padding: 0 7%;
  overflow: hidden;
  border-radius: 2.1cqw;
  background:
    radial-gradient(ellipse at 50% 40%, rgba(95, 76, 55, 0.5), transparent 60%),
    #1a130e;
  box-shadow:
    inset 0 0.8cqw 1.8cqw rgba(0, 0, 0, 0.65),
    inset 0 -0.25cqw 0 rgba(255, 255, 255, 0.08),
    0 0.2cqw 0 rgba(255, 255, 255, 0.09);
}

.reel {
  position: relative;
  width: 22%;
  aspect-ratio: 1;
  flex: none;
  border-radius: 50%;
  background:
    radial-gradient(circle at 50% 50%, #d8c7a7 0 12%, #302419 13% 20%, #6d5d47 21% 31%, #2a2017 32% 64%, #17110d 65% 100%);
  box-shadow:
    0 0 0 0.35cqw rgba(255, 255, 255, 0.09),
    inset 0 0 1.4cqw rgba(0, 0, 0, 0.65);
}

.reel-spin {
  position: absolute;
  inset: 20%;
  border-radius: 50%;
  background: transparent;
}

.spoke {
  position: absolute;
  top: 48%;
  left: 50%;
  width: 44%;
  height: 1.4cqw;
  margin-left: 0%;
  transform-origin: 0 50%;
  border-radius: 1cqw;
  background: rgba(239, 226, 202, 0.72);
  box-shadow: 0 0 0.5cqw rgba(0, 0, 0, 0.3);
}

.reel-hub {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 19%;
  aspect-ratio: 1;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background: #17100e;
  box-shadow: inset 0 0 0 0.35cqw rgba(242, 231, 213, 0.3);
}

.window-gap {
  width: 28%;
  height: 34%;
  border-radius: 1cqw;
  background:
    linear-gradient(90deg, transparent, rgba(0, 0, 0, 0.26) 48%, transparent 52%),
    linear-gradient(180deg, rgba(112, 88, 61, 0.32), rgba(20, 14, 10, 0.32));
  box-shadow: inset 0 0 1.8cqw rgba(0, 0, 0, 0.55);
}

.window-sheen {
  position: absolute;
  inset: 0;
  pointer-events: none;
  border-radius: inherit;
  background: linear-gradient(110deg, rgba(255, 255, 255, 0.13), transparent 28%, transparent 73%, rgba(0, 0, 0, 0.18));
}

.head-cutout {
  position: absolute;
  left: 29%;
  right: 29%;
  bottom: 3.2%;
  height: 4%;
  z-index: 3;
  background: linear-gradient(180deg, rgba(6, 4, 3, 0.85), rgba(32, 23, 16, 0.92));
  clip-path: polygon(9% 0, 91% 0, 100% 100%, 0 100%);
  box-shadow: inset 0 0.4cqw 0.8cqw rgba(0, 0, 0, 0.4);
}

.shell-mark {
  position: absolute;
  z-index: 4;
  left: 7.6%;
  bottom: 7.9%;
  font-family: var(--font-mono);
  font-size: 1.75cqw;
  letter-spacing: 0.17em;
  color: rgba(242, 231, 213, 0.3);
}

.shell-mark::before {
  content: '';
  display: inline-block;
  width: 0.7cqw;
  height: 0.7cqw;
  margin-right: 0.7cqw;
  border-radius: 50%;
  background: var(--orange);
  opacity: 0.8;
}

.field-cassette.theme-studio .shell {
  background:
    radial-gradient(120% 150% at 12% 0%, rgba(255, 255, 255, 0.15), transparent 38%),
    linear-gradient(140deg, #3c3a36 0%, #1e1d1b 32%, #11100f 63%, #29241f 100%);
  border-color: rgba(230, 211, 178, 0.2);
}

.field-cassette.theme-studio .shell-mark::before {
  background: var(--brass);
}

.field-cassette.theme-studio .label {
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.25), transparent 40%),
    url('/textures/paper.png') center / cover,
    #f0e6d2;
}

.field-cassette.theme-studio .label-art {
  box-shadow: 0 0.6cqw 1.2cqw rgba(0, 0, 0, 0.36);
}

.field-cassette.theme-studio .label-topline {
  color: rgba(56, 39, 24, 0.7);
}

.field-cassette.theme-studio .tape-window {
  background:
    radial-gradient(ellipse at 50% 40%, rgba(97, 77, 55, 0.5), transparent 60%),
    #15110d;
}

.field-cassette.theme-studio .shell-gloss {
  background:
    linear-gradient(116deg, rgba(255, 255, 255, 0.17), transparent 22%, transparent 72%, rgba(0, 0, 0, 0.2)),
    linear-gradient(to bottom, rgba(255, 255, 255, 0.04), transparent 32%);
}
</style>
