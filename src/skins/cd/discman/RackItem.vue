<script setup lang="ts">
/**
 * Discman One's shelf object: a CD in a clear jewel case with a printed spine,
 * hinge tabs, booklet edge and a "LOADED" tag for the disc currently in the deck.
 * Purely visual — the shell owns hover/click/drag behaviour.
 */
import { computed } from 'vue';
import type { CSSProperties } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import { coverPalette } from '../../../core/palette';
import type { SkinRackItemProps } from '../../types';

const props = withDefaults(defineProps<SkinRackItemProps>(), {
  active: false,
  ghost: false,
});

const title = computed(() => props.release.title.trim() || 'Untitled');
const artist = computed(() => props.release.artist.trim() || 'Unknown artist');
const palette = computed(() => coverPalette(props.release.title, props.release.artist));
const spineStyle = computed<CSSProperties>(() => ({
  '--spine-bg': palette.value.background,
  '--spine-ink': palette.value.ink,
  '--spine-glow': palette.value.glow,
}));
</script>

<template>
  <article
    class="rack-item"
    :class="{ 'is-active': active, 'is-ghost': ghost }"
    :aria-label="`${title} — ${artist}`"
  >
    <div class="case">
      <div class="case-depth" aria-hidden="true"></div>

      <div class="case-body">
        <div class="cover-window">
          <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
        </div>

        <span class="spine" :style="spineStyle" aria-hidden="true">
          <span class="spine-mark"></span>
          <span class="spine-title">{{ title }}</span>
          <span class="spine-artist">{{ artist }}</span>
        </span>

        <span class="booklet-edge" aria-hidden="true"></span>
        <span class="rim-top" aria-hidden="true"></span>
        <span class="case-hinge case-hinge--top" aria-hidden="true"><i></i><i></i></span>
        <span class="case-hinge case-hinge--bottom" aria-hidden="true"><i></i><i></i></span>
        <span class="spine-seam" aria-hidden="true"></span>
        <span class="open-notch" aria-hidden="true"></span>
        <span class="case-glare" aria-hidden="true"></span>
      </div>

      <span v-if="active" class="loaded-tag" aria-hidden="true"><i></i>LOADED</span>
    </div>
  </article>
</template>

<style scoped>
.rack-item {
  position: relative;
  display: block;
  width: 100%;
  aspect-ratio: 1 / 1;
  container-type: inline-size;
  color: #f2e7d5;
  font-family: var(--font-sans);
  user-select: none;
  -webkit-user-select: none;
  -webkit-user-drag: none;
}

.case {
  position: absolute;
  inset: 2.2cqw 5.2cqw 5.2cqw 0;
  transform-origin: 50% 100%;
  transition: transform 0.32s cubic-bezier(0.2, 0.7, 0.2, 1);
  will-change: transform;
}

/* Smoky right/bottom edge that gives the case its thickness. */
.case-depth {
  position: absolute;
  inset: 0;
  z-index: 0;
  border-radius: 1.5cqw;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.22) 0%, rgba(255, 255, 255, 0) 26%),
    linear-gradient(135deg, #4a5155 0%, #262c30 45%, #121619 100%);
  box-shadow:
    0 2.6cqw 3.4cqw rgba(0, 0, 0, 0.42),
    0 0.8cqw 1.2cqw rgba(0, 0, 0, 0.34);
  transform: translate(2.2cqw, 2.2cqw);
  transition: box-shadow 0.3s ease;
}

/* Clear plastic tray and rim. */
.case-body {
  position: absolute;
  inset: 0;
  z-index: 1;
  overflow: hidden;
  border-radius: 1.5cqw;
  background:
    linear-gradient(
      135deg,
      rgba(255, 255, 255, 0.5) 0%,
      rgba(255, 255, 255, 0.1) 20%,
      rgba(255, 255, 255, 0) 44%
    ),
    linear-gradient(150deg, rgba(86, 101, 109, 0.93) 0%, rgba(43, 52, 58, 0.95) 48%, rgba(18, 23, 27, 0.97) 100%);
  box-shadow:
    inset 0 0 0 0.22cqw rgba(255, 255, 255, 0.45),
    inset 0 0.3cqw 0.6cqw rgba(255, 255, 255, 0.4),
    inset 0 -0.4cqw 0.7cqw rgba(0, 0, 0, 0.45),
    0 0.4cqw 0.7cqw rgba(0, 0, 0, 0.35);
}

/* The booklet behind the clear front. */
.cover-window {
  position: absolute;
  z-index: 2;
  left: 12.6%;
  right: 2.3%;
  top: 4.4%;
  bottom: 4.4%;
  overflow: hidden;
  border-radius: 0.5cqw;
  background: #14110f;
  box-shadow:
    inset 0 0 0.4cqw rgba(0, 0, 0, 0.55),
    inset 0 0 0 0.22cqw rgba(0, 0, 0, 0.3),
    0 0 0 0.18cqw rgba(255, 255, 255, 0.28);
}

/* Printed spine label, tinted from the release's cover palette. */
.spine {
  position: absolute;
  z-index: 4;
  left: 0;
  top: 0;
  bottom: 0;
  width: 12.6%;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2.2cqw;
  padding: 4.2cqw 0 3.6cqw;
  overflow: hidden;
  border-radius: 1.4cqw 0 0 1.4cqw;
  background:
    linear-gradient(
      90deg,
      rgba(255, 255, 255, 0.22) 0%,
      rgba(255, 255, 255, 0) 16%,
      rgba(0, 0, 0, 0) 80%,
      rgba(0, 0, 0, 0.34) 100%
    ),
    linear-gradient(180deg, rgba(255, 255, 255, 0.18) 0%, rgba(255, 255, 255, 0) 30%, rgba(0, 0, 0, 0.28) 100%),
    var(--spine-bg, #3b3f42);
  color: var(--spine-ink, #f2e7d5);
  box-shadow:
    1.2cqw 0 1.4cqw rgba(0, 0, 0, 0.32),
    inset 0 1px 0 rgba(255, 255, 255, 0.32);
}

.spine-mark {
  flex: none;
  width: 2.4cqw;
  height: 2.4cqw;
  border-radius: 50%;
  background: radial-gradient(
    circle,
    var(--spine-ink, #fff) 0 16%,
    transparent 18% 44%,
    var(--spine-ink, #fff) 46% 100%
  );
  box-shadow: 0 0 1.2cqw var(--spine-glow, rgba(255, 255, 255, 0.5));
  opacity: 0.85;
}

.spine-title {
  flex: 0 1 auto;
  min-height: 0;
  max-height: 58%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  writing-mode: vertical-rl;
  font-family: var(--font-sans);
  font-size: 2.95cqw;
  font-weight: 700;
  line-height: 1;
  letter-spacing: 0.02em;
  text-shadow: 0 0.12cqw 0.2cqw rgba(0, 0, 0, 0.3);
}

.spine-artist {
  flex: 0 0 auto;
  max-height: 17%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  writing-mode: vertical-rl;
  font-family: var(--font-mono);
  font-size: 2.1cqw;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  opacity: 0.82;
}

/* Paper edge of the booklet against the plastic. */
.booklet-edge {
  position: absolute;
  z-index: 4;
  right: 2.55%;
  top: 4.4%;
  bottom: 4.4%;
  width: 0.65%;
  border-radius: 0.3cqw;
  background: linear-gradient(
    180deg,
    rgba(255, 255, 255, 0.75) 0%,
    rgba(255, 255, 255, 0.4) 50%,
    rgba(255, 255, 255, 0.65) 100%
  );
  opacity: 0.6;
  pointer-events: none;
}

.rim-top {
  position: absolute;
  z-index: 5;
  left: 12.6%;
  right: 2.3%;
  top: 1.1%;
  height: 2.1%;
  border-radius: 1cqw;
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.72) 0%, rgba(255, 255, 255, 0.08) 60%, rgba(255, 255, 255, 0) 100%);
  opacity: 0.7;
  pointer-events: none;
}

/* Tiny hinge tabs with pins, top and bottom of the front panel. */
.case-hinge {
  position: absolute;
  z-index: 6;
  left: 11.6%;
  width: 13%;
  height: 2.2%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 0.8cqw;
  border-radius: 0.8cqw;
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.55) 0%, rgba(180, 195, 202, 0.2) 100%);
  box-shadow:
    inset 0 0 0 0.12cqw rgba(255, 255, 255, 0.35),
    0 0.15cqw 0.25cqw rgba(0, 0, 0, 0.35);
  pointer-events: none;
}

.case-hinge--top {
  top: 0.9%;
}

.case-hinge--bottom {
  bottom: 0.9%;
}

.case-hinge i {
  display: block;
  width: 0.9cqw;
  height: 0.9cqw;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f5f6f4 0%, #aab1b5 45%, #4e575d 100%);
  box-shadow: 0 0.1cqw 0.2cqw rgba(0, 0, 0, 0.45);
}

.spine-seam {
  position: absolute;
  z-index: 6;
  left: 11.9%;
  top: 8.5%;
  bottom: 8.5%;
  width: 0.55%;
  border-radius: 0.3cqw;
  background: linear-gradient(90deg, rgba(255, 255, 255, 0.4) 0%, rgba(0, 0, 0, 0.35) 100%);
  opacity: 0.7;
  pointer-events: none;
}

.open-notch {
  position: absolute;
  z-index: 7;
  right: 0.35%;
  top: 45.5%;
  width: 1.8%;
  height: 9%;
  border-radius: 1cqw 0 0 1cqw;
  background: rgba(10, 14, 16, 0.72);
  box-shadow:
    inset 0.15cqw 0 0.2cqw rgba(0, 0, 0, 0.6),
    0 0 0 0.1cqw rgba(255, 255, 255, 0.25);
  pointer-events: none;
}

.case-glare {
  position: absolute;
  inset: 0;
  z-index: 8;
  border-radius: inherit;
  background: linear-gradient(
    118deg,
    rgba(255, 255, 255, 0.38) 0%,
    rgba(255, 255, 255, 0.1) 16%,
    rgba(255, 255, 255, 0) 34%,
    rgba(255, 255, 255, 0) 78%,
    rgba(255, 255, 255, 0.07) 92%,
    rgba(255, 255, 255, 0) 100%
  );
  mix-blend-mode: screen;
  opacity: 0.8;
  pointer-events: none;
}

/* Amber "this disc is in the deck" marker. */
.loaded-tag {
  position: absolute;
  z-index: 10;
  top: -1.5cqw;
  right: -1.3cqw;
  display: inline-flex;
  align-items: center;
  gap: 0.9cqw;
  padding: 1.15cqw 1.6cqw 1.05cqw;
  border-radius: 0.8cqw;
  background: linear-gradient(180deg, #2f271d 0%, #17120d 100%);
  color: #ffd89a;
  font-family: var(--font-mono);
  font-size: 3.3cqw;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.11em;
  text-transform: uppercase;
  white-space: nowrap;
  box-shadow:
    0 0.45cqw 1.1cqw rgba(0, 0, 0, 0.5),
    inset 0 0 0 0.14cqw rgba(255, 213, 150, 0.3);
  animation: rack-loaded-in 0.32s ease-out both;
}

.loaded-tag i {
  flex: none;
  width: 1.5cqw;
  height: 1.5cqw;
  border-radius: 50%;
  background: #ffb64d;
  box-shadow: 0 0 1.4cqw rgba(255, 174, 73, 0.95);
}

.rack-item.is-active .case-body {
  box-shadow:
    0 0 0 0.35cqw rgba(255, 187, 99, 0.62),
    0 0 2.6cqw rgba(255, 168, 80, 0.22),
    inset 0 0 0 0.22cqw rgba(255, 255, 255, 0.45),
    inset 0 0.3cqw 0.6cqw rgba(255, 255, 255, 0.4),
    inset 0 -0.4cqw 0.7cqw rgba(0, 0, 0, 0.45),
    0 0.4cqw 0.7cqw rgba(0, 0, 0, 0.35);
}

.rack-item:not(.is-ghost):hover .case {
  transform: translateY(-2.2cqw) rotate(-0.6deg);
}

.rack-item:not(.is-ghost):hover .case-depth {
  box-shadow:
    0 3.4cqw 4.4cqw rgba(0, 0, 0, 0.5),
    0 1cqw 1.6cqw rgba(0, 0, 0, 0.4);
}

/* Drag ghosts stay perfectly still and carry a deeper shadow. */
.rack-item.is-ghost .case,
.rack-item.is-ghost .case-depth {
  transition: none;
}

.rack-item.is-ghost .case-depth {
  box-shadow:
    0 4.2cqw 5.2cqw rgba(0, 0, 0, 0.58),
    0 1.5cqw 2.3cqw rgba(0, 0, 0, 0.45);
}

@keyframes rack-loaded-in {
  from {
    opacity: 0;
    transform: translateY(-0.8cqw) scale(0.96);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

@media (prefers-reduced-motion: reduce) {
  .case,
  .case-depth,
  .loaded-tag {
    transition: none;
    animation: none;
  }

  .rack-item:not(.is-ghost):hover .case {
    transform: none;
  }
}
</style>
