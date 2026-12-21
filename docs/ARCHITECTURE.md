# Spindle 架构（v0.4.2）

Spindle 是一个 Tauri v2 + Rust + Vue 3 的桌面音乐摆件。桌面层只有一台经典机器，按 400×240 设计舞台绘制；v0.4.2 起真正的可见/可交互区域收紧到机器与实际 UI（桌宠 236×240、唱片架 560×270）。曲库、制作台、导入、调校仍是临时工作区。界面只暴露磁带与 CD 两种形式。v0.4 按参考图重做了 TPS-L2 / D-50 的机身比例、翻盖结构与操作，并补上“按住机身拖动窗口”、锁存快进快退与满版服务页；v0.4.1 修复了透明窗口聚焦时的 WebView2 幽灵标题栏；v0.4.2 收紧了左右空白交互区域，机器/唱片架对象尺寸未变。

## 1. 运行时的三层

```
┌───────────────────────────── Tauri / Rust ─────────────────────────────┐
│  bilibili.rs    WBI 签名、游客会话、view/pages/playurl、封面缓存          │
│  proxy.rs       浏览器安全的 127.0.0.1 Range 代理                        │
│  library.rs     Release/Track JSON 库 + Settings + 封面目录              │
│  commands.rs    bootstrap / import / CRUD / resolve / 窗口模式 / 区域 / 穿透│
│  state.rs       共享句柄、代理基地址、click_through 状态                 │
└──────────────────────────────────────────────────────────────────────────┘
                                  ▲ invoke
┌───────────────────────────── Vue / WebView ─────────────────────────────┐
│  PetApp.vue      窗口区域状态、悬停唱片架、舱门状态、服务面板、全局交互     │
│  CompactShelf    唱片架与顶栏按钮（TAPE/CD 切换、曲目、调校、导入）          │
│  classic/*       经典磁带机、CD 机、黑胶唱盘（黑胶仅保留源码）              │
│  core/player.ts  节目时间轴、取流、预取、扫描、落针定位                     │
│  core/bridge.ts  tauriBridge / mockBridge 的唯一门面                       │
│  components/     Sheet 与导入、调校、制作台、曲目卡片（临时工作区）           │
└──────────────────────────────────────────────────────────────────────────┘
```

依赖方向保持单向：组件只读 `DeckModel` 并 `emit` 意图；`PetApp` 负责把意图翻译成播放器/窗口/持久化动作。皮肤不 import 引擎、bridge、Tauri 或网络模块。

## 2. 固定外壳与可见区域

v0.2 通过改窗口尺寸来展开界面，WebView 会重新布局，造成磁带动画短暂跳动。v0.3 改为固定外壳：

| 模式 | 可见 / 可点击区域（CSS 像素，窗口坐标） | 内容 |
| --- | --- | --- |
| `pet` | 236×240，x=88..324 | 机器本体 + 打开的磁带盖；左侧为盖子预留 |
| `shelf` | 560×270，x=88..648 | 右侧紧凑唱片架 + 机器；右侧含面板阴影 |
| `workspace` | 760×660，x=0..760 | 导入 / 调校 / 制作台 / 曲目卡片 |

- Tauri 主窗口**外层固定为 760×660**，透明、无边框、置顶、跳过任务栏、不可缩放。`tauri-plugin-window-state` 只恢复/保存位置。机器仍按 400×240 设计坐标绘制，但 0.4.2 的 region 只暴露实际 UI 范围。
- **透明窗口防幽灵标题栏（v0.4.1）**：主窗口启用 `noRedirectionBitmap: true`（创建时设置 `WS_EX_NOREDIRECTIONBITMAP`）。否则 WebView2 在聚焦/拖动时会在透明内容下方绘制带页面标题与 favicon 的白色标题条（Tauri #14764 / WebView2Feedback #5500）。它位于 WebView 下方，不能用 CSS、WS_CAPTION 或 DWM 非客户区设置去除；也不要通过缩小/移动 region 来“遮”，那会裁掉机器本体。当前实现不改变外层 760×660 或任何 UI 尺寸。
- **交互范围收紧（v0.4.2）**：`pet_window_mode_rect`（`commands.rs`）返回带 x 偏移的矩形。`pet` 的 x=88 覆盖 CD 机身（x=95）、打开的磁带盖（x≈105）及阴影；x=324 覆盖磁带侧键与落点框（x≈318）。`shelf` 的右边界 648 覆盖面板（344..624）及其阴影；不再把旧 400×240 / 660×270 舞台的左右空白算进命中范围。磁带闭合时左侧约 58px 空白是为开盖保留的必要区域。
- 每次模式变化只调用 Win32 `SetWindowRgn` 改变可见/命中区域，不调用 `set_size`、不移动窗口。透明区域对鼠标点击完全穿透。`is_cursor_inside_window` 使用同一矩形（含 left/top 偏移），确保悬停/自动收架与 region 一致。
- 三个区域的矩形集中在 `commands.rs::pet_window_mode_rect`；`apply_pet_window_mode` 在启动时设置初始区域。
- 切换 `pet ↔ shelf` 时，机器始终在窗口左上角区域 `(0,0)` 绘制；右侧唱片架固定在 `left:344px`，并与机器同高。窗口命中区域向右扩到 x=648 以包含面板与阴影。
- 由于 pet/shelf region 从 x=88 开始，`.pet-boot` / `.pet-boot-error` 改为 left:88/width:236，错误卡片宽度改为自适应；提示 toast 在 pet/shelf 模式下改为 left:96、max-width 220/540，确保提示完整落在可见区域内（workspace 仍从 left:10 起）。
- `set_pet_window_mode` 负责应用区域；窗口尺寸不再变化。`is_cursor_inside_window(mode)` 检查真实光标是否落在**当前模式的区域**内，窗口不可见或处于鼠标穿透时返回 false。
- **整机可拖**：`.deck-stage` 的 pointerdown 记录起点，pointermove 超过 6px 后才调用 Rust `start_drag`（原生 `start_dragging`），所以单击仍会落到硬件按钮或打开唱片架；拖完后的 click 会被一次性 capture guard 吃掉。唱片架顶栏握把也调用同一个命令。拖动只移动外层 760×660 窗口，区域尺寸不变。
- 拖动不在按钮上设限：从播放键、翻盖或空白处开始拖动都能移动窗口；小于阈值的移动仍按点击处理。
- 拖动结束且唱片架原本隐藏时，设置 `hoverReentryRequired`：光标必须先离开再回来，唱片架才会自动弹出，避免放下机器后立刻弹开。
- 鼠标穿透由 `set_ignore_cursor_events` 控制，全局快捷键 `Ctrl+Alt+L` 切换。穿透状态下悬停不会弹出唱片架。
- 关闭请求仍隐藏到托盘；托盘显示/穿透/退出保持。

Rust 命令：`bootstrap`、`import_bv`、`import_bv_into`、`create_release`、`update_release`、`delete_release`、`remove_track`、`reorder_tracks`、`resolve_audio`、`save_settings`、`set_always_on_top`、`set_click_through`、`get_click_through`、`show_window`、`hide_window`、`quit_app`、`start_drag`、`set_pet_window_mode`、`is_cursor_inside_window`。

## 3. 唱片架与按钮

- 常态没有顶栏和固定工具栏。`PetApp` 的 `shelfVisible` 决定是否渲染 `CompactShelf`，并决定当前可见区域是 `pet` 还是 `shelf`。
- 触发方式：机器上悬停 480ms、点击机身、打开舱门/碟盖。鼠标离开可见区域约 300ms 后收起。
- 透明 WebView2 在 Windows 区域边界上不总能可靠派发 `pointerenter / pointerleave`。因此 `PetApp` 同时使用真实系统光标轮询：每 220ms 检查当前模式的区域，既用于收起，也用于重新进入时展开。
- 唱片架顶栏：`TAPE` / `CD` 模式循环、曲目、调校、导入；不再有黑胶切换。全部按钮只存在于展开的唱片架中。
- 点击唱片架物件打开制作台；拖动物件进入机器。拖拽由 `PetApp` 在 `window` 上监听并渲染 ghost（预览宽 104px），落点通过 `[data-drop-zone="deck"]` 判断。落点高亮框使用 `form-cassette` / `form-cd` 的 CSS 变量，分别贴合当前机器：磁带约 x 136–318/y 4–238，CD 约 x 94–306/y 4–238，不再使用旧版整舞台的 400×240 框。
- 唱片架 `z-index:2` 覆盖在舞台右侧的留白上，但机器实体结束于 x≈316（磁带）/ 305（CD），因此不会盖住机器。
- 服务面板打开前先把唱片架置为隐藏，区域进入 `workspace`；此时 `shelfVisible=false`。关闭后回到 `pet` 或 `shelf`；若真实光标仍留在机器区域，轮询会重新展开唱片架。

## 4. 物理仪式状态机

磁带与 CD 共用一个应用层 `doorOpen`：

- **关闭**：播放键、快进/快退、曲目键可用（取决于媒体与引擎状态）。
- **打开**：先 `player.pause()`；若已有 Release 则 `player.eject()`（开舱就会取下当前唱片）；显示唱片架。放入媒体只调用 `loadRelease(release, { autoPlay: false })`，因此停在“已暂停”。关闭舱门不会启动播放，必须再按 PLAY。
- **打开来源（v0.4）**：磁带由整块蓝色前面板（左铰链）或 STOP/EJECT 打开；CD 只有三角 OPEN 键能打开，关着时点击盖无效。打开后磁带按盖/STOP·EJECT 合上，CD 按盖合上。盖与键都只 emit `toggle-door`，由 `PetApp` 统一暂停/取盘。
- **放行条件**：只有 `doorOpen === true` 时，磁带的落点才接受。CD/磁带的 Play 与扫描按钮由皮肤禁用，`PetApp` 也会再次守卫。
- **黑胶源码**：拖入唱片即 `loadRelease(..., autoPlay: false)`；`needle-lift` 调 `player.pause()`；`needle-drop(progress)` 调 `player.cueToProgram(progress, true)`。v0.4 的界面不暴露黑胶入口，`FAMILIES` 不含 vinyl。
- **cueToProgram**：把节目时间轴上的 0..1 映射到 `locateProgramPosition`，必要时换轨，然后定位到该 Offset；黑胶盘面内外圈映射见 `VinylDeck.vue`。
- **换形式**：`activeFamily` 改变时关闭舱门、暂停并 `eject`，因此不会出现 CD 机里“自动出现”上一张磁带的内容。
- 放入、开关门、落针、扫描、结束各有合成音效；可在调校关闭。

## 5. 皮肤渲染细节

- 皮肤以 `activeSkin.id` 作为 `:key`（不再把已载入 Release 放进 key）。若 Release 变化也重挂载，开舱瞬间的铰链动画会被跳过，整台机器像“弹了一下”。
- 新机型（v0.4）：
  - `Classic Cassette`：170×224，位于舞台 x=146..316 / y=8..232。146px 蓝色前面板在左长边铰链上翻开 104°；40×130 窄竖窗、白色上箭头、`TPS-L2` 小字；磁带 100×158 竖放，竖直标签 38×56；顶部双耳机孔、橙色 HOTLINE；银色侧条 24px，四键 REW / PLAY / FF / STOP·EJECT。打开时翻盖在 x≈105..146 内，不遮侧键。
  - `Classic CD`：210×234，位于 x=95..305 / y=4..238；顶面 210×194 近方形，后铰链圆盖 178px；OPEN 三角键在右前；前面 42px 高，LCD 与四键；下左透明扇形窗、红色 BASS 指示、`D-50` 小字；圆盖翻开 84°，打开时显示深色内衬与白标签，碟仓完全露出。
- 两台硬件不印 `SPINDLE` / Sony / Walkman / Discman 字标，仅在面板保留 `TPS-L2` / `D-50` 型号小字；`docs/MODEL_HISTORY.md` 记录参考来源。
- REW/FF 是**点按锁存**：`toggleScan(dir)` 第一次 emit `scan-start`，同方向再点 emit `scan-end`，反方向 emit `scan-start(other)`；没有 pointer-hold / keydown-hold 监听。STOP/EJECT 播放或扫描时 emit `pause`，已停时 emit `toggle-door`；盖子负责手动合上。

## 6. 播放引擎

`src/core/player.ts` 以 Release 为播放单元：

- 播放状态：`idle / loading / paused / playing / scanning / ended / error`。
- 节目时间轴：`programPrefixMs + trackPosition`。锁存扫描直接在这个时间轴上移动，结束时解析到对应曲目/偏移。
- 扫描由 `scanStart/scanEnd` 控制；`tickScan` 在到达时间轴头/尾时自动 `finishScan`（带尾进入 ended，开头回到第一首暂停），对应老 Walkman 的自动关机，不再停在边界空转。
- 取流缓存 8 分钟；播放时预取下一首；音频错误会强制重解析后重试一次。
- 自动曲目切换只在 `audio.ended` 后发生；最后一首结束进入 `ended`，不跨 Release。
- `cueToProgram(progress, autoPlay)` 服务于黑胶落针；不影响磁带/CD 的扫描与切轨。
- 换形式不再承诺“音乐不中断”：这是 v0.2 起保留的仪式取舍。

## 7. 数据、迁移与取流

- 领域模型仍是 `Release { title, artist, coverUrl, tracks[] }` + `Track { bvid, cid, title, page, durationSec }`。
- 数据目录：Windows `%APPDATA%\com.spindle.desktop`。`library.json` 与 `settings.json` 原子写入，带 `.bak`。
- 旧机型 ID 映射到 `classic-cassette` / `classic-cd` / `classic-turntable`；活动形式只接受 `cassette` / `cd`，旧的 vinyl 会回退为 cassette；`autoPlayOnDrop` 强制 false 并写回。
- B 站链路仍为：游客态 cookie → WBI 签名 → view → pages → playurl → 音频流/封面；本地 Axum 代理转发 Range 请求，并保留 token 过期重解析、208/206 处理。
- 本地代理与封面缓存不经过外网 CDN 引用的直链，浏览器只碰 127.0.0.1。

## 8. 皮肤契约

- 注册表有三个 `SkinDescriptor`：`classic-cassette`、`classic-cd`、`classic-turntable`；前两者由 `FAMILIES` 暴露给界面，`classic-turntable` 仅保留源码能力。
- `SkinDeckProps { model, doorOpen?, interactive? }`；`DeckEmits` 包含 `toggle-door`、`needle-drop`、`needle-lift` 等意图。
- 皮肤只读 `DeckModel`，通过 emit 表达操作意图；不能直接暂停引擎或写入模型。
- 磁带/CD 皮肤以 `doorOpen` 渲染舱门或碟盖；黑胶皮肤接受但忽略 `doorOpen`。
- v0.4 的磁带皮肤用 `pause`/`toggle-door` 实现 STOP/EJECT 双段行为，用 `scan-start`/`scan-end` 实现锁存扫描；CD 皮肤用 `toggle-door` 区分 OPEN 与合盖，`toggle`/`pause`/`previous`/`next` 驱动四键。
- 每个皮肤带一个 `RackItem`：磁带、CD 盒、唱片封套。
- 原来的 5 台自创机型和 TopBar/Rack/SkinDeckHost 已删除，仍可在 `v0.1.0` 标签找到。

## 9. 服务面板

- `Sheet.vue` 在 v0.3 去掉了半透明模糊与大投影（修“异常阴影”）；v0.4 进一步改成**满版纸页**：`.sheet-scrim` 无 padding、纸色底，`.sheet-card` 宽高 100%、无圆角/边框/投影，旧版右对齐 610px 卡片留下的黑色侧边与上下横边消失。
- 面板打开时区域切到 760×660 的 `workspace`，纸页直接铺满；关闭后回到 pet/shelf。纸质页眉、滚动体与页脚保持，内容字体与纹理不变。
- 服务页的页面内容从固定 610px 改为随窗口铺开；设置页的 01 形式卡、02 声音、03 桌面、04 参考机型、05 关于按单列排布。
- `SettingsSheet` 第 04 节“参考机型”展示 TPS-L2 / D-50 的年份、尺寸、重量、开盖方式和设计来源，来源与出处见 `docs/MODEL_HISTORY.md`。

## 10. 当前边界

1. 不做搜索、登录、离线缓存、歌词、跨设备同步。
2. 不做长视频内部按章节切曲；一个 Track 就是一段视频或一个分 P。
3. 服务页改为满版纸页后仍沿用纸质风格；下一轮可继续把表单语言改成硬件铭牌风格。
4. 仅 Windows 构建验证；当前交付便携 exe，未生成安装器。
5. 黑胶转盘保留实现但没有 UI 入口；如需恢复，应把 vinyl 加回 `FAMILIES` 和设置里的形式选择，并重建 `SKINS` 中对应入口。
6. 磁带机没有复刻 TONE、左右声道音量滑杆、HOLD 与独立 PAUSE 键；CD 没有手动掀起 150mm 的两段开盖。两者均只做应用内可用的简化。
7. 跨 DPI 显示器移动、显示器拔插后没有重算窗口区域；窗口区域为固定矩形 `236×240`（x=88..324）/ `560×270`（x=88..648）/ `760×660`。
