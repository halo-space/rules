# Rules 与 Flow 问题清单

## 已完成 · 0.8.0 与 0.6.0 发布后复查

基线为 `ae424e0`。本轮 10 项改动纳入 [`halo-rules 0.9.0` 和 `halo-flows 0.7.0`](release.md#版本迁移)。从使用者角度检查输入、结果一致性和定位成本，从架构角度检查资源上限、模块边界和发布验证。支持范围见[能力矩阵](capabilities.md)。以下复现数据取自改动前的独立调用程序。P0 优先处理可能终止进程的风险，P1 处理结果与预算，P2 改善诊断和交付，P3 记录测量与优化结果。

### P0 · 运行时 JSON 深度

- [x] **P0.1 规则数据**　改动前 `Engine::check` 和 `execute` 都接受 256 层数据，`assign` 可拼出 129 层事实。现在[预检与执行](../src/runtime/input.rs)共用[结构深度检查与迭代释放](../src/json/depth.rs)，[赋值](../src/runtime/action/assign.rs)在写入前检查目标路径与值的组合深度。已验证[127/128 层边界、20,000 层对象和数组、提前失败与批次恢复](../tests/input/depth.rs)以及[两阶段宿主返回值](../tests/functions/phases.rs)。[结构上限](api.md#规则数据深度)独立于按需生效的表达式预算。
- [x] **P0.2 Flow 消息**　改动前 256 层 payload 可通过 `check` 和 `run`。现在[消息](../flows/src/message.rs)在[字节计量](../flows/src/message/size.rs)前分别检查 payload 与各 metadata 值的[127 层上限](api.md#flow-消息深度)，入口、组件输出、并发暂存和汇聚共用同一检查。超深值[逐层释放](../flows/src/message/depth.rs)。已验证[借用预检、提前拒绝和批次恢复](../flows/tests/depth/entry.rs)，以及[20,000 层输入、取消、丢弃未完成批次、多条 Emit 和汇聚定位](../flows/tests/depth/output.rs)。

### P1 · 执行一致性

- [x] **P1.1 关联索引与求值预算**　改动前 `a.id` 为 `abc`、`b.owner` 为 `xxxxx`、`max_value_bytes = 5` 时，`b.owner == a.id` 返回零命中，`b.data['owner'] == a.id` 报 `value bytes`。现在[关联键](../src/runtime/match/lookup/key.rs)复用[单值检查](../src/expression/bounds.rs)，[索引](../src/runtime/match/lookup.rs)仅在两侧键和未命中的 `false` 均可安全求值时排除候选，否则按序扫描。两种写法均报告相同的超限错误。已验证[编码与深度边界](../tests/lookup/values.rs)、[组合键短路、首错与批次恢复](../tests/lookup/order.rs)和[回退访问计数](../tests/lookup/visits.rs)。
- [x] **P1.2 动作名额**　改动前 `max_updates = 0` 时，`assign` 仍调用一次宿主函数。现在[动作](../src/runtime/action.rs)先向[输出](../src/runtime/output.rs)申请对应[名额](../src/runtime/output/slot.rs)，成功后才求值、渲染或写入。三类动作按已追加的结果独立计数。原复现中宿主调用已降为零。已验证[零名额、跨命中耗尽、批次重置和回调次数](../tests/quota/counts.rs)，以及[首错、动作路径和回调顺序](../tests/quota/order.rs)。
- [x] **P1.3 图构建顺序**　改动前两节点图中第二个类型缺失，第一个工厂仍被调用一次。现在[图校验](../flows/src/compile/graph.rs)通过后，[节点编译](../flows/src/compile/nodes.rs)先查齐所有工厂，再按 `nodes` 声明顺序逐个构造并校验出口。首个缺失节点返回 `UnknownComponent`，原复现中工厂调用降为零。已验证[错误优先级、补注册重试、重复类型、构造顺序与失败停止](../flows/tests/factories.rs)及[缺少下游组件时跳过规则静态求值](../flows/tests/decision/host.rs)。

### P2 · 接入与发布

- [x] **P2.1 定义错误路径**　原复现中 `rank` 传入对象只返回 `$`，现在返回 `rules[0].rank`。[规则](../src/compiler/schema.rs)与 [Flow](../flows/src/definition/schema.rs)保留字段名、原始下标和缺失键。[错误信封](error-contract.md#定义路径)与现场错误共用路径，内嵌规则分别保留图中的完整位置和规则内的相对位置。读取动作类型时保留字段顺序，开启 `preserve_order` 后首错一致。已验证[规则文本、结构化值与缓存](../tests/definition.rs)、[节点、边、汇聚与配置](../flows/tests/definition.rs)和[外部消费端往返](../ci/consumer/tests/api.rs)。
- [x] **P2.2 最低版本证据**　旧报告在 1.101.0 上也写入 `minimum_rust: passed`。现在[编译器检测](../ci/rust.py)读取 Cargo 实际使用的版本，[契约报告](release.md#契约报告)分别记录 `rust.comparison` 和 `rust.minimum_run`。[CI](../.github/workflows/rust.yml) 在独立最低版本任务中要求精确匹配。本地 1.101.0 与 1.97.0 各通过 18 项外部契约，前者标记 `not_run`，后者标记 `passed`。1.97.0 另通过 400 项工作区测试和 48 个基准用例。已实测 `RUSTC` 覆盖时严格模式拒绝版本不符。[回归测试](../ci/rust_test.py)覆盖预发布版、空测试和失败清除旧报告。
- [x] **P2.3 发布时序**　[主分支推送与拉取请求](../.github/workflows/rust.yml)验证源码、最低 Rust 和候选包。[两个归档](../ci/package.py)中的四个 [README 示例](../ci/quickstart.py)在上传前即可运行。GitHub Release 发布或手动触发时，再按[发布顺序](release.md#正式发布顺序)严格核对 crates.io 来源、版本、校验和与外部契约。已在临时副本验证未上传的 `0.9.0 / 0.7.0` 候选对通过，缺包、部分上传与错误示例分别被对应阶段拒绝。[回归测试](../ci/quickstart_test.py)覆盖空注册表、版本漂移和来源替换。

### P3 · 性能测量与优化

- [x] **P3.1 等值比较**　[比较运算](../src/expression/compare.rs)负责分派，[相等判断](../src/expression/equality.rs)按需为嵌套值分配遍历栈，`in`、`not in` 和 `list.contains` 在单次搜索内复用。每批 128 个事实，数字 `==` 少分配 128 次，`in` 遍历 64 项未命中从 8,338 次降至 146 次，整批耗时中位数下降 54.9%。见[独立基准](benchmarks.md#等值与成员比较)、[21 组配对数据](history/benchmarks.md#21-p31-等值与成员比较)及[顺序、类型、精度和深度回归](../src/expression/equality_tests.rs)。
- [x] **P3.2 缓存锁占用**　[缓存](../src/cache.rs)在锁内换出旧状态或完成[按 LRU 淘汰和字节记账](../src/cache/state.rs)，解锁后同步释放旧计划与并发编译产生的重复计划。大计划失去最后一个引用时，并发 `compile_cached` 耗时中位数在清空、单条淘汰和连续淘汰两条的场景分别从 294.000、287.250、575.458 微秒降至 5.584、2.500、3.166 微秒。共享计划对照未见一致提速。见[测量边界](benchmarks.md#缓存并发等待)、[配对数据](history/benchmarks.md#22-p32-缓存并发等待)和[释放顺序回归](../src/cache/tests/release.rs)。

## 已完成 · 架构精简与核心能力收敛

以下为 `halo-rules 0.8.0` 与 `halo-flows 0.6.0` 的验收记录。更早的编号与结论见[历轮复查](history/issues.md)。

### P0 · 移除增量匹配实验

- [x] **P0.1 单一匹配路径**　[扫描匹配](../src/runtime/match.rs)只读取本次输入，保留类型索引、Alpha 复用与等值 Join 索引。
- [x] **P0.2 内部依赖**　删除版本槽、撤回与回滚、实验编译入口、`internal-bench`、隐藏的 `rules::benchmark` 和两组专用基准。
- [x] **P0.3 回归与基线**　[订单回放](../tests/replay.rs)通过公开入口检查四种策略共 1,156 次快照。另测[量词短路](../tests/mode.rs)、[错误顺序](../tests/diagnostics.rs)和[访问预算](../tests/alpha_matcher.rs)。保留[实验设计](history/incremental.md)及[数据与复现版本](history/benchmarks.md#16-p5-批量执行与增量匹配)。
- [x] **P0.4 模块职责**　[输入校验](../src/runtime/input.rs)检查事实和输入预算，[Memory](../src/runtime/memory.rs)管理本次事实与类型索引，[匹配模块](runtime-architecture.md#匹配模块)负责候选、条件和绑定。Engine 和 Cache 共享计划。

### P1 · 公开 API

- [x] **P1.1 编译与执行**　[Engine](../src/engine.rs) 的 5 个定义入口收敛为默认 `build`。[Compiler](../src/compiler.rs) 统一负责 `validate`、`compile` 和 `compile_cached`，显式限制只需配置一次。注册宿主函数后跳过缓存读写，保持函数隔离和淘汰顺序。已验证[外部契约](../ci/consumer/tests/surface.rs)、[缓存](../src/cache/tests.rs)和[函数绑定](../tests/functions/main.rs)。详见[迁移表](release.md#版本迁移)。
- [x] **P1.2 限制配置**　[规则](../src/limits/config.rs)和 [Flow](../flows/src/limits/config.rs) 各自通过 `Limits.compile`、`Limits.run` 配置，原有 35 个默认值保持不变。规则缓存只使用编译分组，`Engine::limits()` 与 `Runner::limits()` 只返回运行分组。函数调用额度独立配置，运行时返回深度使用 `run.max_value_depth`。已验证[阶段隔离](../tests/functions/phases.rs)、[缓存命中](../tests/cache.rs)和[外部接入](../ci/consumer/tests/surface.rs)。见[迁移说明](release.md#限制配置迁移)。
- [x] **P1.3 诊断**　[Stats、Observer 与解释](api.md#诊断入口)分别负责结果计数、即时通知和按需记录。规则复用计划元数据和已提交结果，输入被拒时不建解释行。Flow 直接记录已启动步骤，计划共享节点名。已验证[三种入口](../tests/lifecycle.rs)、[声明顺序](../tests/explain.rs)和[并发失败](../flows/tests/scheduling/observation.rs)。[实测](history/benchmarks.md#19-p13-诊断开销)规则样本少 3,024 次分配，宿主侧耗时仍有波动。
- [x] **P1.4 Flow 接入**　`bind` 注册共享处理器，`register` 支持[组件构造函数](../flows/examples/pipeline.rs)和工厂。[Runner::build](../flows/src/run/build.rs) 直接返回可执行句柄，计划留在内部。`run`、`run_with`、`explain` 和批量入口统一接收消息或 `(Vars, Message)`。验证了[构建与复用](../flows/tests/compile.rs)、[输入隔离](../flows/tests/scheduling/batch.rs)、[并发上限与回调](../flows/tests/scheduling/observation.rs)和[外部调用](../ci/consumer/tests/surface.rs)。见[迁移表](release.md#flow-接入迁移)。
- [x] **P1.5 命名与导出**　[公开接口](api.md)采用每个类型一条导入路径。9 个重复导出已收敛，观察适配器归入 `rules::observer`，组件签名使用 `flows::flow::{Node, BoxFuture}`。两个库的错误与快照按值返回 `Code`。节点通过 `id()` 和 `vars()` 读取身份和变量，执行步数从 `stats().steps` 读取。已核对[导入迁移](release.md#公开路径迁移)、[消费端签名](../ci/consumer/tests/surface.rs)和[错误归属](../ci/consumer/tests/api.rs)。

### P2 · 工程精简

- [x] **P2.1 校验流程**　[统一入口](../ci/check.py)复用消费工程和版本报告。[CI](../.github/workflows/rust.yml) 分别验证 stable、最低 Rust、候选包和已发布示例，发布后严格执行精确版本契约。打包与消费端使用不同的临时构建目录。[同版本回归](../ci/package_test.py)验证旧归档、工作区库、依赖文件与直接链接保持不变。[校验测试](../ci/check_test.py)覆盖来源、版本、特性组合和失败报告。见[验证步骤](release.md#独立工程验证)。
- [x] **P2.2 文档**　[文档索引](README.md)按接入、实现与历史分区。[架构](runtime-architecture.md)说明内部职责，[公开 API](api.md)、[规则 JSON](rule-ir-schema.md)、[表达式](expression-language.md)和 [Flow](../flows/README.md#structured-definitions) 分别维护使用契约。已核对示例、文档链接和[历史记录](README.md#历史记录)，跨轮待办只在本页跟踪。
- [x] **P2.3 依赖**　已核对[四份清单](runtime-architecture.md#依赖边界)的直接调用，统一两个库的序列化与基准声明，收窄缓存、日期、追踪和[基准](benchmarks.md#运行基准)特性。两个宿主工程独立构建且禁止发布。macOS arm64 上按包名和版本去重，工作区全特性依赖树含本地包、构建和开发依赖，从 74 个包减到 65 个。两个库的默认运行及构建依赖包数保持不变。已验证[依赖边界](../ci/deps_test.py)、实际采样和[打包消费](release.md#独立工程验证)。

### P3 · 可靠性与性能

- [x] **P3.1 对抗输入**　[固定种子样本](../tests/input/json.rs)覆盖损坏的 JSON、转义重复键和 127/128 层边界，另测 20,000 层输入安全拒绝。[数值](../tests/input/numbers.rs)与[预算](../tests/input/budget.rs)核对错误路径、失败后复用和临界值。修复规则文本遗漏紧凑字节检查、[高精度 JSON](../ci/consumer/tests/json.rs) 下超大十进制字面量漏检和 [Flow 预检](../flows/tests/input.rs)遗漏首条消息缓冲占用。离线复跑用 `cargo test --workspace --test input --offline`。承接[原 P4.3](history/issues.md#p4--发布质量和长期运行)。
- [x] **P3.2 长序列运行**　[宿主侧回归](benchmarks.md#flow-长序列回归)默认每项 1,024 轮，已在 release 模式下完成四项各 100 万轮。[重复执行](../flows/tests/soak/repeat.rs)验证部分汇聚失败后的隔离，[取消与丢弃](../flows/tests/soak/cancel.rs)验证新令牌恢复、等待任务和唤醒器释放，[版本切换](../flows/tests/soak/switch.rs)验证构建失败、缓存失效、旧批次排空及绑定引擎释放。承接[原 P4.4](history/issues.md#p4--发布质量和长期运行)。
- [x] **P3.3 性能优化**　[求值栈](../src/expression/eval/stack.rs)就地保存首个操作，[绑定](../src/model/bindings.rs)借用计划中的名字，[Flow](../flows/src/run/buffer.rs)直接调度入口并按需分配完成结果。[同机配对](benchmarks.md#同机配对对照)共 31 组，规则每轮分配 2,961 → 2,200 次，Flow 每批 202 → 170 次。两组活跃堆峰值增量分别下降 5.0% 和 38.3%，p50 分别下降 21.3% 和 10.1%。[实测记录](history/benchmarks.md#20-p33-执行分配与延迟)含进程 RSS、独立计时和复测。已核对[错误归因](../tests/diagnostics.rs)、[完成顺序及预算](../flows/tests/run.rs)和[长序列运行](benchmarks.md#flow-长序列回归)。
