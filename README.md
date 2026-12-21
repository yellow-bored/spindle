# Spindle

> 一台住在桌面上的微型唱片机。把 B 站视频整理成 Release，再用经典磁带机或 CD 机，按真实的操作顺序听它。

**Codename: Spindle · 0.3.0**

![Classic Cassette](docs/screenshots/cassette.jpg)

## 这一版

- **小**：可见的桌宠主体仍是 `400×240`（上一版 `1200×720` 的 1/9 面积）。
- **不刷新**：外壳窗口固定不动，只改变 Windows 可见区域。悬停打开唱片架时，磁带机/CD 机不会移动、不会重新布局、不会重载。
- **更安静**：常态只显示机器。唱片架平时隐藏，鼠标停留约半秒、点击机身，或打开舱门时，才从机器**右侧**滑出；鼠标离开可见区域即收起。
- **两种形态**：界面和设置里只保留 **磁带（TAPE）** 与 **CD**。黑胶转盘代码保留在仓库里，但本版不再有入口。
- **经典复刻**：
  - 磁带：**Sony Walkman TPS-L2** 的蓝银配色、双耳机插孔、橙色 HOTLINE 键、正面带舱、侧面机械键。
  - CD：**Sony D-50** 的深色方形机身、顶部大圆掀盖、前部 LCD 与窄条按键。
  - 设备本体不印 Sony / Walkman / Discman 的 Logo 或字标；历史和出处写在“调校”的“参考机型”里。
- **仪式**：
  - 磁带：打开带舱 → 放入磁带 → 合上舱门 → 按 PLAY。
  - CD：掀开碟盖 → 放入光盘 → 合上碟盖 → 按 PLAY。
  - 打开舱门/碟盖会取下当前唱片；放入后停在“已暂停”，不会自动播放。

| 唱片架（紧贴机器右侧） | 带舱打开、磁带放入 |
| --- | --- |
| ![Shelf](docs/screenshots/shelf.jpg) | ![Cassette open](docs/screenshots/cassette-open.jpg) |
| **Classic CD** | **调校中的参考机型档案** |
| ![Classic CD](docs/screenshots/cd.jpg) | ![Settings history](docs/screenshots/settings-history.jpg) |

## 操作方式

- **显示唱片架**：鼠标在机器上停留约 480ms，点击机身，或打开带舱/碟盖。机器本身不会移动；唱片架在右侧展开。
- **移动窗口**：唱片架打开时，拖动顶栏左侧的竖点握把。
- **换歌**：把唱片架里的磁带或 CD 盒拖进机器。磁带/CD 必须先打开舱门；关着时拖入会被拒绝并提示。放入后停在暂停，合上舱门再按 PLAY。
- **换形式**：唱片架顶栏的 `TAPE` / `CD` 按钮循环切换。切换会取下当前唱片并停止播放；黑胶选项已撤下。
- **其他入口**：唱片架顶栏还有曲目、调校、导入（`+`）；有错误时会出现重试。全部按钮只在唱片架展开时出现。
- **调校**：音量、音质、置顶、机械音效、鼠标穿透、收进托盘和退出。第 04 节“参考机型”记录 TPS-L2 与 D-50 的年份、历史和设计来源。
- **托盘与快捷键**：关闭窗口收进托盘；`Ctrl+Alt+L` 锁定/恢复鼠标穿透。穿透状态下悬停不会弹出唱片架。

## 当前机型

| 形式 | 机型 | 参考 |
| --- | --- | --- |
| cassette | Classic Cassette | 1979 Sony Walkman TPS-L2 |
| cd | Classic CD | 1984 Sony D-50 |
| vinyl | Classic Turntable | 代码保留，本版不在界面出现（前版“黑胶可移动唱针”实现仍在源码里） |

两台在用的硬件上，`SPINDLE` 印字、自创型号名和多余面板已经移除（未进入 UI 的黑胶源码里仍保留旧标识）。界面的品牌名只保留在设置、托盘等应用外壳中；外壳与参考机型没有厂商关联。详见 [docs/MODEL_HISTORY.md](docs/MODEL_HISTORY.md)。

## 已实现

- B 站 BV 号/完整链接导入；多 P 视频自动拆为多首。游客态 WBI 签名、真实取流、本地回环 Range 代理。
- Release → Track 两级模型；一个 Release 可以是单曲、专辑、演出或自建歌单。
- 唱片架“+”可新建空白自制唱片，再改名、追加 BV、上下移动、移除或删除曲目。
- 标题、曲目、封面与设置持久化；封面缓存到本地。
- 播放、暂停、上一首/下一首、磁带按住快进/快退、曲目跳转；CD 播放；黑胶落针定位代码仍保留。
- 悬停/点击唱片架、右边缘对齐的固定窗口区域、托盘、置顶、`Ctrl+Alt+L` 穿透切换。
- 原创纹理/图标/合成音效和经典硬件 CSS/SVG，无外来图片素材。

## 已知边界与默认取舍

- **1/9** 按面积计算，所以可见主体为 `400×240`。为了避免 WebView 重排，主窗口外层是固定的 `760×660`，真正的可见/可点击区域由 Windows region 控制（桌宠 400×240、唱片架 660×270、工作区 760×660）。窗口外区域对鼠标透明。
- **黑胶**：上一版同一段反馈里既要求“桌宠只保留 CD/磁带”，又要求“黑胶可移动唱针”。本次按最新的“只保留 CD/磁带”撤下了黑胶入口；转盘与唱针代码保留，需要时可以接回。
- 换形式会停止播放并取下当前唱片；这是为了不绕过开舱仪式。
- 调校、曲目、制作台、导入仍沿用上一版的纸质服务卡片（默认隐藏），下一轮可以继续改成经典硬件语言。
- 不支持搜索、登录、离线缓存、歌词、跨设备同步。长视频内部按章节切歌未做；多 P 视频和多个 BV 组成的 Release 已支持。
- 仅验证 Windows 10/11 x64；尚未做 macOS/Linux 构建。当前提供便携版，未生成 NSIS 安装器。

## 运行与构建

本机便携包：`releases/Spindle-0.3.0-win-x64/Spindle.exe`。

```bash
pnpm install
pnpm tauri dev        # 开发
pnpm typecheck
pnpm test             # 前端时间轴测试
cd src-tauri && cargo test
pnpm tauri build --no-bundle
```

需要 Node 24、pnpm 11、Rust stable 与 WebView2。素材重新生成：`python scripts/generate_assets.py`。

## 数据位置

- 曲库、设置、封面缓存：`%APPDATA%\com.spindle.desktop/`
- 启动时会把旧机型 ID 映射到当前机型；旧的 `vinyl` 活动形式会退回 cassette；`autoPlayOnDrop` 强制关闭。
- 验收前的备份在 `D:\Music\backups\`。

## 文档

- [验收记录](docs/ACCEPTANCE.md)
- [参考机型档案与出处](docs/MODEL_HISTORY.md)
- [改版取舍与交接](docs/PET_MODE_BRIEF.md)
- [架构](docs/ARCHITECTURE.md)
- [扩展皮肤](docs/SKINS.md)
- [原创素材](docs/ASSETS.md)
- [第三方说明](THIRD_PARTY_NOTICES.md)

## 致谢与声明

- 参考机型：Sony Walkman TPS-L2（1979）与 Sony D-50（1984）。造型参考不代表 Sony 的认可或参与，设备未使用其 Logo。
- 取流思路参考 [Bili Music](https://github.com/Jmiao11/bili-music)（MIT）与 [bilibili-API-collect](https://github.com/SocialSisterYi/bilibili-API-collect)。
- Spindle 是非官方个人项目，与哔哩哔哩无关联；用户导入的视频、标题、封面归各自权利人所有。本项目不提供下载或再分发功能。
- 字体使用 SIL Open Font License，许可文本在 `public/licenses/`。
