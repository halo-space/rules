# 公开接口命名变更

[问题清单](issues.md)中的 P5.4 已采用以下六项改名。适用于工作区候选版 `halo-rules 0.4.0` 和 `halo-flows 0.2.0`。两个库都不提供旧名别名。

## Rust 接口

| 旧名 | 新名 | 调用方调整 |
| --- | --- | --- |
| `ErrorCode` | `error::Code` | 分别使用 [rules::error::Code](../src/error/code.rs) 和 [flows::error::Code](../flows/src/error/code.rs)。保留 `Error`、`code()` 和各自的枚举成员 |
| `IntoFacts` | [fact::Input](../src/fact/input.rs) | 泛型约束和自定义实现使用 `rules::fact::Input`，方法仍为 `into_facts()`。直接传 `Fact` 或 `Vec<Fact>` 的代码无需改动 |
| `UpdatedFact` | [Update](../src/model/update.rs) | `decision.updates` 中的每条记录描述一次字段写入 |
| `Invocation` | [Command](../src/model/command.rs) | `invoke` 渲染出的命令由宿主执行 |
| `Decision.invocations` | [Decision.commands](../src/model/decision.rs) | 调整字段访问、构造和解构。元素类型为 `rules::Command` |
| `Stats.selected_hits` | [Stats.selected](../src/stats.rs) | 表示策略选中的命中数，`hits` 保留筛选前数量 |

## JSON 输出

完整决策中的两个必填字段改名。旧键不能替代新键。持久化完整决策的宿主需要更新历史数据、快照和读取字段的查询。

| 旧路径 | 新路径 | 值 |
| --- | --- | --- |
| `invocations` | `commands` | 按执行顺序排列的命令数组，每项包含 `name`、`args`、`ruleId`、`bindings` |
| `stats.selectedHits` | `stats.selected` | 策略选择后的命中数 |

例如，两个订单均命中，`first` 选中其中一个，规则执行两次 `invoke`。此时 `stats.hits` 为 2，`stats.selected` 为 1，`stats.commands` 为 2，根字段 `commands` 有两条记录。

Flow 默认传递相同的完整决策。`output: "facts"` 的消息形状不变，两种模式都会校验完整决策的字节预算。仅这两个键的变化使同一份紧凑 JSON 减少 7 字节。规则输入的 `schemaVersion` 和 `invoke` 动作保持不变。

[决策测试](../tests/decision.rs)验证字段、顺序和旧键拒收。[生命周期测试](../tests/lifecycle.rs)验证精确字节上限。[独立消费工程](../ci/consumer/tests/api.rs)对照自定义输入、默认输入、两种错误码和 Flow 输出。
