# 设计规格

这是最初的需求规格。实现已经覆盖三层的基础类型、事件和光环材质。规格中的网络同步、物理和外部 LLM 连接尚未实现。`NarrativeEvent` 在实现里多了 `reason`、`description`、`operations` 等字段。

# Project: Bevy-Narrative-Universe-Kit (BNUK)

## 开发需求规格说明书 (v1.0)

**文档目标**：描述 BNUK 的模块边界、属性容器和 AI JSON 协议。
**核心哲学**：三源合恰（Matter-Nature-Form Harmony）。
**工程原则**：ECS 架构、数据驱动、逻辑解耦、属性数学。

---

### 1. 技术栈与环境 (Tech Stack & Context)

* **Language**: Rust (Edition 2021)
* **Engine**: Bevy 0.15+ (Latest Stable)
* **Workspace Structure**: Cargo Workspace
* **Target Platform**: Wasm (WebGPU) / Native (Vulkan/Metal)
* **Key Dependencies**:
* `bevy_replicon` (Networking/Sync)
* `bevy_rapier3d` (Physics)
* `serde`, `serde_json` (Serialization)
* `tokio` / `crossbeam` (Async runtime & channels for AI IO)



---

### 2. 模块架构定义 (Module Architecture)

系统必须严格遵循以下 Crate 依赖层级，禁止循环依赖：

* **L0: `crates/bnuk_core` (物/Matter)**: 基础数据结构、属性系统、ECS 组件定义。
* **L1: `crates/bnuk_logic` (性/Nature)**: 叙事逻辑、AI 代理接口、系统模拟。
* **L2: `crates/bnuk_render` (象/Form)**: 渲染管线扩展、Shader 特效、视觉反馈。
* **Root: `src/**`: 统一导出与应用入口。

---

### 3. 详细功能需求 (Detailed Specifications)

#### 3.1 核心层 (`bnuk_core`) - 属性数学与本体定义

**目标**：实现“属性数学”的基础容器，支持动态扩展实体属性，而非硬编码字段。

* **REQ-CORE-01: 动态属性组件 (`AttributeMap`)**
* **描述**: 一个基于 `HashMap` 的组件，用于存储任意类型的数值属性（如“贪婪值”、“灵性值”）。
* **Struct Definition**:
```rust
#[derive(Component, Reflect, Default, Serialize, Deserialize)]
#[reflect(Component)]
pub struct AttributeMap {
    // Key: 属性名 (e.g., "greed", "mana"), Value: 归一化数值 (0.0 - 1.0)
    pub attributes: HashMap<String, f32>,
    // 记录属性变化的最后 Tick，用于脏检查优化
    pub last_changed_tick: u64, 
}

```


* **Methods**: 实现 `get_attr(key)`, `set_attr(key, value)`, `merge_attrs(other_map)`.


* **REQ-CORE-02: 叙事状态锚点 (`NarrativeAnchor`)**
* **描述**: 标识该实体是一个叙事节点。
* **Fields**: `uuid` (UUID), `role_type` (Enum: Protagonist, NPC, Prop), `interaction_radius` (f32).



#### 3.2 逻辑层 (`bnuk_logic`) - 三源互动与 AI 接口

**目标**：实现“性”的流动，通过事件总线驱动世界变化，并集成 AI 决策。

* **REQ-LOGIC-01: 叙事事件总线 (`NarrativeEvent`)**
* **描述**: 定义 Bevy Event，用于解耦逻辑触发。
* **Enum Definition**:
```rust
#[derive(Event, Debug, Clone)]
pub enum NarrativeEvent {
    // 属性变更事件
    AttributeShift { target: Entity, attr: String, delta: f32 },
    // 场景状态变更 (e.g., "进入至暗时刻")
    WorldStateTransition { new_state: String, intensity: f32 },
    // AI 指令注入
    AiDirectives { raw_instruction: String, target_filter: Vec<Entity> },
}

```




* **REQ-LOGIC-02: AI 异步桥接 (`AiBridgePlugin`)**
* **描述**: 不阻塞主线程的情况下，通过 Channel 与外部 LLM 通信。
* **Implementation**:
* 创建 `AiRequestQueue` (Resource) 存储待处理的上下文。
* 创建 `AiResponseQueue` (Resource) 接收 LLM 返回的 JSON 指令。
* System `poll_ai_responses`: 每帧检查 ResponseQueue，解析 JSON 并触发 `NarrativeEvent`。





#### 3.3 渲染层 (`bnuk_render`) - 象随心转

**目标**：将逻辑层的数值映射为视觉表现（Reactive Rendering）。

* **REQ-RENDER-01: 氛围响应系统 (`AtmosphereReactiveSystem`)**
* **描述**: 监听 `WorldStateTransition` 事件或全局 `AttributeMap`，实时修改环境渲染参数。
* **Logic**:
* Input: 全局资源 `WorldTension` (f32, 0.0-1.0).
* Output: 修改 `AmbientLight.color` (高张力 -> 偏红), `FogSettings.density` (高张力 -> 浓雾).




* **REQ-RENDER-02: 数据可视化光环 (`AuraMaterial`)**
* **描述**: 使用 Custom Shader (`MaterialPlugin`)。
* **Logic**:
* 实体的 `AttributeMap["energy"]` 数值直接绑定到 Shader 的 `uniform float intensity`。
* 实现一个简单的 Noise Shader，其脉动频率由 `intensity` 控制。





---

### 4. 接口协议 (Interface Protocol)

**目标**：定义 AI (LLM) 与 BNUK 交互的标准 JSON 格式。

* **REQ-PROTO-01: LLM 响应 Schema**
AI 模型必须输出符合以下 Schema 的 JSON，系统需实现对应的 `serde` 解析：
```json
{
  "type": "narrative_action",
  "target_query": { "component": "NarrativeAnchor", "with_attr": "greed > 0.8" },
  "operations": [
    { "op": "spawn_effect", "effect_id": "lightning_strike" },
    { "op": "modify_attr", "key": "health", "value": -10.0 }
  ],
  "dialogue": "由于你的贪婪，天罚降临。"
}

```



---

### 5. 验收标准 (Acceptance Criteria)

AI 提交的代码必须包含：

1. **Unit Tests**: 针对 `AttributeMap` 的加减运算逻辑编写测试。
2. **Example Scene**: `examples/demo_world.rs`。
* 包含一个地板、一个玩家实体。
* 按下空格键，模拟 AI 发送指令，改变玩家颜色并生成粒子效果。


3. **Documentation**: 每个 public struct 必须有 Rustdoc 注释，解释其在“三源合恰”模型中的位置。

---
