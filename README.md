# mwkit

[![Rust](https://img.shields.io/badge/rust-1.82%2B-blue.svg)](https://www.rust-lang.org/)
[![Bevy](https://img.shields.io/badge/bevy-0.15-orange.svg)](https://bevyengine.org/)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

Bevy Narrative Universe Kit（BNUK）是一套基于 [Bevy](https://bevyengine.org/) 0.15 的叙事工具。实体属性放在数据层，叙事事件和 AI 协议放在逻辑层，视觉反馈放在渲染层，三层之间不循环依赖。

属性用归一化浮点表示（通常在 `0.0..=1.0`），名字由调用方决定，例如 `energy`、`mood`、`greed`。AI 侧目前是进程内模拟器，按指令文本生成 JSON 动作，不连接外部模型。

## 布局

```
crates/bnuk_core     物：AttributeMap、NarrativeAnchor
crates/bnuk_logic    性：叙事事件、JSON 协议、本地 AI 模拟器
crates/bnuk_render   象：张力驱动的环境光、属性驱动的光环材质
```

`bnuk_render` 只依赖 `bnuk_core`。示例在应用里同时挂上逻辑插件和渲染插件。

## 使用

要求 Rust 1.82 或更新（与 Bevy 0.15 一致）。

```toml
[dependencies]
bnuk_core = { git = "https://github.com/chy3xyz/mwkit" }
bnuk_logic = { git = "https://github.com/chy3xyz/mwkit" }
bnuk_render = { git = "https://github.com/chy3xyz/mwkit" }
```

```rust
use bevy::prelude::*;
use bnuk_core::BnukCorePlugin;
use bnuk_logic::BnukLogicPlugin;
use bnuk_render::BnukRenderPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            BnukCorePlugin,
            BnukLogicPlugin,
            BnukRenderPlugin,
        ))
        .run();
}
```

从本仓库运行示例：

```bash
cargo run -p bnuk_render --example demo_narrative
cargo run -p bnuk_render --example test_aura
```

`demo_narrative` 的按键：`E` / `D` 调整 energy，`M` / `N` 调整 mood，`T` / `R` 调整世界张力，空格提交一次本地 AI 请求，`Esc` 退出。

着色器位于 `crates/bnuk_render/assets/shaders/aura_material.wgsl`。Bevy 从该 crate 的 `assets/` 目录加载它。

## 开发

```bash
cargo test --workspace
cargo fmt --all -- --check
```

设计规格见 [docs/SPEC.md](docs/SPEC.md)，后续工作见 [docs/ROADMAP.md](docs/ROADMAP.md)。

## 许可证

[MIT](LICENSE)。
