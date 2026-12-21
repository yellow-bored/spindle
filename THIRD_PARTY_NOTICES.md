# Third-party notices / 第三方说明

Spindle 的原创代码、界面、图标、纹理与合成音效由本项目生成。以下是需要保留的第三方归属与说明。

## 字体

以下字体通过 Fontsource npm 包随构建产物分发，使用 SIL Open Font License 1.1（OFL-1.1）。许可全文随包保存在 `public/licenses/`。

| 字体 | npm 包 | 许可文件 |
| --- | --- | --- |
| DM Sans | `@fontsource-variable/dm-sans` | `dm-sans-OFL.txt` |
| Fraunces | `@fontsource-variable/fraunces` | `fraunces-OFL.txt` |
| IBM Plex Mono | `@fontsource/ibm-plex-mono` | `ibm-plex-mono-OFL.txt` |
| Caveat | `@fontsource/caveat` | `caveat-OFL.txt` |

## 技术参考

- [bilibili-API-collect](https://github.com/SocialSisterYi/bilibili-API-collect)：B 站公开接口、WBI 签名与参数整理的社区资料。
- [Bili Music](https://github.com/Jmiao11/bili-music)：同类桌面客户端的取流、WBI 签名与本地媒体代理路线，作为技术对照（MIT License）。Spindle 的 Rust 实现、Vue 组件、皮肤、播控、素材与界面均为本项目独立编写，没有复制该项目的界面或业务代码。

## 运行依赖

前端运行依赖（Vue、Tauri API 等）与 Rust crate（Tauri、Axum、reqwest 等）保留各自的许可证声明，完整清单见 `package.json`、`pnpm-lock.yaml`、`src-tauri/Cargo.toml` 与 `src-tauri/Cargo.lock`。开发依赖 `playwright-core` 仅用于视觉 QA，不随应用分发。

## 内容与商标

- Spindle 与哔哩哔哩（bilibili）没有关联、合作或官方背书关系。
- 用户导入的视频、标题、封面等内容的权利归各自权利人所有；Spindle 仅读取公开接口并做本地播放，不提供下载或再分发。
- Spindle 是非官方个人项目。v0.4 的磁带机与 CD 机分别以 **Sony Walkman TPS-L2（1979）** 与 **Sony D-50（1984）** 的造型、比例和使用方式为参考；Sony、Walkman、Discman 是其各自权利人的商标。Spindle 与 Sony 没有关联、合作或官方背书关系，也未获其授权。
- 设备本体与界面不印 Sony / Walkman / Discman 的 Logo 或字标；面板保留 `TPS-L2` / `D-50` 型号小字，以便与参考原型对应。完整参考历史、参数与出处见 `docs/MODEL_HISTORY.md`。
- 参考照片由用户提供，仅用于设计对照，不随项目或发布包分发。除参考机型的历史名称与型号小字外，播放器没有使用其他真实品牌名、Logo 或商标作为产品标识。
