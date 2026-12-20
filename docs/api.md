# Public API

两个 crate 的公开接口按职责划分。业务代码优先使用根导出，只有需要扩展或读取诊断时才进入对应模块。

## halo-rules

| 用途 | 入口 |
|---|---|
| 编译和执行 | `Engine`, `Compiler` |
| 执行前预检 | `Engine::check`, `Engine::limits` |
| 输入事实 | `Fact`, `fact::Input` |
| 决策结果 | `Decision`, `Matched`, `Event`, `Update`, `Command`, `FactRef`, `Stats` |
| 策略和模式 | `Policy`, `Mode`, `Limits` |
| 错误 | `Error`, `error::Code`, `error::Phase`, `error::Location` |
| 观察 | `Observer`, `Collector`, `observer::Event` |
| 静态检查 | `Engine::validate*`, `Compiler::validate*`, `inspect::Plan` |
| 解释 | `explain::Report`, `explain::Failure`, `explain::Reason` |
| 缓存 | `Cache` |
| JSON 工具 | `json::parse`, `json::normalize` |

`Compiler`, `Engine`, `Cache` 和 `Limits` 负责运行配置。`Fact` 和 `fact::Input` 负责输入。`Decision`、`Update` 和 `Command` 负责输出。`error`、`observer`、`inspect` 和 `explain` 提供边界信息。

规则执行统一使用 `Engine::from_json*` 或 `Engine::from_value*` 构建引擎，再调用
`execute`、`execute_with_observer`、`explain` 或 `batch`。不再提供只执行一次的
自由函数，避免和可复用引擎重复。

原先的一次性调用应改为 `Engine::from_json(rules)?.execute(facts)?`，需要自定义
限制时使用 `Engine::from_json_with_limits(rules, limits)?.execute(facts)?`。

宿主持有结构化 `serde_json::Value` 时，使用 `Engine::validate_value(value)` 或
`Compiler::validate_value(value)` 做无引擎校验。文本入口继续使用 `validate`，并保留
重复 JSON 键检查。

规则编译器、匹配器、动作调度器、运行时内存和增量实验模块属于实现细节。业务代码不应依赖这些模块。`benchmark` 只在 `internal-bench` 特性下提供内部基准支持。

## halo-flows

| 用途 | 入口 |
|---|---|
| 图和组件 | `Plan`, `Registry`, `Component`, `Factory` |
| 消息和路由 | `Message`, `Route`, `Emit`, `Outcome` |
| 运行 | `Runner`, `run::Options`, `run::Cancellation` |
| 执行前预检 | `Runner::check`, `Runner::limits` |
| 运行上下文 | `Context`, `flow::Context` |
| 结果 | `Output`, `Completion`, `Stats` |
| 错误 | `Error`, `error::Code`, `error::Join` |
| 决策节点 | `decision::register`, `decision::Factory` |
| 观察和解释 | `Observer`, `observer::Call`, `explain::Report`, `explain::Failure` |

根部的 `Context` 保存宿主传入的业务变量。`flow::Context` 是组件执行时使用的只读节点上下文。两个类型分别服务于输入和执行过程，组件签名使用 `flow::Context`。

组件实现只需要依赖 `Component`, `Factory`, `Message`, `Outcome`, `Route` 和 `flow::Context`。图构建依赖 `Plan` 和 `Registry`。批量执行和取消控制依赖 `Runner`, `run::Options` 和 `run::Cancellation`。

## 版本

所有 Cargo 包和文档中的包版本都使用 `major.minor.patch` 三段格式，例如 `0.7.0`。修复使用 patch 位。向使用者提供新能力时增加 minor 位。项目当前保持 `0.x.y`，不通过省略版本段表达版本变化。

`Stats` 只从两个 crate 根导出，两个 `stats` 实现模块均为私有，因此结果类型只有一个公开路径。

Rule IR 的 schema 版本只在编译阶段内部使用，不属于公开 API。
