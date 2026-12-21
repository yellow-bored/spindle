import type { Component } from 'vue';
import type { DeckModel, FormFamily, Release } from '../core/types';

/**
 * Contract between the application shell and a physical player skin.
 *
 * A skin provides:
 *  - `deck`: the full player object. It reads `model` and emits intents. It
 *    never calls the bridge, never owns the audio element and never mutates the
 *    model.
 *  - `rackItem`: the physical object shown on the shelf (cassette, CD case,
 *    record sleeve). The shell handles clicks and dragging.
 *
 * To add a new deck: create Deck.vue and RackItem.vue, then append one
 * SkinDescriptor in registry.ts. No other module needs to change.
 */
export interface SkinDeckProps {
  model: DeckModel;
  interactive?: boolean;
}

export interface SkinRackItemProps {
  release: Release;
  active?: boolean;
  ghost?: boolean;
}

export interface DeckEmits {
  (event: 'toggle'): void;
  (event: 'pause'): void;
  (event: 'eject'): void;
  (event: 'next'): void;
  (event: 'previous'): void;
  (event: 'scan-start', direction: -1 | 1): void;
  (event: 'scan-end'): void;
  (event: 'open-tracks'): void;
}

export interface SkinCapabilities {
  /** Does this object have a hold-to-scan transport? */
  scan: boolean;
  /** Does this object have next/previous track buttons? */
  nextPrevious: boolean;
  /** Does this object have a literal needle-drop gesture? */
  needleDrop: boolean;
}

export interface SkinDescriptor {
  id: string;
  family: FormFamily;
  /** Product name of this hardware, e.g. "Field Note" */
  name: string;
  /** Material / era subtitle, e.g. "Portable recorder · 1978" */
  subtitle: string;
  /** A line shown in settings / model picker. */
  description: string;
  /** Swatch used by the model picker. */
  swatch: string;
  deck: Component;
  rackItem: Component;
  capabilities: SkinCapabilities;
}

export const FAMILIES: Array<{
  id: FormFamily;
  label: string;
  shortLabel: string;
  tagline: string;
  description: string;
}> = [
  {
    id: 'cassette',
    label: 'Cassette',
    shortLabel: 'TAPE',
    tagline: '卷轴、磁带与机械按键',
    description: '把一张专辑装进磁带，按下 PLAY，让时间在卷轴上流过。',
  },
  {
    id: 'cd',
    label: 'Compact Disc',
    shortLabel: 'CD',
    tagline: '激光、光盘与便携播放器',
    description: '掀开舱盖，放一张光盘，看它在激光头上旋转。',
  },
  {
    id: 'vinyl',
    label: 'Vinyl',
    shortLabel: 'VINYL',
    tagline: '唱盘、唱臂与一圈圈沟槽',
    description: '落针，转动，让唱臂沿着自己的弧线走向唱片中心。',
  },
];
