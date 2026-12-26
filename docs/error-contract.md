# 错误与控制契约

这份契约面向直接调用 `halo-rules`、`halo-flows` 的宿主。框架负责报告
错误、限制和协作控制，宿主负责跨进程传递、持久化、重试和幂等。

完整枚举见[规则错误码](../src/error/code.rs)和 [Flow 错误码](../flows/src/error/code.rs)。下表按宿主处理方式归类。

## 分类

| 类别 | 典型 Code | 宿主处理 |
|---|---|---|
| 定义和配置 | `InvalidJson`、`InvalidSchema`、`InvalidDefinition`、`InvalidConfiguration`、`UnknownComponent`、`Cycle` | 修正规则、流程图或组件配置后再提交 |
| 输入 | `InvalidFact`、`DuplicateFactId`、`InvalidMessage`、`Join` | 修正输入，或补齐缺失的上游消息。不要盲目重试相同输入 |
| 资源 | `ResourceLimitExceeded` | 缩小输入或调整构建时限制。当前结果没有部分成功语义 |
| 规则执行 | `ExpressionEvaluation`、`ActionTargetNotFound`、`PolicyConflict` | 检查规则和事实。只有宿主确认没有外部副作用时才考虑重试 |
| 组件执行 | `ComponentExecution` | 由宿主判断依赖故障和幂等性，再决定是否重试 |
| 控制 | `Cancelled`、`DeadlineExceeded` | 取消表示调用方停止当前尝试。截止时间需要新尝试和新 deadline，二者都不由框架自动重试 |

规则错误使用 `rules::error::Code`、`location()` 和 `rule_id()` 提供阶段与来源。
Flow 错误使用 `flows::error::Code`、`node()` 和 `step()` 提供图位置。跨进程时
调用 `Error::info()` 获取 `error::Info`，再由宿主选择 JSON、消息队列或 RPC 的
传输格式。

两个库的 `Error::code()` 和 `error::Info::code()` 均按值返回各自的 `error::Code`。宿主实现 `rules::fact::Input` 时可用 `rules::Error::new(code, message).with_path("orders[2].id")` 指明字段。引擎保留该路径，填入 `Phase::Fact`。规则归属与执行阶段由引擎标注，预算错误仍可同时保留来源字段与限额名称。

## `source()`

在 `flows::Error` 上，decision 适配器把底层 `rules::Error` 保留在标准 `std::error::Error::source()` 中。规则编译失败映射为 `InvalidConfiguration`，执行失败映射为 `ComponentExecution`。宿主可以同时读取 Flow 节点、步骤和原始规则阶段。

普通组件直接返回的 Flow 错误没有隐含 cause，`source()` 返回空值。框架不把
字符串错误猜测成其他层的错误，也不制造重复的错误链。

```rust
use std::error::Error as _;

if let Some(rule_error) = error.source() {
    // decision 节点的底层 rules::Error
    let _ = rule_error.to_string();
}

let envelope = error.info();
let json = serde_json::to_string(&envelope)?;
```

跨进程传输时，宿主应保存 `Code`、消息、节点、步骤、规则阶段和路径等结构化
字段，并根据业务协议补充 request、tenant 和幂等键。不要依赖 `Display` 文本
作为机器可读协议。

## 取消、截止时间和批量

- `Cancellation` 是共享的协作信号。调用前和分发前会检查，长耗时组件应使用
  `ctx.cancelled()` 或 `ctx.check()` 主动退出。
- `DeadlineExceeded` 只代表当前尝试超过 deadline。组件内部 I/O 的超时仍由宿主
  负责传递和取消。
- `Runner::batch` 按输入顺序返回结果。每个已接纳输入都有独立的 `Result`，单项
  失败不会改写其他项。取消和截止时间以每项错误返回。
- 丢弃 batch stream 会停止继续拉取输入，并丢弃尚未完成的 future。框架不创建
  后台任务，也不提供隐式重试。

## 重试责任

重试前宿主应确认操作是否具有幂等键、外部副作用是否已提交、输入是否仍然有效，
并为新尝试创建新的 deadline。配置、输入和资源错误应先修正条件。组件错误可以
按宿主策略重试。取消通常表示调用方主动结束，不应自动重试。
