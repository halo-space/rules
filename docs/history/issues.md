# 历轮问题与验收

> 历史记录。每轮的“当前版本”和测试数字均对应各自基线，未完成工作只在[当前清单](../issues.md)更新。现行范围见[能力矩阵](../capabilities.md)，接入与维护见[文档索引](../README.md)。

## 发布后复查

复查基线为 [`halo-rules 0.3.0` 和 `halo-flows 0.1.0`](../release.md)，发布提交为 `ce4dc6d`。
本轮 P0 至 P5 共 29 项已完成，随 `halo-rules 0.4.0` 和 `halo-flows 0.2.0` 发布。P5.4 的[六项改名](migrations.md#公开命名)已实施，未保留兼容别名。[上一轮记录](#上一轮记录)保留原验收结果。

### P0 · 决策与写入正确性

以下四项均从独立消费工程复现样本转为回归测试。[外部消费工程](../../ci/consumer/tests/json.rs)分别验证默认配置、`preserve_order`、`arbitrary_precision` 及两者同时开启的组合。

- [x] **P0.1 整数越界**　原先 `18446744073709551616 == 18446744073709551617` 会误命中。现在编译时拒绝超出 `i64::MIN` 至 `u64::MAX` 的整数字面量。[边界测试](../../tests/literals.rs)覆盖两端、越界一位、2⁵³ 以上的相邻整数和浮点除法。
- [x] **P0.2 赋值路径**　[`assign`](../../src/compiler/target.rs) 与读取共用路径语法，点号后只接受标识符，特殊键用引号下标。支持写入已有数组位置。[`o.price + 1`、可选路径和身份字段写入](../../tests/diagnostics.rs)在编译期定位到 `target`。
- [x] **P0.3 缓存一致性**　[定义解析](../../src/json.rs)递归排序对象键并保留数组顺序。交换 `{"z":1,"a":2}` 的键序后，直接编译、冷缓存、热缓存的完整决策一致，两个模板字段都出错时报告同一个首错。
- [x] **P0.4 JSON 数字类型**　公共解析入口先检查解码后的重复键，再由 `serde_json` 构造值。顶层、数组及嵌套对象中的 `1.25` 保持数字类型。规则和 Flow 编译均保留转义重名检查。

### P1 · 资源与取消

原样本中，`vars` 连续 11 层组合数组产生 8,189 字节的中间值，最终决策仅 402 字节。
[预算测试](../../tests/budgets.rs)在 512 字节的输出限制下独立验证中间值上限。下列大小按紧凑 JSON 字节数计算，当时未测该样本的实际堆内存峰值。后续[变量链测量](benchmarks.md#31-p12-规则变量链)单独记录了其他样本的分配和峰值。

- [x] **P1.1 中间值**　[求值预算](../../src/expression/budget.rs)限制每个运行时值，默认 8 MiB、64 层容器。样本在 8,189 字节且 11 层时通过，少一字节或一层均失败，短路跳过的分支不计费。
- [x] **P1.2 累计输入**　[输入校验](../../src/runtime/input.rs)在构建 Memory 和通知 Observer 前检查整个 Fact 数组，默认 32 MiB，包含 `type`、`id`、`data` 和标点。覆盖单条合规而总量超限及空数组。
- [x] **P1.3 函数参数**　[参数收集](../../src/expression/items.rs)在编译和执行时按每次调用累计检查，默认 8 MiB。超限时不进入目标回调。调用次数、累计返回大小与单值限制独立检查。
- [x] **P1.4 模板渲染**　[渲染器](../../src/runtime/template.rs)使用剩余决策预算，逐段检查重复插值、嵌套容器、转义字符和多字节文本。超限后不再调用后续函数，完成的动作只计一次。
- [x] **P1.5 缓存容量**　[缓存](../../src/cache.rs)按条目数和估算字节数同时淘汰，默认 64 MiB，估算包括规范化文档及预计算的 payload 值。覆盖[连续淘汰和重复键](../../src/cache/tests.rs)、[大条目跳过及并发计量](../../tests/cache.rs)。
- [x] **P1.6 协作取消**　令牌和组件上下文均提供 `cancelled().await`。[回归测试](../../flows/tests/cancellation.rs)覆盖提前取消、等待中取消、多个等待者、丢弃等待任务以及不启动下游。截止时间独立检查。

### P2 · 使用者接入

[订单示例](../../flows/examples/orders/main.rs)把两个租户的订单交错输入同一张[流程图](../../flows/examples/orders/flow.json)。通过校验的订单依次进行风险判断和优惠计算，未通过的订单在第一步退出。

- [x] **P2.1 批量上下文**　[`Runner::batch`](../../flows/src/run/batch.rs) 逐项接收 `(Vars, Message)`，P1.4 已将 `batch_with` 合并到此入口。[交错测试](../../flows/tests/scheduling/batch.rs)对照单次运行，覆盖先完成的后续项、单项失败、空变量及输出顺序。
- [x] **P2.2 节点串联**　[`config.output`](../../flows/src/decision/output.rs) 默认输出完整决策，设置为 `"facts"` 时只传最终 Fact 数组。[三段串联测试](../../flows/tests/decision/chain.rs)核对更新、metadata、路由和完整决策预算。需要中间事件或命令时使用完整输出。
- [x] **P2.3 注入规则能力**　[`decision::Factory::new(compiler)`](../../flows/src/decision/factory.rs) 使用宿主函数和限制，`with_observer` 为每次调用创建独立观察器。每个节点编译一次，不查询共享计划缓存。[宿主测试](../../flows/tests/decision/host.rs)覆盖同名函数隔离、编译和执行限制、错误来源与观察器生命周期。
- [x] **P2.4 结构化定义**　[`Engine::build`](../../tests/value.rs)、`Compiler::compile` 和 [`Runner::build`](../../flows/tests/compile.rs) 直接接收 JSON 值。紧凑 JSON 字节上限、嵌套深度和错误路径均有对照测试。原始重复键只能在文本入口检查。[动态文档流程](../../flows/examples/document/plan.rs)可以直接组装 Value，暂不增加 Builder。

### P3 · 性能与状态隔离

[基准记录](benchmarks.md#17-发布后复查)列出 P2 工作区基线、对照数据、测量范围和复现命令。

- [x] **P3.1 编译开销**　[Names](../../src/compiler/names.rs) 借用只读 payload 表和局部名称集合。300 条规则、1,000 个未引用的声明下，七次编译中位耗时由 40.611 ms 降至 1.276 ms。[作用域测试](../../tests/visibility.rs)覆盖当前绑定、量词、变量可见性和首错路径。
- [x] **P3.2 增量状态隔离**　[Memory](../../src/runtime/memory.rs) 复用输入数组，4,096 条 Fact 省去 32 KiB 版本号。历史版本中的 Slots 和 Bounds 曾分别管理变更状态和资源上限，现随[增量实验](incremental.md)移除。
- [x] **P3.3 缓存淘汰**　[链式 LRU](../../src/cache/state.rs) 取代锁内全表扫描。保留双预算、同键复用与[跨原时钟边界对照](../../src/cache/tests.rs)。容量 4,096、四线程全部未命中时平均耗时由 70.493 µs 降至 7.025 µs，同一组 P95 由 30.292 µs 升至 34.667 µs。
- [x] **P3.4 分支调度**　[模拟调度](../../flows/benches/window.rs)中滑动窗口耗时更短，但第三个任务慢失败时已启动五个任务。单次 Flow 保留[分组](../../flows/src/run/group.rs)，避免额外宿主调用。[分支测试](../../flows/tests/scheduling/branches.rs)验证启动范围、FIFO、步骤编号、取消与预算。

### P4 · 诊断与观察

- [x] **P4.1 模板路径**　[路径](../../src/error/path.rs)由编译和渲染共用。错误可定位到 `rules[0].then[0].payload.detail[0].price`。特殊键用 JSON 字符串下标。保留[变量声明路径和预算名](../../tests/diagnostics.rs)。
- [x] **P4.2 汇聚来源**　[Join](../../flows/src/error.rs) 区分冲突输入和缺失来源。前者保留来源节点及逻辑步号，后者按声明顺序列出来源。目标节点不虚构步骤。[测试](../../flows/tests/join.rs)覆盖串行、并发、重复、metadata 冲突和多项缺失。
- [x] **P4.3 事件来源**　`Event.rule_id` 序列化为 `ruleId`。在渲染前预留字节，完整决策仍受输出上限约束。[测试](../../tests/events.rs)核对同名事件、反序列化、恰好合规和超限一字节。
- [x] **P4.4 Flow 观察器**　[Observer](../../flows/src/observer/hooks.rs) 可通过 `Options::with_observer` 启用。开始和结束按实际调用顺序，成功路由按 FIFO，最终失败只通知一次。[并发对照](../../flows/tests/scheduling/observation.rs)覆盖先完成的后续步骤、取消、限额和批次下标。
- [x] **P4.5 失败解释**　[Engine::explain](../../src/engine/execute.rs) 保存已到达的模式，[Runner::explain](../../flows/src/run/explain.rs) 保存实际启动的步骤。失败仅返回原始错误和记录，分别受模式声明数量与 `max_steps` 约束。[订单示例](../../flows/examples/observe.rs)从节点追溯到除零的模板字段。
- [x] **P4.6 统计口径**　`stats.patterns` 保留启用规则的声明数，`report.reached()` 从已有解释行计算实际到达数。首段失败时[测试](../../tests/explain.rs)分别得到 2 和 1。普通执行无需新增计数或扩大统计结果。

### P5 · 模块职责与公开接口

- [x] **P5.1 执行职责**　[run](../../src/runtime/run.rs) 串联输入校验、匹配与动作。[Context](../../src/runtime/context.rs) 维护事实和求值状态，[Output](../../src/runtime/output.rs) 收集并校验决策，[Hooks](../../src/runtime/hooks.rs) 分发通知。[生命周期测试](../../tests/lifecycle.rs)验证输入失败不启动、先通知命中再执行动作、开始后只有一次终态通知。
- [x] **P5.2 表达式预算**　[Scope](../../src/expression/scope.rs) 必须借用当前阶段的[预算](../../src/expression/budget.rs)。静态准备与每次执行分别计数。[阶段测试](../../tests/functions/phases.rs)覆盖短路、变量多次读取、同一执行跨候选累计、批次下一项重置和不同阶段的单值限制。
- [x] **P5.3 规则节点**　[decision](../../flows/src/decision.rs) 负责注册，配置、构建、执行、投影与错误转换分别实现。[错误测试](../../flows/tests/decision/errors.rs)和[外部消费测试](../../ci/consumer/tests/api.rs)验证编译及执行错误保留原始类型、阶段和路径，普通配置与消息错误不附加规则错误。
- [x] **P5.4 公开命名**　[六项变更](migrations.md#公开命名)统一使用 `error::Code`、`fact::Input`、`Update`、`Command`、`Decision.commands` 和 `Stats.selected`。[决策测试](../../tests/decision.rs)覆盖命令顺序、统计和旧字段拒收。[外部测试](../../ci/consumer/tests/api.rs)核对自定义输入与完整 Flow 输出。
- [x] **P5.5 最低 Rust 版本**　[CI](../../.github/workflows/rust.yml) 从两个清单读取最低版本，独立运行消费工程。本地隔离的 Rust 1.97.0 通过默认及全特性两组消费测试，每组 6 项。开发工具链仍为 stable 1.100.0。[验证步骤](../release.md#rust-版本)可独立复现。

### P6 · 使用者接入与公开 API

- [x] 三个真实业务示例。订单风控和优惠见 [`order_business`](../../examples/order_business.rs)，文档处理见 [`document_business`](../../flows/examples/document_business.rs)，租户事件分流见 [`events_business`](../../flows/examples/events_business.rs)。示例只调用框架并返回宿主可消费的结果，持久化、I/O、Embedding、对象存储和消息投递仍由宿主负责。
- [x] 公开 API 检查。新增[公开接口清单](../api.md)和[独立消费测试](../../ci/consumer/tests/surface.rs)，覆盖规则与 Flow 的核心入口。内部编译器、匹配器、运行时内存和调度实现没有加入公开使用路径。
- [x] 版本规则。所有包使用 `major.minor.patch` 三段格式。当前版本保持 `0.x.y`，修复使用 patch 位，新能力使用 minor 位。
- [x] 公开 API 收缩。`Stats` 只从两个 crate 根导出，重复的 `stats` 模块和仅供编译使用的 `schema` 模块已设为私有。其余公开模块分别承担错误、观察、诊断、扩展点或运行控制职责。

### P6.1 · 公开入口复查

- [x] **移除重复执行入口**　`rules::evaluate` 和 `rules::evaluate_with_limits` 只是构建 `Engine` 后立即调用 `execute`，与现有构建和执行入口重复。统一使用 `Engine` 执行，显式限制现由 `Compiler::with_limits` 配置。
- [x] **保留扩展点**　`flows::flow::BoxFuture` 是 `Component` 的 trait 签名，`flow::Node` 是组件节点上下文，`decision::KIND` 是注册协议，均有外部实现或图配置依赖，不能为了减少导出而合并。
- [x] **收敛跨 crate JSON 边界**　公开入口统一为 [`rules::json::decode`](../../src/json.rs)，通过 `json::Source` 接收文本或 `Value`，一次完成重复键、排序、深度和字节检查并返回 `rules::Error`。`json::parse` 和 `json::normalize` 已移除，规则编译器内部准备逻辑保持私有。

上一轮发布版本为 `halo-rules 0.6.0` 和 `halo-flows 0.4.0`，包含结构化 Value 校验入口。本轮发布版本为 `halo-rules 0.7.0` 和 `halo-flows 0.5.0`，包含执行前限制预检接口。

### P7 · 使用者与架构复查

#### P0 · 发布与最低版本

- [x] **P0.1 最低版本全量验证**　最低 Rust 任务当前同时运行独立消费工程和 workspace 全目标、全特性测试，覆盖声明的 Rust 1.97 最低版本，稳定版任务继续负责格式、Clippy、文档、打包和示例。
- [x] **P0.2 发布契约回归**　[精确版本检查](../../ci/check.py)从两个清单读取版本，在无路径依赖的临时工程中运行公开 API、序列化字段和错误路径测试。发布后使用 `registry`，未发布或解析失败都会返回非零状态。

#### P1 · 接入和运行边界

- [x] **P1.1 结构化校验对称**　文本与 `serde_json::Value` 共用编译路径，无需保留引擎。新一轮 P1.1 已将定义校验统一到 `Compiler::validate`。
- [x] **P1.2 限制预检**　[`Engine::check`](../../src/engine/execute.rs) 与 [`Runner::check`](../../flows/src/run/runner.rs) 只检查执行开始前必然失败的条件，并通过 `limits()` 暴露生效的运行限制。规则侧检查事实结构、身份、数量、单条和累计输入字节，Flow 侧检查首条消息字节和初始 pending 名额。候选访问、分支、汇聚、组件调用、动作、完成数和输出大小仍在运行阶段检查，避免预检猜测动态行为。[规则回归](../../tests/preflight.rs)和 [Flow 回归](../../flows/tests/run.rs)覆盖错误上下文及不调用组件。
- [x] **P1.3 取消和错误边界**　[错误契约](../error-contract.md)统一说明 `Code`、节点、步骤和 `source()` 的边界。Decision 节点只通过标准 `source()` 暴露原始 `rules::Error`，普通组件错误不制造隐含 cause。批量保持输入顺序并逐项返回错误，取消和截止时间只终止当前尝试。重试、幂等、持久化和跨进程投递由宿主负责。[契约回归](../../flows/tests/error_contract.rs)、[Decision 错误](../../flows/tests/decision/errors.rs)和[取消批次测试](../../flows/tests/scheduling/batch.rs)锁定这些语义。
- [x] **P1.4 跨进程错误信封**　规则和 Flow 都提供 `Error::info()` 与 `error::Info`。信封使用 camelCase 字段和 snake_case `Code`，规则侧保留 `path`、`ruleId`、`location`，Flow 侧保留 `node`、`step`、嵌套 `source` 和 `join`。它只传输诊断数据，不执行重试、持久化或幂等推断。[规则信封测试](../../tests/error_info.rs)和 [Flow 信封测试](../../flows/tests/error_info.rs)覆盖 JSON 往返。

#### P2 · 公开 API 和模块职责

- [x] **P2.1 上下文命名**　根类型改为 [`Vars`](../../flows/src/vars.rs)，只负责宿主传入的业务变量；[`flow::Node`](../../flows/src/flow/node.rs) 只负责单次组件调用的节点、步骤和协作控制。组件签名、批量输入和文档均使用新名称，移除了歧义的 `Context` 公共名称，没有兼容别名。
- [x] **P2.2 JSON 边界收敛**　[`json::decode`](../../src/json.rs) 是唯一公开 JSON 入口，通过 `Source` 接收文本或已有 `Value`，统一完成重复键、递归排序、深度和紧凑字节限制，并统一返回 `rules::Error`。Flow 只做一次错误码适配，规则编译器继续保留私有的 schema 错误映射。
- [x] **P2.3 构造入口数量**　该轮按输入类型合并入口，后续 P1.1 将显式构建和缓存移到 [Compiler](../../src/compiler.rs)。Compiler 的 `compile`、`validate` 以及 Flow 的 [`Runner::build`](../../flows/src/run/build.rs) 直接接收文本或 `Value`，移除了 `from_json`、`from_value`、`compile_value` 和 `validate_value` 的重复组合，没有兼容别名。
- [x] **P2.4 批量预检与惰性输入**　新增 [`Engine::check_batch`](../../src/engine/batch.rs) 和 [`Runner::check_batch`](../../flows/src/run/batch.rs)。两者都按需拉取输入，逐项复用单条 `check`，不匹配规则、不调用组件，也不预先消费完整迭代器。`batch` 执行入口继续保持有界窗口、输入顺序和独立错误。

#### P3 · 质量与性能

- [x] **P3.1 资源测量**　新增独立宿主工程 [`ci/resource-bench`](../../ci/resource-bench) 和 [`ci/resource_measure.py`](../../ci/resource_measure.py)。固定规则与 Flow 数据集、2 次预热和 24 次样本，输出分配/释放次数、峰值分配字节、Flow p50/p95/p99 以及子进程 RSS 峰值。测量边界和复现命令见[基准记录](../benchmarks.md#资源测量)。分配器、RSS 和延迟统计不进入核心 crate，不设置跨机器绝对门禁，也不替代宿主生产监控。
- [x] **P3.2 文档同步**　新增[能力矩阵](../capabilities.md)作为当前支持、宿主职责、内部实验和未纳入核心的唯一来源。架构文档和发布文档均链接该矩阵，并修正批量、并发、汇聚、观察器、解释、预算、错误信封和增量匹配的过时描述。实现计划中的公开增量和完整 Trace 表述也已同步。
- [x] **P3.3 资源观测**　宿主报告统一为 `halo-space.resource.v1` JSON 信封，使用相同的 `runs`、`workload`、`latency_ns` 和 `alloc` 字段承载规则与 Flow 数据。`host` 单独记录子进程 RSS 和机器信息。[格式说明](../benchmarks.md#观测格式)和 [`resource_measure.py`](../../ci/resource_measure.py) 在输出前拒绝缺字段、类型错误、样本数不一致和无序分位数，监控仍由宿主负责，不进入框架核心。
- [x] **P3.4 计划生命周期**　新增[Plan 生命周期契约](../plan-lifecycle.md)，明确新版本先构建校验、活动句柄原子替换、旧请求排空和失败回退。新增 `Cache::clear()` 完整失效能力，既有 Engine 不受影响，选择性失效由宿主替换 Cache 实例。持久化、重试、幂等和投递继续由宿主负责。

#### P4 · 发布质量和长期运行

- [x] **P4.1 包归档闭环**　[候选包检查](../../ci/package.py)验证两个归档并运行包内 README。独立工程通过补丁、Cargo 元数据和锁文件确认 Flow 只依赖本次解包的规则库。
- [x] **P4.2 公开契约矩阵**　[契约报告](../../ci/check.py)按版本和来源输出 `halo-space.contract.v1`，覆盖最低 Rust、公开 API、JSON 字段和错误信封。当前工作区使用 `Engine::build`，已发布的 `halo-rules 0.7.0` 仍使用 `Engine::from_json`，精确 `registry` 检查会拒绝这一差异。
- [x] **P4.3 对抗输入回归**　由 0.8.0 / 0.6.0 的 [P3.1](../issues.md#p3--可靠性与性能) 完成。固定种子生成[结构化输入](../../tests/input/json.rs)，覆盖深度、重复键、超大数字和错误位置。
- [x] **P4.4 Flow 长序列稳定性**　由 0.8.0 / 0.6.0 的 [P3.2](../issues.md#p3--可靠性与性能) 完成。[长序列回归](../../flows/tests/soak/main.rs)覆盖反复运行、取消恢复、版本切换和资源释放。

## 上一轮记录

基线为 `halo-rules 0.2.0` 和工作区 `flows`，复现于提交 `bcc0de4`。先解决决策正确性和运行可靠性，再推进结构、接入体验及新能力。每项以可复现的验收条件跟踪。

### P0 · 决策正确性

- [x] Fact 根键。存在的 `o['risk-level']` 被判为缺失。字段读取和 `exists`、`is_null`、`is_missing` 应与显式 `o.data['risk-level']` 一致，保留信封字段语义。两种安全下标写法均可用。
- [x] 变量求值。将除法提取到 `vars` 后，零值保护失效。按实际访问求值，覆盖嵌套短路、依赖链、候选隔离和动作读写顺序。
- [x] 匹配一致性。等价的索引、回退扫描和增量条件应产生相同的命中或表达式错误，前置条件已排除的候选不能触发后续变量错误。

回归用例见 [字段与空值](../../tests/presence.rs)、[变量作用域](../../tests/vars.rs) 和 [历史增量匹配对照](https://github.com/halo-space/rules/blob/c54135d0bf16abb81527659382c9a9603cf7a17f/src/runtime/incremental/tests/localized.rs)。

### P1 · 运行可靠性

- [x] 赋值目标。编译时拒绝 `o.items[abc]` 等非法路径，保留运行时容器和越界检查。
- [x] 统计。逐个 Pattern 累加实际生成的绑定。前一步生成两条、下一步全部淘汰时，`bindings = 2`，`hits = 0`。
- [x] 诊断。编译、匹配、变量、动作和 Fact 错误带原始位置。Flow 的 decision 节点保留规则错误及自身节点和步骤。
- [x] 结果大小。追加匹配和动作输出时计费，最终精确核对序列化大小。验证刚好达标、超限提前终止和无部分结果。
- [x] Flow 内存。限制待执行和已完成消息的合计字节，扇出前检查全部副本，队列消费后释放额度。
- [x] 重复连线。编译时拒绝重复的 `from / route / to`，允许同一路由到不同节点、不同路由到相同节点。

规则侧用例见 [路径与诊断](../../tests/diagnostics.rs)、[计数](../../tests/stats.rs) 和 [结果预算](../../tests/limits.rs)。Flow 侧用例见 [图校验](../../flows/tests/compile.rs)、[消息缓冲](../../flows/tests/run.rs) 和 [决策错误](../../flows/tests/decision/main.rs)。

### P2 · 模块与执行成本

- [x] 将静态 payload 计算和路由索引构建前移，基准对比编译、单次执行和反复执行的成本。
- [x] 按职责整理编译器、变量作用域、动作、扫描匹配、图校验和调度模块。复用重复 JSON 键校验，确认独立打包可用。
- [x] 评估严格路由模式，显式区分正常结束、允许的未处理出口和漏接的路由。

[基准结果](benchmarks.md#14-p2-编译与复用) 记录构建、单次执行和连续 32 次执行的成本。
[静态值测试](../../tests/payloads.rs) 覆盖声明顺序、依赖、限制和缓存。
[路由测试](../../flows/tests/decision/main.rs) 验证默认模式、严格模式、显式出口和扇出顺序。
CI 通过 `python3 ci/check.py package` 隔离验证两个独立包。发布状态见 P3。

### P3 · 接入与发布

- [x] 用独立工程验证注册表发布包和 README 快速入门代码，保留本地路径检查。
- [x] 简化函数式组件注册，保留有初始化需求的 Factory。确认 Flow 的发布包名、依赖版本和发布范围。
- [x] 修正文档示例中写死的文档 ID，传递调用方的 request、tenant 等 metadata，并验证按配置截取流程。

[注册测试](../../flows/tests/registry.rs) 覆盖 `Registry::bind` 的路由、配置、重复注册和错误定位。需要逐节点初始化时继续使用 `Registry::register` 和 `Factory`。
[文档流程测试](../../flows/examples/document/tests.rs) 覆盖 1 至 4 步、不同文档复用计划、metadata 原样传递和异常输入。
[接入检查](../../ci/quickstart.py) 分别使用 crates.io 发布包和本地打包产物运行两个 README 的快速入门示例。

**发布状态**　[halo-rules 0.4.0](https://crates.io/crates/halo-rules/0.4.0) 和 [halo-flows 0.2.0](https://crates.io/crates/halo-flows/0.2.0) 已发布。依赖配置与验证方法见[发布与接入](../release.md)。

### P4 · 使用能力

- [x] 提供定义校验、`inspect` 和 `explain`，验证编译诊断、静态依赖、命中和跳过原因并测量开销。
- [x] 提供 `Compiler::register` 注册纯函数，验证名称、参数个数、编译和执行隔离、调用次数、返回字节数和深度上限。

[校验与依赖查看](../../tests/inspect.rs) 覆盖禁用规则、静态值、变量、条件和嵌套模板。
[解释测试](../../tests/explain.rs) 对比正常决策和解释结果，覆盖四种策略、空输入、否定条件和失败路径。
[函数测试](../../tests/functions/main.rs) 与[预算测试](../../tests/functions/calls.rs) 验证函数隔离、短路、跨阶段计费和并行执行。
[基准结果](benchmarks.md#15-p4-校验查看与解释) 记录普通执行、解释、依赖查看和自定义函数的耗时。

示例见 [explain](../../examples/explain.rs) 和 [functions](../../examples/functions.rs)。回调由宿主提供并保证纯度，默认缓存与 Flow 内置决策组件继续使用内置函数。

### P5 · 高级执行能力

- [x] 根据订单和文档样本评估批量执行、显式汇聚与有界并发，确定顺序、取消和失败语义。
- [x] 以差异测试和性能数据评估增量匹配公开接口。

[`Engine::batch`](../../examples/batch.rs) 按需处理独立订单，每项可包含一组相关 Fact。
[文档示例](../../flows/examples/join.rs) 展示两个分支按声明顺序汇聚，以及 `Runner::batch` 按输入顺序返回独立结果。
并发默认 1，计划上限默认 16。单次运行按组等待并按逻辑步骤分发，批次内不叠加分支并发。取消和超时阻止后续调用，已运行的组件需要协作退出。

[规则批次](../../tests/batch.rs)、[汇聚](../../flows/tests/join.rs)、[分支调度](../../flows/tests/scheduling/branches.rs) 和 [Flow 批次](../../flows/tests/scheduling/batch.rs) 覆盖顺序、失败隔离、取消、部分输入和预算。
[原始差异测试](https://github.com/halo-space/rules/blob/c54135d0bf16abb81527659382c9a9603cf7a17f/src/runtime/incremental/tests/orders.rs) 的 1,156 次快照对照通过。见[性能与能力评估](benchmarks.md#16-p5-批量执行与增量匹配)。本轮 P0 已移除实验，保留[公开接口回放](../../tests/replay.rs)。

持久化、消息投递、重试、幂等记录、检查点、对象存储、向量库和 Embedding 由宿主负责。
