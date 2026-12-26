# 已发布版本迁移记录

> 历史迁移说明。以下入口属于对应发布阶段。升级到最新版本请查阅[版本迁移](../release.md#版本迁移)。现行范围见[能力矩阵](../capabilities.md)，接入与维护见[文档索引](../README.md)。

## 公开命名

[问题清单](issues.md)中的 P5.4 已采用以下六项改名。适用于 `halo-rules 0.4.0` 和 `halo-flows 0.2.0`。两个库都不提供旧名别名。

### Rust 接口

| 旧名 | 新名 | 调用方调整 |
| --- | --- | --- |
| `ErrorCode` | `error::Code` | 分别使用 [rules::error::Code](../../src/error/code.rs) 和 [flows::error::Code](../../flows/src/error/code.rs)。保留 `Error`、`code()` 和各自的枚举成员 |
| `IntoFacts` | [fact::Input](../../src/fact.rs) | 泛型约束和自定义实现使用 `rules::fact::Input`，方法仍为 `into_facts()`。直接传 `Fact` 或 `Vec<Fact>` 的代码无需改动 |
| `UpdatedFact` | [Update](../../src/model/update.rs) | `decision.updates` 中的每条记录描述一次字段写入 |
| `Invocation` | [Command](../../src/model/command.rs) | `invoke` 渲染出的命令由宿主执行 |
| `Decision.invocations` | [Decision.commands](../../src/model/decision.rs) | 调整字段访问、构造和解构。元素类型为 `rules::Command` |
| `Stats.selected_hits` | [Stats.selected](../../src/stats.rs) | 表示策略选中的命中数，`hits` 保留筛选前数量 |

### JSON 输出

完整决策中的两个必填字段改名。旧键不能替代新键。持久化完整决策的宿主需要更新历史数据、快照和读取字段的查询。

| 旧路径 | 新路径 | 值 |
| --- | --- | --- |
| `invocations` | `commands` | 按执行顺序排列的命令数组，每项包含 `name`、`args`、`ruleId`、`bindings` |
| `stats.selectedHits` | `stats.selected` | 策略选择后的命中数 |

例如，两个订单均命中，`first` 选中其中一个，规则执行两次 `invoke`。此时 `stats.hits` 为 2，`stats.selected` 为 1，`stats.commands` 为 2，根字段 `commands` 有两条记录。

Flow 默认传递相同的完整决策。`output: "facts"` 的消息形状不变，两种模式都会校验完整决策的字节预算。仅这两个键的变化使同一份紧凑 JSON 减少 7 字节。规则输入的 `schemaVersion` 和 `invoke` 动作保持不变。

[决策测试](../../tests/decision.rs)验证字段、顺序和旧键拒收。[生命周期测试](../../tests/lifecycle.rs)验证精确字节上限。[独立消费工程](../../ci/consumer/tests/api.rs)对照自定义输入、默认输入、两种错误码和 Flow 输出。

## 版本变化

升级到 0.4.0 时，删除 `Limits` 初始化中的 `max_evaluations`、`max_frontiers`、`max_dependencies`。它们只用于内部增量实验，公开扫描执行不受影响。计划缓存改用链式 LRU，容量和字节上限的语义不变。性能样本及限制见[实测结果](benchmarks.md#17-发布后复查)。

0.4.0 的 Event 新增必填 `rule_id`，JSON 对应 `ruleId`。宿主需更新手动构造的事件、旧事件数据和完整决策的字节预算。`Engine::explain` 的错误类型改为 `rules::explain::Failure`，通过 `failure.error` 读取装箱的原始错误，`failure.steps` 仅保留已到达的模式。`execute` 的错误类型不变。模板错误路径细化到字段和数组下标，表达式预算错误的 `location()` 标记预算名。

升级到 0.5.0 时，移除重复的 `rules::evaluate` 和 `rules::evaluate_with_limits`。使用
`Engine` 构建实例后调用 `execute`。

升级到 0.6.0 时，新增 `Engine::validate` 和 `Compiler::validate`，可在不保留引擎的情况下校验定义。

升级到 0.7.0 时，新增 `Engine::check` 和 `Engine::limits`，以及 `Runner::check` 和
`Runner::limits`。预检只处理执行开始前必然失败的事实、消息大小和初始 pending
限制，动态分支、汇聚、组件调用和输出限制仍在运行阶段检查。

Flow 0.5.0 可通过 `Options::with_observer` 观察节点与路由，通过 `Runner::explain` 获取调用步骤。汇聚错误的目标与输入来源可分别从 `node()`、`join()` 读取。[观察示例](../../flows/examples/observe.rs)展示了如何取回底层规则错误。
