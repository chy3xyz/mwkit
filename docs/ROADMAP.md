# 路线图

## 已有

- `bnuk_core`：动态属性表、按属性记录变更 tick、叙事锚点
- `bnuk_logic`：叙事事件、JSON 动作协议、进程内 AI 模拟器
- `bnuk_render`：张力改变环境光；属性驱动光环材质
- 示例：`demo_narrative`、`test_aura`

## 未做

- 用可配置的 HTTP 客户端替换 AI 模拟器
- 把世界状态事件写进共享资源，而不是只在示例里改 `WorldTension`
- 按 `AtmosphereSettings` 驱动雾
- 解析 `TargetQuery`，把 AI 动作落到具体实体
- 编辑器、网络同步、物理，不在当前 crate 边界内
