<script setup lang="ts">
/**
 * Classic Turntable's shelf object: a paper record sleeve with the cover art
 * and a printed title strip, with the black record peeking out behind its
 * top-right corner. Purely visual — the shell owns hover, click and drag.
 *
 * Everything is sized in container units so the same drawing works in the
 * two-column compact shelf (~130 px wide) and as a larger drag ghost.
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

const title = computed(() => props.release.title.trim() || 'Untitled record');
const artist = computed(() => props.release.artist.trim() || 'Unknown artist');

/** Pull one accent from the cover palette for the record label and the strip rule. */
const paletteStyle = computed<CSSProperties>(() => {
  const palette = coverPalette(props.release.title, props.release.artist);
  return {
    '--vinyl-label': palette.accent,
  };
});
</script>

<template>
  <div
    class="vinyl-rack"
    :class="{ 'is-active': active, 'is-ghost': ghost }"
    role="img"
    :aria-label="`${title} — ${artist}，黑胶唱片`"
  >
    <!-- The record slides out from behind the sleeve's top-right corner. -->
    <div class="disc" aria-hidden="true">
      <span class="disc-grooves"></span>
      <span class="disc-label" :style="paletteStyle"></span>
      <span class="disc-sheen"></span>
    </div>

    <div class="sleeve">
      <div class="sleeve-cover">
        <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
      </div>

      <div class="title-strip" :style="paletteStyle">
        <span class="title-name">{{ title }}</span>
        <span class="title-artist">{{ artist }}</span>
      </div>

      <span class="sleeve-edge" aria-hidden="true"></span>
      <span class="sleeve-sheen" aria-hidden="true"></span>
    </div>

    <span class="shelf-shadow" aria-hidden="true"></span>
  </div>
</template>

<style scoped>
.vinyl-rack {
  position: relative;
  display: block;
  width: 100%;
  aspect-ratio: 1 / 1.07;
  container-type: inline-size;
  color: #f2e7d5;
  font-family: var(--font-sans);
  user-select: none;
  -webkit-user-select: none;
  -webkit-user-drag: none;
  filter: drop-shadow(0 3.2cqw 2.8cqw rgba(0, 0, 0, 0.36));
  transition: filter 200ms ease;
}

/* ---------- the record behind the sleeve ---------- */

.disc {
  position: absolute;
  z-index: 1;
  top: 0;
  right: 0;
  width: 86cqw;
  aspect-ratio: 1;
  overflow: hidden;
  border-radius: 50%;
  background: radial-gradient(
    circle at 36% 28%,
    #383c40 0%,
    #181a1d 32%,
    #0b0c0e 62%,
    #040405 100%
  );
  box-shadow:
    0 1.8cqw 2.8cqw rgba(0, 0, 0, 0.45),
    inset 0 0.5cqw 0.7cqw rgba(255, 255, 255, 0.12),
    inset 0 0 0 0.28cqw rgba(255, 255, 255, 0.2),
    inset 0 0 4cqw rgba(0, 0, 0, 0.6);
  transition:
    transform 260ms cubic-bezier(0.22, 0.8, 0.24, 1),
    box-shadow 260ms ease;
}

.disc-grooves {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: url('/textures/vinyl-grooves.png') center / cover no-repeat;
  opacity: 0.8;
  mix-blend-mode: screen;
}

.disc-label {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 31%;
  aspect-ratio: 1;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background:
    radial-gradient(circle at 38% 30%, rgba(255, 255, 255, 0.34), transparent 46%),
    var(--vinyl-label, #d3b98c);
  box-shadow:
    0 0 0 0.4cqw rgba(7, 8, 9, 0.82),
    0 0 0 0.65cqw rgba(238, 228, 208, 0.24);
}

.disc-label::after {
  content: '';
  position: absolute;
  left: 50%;
  top: 50%;
  width: 16%;
  aspect-ratio: 1;
  transform: translate(-50%, -50%);
  border-radius: 50%;
  background: #0e0f10;
  box-shadow: 0 0 0 0.2cqw rgba(242, 231, 213, 0.35);
}

.disc-sheen {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: conic-gradient(
    from 312deg,
    transparent 0 24%,
    rgba(255, 244, 225, 0.17) 31%,
    transparent 38% 72%,
    rgba(255, 244, 225, 0.07) 79%,
    transparent 86%
  );
  mix-blend-mode: screen;
  pointer-events: none;
}

/* ---------- paper sleeve ---------- */

.sleeve {
  position: absolute;
  z-index: 2;
  left: 0;
  bottom: 0;
  width: 86cqw;
  aspect-ratio: 1;
  overflow: hidden;
  border-radius: 1.4cqw;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.18) 0%, transparent 30%, transparent 74%, rgba(0, 0, 0, 0.22) 100%),
    url('/textures/paper.png') center / cover,
    #d8c5a6;
  box-shadow:
    0 2.6cqw 3.6cqw rgba(0, 0, 0, 0.45),
    0 0.4cqw 0.9cqw rgba(0, 0, 0, 0.35),
    0 0 0 0.16cqw rgba(0, 0, 0, 0.45),
    inset 0 0 0 0.22cqw rgba(255, 255, 255, 0.2);
  transition:
    box-shadow 260ms ease,
    transform 260ms cubic-bezier(0.22, 0.8, 0.24, 1);
}

.sleeve-cover {
  position: absolute;
  inset: 3cqw;
  overflow: hidden;
  border-radius: 0.9cqw;
  background: #15120f;
  box-shadow:
    0 0 0 0.16cqw rgba(0, 0, 0, 0.35),
    0 0.6cqw 1.2cqw rgba(0, 0, 0, 0.3);
}

.title-strip {
  position: absolute;
  z-index: 4;
  left: 5.5cqw;
  right: 5.5cqw;
  bottom: 5.5cqw;
  display: flex;
  flex-direction: column;
  gap: 0.9cqw;
  min-width: 0;
  padding: 3cqw 2.6cqw 2.3cqw;
  overflow: hidden;
  color: #2a1e14;
  border-radius: 0.9cqw;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.44) 0%, transparent 38%),
    url('/textures/paper.png') center / cover,
    #e9dabd;
  box-shadow:
    0 0.9cqw 1.6cqw rgba(0, 0, 0, 0.4),
    0 0 0 0.18cqw rgba(46, 30, 16, 0.4),
    inset 0 0.15cqw 0 rgba(255, 255, 255, 0.55);
  transform: rotate(-0.7deg);
  transform-origin: 50% 100%;
}

/* Printed rule in the release's label colour. */
.title-strip::before {
  content: '';
  position: absolute;
  left: 2.6cqw;
  right: 2.6cqw;
  top: 1.35cqw;
  height: 0.5cqw;
  border-radius: 0.25cqw;
  background: var(--vinyl-label, #b8734a);
  opacity: 0.92;
}

.title-name {
  display: block;
  overflow: hidden;
  font-family: var(--font-display);
  font-size: 7.2cqw;
  font-weight: 600;
  line-height: 1.04;
  letter-spacing: -0.012em;
  white-space: nowrap;
  text-overflow: ellipsis;
  text-shadow: 0 0.1cqw 0 rgba(255, 255, 255, 0.42);
}

.title-artist {
  display: block;
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 3.4cqw;
  font-weight: 500;
  line-height: 1.1;
  letter-spacing: 0.07em;
  text-transform: uppercase;
  white-space: nowrap;
  text-overflow: ellipsis;
  opacity: 0.68;
}

.sleeve-edge {
  position: absolute;
  z-index: 3;
  top: 0;
  right: 0;
  bottom: 0;
  width: 1.1cqw;
  background: linear-gradient(90deg, rgba(255, 255, 255, 0.18), rgba(28, 17, 10, 0.5));
  pointer-events: none;
}

.sleeve-sheen {
  position: absolute;
  z-index: 5;
  inset: 0;
  border-radius: inherit;
  pointer-events: none;
  background:
    linear-gradient(112deg, rgba(255, 255, 255, 0.2) 0%, transparent 20%, transparent 70%, rgba(0, 0, 0, 0.16) 100%),
    linear-gradient(to bottom, rgba(255, 255, 255, 0.06), transparent 18%);
  mix-blend-mode: soft-light;
}

/* ---------- ground shadow ---------- */

.shelf-shadow {
  position: absolute;
  z-index: 0;
  left: 6cqw;
  right: 10cqw;
  bottom: 0;
  height: 13cqw;
  border-radius: 50%;
  background: rgba(0, 0, 0, 0.48);
  filter: blur(1.6cqw);
  pointer-events: none;
}

/* ---------- shell states ---------- */

/* On the platter: the sleeve catches the deck's amber light and the record
   slides a little further out of its jacket. */
.vinyl-rack.is-active {
  filter: drop-shadow(0 3.2cqw 2.8cqw rgba(0, 0, 0, 0.38)) drop-shadow(0 0 2.2cqw rgba(255, 157, 90, 0.32));
}

.vinyl-rack.is-active .sleeve {
  box-shadow:
    0 0 0 0.65cqw rgba(255, 176, 108, 0.9),
    0 0 3.8cqw rgba(255, 148, 80, 0.3),
    0 2.6cqw 3.6cqw rgba(0, 0, 0, 0.45),
    0 0.4cqw 0.9cqw rgba(0, 0, 0, 0.35),
    inset 0 0 0 0.22cqw rgba(255, 255, 255, 0.2);
}

.vinyl-rack.is-active .disc {
  transform: translate(2.2cqw, 0);
  box-shadow:
    0 0 0 0.4cqw rgba(255, 176, 108, 0.6),
    0 0 2.8cqw rgba(255, 148, 80, 0.22),
    0 1.8cqw 2.8cqw rgba(0, 0, 0, 0.45),
    inset 0 0.5cqw 0.7cqw rgba(255, 255, 255, 0.12),
    inset 0 0 0 0.28cqw rgba(255, 255, 255, 0.2),
    inset 0 0 4cqw rgba(0, 0, 0, 0.6);
}

/* Drag ghost: still, a touch tilted, with a deeper shadow. */
.vinyl-rack.is-ghost {
  filter: drop-shadow(0 6cqw 5cqw rgba(0, 0, 0, 0.52));
  transform: rotate(-2.2deg) scale(1.02);
}

.vinyl-rack.is-ghost .sleeve,
.vinyl-rack.is-ghost .disc {
  transition: none;
}

@media (prefers-reduced-motion: reduce) {
  .vinyl-rack,
  .sleeve,
  .disc {
    transition: none;
  }
}
</style>
