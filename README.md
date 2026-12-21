# Spindle

> **Spindle（主轴）**：把 B 站公开视频压成实体发行物的桌面唱片机。  
> 唱盘有主轴，磁带卷轴也有主轴。

Spindle 不是列表播放器，也不是“换了皮肤的迷你音乐 App”。桌面上只摆两件东西：一只**唱片架**和一台**播放器**。一个 B 站视频（或一组视频）被压成一张唱片，放进唱片架；把唱片拖进机器，它才开始播放。一级对象是整张唱片，二级才是曲目。

![Field Note 磁带机与磁带架](docs/screenshots/field.jpg)

第一版包含 **5 台原创机器**：3 款磁带机、1 款便携 CD 机、1 台黑胶唱盘。所有外壳、纹理、图标、音效均由本仓库代码生成，没有使用来源不明的图片素材。

| 磁带 · Pocket One | 磁带 · Studio 77 |
| --- | --- |
| ![Pocket One](docs/screenshots/pocket.jpg) | ![Studio 77](docs/screenshots/studio.jpg) |
| **CD · Discman One** | **黑胶 · Turntable 33** |
| ![Discman One](docs/screenshots/cd.jpg) | ![Turntable 33](docs/screenshots/vinyl.jpg) |

## 现在能做什么

- **从 BV 导入**：在导入面板输入 BV 号或完整 B 站视频链接。多 P 视频会自动展开为同一张唱片里的多首曲目。第一版不做搜索，也不需要登录。
- **按 Release 听歌**：唱片架展示 Release；拖进播放器后按顺序播放，曲间断开则自动接下一首，整张放完就停止，不会自动接下一张。
- **真实取流**：Rust 后端完成游客身份、WBI 签名、`view/playurl` 解析与音频轨选择，通过仅监听 `127.0.0.1` 的本地代理把带 `Referer/Range` 的音频流交给播放器。
- **五种机型 / 三种播放形式**：
  - 磁带 · **Field Note**：橄榄绿便携录音机风格，机械式 VU 表、钢琴键、透明带舱。
  - 磁带 · **Pocket One**：蓝色阳极铝随身听，橙色耳机线与发泡耳罩。
  - 磁带 · **Studio 77**：胡桃木侧板、拉丝黑面板、双 VU 表、玻璃带舱的三磁头卡座。
  - CD · **Discman One**：珠光白便携 CD 机，上翻烟色舱盖，旋转盘面、点阵 LCD。
  - 黑胶 · **Turntable 33**：胡桃木底座、铝转盘、铜色唱臂与 33⅓ 转唱盘。
- **像操作机器一样操作**：拖拽装载、播放/暂停、按住快进/快退、弹出、曲目内页、逐曲跳转。磁带机的快进快退是“时间轴扫描”，不会对每一段 B 站音频做高速取流。
- **自制唱片**：导入面板可以新建空白自制唱片；制作台支持改名、追加曲目、上移/下移、移除、删除；追加曲目不会打断正在播放的唱片。
- **换机器不打断音乐**：顶栏直接切换播放形式；模型拨片循环切换当前形式的皮肤；“调校”面板提供完整列表。
- **真正像个桌面摆件**：透明无边框窗口、默认置顶、托盘、隐藏到托盘（Alt+F4/关闭窗口也收进托盘）、锁定鼠标穿透（托盘或 `Ctrl+Alt+L` 恢复）、界面音效可关、数据本地保存。

## 第一版下载与启动

**Windows 10/11 x64 便携版：**

```text
releases/Spindle-0.1.0-win-x64/Spindle.exe
```

双击即可。需要系统自带的 WebView2 Runtime（Windows 10/11 通常已安装）。第一版没有自动更新，也不需要安装器。

首次启动是空唱片架。点击 **导入 BV**（或架子上的加号），输入例如 `BV1GJ411x7h7`，压出第一张唱片，然后把它拖进机器。

> 这里是个人项目的第一版；B 站接口非官方且可能变化。Spindle 不下载、不导出、不重新分发音视频，也不绕过登录、会员或地区权限。

## 快速上手

1. **导入**：顶栏“导入 BV”或架子上的加号。
2. **装载**：把架子上的磁带/CD/纸套拖到机器上，松手后自动播放（可在“调校”里关闭自动播放）。
3. **磁带机**：按住 REW/FF 快退/快进，松开返回播放位置；`INDEX`/`TRACKS` 打开曲目内页，`EJECT` 弹出。
4. **CD 机**：`OPEN` 弹出，`REW`/`FF` 按住扫描，`PREV`/`NEXT` 逐曲切换，`TRACKS` 打开内页。
5. **黑胶**：`START/STOP` 启停转盘，`EJECT` 弹出，`TRACK LIST` 打开曲目内页。黑胶没有快进快退，选曲靠曲目内页。
6. **自制歌单**：导入面板 → “新建空白自制唱片” → 在制作台起名、追加 BV、排序、保存 → 装到机器上。
7. **换机器**：顶栏 `TAPE / CD / VINYL` 切换形式，`MODEL` 循环当前形式的机型；“调校”里有完整列表、音质、音量、置顶与音效设置。

### 硬件控件的真实边界

- 音量、音质当前在“调校”面板里调整。  
- CD 面板上的 `HOLD / BASS BOOST` 与 Studio 77 的输出/平衡旋钮是外观细节，不改变音频。  
- 黑胶的 `33 / 45` 与 `PITCH` 会改变转盘的**视觉转速**，但不会改变音频音高或速度。  
- 磁带/CD 的 `REW / FF` 是节目时间轴扫描：按久了会快速移动播放位置，松开后重新取当前曲目并续播；它的目的是保证跨多个 B 站视频也能稳定工作。

## 数据放在哪里

Windows：

```text
%APPDATA%\com.spindle.desktop\
├── library.json     # 唱片、曲目（只存 BVID/CID，不存会过期的音频直链）
├── settings.json    # 形式、机型、音量、音质、窗口偏好
├── covers\          # 按 URL 哈希缓存的封面
└── *.bak            # 上一次成功保存的备份
```

写入采用临时文件 + 备份的原子方式。曲库文件损坏时不会用空数据覆盖；`library.json.bak` 可用于手动恢复。封面从 B 站下载后本地提供，音频不落盘。

## 技术栈

- **桌面壳**：Tauri v2（窗口透明、无边框、置顶、托盘、全局快捷键、窗口位置记忆）
- **后端**：Rust、Axum 本地媒体代理、reqwest、serde
- **前端**：Vue 3、TypeScript、Vite
- **视觉**：手写 SVG / CSS transforms / 程序生成 PNG 纹理，不使用重型 3D 或动画引擎
- **素材**：Python（Pillow + numpy）生成纹理、图标、演示音轨与合成音效；字体使用 Fontsource 打包的 OFL 字体

## 开发与构建

前置：Node.js ≥ 22、pnpm、Rust 稳定版（MSVC 工具链）、WebView2、Python 3（仅重新生成素材时需要，依赖 Pillow/numpy）。

```bash
pnpm install
pnpm dev                 # 浏览器预览：自动使用 mockBridge，不访问真实 B 站
pnpm tauri dev           # 真实桌面应用（dev，使用 Vite）
pnpm typecheck
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml live_probe -- --ignored --nocapture
pnpm tauri build --no-bundle   # 产出 src-tauri/target/release/spindle.exe
```

> `live_probe` 会访问真实的 B 站公开接口，因此被标记为 ignored；常规测试不联网。

重新生成全部原创素材：

```bash
python scripts/generate_assets.py
```

浏览器预览使用 `src/core/mockBridge.ts` 和 `public/demo` 下的演示内容；真实桌面应用使用 `src/core/tauriBridge.ts`，不会把演示库混入你的曲库。

## 项目结构

```text
src/
  App.vue                     应用编排：拖拽、面板、曲库、设置、音效
  core/
    types.ts                  Release / Track / Settings / DeckModel
    player.ts                 播放状态机、节目时间轴、扫描、预加载
    timeline.ts               纯函数：Release → 节目位置映射
    bridge.ts                 AppBridge 接口
    tauriBridge.ts / mockBridge.ts
    sfx.ts                    界面音效服务
    palette.ts                封面配色与时间格式化
  skins/
    types.ts                  皮肤契约
    index.ts                  皮肤注册表
    cassette/field/           Field Note（含可复用磁带外观）
    cassette/pocket/          Pocket One
    cassette/studio/          Studio 77
    cd/discman/               Discman One
    vinyl/turntable/          Turntable 33
  components/                 顶栏、唱片架、服务卡片、制作台、曲目卡
  styles/                     设计令牌、全局表单样式
public/                        textures、sfx、demo、licenses、favicon
src-tauri/
  src/bilibili.rs             游客身份、WBI、视频/音频解析
  src/proxy.rs                Range 音频代理与封面服务
  src/library.rs              曲库/设置/原子写入
  src/commands.rs             Tauri 命令与窗口/托盘逻辑
  src/state.rs / main.rs
  src/lib.rs                  应用启动、托盘、全局快捷键
scripts/generate_assets.py    纹理、图标、音效、演示素材
docs/                         架构、皮肤扩展、素材与验收记录
```

## 扩展一台新机器

添加皮肤只需要两个 Vue 组件和一个注册项。完整契约、当前 5 台机器的实现要点与常见坑见 [docs/SKINS.md](docs/SKINS.md)。核心规则：

- `Deck.vue` 读取 `DeckModel`，只 `emit` 操作意图；不访问网络、不碰音频元素、不改状态。
- `RackItem.vue` 只负责架子上的物件外观；点击、拖拽、投放由壳层处理。
- 在 `src/skins/index.ts` 的 `SKINS` 中增加一条 `SkinDescriptor` 即可出现在顶栏 `MODEL` 循环和调校列表中。
- 新增播放形式（超出 cassette / cd / vinyl）还需要同步扩展 `FormFamily`、`FAMILIES`、后端设置校验和默认值。

## 测试与验收

已完成的自动化与真实验收见 [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md)，包含真实 B 站取流、Tauri 本地代理播放、唱片制作台流程与已知边界。第三方归属见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

## 已知限制（第一版）

- 不做搜索、点赞收藏导入或 B 站账号登录；也不能去广告、绕过付费/会员/地区限制。
- 不支持离线缓存、导出音视频、歌词、云同步。
- 一个长视频内的多首歌不会自动切分；多 P 视频、多个 BV 组成的 Release 已经支持。
- 关闭窗口/Alt+F4 是隐藏到托盘，不是退出；退出请用托盘菜单或调校面板。
- 不保存播放进度到下次启动。
- 部分装饰硬件控件不驱动音频（见上文“硬件控件的真实边界”）。
- 仅支持 Windows 桌面；macOS/Linux 未验证、未构建。

## 致谢与声明

- B 站接口与 WBI 流程参考了 [bilibili-API-collect](https://github.com/SocialSisterYi/bilibili-API-collect) 的公开整理，并以 [Bili Music](https://github.com/Jmiao11/bili-music)（MIT）的技术路线作为对照。Spindle 的 Rust 实现、视觉、播控与素材均为本项目原创。
- 字体：Fraunces、DM Sans、IBM Plex Mono、Caveat，均使用 SIL Open Font License；许可证随包存放在 `public/licenses/`。
- Spindle 是非官方个人项目，与哔哩哔哩无关联。B 站音视频、封面与标题的权利归原作者/权利人所有；请遵守 B 站用户协议与当地法律。
- 项目目前未指定开源许可证；在公开发布前请先决定授权方式。字体与第三方依赖仍受各自许可证约束。
