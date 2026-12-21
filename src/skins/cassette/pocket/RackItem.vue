<script setup lang="ts">
import { computed } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { SkinRackItemProps } from '../../types';

/**
 * POCKET ONE rack cassette.
 *
 * A purely visual object: the shell handles click / drag gestures. Everything
 * is sized in container units so the same mark works as a 160 px shelf item
 * and as a large drag ghost.
 */
const props = defineProps<SkinRackItemProps>();

const displayTitle = computed(() => props.release.title?.trim() || 'Untitled tape');
const displayArtist = computed(() => props.release.artist?.trim() || 'Unknown artist');
const coverSource = computed(() => props.release.coverUrl || props.release.coverRemote || '');
const trackCount = computed(() => props.release.tracks?.length ?? 0);
const trackMeta = computed(() => {
  const count = trackCount.value;
  return count > 0 ? `${count} TRACK${count === 1 ? '' : 'S'} · HIGH BIAS` : 'HIGH BIAS · TYPE I';
});
</script>

<template>
  <div class="pocket-rack-item" :class="{ 'is-active': active, 'is-ghost': ghost }">
    <div class="rack-shell">
      <span class="rack-lip rack-lip--top" aria-hidden="true"></span>
      <span class="rack-lip rack-lip--bottom" aria-hidden="true"></span>
      <span class="rack-screw rack-screw--tl" aria-hidden="true"></span>
      <span class="rack-screw rack-screw--tr" aria-hidden="true"></span>
      <span class="rack-screw rack-screw--bl" aria-hidden="true"></span>
      <span class="rack-screw rack-screw--br" aria-hidden="true"></span>

      <div class="rack-label">
        <div class="rack-head">
          <span class="rack-side">SIDE A <i aria-hidden="true">·</i> TYPE I</span>
          <span v-if="active" class="rack-loaded"><i aria-hidden="true"></i>LOADED</span>
          <span v-else class="rack-brand">SPINDLE</span>
        </div>
        <div class="rack-main">
          <div class="rack-cover">
            <CoverArt
              :src="coverSource"
              :title="displayTitle"
              :artist="displayArtist"
              subtitle="SIDE A"
            />
          </div>
          <div class="rack-copy">
            <strong class="rack-title">{{ displayTitle }}</strong>
            <span class="rack-artist">{{ displayArtist }}</span>
            <span class="rack-meta">
              <i aria-hidden="true"></i>
              <span>{{ trackMeta }}</span>
            </span>
          </div>
        </div>
      </div>

      <div class="rack-window" aria-hidden="true">
        <span class="rack-reel"></span>
        <span class="rack-gap">
          <span class="rack-gap-mark">SPINDLE</span>
          <span class="rack-gap-sub">C-60 · HIGH BIAS</span>
        </span>
        <span class="rack-reel"></span>
      </div>

      <div class="rack-gloss" aria-hidden="true"></div>
    </div>
  </div>
</template>

<style scoped>
.pocket-rack-item {
  position: relative;
  width: 100%;
  aspect-ratio: 1.6;
  container-type: inline-size;
  user-select: none;
}

.rack-shell {
  position: absolute;
  inset: 0;
  overflow: hidden;
  border-radius: 4.2cqw;
  background:
    radial-gradient(130% 160% at 12% 0%, rgba(160, 215, 252, 0.4), transparent 44%),
    linear-gradient(152deg, #4c90c6 0%, #2e6fa6 30%, #1c4d7b 64%, #12375a 100%);
  box-shadow:
    inset 0 0 0 0.4cqw rgba(236, 245, 252, 0.22),
    inset 0 0 0 0.85cqw rgba(4, 14, 26, 0.5),
    inset 0 0.6cqw 0 rgba(255, 255, 255, 0.1),
    inset 0 -1.6cqw 2.6cqw rgba(0, 0, 0, 0.42),
    0 2.6cqw 4.2cqw rgba(0, 0, 0, 0.4),
    0 0.6cqw 1.2cqw rgba(0, 0, 0, 0.28);
  transition:
    transform 0.18s ease,
    box-shadow 0.18s ease;
}

/* Brushed silver edge rails ------------------------------------------ */

.rack-lip {
  position: absolute;
  left: 0;
  right: 0;
  z-index: 1;
  pointer-events: none;
  background:
    linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.6) 0%,
      rgba(255, 255, 255, 0.05) 30%,
      rgba(0, 0, 0, 0.16) 76%,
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
}

.rack-lip--top {
  top: 0;
  height: 2.6cqw;
  box-shadow: inset 0 -0.2cqw 0 rgba(0, 0, 0, 0.28);
}

.rack-lip--bottom {
  bottom: 0;
  height: 2.5cqw;
  box-shadow: 0 0.2cqw 0.3cqw rgba(0, 0, 0, 0.25);
}

/* Screws -------------------------------------------------------------- */

.rack-screw {
  position: absolute;
  z-index: 5;
  width: 1.7cqw;
  height: 1.7cqw;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f5f7f5, #b8bfc2 45%, #6a7378 100%);
  box-shadow:
    0 0 0 0.22cqw rgba(4, 12, 20, 0.55),
    inset 0 0 0.2cqw rgba(255, 255, 255, 0.6);
}

.rack-screw::after {
  content: '';
  position: absolute;
  left: 30%;
  right: 30%;
  top: 50%;
  height: 0.24cqw;
  border-radius: 0.3cqw;
  background: #2b3338;
  transform: translateY(-50%) rotate(38deg);
}

.rack-screw--tr::after,
.rack-screw--bl::after {
  transform: translateY(-50%) rotate(-28deg);
}

.rack-screw--tl {
  top: 0.45cqw;
  left: 1.5cqw;
}

.rack-screw--tr {
  top: 0.45cqw;
  right: 1.5cqw;
}

.rack-screw--bl {
  bottom: 0.4cqw;
  left: 1.5cqw;
}

.rack-screw--br {
  bottom: 0.4cqw;
  right: 1.5cqw;
}

/* Paper label --------------------------------------------------------- */

.rack-label {
  position: absolute;
  z-index: 3;
  top: 6.2cqw;
  left: 6.4cqw;
  right: 6.4cqw;
  height: 30.6cqw;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border-radius: 1.2cqw;
  color: #261c13;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.18), transparent 45%),
    url('/textures/paper.png') center / cover,
    #e9dcc4;
  box-shadow:
    0 0.6cqw 1.2cqw rgba(0, 0, 0, 0.35),
    inset 0 0 0 0.3cqw rgba(102, 70, 38, 0.14);
  transition: box-shadow 0.18s ease;
}

.rack-head {
  flex: none;
  height: 5.8cqw;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1cqw;
  padding: 0 1.8cqw;
  background: linear-gradient(90deg, #1a3349 0%, #274a66 58%, #1b3750 100%);
  color: rgba(247, 237, 220, 0.88);
  font-family: var(--font-mono);
  font-size: 2.05cqw;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.14em;
  white-space: nowrap;
  overflow: hidden;
}

.rack-side {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.rack-side i {
  font-style: normal;
  opacity: 0.5;
  margin: 0 0.25cqw;
}

.rack-brand {
  flex: none;
  color: rgba(247, 237, 220, 0.58);
  letter-spacing: 0.2em;
}

.rack-loaded {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 0.7cqw;
  color: var(--orange-glow);
  font-weight: 600;
  letter-spacing: 0.16em;
}

.rack-loaded i {
  flex: none;
  width: 1.1cqw;
  height: 1.1cqw;
  border-radius: 50%;
  background: var(--orange-glow);
  box-shadow: 0 0 1.2cqw rgba(255, 154, 105, 0.95);
}

.rack-main {
  flex: 1;
  min-height: 0;
  display: flex;
  align-items: center;
  gap: 2.4cqw;
  padding: 2.1cqw 2.2cqw;
}

.rack-cover {
  flex: none;
  width: 19.4cqw;
  height: 19.4cqw;
  overflow: hidden;
  border-radius: 0.9cqw;
  background: #15110d;
  box-shadow:
    0 0.5cqw 1.1cqw rgba(0, 0, 0, 0.36),
    0 0 0 0.25cqw rgba(40, 26, 14, 0.4);
}

.rack-copy {
  flex: 1;
  min-width: 0;
  height: 19.4cqw;
  display: flex;
  flex-direction: column;
}

.rack-title {
  font-family: var(--font-display);
  font-weight: 600;
  font-size: 5.1cqw;
  line-height: 0.98;
  letter-spacing: -0.02em;
  color: #241a12;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
  text-wrap: balance;
}

.rack-artist {
  margin-top: 0.8cqw;
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 2.15cqw;
  line-height: 1.15;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: #5d4834;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.rack-meta {
  margin-top: auto;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 0.8cqw;
  font-family: var(--font-mono);
  font-size: 1.95cqw;
  line-height: 1.1;
  letter-spacing: 0.08em;
  color: #6a523b;
}

.rack-meta > i {
  flex: none;
  width: 0;
  height: 0;
  border-top: 0.85cqw solid transparent;
  border-bottom: 0.85cqw solid transparent;
  border-left: 1.3cqw solid var(--orange);
}

.rack-meta > span {
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

/* Tape window and reels ---------------------------------------------- */

.rack-window {
  position: absolute;
  z-index: 2;
  top: 38.8cqw;
  left: 9.2cqw;
  right: 9.2cqw;
  height: 20.2cqw;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.8cqw;
  padding: 0 2cqw;
  overflow: hidden;
  border-radius: 3cqw;
  background:
    radial-gradient(ellipse at 50% 40%, rgba(95, 76, 55, 0.42), transparent 62%),
    #0c1118;
  box-shadow:
    inset 0 0.7cqw 1.6cqw rgba(0, 0, 0, 0.75),
    inset 0 -0.2cqw 0 rgba(255, 255, 255, 0.08),
    0 0.2cqw 0 rgba(255, 255, 255, 0.12);
}

.rack-reel {
  position: relative;
  flex: none;
  width: 17.2cqw;
  aspect-ratio: 1;
  overflow: hidden;
  border-radius: 50%;
  background: repeating-radial-gradient(
    circle at 50% 50%,
    #2f1f14 0 0.35cqw,
    #3e291a 0.35cqw 0.7cqw,
    #21140d 0.7cqw 1cqw
  );
  box-shadow:
    inset 0 0 1.4cqw rgba(0, 0, 0, 0.7),
    0 0 0 0.28cqw rgba(200, 225, 245, 0.16);
}

.rack-reel::before {
  content: '';
  position: absolute;
  inset: 27%;
  border-radius: 50%;
  background:
    radial-gradient(
      circle at 50% 50%,
      #0a0705 0 24%,
      #e9dfcb 24% 40%,
      #a8967a 40% 48%,
      transparent 48%
    ),
    repeating-conic-gradient(from 0deg, #ebe0cb 0deg 18deg, #1b120c 18deg 36deg);
  box-shadow:
    0 0 0 0.25cqw rgba(10, 7, 4, 0.75),
    0 0.4cqw 0.6cqw rgba(0, 0, 0, 0.5);
}

.rack-reel::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  pointer-events: none;
  background: conic-gradient(
    from 25deg,
    transparent 0deg 44deg,
    rgba(255, 226, 196, 0.18) 58deg,
    transparent 86deg,
    transparent 205deg,
    rgba(255, 226, 196, 0.1) 236deg,
    transparent 268deg
  );
}

.rack-gap {
  flex: 1;
  min-width: 0;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.8cqw;
  text-align: center;
}

.rack-gap-mark {
  font-family: var(--font-mono);
  font-size: 1.9cqw;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.2em;
  color: rgba(232, 220, 200, 0.42);
}

.rack-gap-sub {
  font-family: var(--font-mono);
  font-size: 1.65cqw;
  line-height: 1;
  letter-spacing: 0.12em;
  color: rgba(232, 220, 200, 0.28);
}

/* Gloss, hover, loaded and ghost variants ----------------------------- */

.rack-gloss {
  position: absolute;
  inset: 0;
  z-index: 6;
  border-radius: inherit;
  pointer-events: none;
  background:
    linear-gradient(
      118deg,
      rgba(255, 255, 255, 0.18) 0%,
      transparent 22%,
      transparent 72%,
      rgba(0, 0, 0, 0.16)
    ),
    linear-gradient(to bottom, rgba(255, 255, 255, 0.05), transparent 30%);
  mix-blend-mode: soft-light;
}

.pocket-rack-item.is-active .rack-label {
  box-shadow:
    0 0.6cqw 1.2cqw rgba(0, 0, 0, 0.35),
    0 0 1.3cqw rgba(255, 154, 105, 0.3),
    inset 0 0 0 0.3cqw rgba(102, 70, 38, 0.14);
}

.rack:not(.is-ghost):hover .rack-shell {
  transform: translateY(-0.9cqw) rotate(-0.25deg);
  box-shadow:
    inset 0 0 0 0.4cqw rgba(236, 245, 252, 0.26),
    inset 0 0 0 0.85cqw rgba(4, 14, 26, 0.5),
    inset 0 0.6cqw 0 rgba(255, 255, 255, 0.14),
    inset 0 -1.6cqw 2.6cqw rgba(0, 0, 0, 0.42),
    0 3.6cqw 5.4cqw rgba(0, 0, 0, 0.48),
    0 0.8cqw 1.4cqw rgba(0, 0, 0, 0.3);
}

.rack:not(.is-ghost):hover .rack-label {
  box-shadow:
    0 0.9cqw 1.6cqw rgba(0, 0, 0, 0.4),
    inset 0 0 0 0.3cqw rgba(102, 70, 38, 0.14);
}

.pocket-rack-item.is-ghost {
  pointer-events: none;
  filter: drop-shadow(0 2.4cqw 3.2cqw rgba(0, 0, 0, 0.42));
}

.pocket-rack-item.is-ghost .rack-shell {
  transition: none;
  box-shadow:
    inset 0 0 0 0.4cqw rgba(236, 245, 252, 0.24),
    inset 0 0 0 0.85cqw rgba(4, 14, 26, 0.5),
    inset 0 0.6cqw 0 rgba(255, 255, 255, 0.1),
    inset 0 -1.6cqw 2.6cqw rgba(0, 0, 0, 0.42),
    0 4.6cqw 6.4cqw rgba(0, 0, 0, 0.52),
    0 1.2cqw 2.4cqw rgba(0, 0, 0, 0.38);
}

.pocket-rack-item.is-ghost .rack-label {
  transition: none;
  box-shadow:
    0 0.9cqw 1.8cqw rgba(0, 0, 0, 0.42),
    inset 0 0 0 0.3cqw rgba(102, 70, 38, 0.14);
}
</style>
