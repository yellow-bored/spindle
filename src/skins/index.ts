import type { FormFamily } from '../core/types';
import type { SkinDescriptor } from './types';

import CassetteDeck from './classic/cassette/CassetteDeck.vue';
import CassetteRackItem from './classic/cassette/CassetteRackItem.vue';
import CdDeck from './classic/cd/CdDeck.vue';
import CdRackItem from './classic/cd/CdRackItem.vue';
import VinylDeck from './classic/vinyl/VinylDeck.vue';
import VinylRackItem from './classic/vinyl/VinylRackItem.vue';

/**
 * The skin registry is deliberately a plain array. Adding hardware should only
 * require dropping a pair of components into src/skins/<family>/<name>/ and
 * appending an entry here.
 */
export const SKINS: SkinDescriptor[] = [
  {
    id: 'classic-cassette',
    family: 'cassette',
    name: 'Classic Cassette',
    subtitle: '1980s portable cassette player',
    description: '蓝银机身、透明带舱、顶置机械键。打开带舱，放入磁带，合上，再按下 PLAY。',
    swatch: '#315a86',
    deck: CassetteDeck,
    rackItem: CassetteRackItem,
    capabilities: { scan: true, nextPrevious: false, needleDrop: false, door: true },
  },
  {
    id: 'classic-cd',
    family: 'cd',
    name: 'Classic CD',
    subtitle: '1990s portable CD player',
    description: '方形机身、圆形上翻盖、单色液晶。掀盖，放光盘，合上，再按 PLAY。',
    swatch: '#9a9a96',
    deck: CdDeck,
    rackItem: CdRackItem,
    capabilities: { scan: false, nextPrevious: true, needleDrop: false, door: true },
  },
  {
    id: 'classic-turntable',
    family: 'vinyl',
    name: 'Classic Turntable',
    subtitle: 'Direct-drive turntable',
    description: '黑色唱盘、金属转盘、可拖动唱臂。将唱针放到唱片上开始播放。',
    swatch: '#262726',
    deck: VinylDeck,
    rackItem: VinylRackItem,
    capabilities: { scan: false, nextPrevious: false, needleDrop: true, tonearm: true },
  },
];

export function skinsForFamily(family: FormFamily): SkinDescriptor[] {
  return SKINS.filter((skin) => skin.family === family);
}

export function findSkin(family: FormFamily, id: string | undefined | null): SkinDescriptor {
  const candidates = skinsForFamily(family);
  return candidates.find((skin) => skin.id === id) ?? candidates[0];
}

export function cycleSkin(family: FormFamily, currentId: string | undefined | null): SkinDescriptor {
  const candidates = skinsForFamily(family);
  const index = candidates.findIndex((skin) => skin.id === currentId);
  return candidates[(index + 1) % candidates.length] ?? candidates[0];
}
