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
  /** True while a cassette/CD compartment is open. Vinyl decks ignore this. */
  doorOpen?: boolean;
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
  /** Open/close a cassette door or CD lid. */
  (event: 'toggle-door'): void;
  (event: 'eject'): void;
  (event: 'next'): void;
  (event: 'previous'): void;
  (event: 'scan-start', direction: -1 | 1): void;
  (event: 'scan-end'): void;
  (event: 'open-tracks'): void;
  /** Vinyl: user released the tonearm over the record. progress is 0..1. */
  (event: 'needle-drop', progress: number): void;
  /** Vinyl: user lifted / grabbed the tonearm. */
  (event: 'needle-lift'): void;
}

export interface SkinCapabilities {
  /** Does this object have a hold-to-scan transport? */
  scan: boolean;
  /** Does this object have next/previous track buttons? */
  nextPrevious: boolean;
  /** Does this object have a literal needle-drop gesture? */
  needleDrop: boolean;
  /** Does this object have a door/lid that must open before inserting media? */
  door?: boolean;
  /** Does this object have a draggable tonearm? */
  tonearm?: boolean;
}

export interface SkinDescriptor {
  id: string;
  family: FormFamily;
  /** Generic hardware name, e.g. "Classic Cassette". */
  name: string;
  /** Era / material subtitle. */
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
    tagline: '1979 随身磁带机',
    description: '打开带舱，放入磁带，合上，再按下 PLAY。',
  },
  {
    id: 'cd',
    label: 'CD',
    shortLabel: 'CD',
    tagline: '1984 便携 CD 机',
    description: '掀开上盖，放入光盘，合上，再按下 PLAY。',
  },
];

// The classic turntable skin remains in the registry for future use, but the
// desktop-pet UI intentionally exposes only cassette and CD (user feedback
// 2026-12-22). The component files stay in src/skins/classic/vinyl/.
