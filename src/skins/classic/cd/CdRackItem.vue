<script setup lang="ts">
/**
 * Classic CD — the shelf object: a compact clear jewel case around a booklet.
 * Purely visual; the shell owns hover, click and drag behaviour.
 */
import { computed } from 'vue';
import CoverArt from '../../../components/CoverArt.vue';
import type { SkinRackItemProps } from '../../types';

const props = withDefaults(defineProps<SkinRackItemProps>(), {
  active: false,
  ghost: false,
});

const title = computed(() => props.release.title.trim() || 'Untitled');
const artist = computed(() => props.release.artist.trim() || 'Unknown artist');
</script>

<template>
  <div
    class="classic-case"
    :class="{ 'is-active': active, 'is-ghost': ghost }"
    role="img"
    :aria-label="`${title} — ${artist}，CD 盒`"
  >
    <div class="case-depth" aria-hidden="true"></div>

    <div class="case-body" aria-hidden="true">
      <div class="case-cover">
        <CoverArt :src="release.coverUrl" :title="release.title" :artist="release.artist" />
      </div>

      <span class="case-spine"></span>
      <span class="case-hinge case-hinge--top"><i></i><i></i></span>
      <span class="case-hinge case-hinge--bottom"><i></i><i></i></span>
      <span class="case-cover-edge"></span>
      <span class="case-notch"></span>
      <span class="case-rim"></span>
      <span class="case-glare"></span>
    </div>
  </div>
</template>

<style scoped>
.classic-case {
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

/* Smoky, translucent edge that gives the case its thickness. */
.case-depth {
  position: absolute;
  z-index: 0;
  inset: 2.4cqw 5.6cqw 5.6cqw 0.6cqw;
  border-radius: 2.4cqw;
  background:
    linear-gradient(135deg, rgba(235, 241, 243, 0.5) 0%, rgba(150, 164, 170, 0.4) 24%, rgba(80, 94, 101, 0.55) 50%, rgba(26, 33, 37, 0.75) 100%);
  box-shadow:
    0 3cqw 4.2cqw rgba(0, 0, 0, 0.5),
    0 0.8cqw 1.4cqw rgba(0, 0, 0, 0.4);
  transform: translate(2.2cqw, 2.2cqw);
  transition: box-shadow 0.24s ease;
}

/* Front of the clear plastic case. */
.case-body {
  position: absolute;
  z-index: 1;
  inset: 2.4cqw 5.6cqw 5.6cqw 0.6cqw;
  overflow: hidden;
  border-radius: 2.4cqw;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.52) 0%, rgba(255, 255, 255, 0.14) 14%, rgba(255, 255, 255, 0) 30%),
    linear-gradient(118deg, rgba(255, 255, 255, 0) 44%, rgba(255, 255, 255, 0.14) 56%, rgba(255, 255, 255, 0) 68%),
    linear-gradient(150deg, rgba(126, 142, 150, 0.94) 0%, rgba(60, 73, 80, 0.96) 48%, rgba(21, 28, 32, 0.98) 100%);
  box-shadow:
    inset 0 0 0 0.24cqw rgba(255, 255, 255, 0.55),
    inset 0 0.36cqw 0.55cqw rgba(255, 255, 255, 0.42),
    inset 0 -0.42cqw 0.65cqw rgba(0, 0, 0, 0.42),
    0 0.45cqw 0.9cqw rgba(0, 0, 0, 0.42);
  transition:
    box-shadow 0.24s ease,
    filter 0.24s ease;
}

/* Printed booklet window behind the clear front. */
.case-cover {
  position: absolute;
  z-index: 2;
  left: 10.4%;
  right: 2.6%;
  top: 3.2%;
  bottom: 3.2%;
  overflow: hidden;
  border-radius: 0.55cqw;
  background: #14110f;
  box-shadow:
    inset 0 0 0.5cqw rgba(0, 0, 0, 0.55),
    0 0 0 0.18cqw rgba(255, 255, 255, 0.28),
    0 0 0 0.3cqw rgba(0, 0, 0, 0.22);
}

/* Clear hinge strip on the left. */
.case-spine {
  position: absolute;
  z-index: 5;
  left: 0;
  top: 0;
  bottom: 0;
  width: 10.4%;
  background: linear-gradient(
    90deg,
    rgba(255, 255, 255, 0.42) 0%,
    rgba(255, 255, 255, 0.08) 22%,
    rgba(255, 255, 255, 0) 40%,
    rgba(0, 0, 0, 0.18) 70%,
    rgba(255, 255, 255, 0.24) 88%,
    rgba(0, 0, 0, 0.25) 100%
  );
  pointer-events: none;
}

.case-spine::before {
  content: '';
  position: absolute;
  left: 44%;
  top: 0;
  bottom: 0;
  width: 0.25cqw;
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.35), rgba(0, 0, 0, 0.25));
}

/* Hinge tabs, top and bottom of the hinge strip. */
.case-hinge {
  position: absolute;
  z-index: 6;
  left: 1.6%;
  width: 8.4%;
  height: 2.2%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 0.7cqw;
  border-radius: 0.7cqw;
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.6) 0%, rgba(174, 188, 195, 0.25) 100%);
  box-shadow:
    inset 0 0 0 0.1cqw rgba(255, 255, 255, 0.35),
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
  width: 0.85cqw;
  height: 0.85cqw;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #f5f6f4 0%, #aab1b5 45%, #4e575d 100%);
  box-shadow: 0 0.1cqw 0.2cqw rgba(0, 0, 0, 0.45);
}

/* Thin paper edge where the booklet meets the plastic. */
.case-cover-edge {
  position: absolute;
  z-index: 6;
  right: 2.9%;
  top: 3.4%;
  bottom: 3.4%;
  width: 0.55%;
  border-radius: 0.3cqw;
  background: linear-gradient(
    180deg,
    rgba(255, 255, 255, 0.7) 0%,
    rgba(255, 255, 255, 0.35) 50%,
    rgba(255, 255, 255, 0.6) 100%
  );
  opacity: 0.5;
  pointer-events: none;
}

/* Finger notch for opening the case. */
.case-notch {
  position: absolute;
  z-index: 8;
  right: 0.15%;
  top: 44%;
  width: 1.6%;
  height: 12%;
  border-radius: 1cqw 0 0 1cqw;
  background: rgba(8, 11, 13, 0.65);
  box-shadow:
    inset 0.12cqw 0 0.18cqw rgba(0, 0, 0, 0.6),
    0 0 0 0.09cqw rgba(255, 255, 255, 0.22);
  pointer-events: none;
}

.case-rim {
  position: absolute;
  inset: 0;
  z-index: 7;
  border: 0.2cqw solid rgba(255, 255, 255, 0.34);
  border-radius: inherit;
  box-shadow:
    inset 0 0 0 0.12cqw rgba(255, 255, 255, 0.2),
    inset 0 0.5cqw 0.7cqw rgba(255, 255, 255, 0.24),
    inset 0 -0.55cqw 0.8cqw rgba(0, 0, 0, 0.38);
  pointer-events: none;
}

.case-glare {
  position: absolute;
  inset: 0;
  z-index: 9;
  border-radius: inherit;
  background: linear-gradient(
    116deg,
    rgba(255, 255, 255, 0.34) 0%,
    rgba(255, 255, 255, 0.09) 14%,
    rgba(255, 255, 255, 0) 30%,
    rgba(255, 255, 255, 0) 76%,
    rgba(255, 255, 255, 0.08) 90%,
    rgba(255, 255, 255, 0) 100%
  );
  mix-blend-mode: screen;
  opacity: 0.8;
  pointer-events: none;
  transition: opacity 0.24s ease;
}

/* The disc currently in the deck: warm rim glow, kept subtle. */
.classic-case.is-active .case-body {
  box-shadow:
    0 0 0 0.35cqw rgba(255, 190, 105, 0.68),
    0 0 2.6cqw rgba(255, 168, 80, 0.26),
    inset 0 0 0 0.24cqw rgba(255, 255, 255, 0.55),
    inset 0 0.36cqw 0.55cqw rgba(255, 255, 255, 0.42),
    inset 0 -0.42cqw 0.65cqw rgba(0, 0, 0, 0.42),
    0 0.45cqw 0.9cqw rgba(0, 0, 0, 0.42);
}

.classic-case.is-active .case-rim {
  border-color: rgba(255, 208, 146, 0.5);
}

/* The floating drag copy stays still and carries a deeper shadow. */
.classic-case.is-ghost {
  filter: drop-shadow(0 1.2cqw 2.4cqw rgba(0, 0, 0, 0.5));
}

.classic-case.is-ghost .case-depth {
  box-shadow:
    0 4.6cqw 6cqw rgba(0, 0, 0, 0.6),
    0.8cqw 1.4cqw 2.2cqw rgba(0, 0, 0, 0.45);
}

.classic-case.is-ghost .case-body {
  filter: brightness(1.03) saturate(1.02);
}

.classic-case.is-ghost .case-glare {
  opacity: 0.95;
}

@media (prefers-reduced-motion: reduce) {
  .case-depth,
  .case-body,
  .case-glare {
    transition: none;
  }
}
</style>
