<script setup lang="ts">
import { computed } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { SkinRackItemProps } from '../../types';

/**
 * CLASSIC CASSETTE shelf item.
 *
 * A purely visual compact cassette: no buttons and no interaction of its own.
 * The shell handles click / drag gestures. Every measurement is expressed in
 * container units, so the same cassette reads correctly as a ~130 px shelf item
 * and as a larger drag ghost.
 */
const props = defineProps<SkinRackItemProps>();

const releaseTitle = computed(() => props.release.title?.trim() || 'Untitled tape');
const releaseArtist = computed(() => props.release.artist?.trim() || 'Unknown artist');
const coverSource = computed(() => props.release.coverUrl || props.release.coverRemote || '');
const trackCount = computed(() => Math.max(0, props.release.tracks?.length ?? 0));
const trackMeta = computed(() => {
  if (trackCount.value <= 0) return 'TYPE I';
  return `${trackCount.value} TRACK${trackCount.value === 1 ? '' : 'S'}`;
});
</script>

<template>
  <div class="classic-rack-item" :class="{ 'is-active': active, 'is-ghost': ghost }">
    <div class="rack-stage">
      <div class="rack-shell">
        <span class="rack-screw rack-screw--tl" aria-hidden="true"></span>
        <span class="rack-screw rack-screw--tr" aria-hidden="true"></span>
        <span class="rack-screw rack-screw--bl" aria-hidden="true"></span>
        <span class="rack-screw rack-screw--br" aria-hidden="true"></span>

        <div class="rack-label">
          <div class="rack-label-head" aria-hidden="true">
            <span>SIDE A</span>
            <span>{{ trackMeta }}</span>
          </div>
          <div class="rack-label-main">
            <div class="rack-cover">
              <CoverArt
                :src="coverSource"
                :title="releaseTitle"
                :artist="releaseArtist"
                subtitle="SIDE A"
              />
            </div>
            <div class="rack-copy">
              <strong class="rack-title" :title="releaseTitle">{{ releaseTitle }}</strong>
              <span class="rack-artist">{{ releaseArtist }}</span>
            </div>
          </div>
        </div>

        <div class="rack-reel-window" aria-hidden="true">
          <span class="rack-reel rack-reel--left">
            <span class="rack-reel-pack"></span>
            <span class="rack-reel-hub"></span>
          </span>
          <span class="rack-reel rack-reel--right">
            <span class="rack-reel-pack"></span>
            <span class="rack-reel-hub"></span>
          </span>
        </div>

        <span class="rack-gloss" aria-hidden="true"></span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.classic-rack-item {
  position: relative;
  width: 100%;
  aspect-ratio: 1.58;
  user-select: none;
}

.rack-stage {
  position: absolute;
  inset: 0;
  container-type: inline-size;
}

.rack-shell {
  --rack-ring: 0 0 0 0 rgba(0, 0, 0, 0);
  --rack-cast:
    0 2.1cqw 3.4cqw rgba(0, 0, 0, 0.42),
    0 0.5cqw 1.2cqw rgba(0, 0, 0, 0.3);
  position: absolute;
  inset: 0;
  overflow: hidden;
  border-radius: 4.4cqw 4.4cqw 6.4cqw 6.4cqw / 3.6cqw 3.6cqw 7.6cqw 7.6cqw;
  background:
    linear-gradient(
      140deg,
      rgba(255, 255, 255, 0.18) 0%,
      transparent 27%,
      transparent 72%,
      rgba(0, 0, 0, 0.32) 100%
    ),
    linear-gradient(160deg, #4b545c 0%, #2c3238 40%, #191e23 70%, #0e1114 100%);
  box-shadow:
    var(--rack-ring),
    inset 0 0.3cqw 0 rgba(255, 255, 255, 0.2),
    inset 0 0 0 0.35cqw rgba(255, 255, 255, 0.09),
    inset 0 0 0 0.9cqw rgba(0, 0, 0, 0.26),
    inset 0 -0.8cqw 1.6cqw rgba(0, 0, 0, 0.42),
    var(--rack-cast);
  transition:
    transform 0.18s ease,
    box-shadow 0.18s ease;
}

.rack-shell::before {
  content: '';
  position: absolute;
  z-index: 1;
  inset: 0;
  border-radius: inherit;
  background: url('/textures/brushed.png') center / cover;
  opacity: 0.5;
  mix-blend-mode: soft-light;
  pointer-events: none;
}

.rack-shell::after {
  content: '';
  position: absolute;
  z-index: 6;
  inset: 1.6cqw;
  border-radius: 2.8cqw;
  box-shadow:
    inset 0 0 0 0.22cqw rgba(255, 255, 255, 0.09),
    inset 0 0.6cqw 1.2cqw rgba(0, 0, 0, 0.34);
  pointer-events: none;
}

/* Screws -------------------------------------------------------------- */

.rack-screw {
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

.rack-screw::after {
  content: '';
  position: absolute;
  top: 50%;
  right: 20%;
  left: 20%;
  height: 0.15cqw;
  background: #222b31;
  transform: translateY(-50%) rotate(34deg);
}

.rack-screw--tl {
  top: 1.7cqw;
  left: 2.5cqw;
}

.rack-screw--tr {
  top: 1.7cqw;
  right: 2.5cqw;
}

.rack-screw--tr::after,
.rack-screw--bl::after {
  transform: translateY(-50%) rotate(-30deg);
}

.rack-screw--bl {
  bottom: 1.6cqw;
  left: 2.7cqw;
}

.rack-screw--br {
  right: 2.7cqw;
  bottom: 1.6cqw;
}

/* Paper label --------------------------------------------------------- */

.rack-label {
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

.rack-label-head {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: space-between;
  gap: 1cqw;
  height: 6.2cqw;
  padding: 0 2.2cqw;
  overflow: hidden;
  background: linear-gradient(90deg, #17344e 0%, #265474 55%, #1a3d5a 100%);
  color: rgba(248, 238, 223, 0.92);
  font-family: var(--font-mono);
  font-size: 2.15cqw;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.14em;
  white-space: nowrap;
  box-shadow: inset 0 -0.3cqw 0 rgba(255, 154, 105, 0.5);
  transition: background 0.18s ease;
}

.rack-label-head > span {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.rack-label-main {
  display: flex;
  flex: 1;
  gap: 2.6cqw;
  min-height: 0;
  align-items: flex-start;
  padding: 1.9cqw 2.2cqw 1.4cqw;
}

.rack-cover {
  flex: none;
  width: 19.2cqw;
  height: 19.2cqw;
  overflow: hidden;
  border-radius: 0.7cqw;
  background: #17120e;
  box-shadow:
    0 0.5cqw 1cqw rgba(0, 0, 0, 0.36),
    0 0 0 0.22cqw rgba(48, 32, 18, 0.42);
}

/* These covers are thumbnails; keep CoverArt's fallback graphic-only. */
.rack-cover :deep(.cover-fallback .fallback-copy),
.rack-cover :deep(.cover-fallback .fallback-subtitle) {
  display: none;
}

.rack-copy {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 0.9cqw;
  min-width: 0;
}

.rack-title {
  display: -webkit-box;
  overflow: hidden;
  color: #221810;
  font-family: var(--font-display);
  font-size: 6.1cqw;
  font-weight: 600;
  line-height: 1.02;
  letter-spacing: -0.015em;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  text-wrap: balance;
}

.rack-artist {
  overflow: hidden;
  color: #5d4834;
  font-family: var(--font-mono);
  font-size: 2.3cqw;
  line-height: 1.15;
  letter-spacing: 0.07em;
  text-transform: uppercase;
  white-space: nowrap;
  text-overflow: ellipsis;
}

/* Reels --------------------------------------------------------------- */

.rack-reel-window {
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

.rack-reel {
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

.rack-reel-pack {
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
}

.rack-reel-pack::after {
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

.rack-reel--left .rack-reel-pack {
  --pack: 86%;
}

.rack-reel--right .rack-reel-pack {
  --pack: 58%;
}

.rack-reel-hub {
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

.rack-gloss {
  position: absolute;
  z-index: 5;
  inset: 0;
  border-radius: inherit;
  background: linear-gradient(
    112deg,
    rgba(255, 255, 255, 0.14) 0%,
    transparent 22%,
    transparent 78%,
    rgba(0, 0, 0, 0.16) 100%
  );
  mix-blend-mode: soft-light;
  pointer-events: none;
}

/* Shelf states -------------------------------------------------------- */

.classic-rack-item:not(.is-ghost):hover .rack-shell {
  transform: translateY(-0.9cqw) rotate(-0.3deg);
}

.classic-rack-item.is-active .rack-shell {
  --rack-ring:
    0 0 0 0.34cqw rgba(255, 154, 105, 0.86),
    0 0 2.4cqw rgba(255, 154, 105, 0.28);
}

.classic-rack-item.is-active .rack-label-head {
  background: linear-gradient(90deg, #1c3b56 0%, #2d6084 55%, #1e4564 100%);
  box-shadow: inset 0 -0.3cqw 0 rgba(255, 154, 105, 0.82);
}

.classic-rack-item.is-ghost {
  pointer-events: none;
}

.classic-rack-item.is-ghost .rack-shell {
  --rack-cast:
    0 4.4cqw 5.4cqw rgba(0, 0, 0, 0.5),
    0 1cqw 2.2cqw rgba(0, 0, 0, 0.38);
  transition: none;
}

.classic-rack-item.is-ghost .rack-label-head {
  transition: none;
}

@media (prefers-reduced-motion: reduce) {
  .rack-shell,
  .rack-label-head {
    transition: none;
  }
}
</style>
