<script setup lang="ts">
import type { Release } from '../../../core/types';
import FieldCassette from './FieldCassette.vue';

withDefaults(
  defineProps<{
    release: Release;
    active?: boolean;
    ghost?: boolean;
  }>(),
  { active: false, ghost: false },
);
</script>

<template>
  <div class="field-rack-item" :class="{ 'is-active': active, 'is-ghost': ghost }">
    <FieldCassette :release="release" />
  </div>
</template>

<style scoped>
.field-rack-item {
  position: relative;
  width: 100%;
  aspect-ratio: 1.58;
  filter: drop-shadow(0 7px 7px rgba(0, 0, 0, 0.28));
  transition: filter 180ms ease, transform 180ms ease;
}

.field-rack-item::after {
  content: '';
  position: absolute;
  z-index: -1;
  left: 7%;
  right: 7%;
  bottom: -10%;
  height: 13%;
  border-radius: 50%;
  background: rgba(0, 0, 0, 0.36);
  filter: blur(5px);
  opacity: 0.7;
}

.field-rack-item.is-active {
  filter: drop-shadow(0 7px 8px rgba(0, 0, 0, 0.28)) drop-shadow(0 0 10px rgba(230, 91, 51, 0.24));
}

.field-rack-item.is-ghost {
  transform: rotate(-4deg) scale(1.04);
  filter: drop-shadow(0 22px 20px rgba(0, 0, 0, 0.45));
}
</style>
