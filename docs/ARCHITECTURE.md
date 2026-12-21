# Spindle 架构

> 目标不是做一个“有皮肤的播放器”，而是把「实体发行物」当作第一公民：一个 Release 可以被压成磁带、CD 或黑胶，播放引擎只认 Release 与曲目；皮肤只负责把它变成一台具体机器。

## 1. 领域模型

```ts
type FormFamily = 'cassette' | 'cd' | 'vinyl';

interface Release {
  id: string;
  title: string;
  artist: string;
  kind: 'single' | 'album' | 'concert' | 'custom';
  coverUrl: string;          // 当前本地代理地址，仅运行时使用
  bvid?: string;             // 自动导入时的来源 BV
  tracks: Track[];
  createdAt: number;
  updatedAt: number;
}

interface Track {
  id: string;
  title: string;
  bvid: string;
  cid: number;
  page?: number;
  durationSec: number;
}

interface DeckModel {
  release: Release | null;
  track: Track | null;
  trackIndex: number;
  trackCount: number;
  status: 'idle' | 'loading' | 'paused' | 'playing' | 'scanning' | 'ended' | 'error';
  trackPositionMs: number;
  trackDurationMs: number;
  programPositionMs: number;
  programDurationMs: number;
  scanDirection: -1 | 0 | 1;
  error: string | null;
  volume: number;
  buffering: boolean;
  qualityLabel: string;
}
```

- **Release** 是一级对象：一张专辑、一场演出、一个自制歌单、一个单曲 Release 都使用同一结构。
- **Track** 是二级对象，绑定一个 B 站 `bvid + cid`，可带分 P 页码。
- 介质类型（磁带/CD/黑胶）不写进 Release。第一版由当前全局皮肤决定，同一张 Release 换肤后仍是同一张唱片。
- **Program** 是运行时从 Release 展开的平坦节目时间轴，由 `src/core/timeline.ts` 纯函数计算；快进、快退和跨曲播放都基于它。
- 库中只持久化 `bvid/cid`，不持久化会过期的音频直链。

## 2. 模块关系

```text
┌──────────────────────────── Vue 壳层 ─────────────────────────────┐
│ App.vue                                                          │
│  ├─ TopBar.vue            形式、机型、导入、调校入口             │
│  ├─ Rack.vue              一级对象：架子 + 拖拽源                 │
│  ├─ SkinDeckHost.vue      皮肤宿主、投放提示                     │
│  ├─ Import/Settings/Release/Track 服务卡片                      │
│  └─ DragGhost / Toasts / ErrorSlip                              │
│                                                                  │
│  ├─ PlayerEngine (core/player.ts)  ── 状态机、时间轴、扫描、预取 │
│  ├─ AppBridge (core/bridge.ts)     ── Tauri 或 browser mock      │
│  └─ Skin registry (skins/index.ts) ── SkinDescriptor → 组件       │
└───────────────────────────────┬──────────────────────────────────┘
                                │ Tauri invoke
┌───────────────────────────────▼──────────────────────────────────┐
│ Rust 后端                                                        │
│  命令层 commands.rs     bootstrap / import / CRUD / resolve / 窗口│
│  BiliClient bilibili.rs 游客身份 + WBI + view + playurl + probe  │
│  Proxy  proxy.rs        127.0.0.1 Range 音频代理 + 封面服务      │
│  Library library.rs     library.json / settings.json / covers    │
│  Tray + Shortcut       托盘、Ctrl+Alt+L 鼠标穿透切换             │
└───────────────────────────────┬──────────────────────────────────┘
                                │ HTTPS
                       Bilibili 公开接口 / CDN
```

### 依赖方向

- 皮肤组件**只**读取 `DeckModel` 并通过 `emit` 发出操作意图；不能调用 bridge、不能访问音频、不能修改模型。
- `PlayerEngine` 不接触 DOM、不设计样式、不拼 B 站请求；它只依赖 `AppBridge.resolveAudio()`。
- `App.vue` 负责编排：把 5 类事件（拖拽、点按、导入、制作台、设置）翻译成 bridge 调用与引擎动作。
- Rust 的 `bilibili.rs` 只做协议与解析；`library.rs` 只做数据；`proxy.rs` 只做媒体字节转发。命令层把它们组合起来。

## 3. 播放引擎

### 状态机

```text
idle ──loadRelease──▶ loading ──ok──▶ paused ◀──pause/play──▶ playing
                           │              │                    │
                           └─fail──▶ error                 ended
                                        ▲                    ▲
                                        └── scan finished ───┘
scanning: 从 playing/paused/ended 进入，通过 programPositionMs 计算
```

### 关键行为

- **整张 Release 一个播放单元**：自动曲目切换只在 `audio.ended` 后由 `trackIndex + 1` 触发；最后一首结束进入 `ended`，不跨 Release。
- **节目时间轴**：`programPositionMs = 前序曲目总时长 + 当前曲目位置`。扫描时直接移动这个值，并重新定位 `trackIndex/offset`，**不解析中间每一首的流**。
- **扫描**：`scanStart(dir)` 暂停音频，启动 30ms 定时器按约 12 倍速移动时间轴；`scanEnd()` 再解析落点曲目并 seek，如果扫描前在播放就恢复播放。跨多个 BV 的 Release 因此也能可靠快进/快退。
- **加载缓存**：`resolveAudio` 结果缓存 8 分钟（键为 `track.id:quality`）；播放时预取下一首；音频错误会自动强制重解析并重试一次。
- **竞态保护**：每次加载持有递增 token，迟到的解析/媒体事件不会覆盖新选择。
- **质量设置**：下一次解析时生效。缓存键包含质量，避免不同码率串用。
- **扫描/拖动/弹窗**：扫描期间 UI 仍可切换皮肤；皮肤切换不会停止音频。宿主关闭窗口会隐藏到托盘，音频继续。

### 播放器状态到皮肤

皮肤通过 `model` 得到状态、位置、曲目、错误；通过事件表达意图：

```ts
interface DeckEmits {
  (event: 'toggle'): void;
  (event: 'pause'): void;
  (event: 'eject'): void;
  (event: 'next'): void;
  (event: 'previous'): void;
  (event: 'scan-start', direction: -1 | 1): void;
  (event: 'scan-end'): void;
  (event: 'open-tracks'): void;
}
```

第一版 `SkinDeckHost` 统一转发这些事件；不同机器可以只显示自己拥有的控件。`FieldDeck` 还支持用键盘空格/回车触发按住扫描的等价操作。

## 4. B 站音源链路

1. `BiliClient::guest_identity()`：访问首页解析 `buvid3/buvid4/b_nut`，不足时走 `x/frontend/finger/spi`；缓存游客 cookie。
2. WBI：请求 `x/web-interface/nav` 取 `img_url/sub_url`，按 mixin-key 表生成 32 位 key，缓存 1 小时。
3. `video(bvid)`：对 `x/web-interface/wbi/view` 签名请求，解析标题、UP 主、封面、`pages[]`。无 `pages` 的视频回退为一页；全部字段标准化为 `VideoPage`。
4. `resolve_audio(bvid, cid, quality)`：请求 `x/player/wbi/playurl`（`fnval=4048`），从 `dash.audio` 按质量偏好挑 AAC 轨；探测候选 URL，优先非 mcdn 主机，最多尝试 4 个；没有 DASH 时回退 `durl`。
5. 命令层把选中的远端 URL 注册为随机 token；前端只拿到 `http://127.0.0.1:<port>/audio/<token>`。
6. `proxy.rs` 用带 `Referer`、桌面 UA、`Range` 的请求转发；把 `application/octet-stream` 规范为 `audio/mp4`；转发 `Content-Range/Content-Length` 等。音频直链会过期，代理返回非 2xx 时引擎触发重解析并续播。

接口是非官方的，可能随时变化；实现保持「不绕过登录、会员或地区限制」。`cargo test ... live_probe -- --ignored` 是真实接口探针，不属于默认联网测试。

## 5. 数据与本地代理

- 数据目录：`app_data_dir()` → Windows `%APPDATA%\com.spindle.desktop`。
- `library.json`、`settings.json` 采用临时文件 + `.bak` 的写入流程；库文件损坏时启动失败而不是用空库覆盖。
- 封面按 URL 的 md5 文件名缓存（按内容头识别 jpg/png/webp/gif）。
- 音频代理只绑定 `127.0.0.1`，主动避开浏览器禁用端口；所有远端流由 token 映射，拒绝任意 URL。封面服务只允许简单文件名并限定在 covers 目录内。
- 第一版没有音频磁盘缓存；音频字节只从代理转发给 `<audio>` 元素。

## 6. 桌面窗口与托盘

- Tauri 主窗口：1200×720、透明、无边框、无阴影、默认置顶、跳过任务栏、不可缩放。
- 前端 `showWindow` 在首屏数据就绪后显示；Rust 侧另有 1.6 秒兜底显示，避免页面慢时用户看不到窗口。
- 窗口位置与尺寸由 `tauri-plugin-window-state` 记住。
- 关闭按钮/Alt+F4 → 隐藏到托盘；托盘菜单：显示、切换鼠标穿透、退出；左键托盘图标显示窗口。
- `Ctrl+Alt+L` 经 `tauri-plugin-global-shortcut` 注册，切换鼠标穿透；设置面板里也有“锁定鼠标穿透”。
- 顶栏品牌区与拖拽手柄调用 Rust `start_drag` 开始原生拖动。
- 输入/拖动/按钮都保留标准 DOM 可访问性（真实 `<button>`、aria-label/aria-pressed/disabled、Esc 关闭服务卡片）。

## 7. 皮肤系统与素材

- `SkinDescriptor` 含 `deck/rackItem` 两个 Vue 组件和 `capabilities` 描述；注册表为纯数组。
- 可选能力（扫描/切歌/落针）只用于 UI 与说明，引擎操作集合保持统一。
- 皮肤内部的旋转动画由 rAF 驱动，累加角度而不是对齐 `model` 时间，避免暂停时跳变；皮肤卸载时会释放计时器/全局监听。
- 文案硬件标识为英文，功能提示为中文。全部机器名称与外形是原创设计，只借鉴年代与品类特征，不使用真实品牌 Logo 或商标。
- 生成素材：`scripts/generate_assets.py` 使用固定随机种子生成 `public/textures`、`public/sfx`、`public/demo` 与 `src-tauri/icons`；字体为 OFL 字体，许可文本在 `public/licenses/`。

更多皮肤约定见 [SKINS.md](SKINS.md)，素材清单见 [ASSETS.md](ASSETS.md)。

## 8. 第一版的架构边界

1. **不跨 Release 排队**：没有全局播放队列；一张唱片放完即停是产品行为。
2. **没有统一持久化播放状态**：重启后播放器为空，只记住曲库和设置。
3. **不做长视频章节手动切片**：第一版一个 Track 就是一段完整视频或一个分 P；要做“单视频多首歌”需要后续给 Track 增加 cue/章节能力并补制作台交互。
4. **没有登录/搜索/离线**：后端接口边界已经独立，将来增加不影响皮肤与播放引擎。
5. **视觉优先于全部装饰控件接线**：黑胶调速/微调只影响视觉盘速，CD/卡座部分装饰件不驱动音频；已接线控件都在 UI 中可操作并有真实行为。
