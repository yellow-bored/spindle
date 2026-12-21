# Spindle

> 一台住在桌面上的微型唱片机。把 B 站视频整理成 Release，再用经典磁带机、CD 机或黑胶唱盘，按真实的操作顺序听它。

**Codename: Spindle · 0.2.0「桌面摆件」**

![Spindle Classic Cassette](docs/screenshots/cassette.jpg)

## 这一版

- **小**：常态窗口为 `400×240`，面积约为上一版 `1200×720` 的 1/9。
- **安静**：平时只显示机器本身。唱片架、模式切换、曲目、调校、导入按钮全部隐藏；鼠标停留、点击机身，或打开舱门时，唱片架才从左侧滑出。
- **经典**：只保留三台经典复刻——便携磁带机、便携 CD 机、直接驱动唱盘。上一版的三台自创磁带机、便携机、黑胶都已从界面和代码中退役（保留在 `v0.1.0` 标签里）。
- **仪式**：
  - 磁带：打开带舱 → 放入磁带 → 合上舱门 → 按 PLAY。
  - CD：掀开碟盖 → 放入光盘 → 合上碟盖 → 按 PLAY。
  - 黑胶：放上唱片 → 用手拖动唱臂落针；抬起唱臂暂停。
- **真实操作**：放入磁带/CD 不会自动播放；舱门打开时播放、快进、快退键都是失效的。打开舱门/碟盖会把当前唱片取下。

| Classic CD | Classic Turntable |
| --- | --- |
| ![Classic CD](docs/screenshots/cd.jpg) | ![Classic Turntable](docs/screenshots/vinyl.jpg) |
| **磁带舱打开 + 唱片架** | **唱片架（悬停/点击出现）** |
| ![Cassette compartment open](docs/screenshots/cassette-open.jpg) | ![Compact shelf](docs/screenshots/shelf.jpg) |

## 操作方式

- **显示唱片架**：鼠标在机器上停留约半秒，或点击机器外壳；打开带舱/碟盖也会自动显示。鼠标移出窗口后收起，窗口缩回 `400×240`。
- **移动窗口**：唱片架打开时，拖动顶栏左侧的竖点握把。
- **换歌**：把唱片架里的磁带、CD 盒或唱片拖进机器。
  - 必须先打开磁带/CD 的舱门；门关着时拖入会被拒绝，并在底部提示。
  - 放入后停在“已暂停”，合上舱门再按 PLAY 才开始。
- **换形式**：唱片架顶栏的 `TAPE / CD / VINYL` 按钮循环切换。切换前请先把当前唱片从机器上取下；切换时会自动弹出并停止当前播放。
- **其他入口**：唱片架顶栏包含切换形式、曲目、调校、导入（`+`），按状态会出现重试或“取下唱片”。
- **曲目页**：在曲目页点击任意曲目即可跳转；曲目会自动顺序播放到本张唱片结束。
- **调校**：音量、音质、置顶、机械音效、鼠标穿透、收进托盘和退出都在这里；切换形式会取下当前唱片。
- **托盘与快捷键**：关闭窗口只收进托盘；`Ctrl+Alt+L` 锁定/恢复鼠标穿透。托盘菜单可以显示窗口、切换穿透或退出。

## 当前机型

| 形式 | 机型 | 说明 |
| --- | --- | --- |
| cassette | Classic Cassette | 蓝银便携磁带机、顶置机械键、可翻开的带舱、磁带窗与卷轴 |
| cd | Classic CD | 银色圆角方形便携 CD 机、圆形上翻盖、单色 LCD、物理按键 |
| vinyl | Classic Turntable | 石墨色唱盘、金属转盘、可拖动唱臂、唱片封套架 |

界面上没有真实厂商名称或 Logo；屏幕上的 `SPINDLE` 是本项目的代号。唱片架物件、服务卡片和所有按钮都只在需要时出现。

## 已实现

- B 站 BV 号/完整链接导入；多 P 视频自动拆为多首。游客态 WBI 签名、真实取流、本地回环 Range 代理。
- Release → Track 两级模型；Release 可以是单曲、专辑、演出或自建歌单。
- 唱片架的“+”可以新建空白自制唱片，再改名、追加 BV、上下移动、移除或删除曲目。
- 每张唱片的封面下载到本地缓存；标题、封面、曲目位置持久化。
- 真实播放、暂停、上一首/下一首、磁带按住快进/快退、CD 逐曲、黑胶落针定位。
- 窗口动态模式：`400×240` 常态、`720×260` 唱片架展开、`760×660` 临时工作区。
- 置顶、托盘、隐藏到托盘、全局快捷键切换鼠标穿透；透明无边框窗口；自动记住位置。
- 所有外观、纹理、图标、合成音效都由仓库的 `scripts/generate_assets.py` 与 CSS/SVG 生成，没有外来图片素材。

## 已知边界与默认取舍

- **1/9** 按面积计算，因此常态窗口为 `400×240`（长宽各 1/3）；展开的唱片架和工作区只是临时交互尺寸。
- 用户本轮同时要求“桌宠只保留 CD/磁带”和“黑胶可移动唱针”。当前实现**把黑胶保留为第三种可切换形式**；如果后续确定桌宠完全不需要黑胶，可以在模式切换和调校中去掉它。
- 切换形式会停止播放并取下当前唱片；这是为了不绕开“开门 → 放入 → 关门 → 播放”的流程。若希望换形式时继续播放，可以再调整。
- 调校、曲目、制作台、导入仍是 v0.1 的纸质服务卡片；它们只作为隐藏工作区出现，不参与常态桌宠。下一轮可以按经典硬件语言继续简化。
- 不支持搜索、登录、离线缓存、歌词、跨设备同步。长视频内部按章节自动切曲未做；多 P 视频和多个 BV 组成的 Release 已支持。
- 仅验证 Windows 10/11 x64；尚未做 macOS/Linux 构建。未生成安装器，当前是便携版 exe。

## 运行与构建

本机验收包：[Spindle-0.2.0-win-x64/Spindle.exe](releases/Spindle-0.2.0-win-x64/Spindle.exe) · [整包 zip](releases/Spindle-0.2.0-win-x64.zip)。

```bash
pnpm install
pnpm tauri dev        # 开发
pnpm typecheck
pnpm test             # 前端时间轴测试
cd src-tauri && cargo test
pnpm tauri build --no-bundle
```

需要 Node 24、pnpm 11、Rust stable 与 WebView2。素材重新生成：

```bash
python scripts/generate_assets.py
```

## 数据位置

- 曲库、设置、封面缓存：`%APPDATA%\com.spindle.desktop/`
- 本机已有曲库与设置会在首次启动 0.2.0 时迁移：旧版自创机型 ID 自动映射到三台经典机，`autoPlayOnDrop` 强制关闭。
- 验收前的备份在 `D:\Music\backups\`（`before-qa...`、`before-v02...`）。

## 文档

- [验收记录](docs/ACCEPTANCE.md)
- [桌面摆件改版说明与取舍](docs/PET_MODE_BRIEF.md)
- [架构](docs/ARCHITECTURE.md)
- [扩展新皮肤](docs/SKINS.md)
- [原创素材](docs/ASSETS.md)
- [第三方说明](THIRD_PARTY_NOTICES.md)

## 致谢与声明

- 取流思路参考 [Bili Music](https://github.com/Jmiao11/bili-music)（MIT）与 [bilibili-API-collect](https://github.com/SocialSisterYi/bilibili-API-collect)。
- Spindle 是非官方个人项目，与哔哩哔哩无关联；用户导入的视频、标题、封面归各自权利人所有。本项目不提供下载或再分发功能。
- 字体使用 SIL Open Font License，许可文本在 `public/licenses/`；详见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
