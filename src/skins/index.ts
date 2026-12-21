import type { FormFamily } from '../core/types';
import type { SkinDescriptor } from './types';

import FieldDeck from './cassette/field/FieldDeck.vue';
import FieldRackItem from './cassette/field/RackItem.vue';
import PocketDeck from './cassette/pocket/PocketDeck.vue';
import PocketRackItem from './cassette/pocket/RackItem.vue';
import StudioDeck from './cassette/studio/StudioDeck.vue';
import StudioRackItem from './cassette/studio/RackItem.vue';
import DiscmanDeck from './cd/discman/Deck.vue';
import DiscmanRackItem from './cd/discman/RackItem.vue';
import TurntableDeck from './vinyl/turntable/Deck.vue';
import TurntableRackItem from './vinyl/turntable/RackItem.vue';

/**
 * The skin registry is deliberately a plain array. Adding hardware should only
 * require dropping a pair of components into src/skins/<family>/<name>/ and
 * appending an entry here.
 */
export const SKINS: SkinDescriptor[] = [
  {
    id: 'k7-field',
    family: 'cassette',
    name: 'Field Note',
    subtitle: 'Portable cassette · 1977',
    description: '橄榄绿机身、奶油色钢琴键、一只会呼吸的 VU 表。适合把磁带带出门。',
    swatch: '#4e5c48',
    deck: FieldDeck,
    rackItem: FieldRackItem,
    capabilities: { scan: true, nextPrevious: false, needleDrop: false },
  },
  {
    id: 'k7-pocket',
    family: 'cassette',
    name: 'Pocket One',
    subtitle: 'Personal stereo · 1981',
    description: '蓝色阳极铝外壳，橙色耳机线，透明窗里能看见卷轴在转。',
    swatch: '#3f6380',
    deck: PocketDeck,
    rackItem: PocketRackItem,
    capabilities: { scan: true, nextPrevious: false, needleDrop: false },
  },
  {
    id: 'k7-studio',
    family: 'cassette',
    name: 'Studio 77',
    subtitle: 'Three-head deck · 1983',
    description: '拉丝黑面板、胡桃木侧板、双 VU 表和玻璃带舱。深夜听现场。',
    swatch: '#33261d',
    deck: StudioDeck,
    rackItem: StudioRackItem,
    capabilities: { scan: true, nextPrevious: false, needleDrop: false },
  },
  {
    id: 'cd-discman',
    family: 'cd',
    name: 'Discman One',
    subtitle: 'Portable CD player · 1990',
    description: '珠光机身、烟色上翻盖，一张会反射彩虹的光盘。',
    swatch: '#b9b6ad',
    deck: DiscmanDeck,
    rackItem: DiscmanRackItem,
    capabilities: { scan: true, nextPrevious: true, needleDrop: false },
  },
  {
    id: 'lp-turntable',
    family: 'vinyl',
    name: 'Turntable 33',
    subtitle: 'Belt-drive turntable · 1976',
    description: '胡桃木底座、铝转盘、铜色唱臂 -- 把唱针放到唱片上。',
    swatch: '#6b4a2e',
    deck: TurntableDeck,
    rackItem: TurntableRackItem,
    capabilities: { scan: false, nextPrevious: false, needleDrop: true },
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
