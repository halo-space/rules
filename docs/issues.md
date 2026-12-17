# Rules 与 Flow 问题清单

基线为 `halo-rules 0.2.0` 和工作区 `flows`，复现于提交 `bcc0de4`。先解决决策正确性和运行可靠性，再推进结构、接入体验及新能力。每项以可复现的验收条件跟踪。

## P0 · 决策正确性

- [x] Fact 根键。存在的 `o['risk-level']` 被判为缺失。字段读取和 `exists`、`is_null`、`is_missing` 应与显式 `o.data['risk-level']` 一致，保留信封字段语义。两种安全下标写法均可用。
- [x] 变量求值。将除法提取到 `vars` 后，零值保护失效。按实际访问求值，覆盖嵌套短路、依赖链、候选隔离和动作读写顺序。
- [x] 匹配一致性。等价的索引、回退扫描和增量条件应产生相同的命中或表达式错误，前置条件已排除的候选不能触发后续变量错误。

回归用例见 [字段与空值](../tests/presence.rs)、[变量作用域](../tests/vars.rs) 和 [增量匹配对照](../src/runtime/incremental/tests/localized.rs)。

## P1 · 运行可靠性

- [x] 赋值目标。编译时拒绝 `o.items[abc]` 等非法路径，保留运行时容器和越界检查。
- [x] 统计。逐个 Pattern 累加实际生成的绑定。前一步生成两条、下一步全部淘汰时，`bindings = 2`，`hits = 0`。
- [x] 诊断。编译、匹配、变量、动作和 Fact 错误带原始位置。Flow 的 decision 节点保留规则错误及自身节点和步骤。
- [x] 结果大小。追加匹配和动作输出时计费，最终精确核对序列化大小。验证刚好达标、超限提前终止和无部分结果。
- [x] Flow 内存。限制待执行和已完成消息的合计字节，扇出前检查全部副本，队列消费后释放额度。
- [x] 重复连线。编译时拒绝重复的 `from / route / to`，允许同一路由到不同节点、不同路由到相同节点。

规则侧用例见 [路径与诊断](../tests/diagnostics.rs)、[计数](../tests/stats.rs) 和 [结果预算](../tests/limits.rs)。Flow 侧用例见 [图校验](../flows/tests/compile.rs)、[消息缓冲](../flows/tests/run.rs) 和 [决策错误](../flows/tests/decision.rs)。

## P2 · 模块与执行成本

- [x] 将静态 payload 计算和路由索引构建前移，基准对比编译、单次执行和反复执行的成本。
- [x] 按职责整理编译器、变量作用域、动作、扫描匹配、图校验和调度模块。复用重复 JSON 键校验，确认独立打包可用。
- [x] 评估严格路由模式，显式区分正常结束、允许的未处理出口和漏接的路由。

[基准结果](benchmarks.md#14-p2-编译与复用) 记录构建、单次执行和连续 32 次执行的成本。
[静态值测试](../tests/payloads.rs) 覆盖声明顺序、依赖、限制和缓存。
[路由测试](../flows/tests/decision.rs) 验证默认模式、严格模式、显式出口和扇出顺序。
CI 通过 `cargo package --workspace` 验证两个独立包。发布状态见 P3。

## P3 · 接入与发布

- [x] 用独立工程验证注册表发布包和 README 快速入门代码，保留本地路径检查。
- [x] 简化函数式组件注册，保留有初始化需求的 Factory。确认 Flow 的发布包名、依赖版本和发布范围。
- [x] 修正文档示例中写死的文档 ID，传递调用方的 request、tenant 等 metadata，并验证按配置截取流程。

[注册测试](../flows/tests/registry.rs) 覆盖 `Registry::bind` 的路由、配置、重复注册和错误定位。需要逐节点初始化时继续使用 `Registry::register` 和 `Factory`。
[文档流程测试](../flows/examples/document/tests.rs) 覆盖 1 至 4 步、不同文档复用计划、metadata 原样传递和异常输入。
[接入检查](../ci/quickstart.py) 分别使用 crates.io 发布包和本地打包产物运行两个 README 的快速入门示例。

**发布状态**　[halo-rules 0.3.0](https://crates.io/crates/halo-rules/0.3.0) 和 [halo-flows 0.1.0](https://crates.io/crates/halo-flows/0.1.0) 已发布。依赖配置与验证方法见[发布与接入](release.md)。

## P4 · 使用能力

- [x] 提供 `Engine::validate`、`inspect` 和 `explain`，验证编译诊断、静态依赖、命中和跳过原因并测量开销。
- [x] 提供 `Compiler::register` 注册纯函数，验证名称、参数个数、编译和执行隔离、调用次数、返回字节数和深度上限。

[校验与依赖查看](../tests/inspect.rs) 覆盖禁用规则、静态值、变量、条件和嵌套模板。
[解释测试](../tests/explain.rs) 对比正常决策和解释结果，覆盖四种策略、空输入、否定条件和失败路径。
[函数测试](../tests/functions/main.rs) 与[预算测试](../tests/functions/calls.rs) 验证函数隔离、短路、跨阶段计费和并行执行。
[基准结果](benchmarks.md#15-p4-校验查看与解释) 记录普通执行、解释、依赖查看和自定义函数的耗时。

示例见 [explain](../examples/explain.rs) 和 [functions](../examples/functions.rs)。回调由宿主提供并保证纯度，默认缓存与 Flow 内置决策组件继续使用内置函数。

## P5 · 高级执行能力

- [x] 根据订单和文档样本评估批量执行、显式汇聚与有界并发，确定顺序、取消和失败语义。
- [x] 以差异测试和性能数据评估增量匹配公开接口。

[`Engine::batch`](../examples/batch.rs) 按需处理独立订单，每项可包含一组相关 Fact。
[文档示例](../flows/examples/join.rs) 展示两个分支按声明顺序汇聚，以及 `Runner::batch` 按输入顺序返回独立结果。
并发默认 1，计划上限默认 16。单次运行按组等待并按逻辑步骤分发，批次内不叠加分支并发。取消和超时阻止后续调用，已运行的组件需要协作退出。

[规则批次](../tests/batch.rs)、[汇聚](../flows/tests/join.rs)、[分支调度](../flows/tests/scheduling/branches.rs) 和 [Flow 批次](../flows/tests/scheduling/batch.rs) 覆盖顺序、失败隔离、取消、部分输入和预算。
[订单回放](../src/runtime/incremental/tests/orders.rs) 的 1,156 次快照对照通过。依据[性能与能力评估](benchmarks.md#16-p5-批量执行与增量匹配)，增量匹配暂留内部，常规决策继续走扫描。

持久化、消息投递、重试、幂等记录、检查点、对象存储、向量库和 Embedding 由宿主负责。
