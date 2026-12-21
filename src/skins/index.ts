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
    subtitle: '1979 portable cassette · TPS-L2 reference',
    description: '蓝银随身听、双耳机孔与整面翻开的带舱。掀起前面板，放入竖放的磁带，合上，再按下 PLAY。',
    swatch: '#315a86',
    deck: CassetteDeck,
    rackItem: CassetteRackItem,
    capabilities: { scan: true, nextPrevious: false, needleDrop: false, door: true },
  },
  {
    id: 'classic-cd',
    family: 'cd',
    name: 'Classic CD',
    subtitle: '1984 portable CD · D-50 reference',
    description: '近方形深色机身、后铰链大圆盖、单色液晶与窄条按键。按 OPEN 掀盖，放光盘，合上，再按 PLAY。',
    swatch: '#4a4b4c',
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
