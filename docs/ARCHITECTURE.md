# Spindle 架构（v0.2）

Spindle 是一个 Tauri v2 + Rust + Vue 3 的桌面音乐摆件。v0.2 起，桌面层只有一台不过 400×240 的经典机器；曲库、制作台、导入、调校都藏在临时展开的工作区里。

## 1. 运行时的三层

```
┌───────────────────────────── Tauri / Rust ─────────────────────────────┐
│  bilibili.rs    WBI 签名、游客会话、view/pages/playurl、封面缓存          │
│  proxy.rs       浏览器安全的 127.0.0.1 Range 代理                        │
│  library.rs     Release/Track JSON 库 + Settings + 封面目录              │
│  commands.rs    bootstrap / import / CRUD / resolve / 窗口模式 / 穿透     │
│  state.rs       共享句柄与代理基地址                                     │
└──────────────────────────────────────────────────────────────────────────┘
                                  ▲ invoke
┌───────────────────────────── Vue / WebView ─────────────────────────────┐
│  PetApp.vue      常态窗口、悬停唱片架、舱门状态、服务面板、全局交互       │
│  CompactShelf    唱片架与顶栏按钮（模式/曲目/调校/导入）                  │
│  classic/*       磁带机、CD 机、黑胶唱盘的纯视图组件                     │
│  core/player.ts  节目时间轴、取流、预取、扫描、落针定位                   │
│  core/bridge.ts  tauriBridge / mockBridge 的唯一门面                     │
│  components/     Sheet 与导入、调校、制作台、曲目卡片（临时工作区）       │
└──────────────────────────────────────────────────────────────────────────┘
```

依赖方向保持单向：组件只读 `DeckModel` 并 `emit` 意图；`PetApp` 负责把意图翻译成播放器/窗口/持久化动作。皮肤不 import 引擎、bridge、Tauri 或网络模块。

## 2. 常态与窗口模式

| 模式 | 逻辑尺寸 | 显示 |
| --- | --- | --- |
| `pet` | 400×240 | 机器本体 |
| `shelf` | 720×260 | 左侧紧凑唱片架 + 右侧机器 |
| `workspace` | 760×660 | 导入 / 调校 / 制作台 / 曲目卡片 |

- 尺寸在 Rust `set_pet_window_mode` 中定义；右边缘和顶部固定，靠近屏幕边缘时自动夹回显示器内。
- `tauri-plugin-window-state` 只恢复/保存位置，窗口尺寸始终由前端模式控制。
- 窗口无边框、透明、置顶、跳过任务栏、默认不可缩放；Tauri 配置初始为 400×240。
- 鼠标穿透由 `set_ignore_cursor_events` 控制，全局快捷键 `Ctrl+Alt+L` 切换。
- 关闭请求仍隐藏到托盘；托盘显示/穿透/退出保持。

Rust 命令：`bootstrap`、`import_bv`、`import_bv_into`、`create_release`、`update_release`、`delete_release`、`remove_track`、`reorder_tracks`、`resolve_audio`、`save_settings`、`set_always_on_top`、`set_click_through`、`get_click_through`、`show_window`、`hide_window`、`quit_app`、`start_drag`、`set_pet_window_mode`、`is_cursor_inside_window`。

## 3. 唱片架与按钮

- 常态没有顶栏和固定工具栏。`PetApp` 的 `shelfVisible` 决定是否渲染 `CompactShelf`。
- 触发方式：机器上悬停 480ms、点击机身、打开舱门/碟盖。鼠标离开窗口 300ms 后，或主进程检测到真实光标在窗口外约 280ms 后收起。
- 透明 WebView2 不总是派发 `pointerleave`；`is_cursor_inside_window` 用真实系统光标做兜底，避免展开后的窗口卡在 720×260。
- 唱片架顶栏：模式循环、曲目、调校、导入；黑胶已装盘时额外显示取下唱片。全部按钮只存在于展开的唱片架中。
- 点击唱片架物件打开制作台；拖动物件进入机器。拖拽由 `PetApp` 在 `window` 上监听并渲染 ghost，落点通过 `[data-drop-zone="deck"]` 判断。
- 服务面板打开前先把唱片架置为隐藏，布局进入 `workspace`；关闭后回到 `pet`。若鼠标仍停在机器上，悬停会把唱片架重新展开。

## 4. 物理仪式状态机

磁带与 CD 共用一个应用层 `doorOpen`：

- **关闭**：播放键、快进/快退、曲目键可用（取决于媒体与引擎状态）。
- **打开**：先 `player.pause()`；若已有 Release 则 `player.eject()`（开舱就会取下当前唱片）；显示唱片架。放入媒体只调用 `loadRelease(release, { autoPlay: false })`，因此停在“已暂停”。关闭舱门不会启动播放，必须再按 PLAY。
- **放行条件**：只有 `doorOpen === true` 时，磁带的落点才接受。CD/磁带的 Play 与扫描按钮由皮肤禁用，`PetApp` 也会再次守卫。
- **黑胶无舱门**：拖入唱片即 `loadRelease(..., autoPlay: false)`；唱臂的 `needle-lift` 调 `player.pause()`；`needle-drop(progress)` 调 `player.cueToProgram(progress, true)`。
- **cueToProgram**：把节目时间轴上的 0..1 映射到 `locateProgramPosition`，必要时换轨，然后定位到该 Offset；黑胶盘面内外圈映射见 `VinylDeck.vue`。
- **换形式**：`activeFamily` 改变时关闭舱门、暂停并 `eject`，因此不会出现 CD 机里“自动出现”上一张磁带的内容。
- 放入、开关门、落针、扫描、结束各有合成音效；可在调校关闭。

## 5. 播放引擎

`src/core/player.ts` 以 Release 为播放单元：

- 播放状态：`idle / loading / paused / playing / scanning / ended / error`。
- 节目时间轴：`programPrefixMs + trackPosition`。按住扫描直接在这个时间轴上移动，结束时解析到对应曲目/偏移。
- 取流缓存 8 分钟；播放时预取下一首；音频错误会强制重解析后重试一次。
- 自动曲目切换只在 `audio.ended` 后发生；最后一首结束进入 `ended`，不跨 Release。
- `cueToProgram(progress, autoPlay)` 服务于黑胶落针；不影响磁带/CD 的扫描与切轨。
- 换形式不再承诺“音乐不中断”：这是 v0.2 的仪式取舍；如果需要连续播放，应从 `PetApp` 的 family watcher 里调整。

## 6. 数据、迁移与取流

- 领域模型仍是 `Release { title, artist, coverUrl, tracks[] }` + `Track { bvid, cid, title, page, durationSec }`。
- 数据目录：Windows `%APPDATA%\com.spindle.desktop`。`library.json` 与 `settings.json` 原子写入，带 `.bak`。
- 从 v0.1 启动时，若保存的机型 ID 已不在注册表中，活动形式回退为 cassette，三套机型映射为 `classic-cassette` / `classic-cd` / `classic-turntable`；`autoPlayOnDrop` 强制 false 并写回。
- B 站链路仍为：游客态 cookie → WBI 签名 → view → pages → playurl → 音频流/封面；本地 Axum 代理转发 Range 请求，并保留 token 过期重解析、208/206 处理。
- 本地代理与封面缓存不经过外网 CDN 引用的直链，浏览器只碰 127.0.0.1。

## 7. 皮肤契约

- 注册表只有三个 `SkinDescriptor`：`classic-cassette`、`classic-cd`、`classic-turntable`。
- `SkinDeckProps { model, doorOpen?, interactive? }`；`DeckEmits` 增加 `toggle-door`、`needle-drop`、`needle-lift` 等意图。
- 皮肤只读 `DeckModel`，通过 emit 表达操作意图；不能直接暂停引擎或写入模型。
- 磁带/CD 皮肤以 `doorOpen` 渲染舱门或碟盖；黑胶皮肤接受但忽略 `doorOpen`。
- 每个皮肤带一个 `RackItem`：磁带、CD 盒、唱片封套。
- 原来的 5 台自创机型和 TopBar/Rack/SkinDeckHost 已删除，仍可在 `v0.1.0` 标签找到。

## 8. 当前边界

1. 不做搜索、登录、离线缓存、歌词、跨设备同步。
2. 不做长视频内部按章节切曲；一个 Track 就是一段视频或一个分 P。
3. 服务卡片沿用 v0.1 的纸质风格与 610px 宽度；只作为临时工作区。
4. 仅 Windows 构建验证；未生成安装器。
