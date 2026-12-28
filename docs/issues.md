# Rules 与 Flow 问题清单

## 已完成 · 0.18.0 与 0.16.0 发布前收尾

### P0 · 清单与验收

- [x] **P0.1 历史清单**　[旧 P4.3、P4.4](history/issues.md#p4--发布质量和长期运行)已关联实际回归与验收版本。[替换扫描匹配器的提案](history/incremental.md)已撤销。宿主上线验收单列。
- **宿主上线验收**　[负载演练](load.md#验收条件)已提供合成样本。真实流量分布、部署环境的服务目标、外部依赖、重启去重和持久写入由接入方验证。单独跟踪，不作为框架已通过的生产验收。

### P1 · 性能复测

- [x] **P1.1 宽关联全命中**　[单等值条件](../src/runtime/match/join.rs)只读一个上游事实。1,024 个前缀少分配 1,024 次，默认和高精度保序耗时分别下降 75.5% 和 75.9%。[回归](../tests/join_lookup.rs)保留完整绑定、访问数和回退首错。
- [x] **P1.2 变量全读**　[双事实作用域](../src/expression/scope/facts.rs)内联存储，32 个变量全读耗时下降 14.8%。未读、稀疏读取和切换候选一同验证。见[历史参照与本轮对照](history/benchmarks.md#58-发布前性能复测)。
- [x] **P1.3 同级选择**　[同级选择](../src/runtime/policy.rs)保留原命中向量，[决策计费](../src/runtime/output.rs)复用已确认的记录字节。65,536 个同级命中的 `all` 和 `priority` 分别下降 38.5% 和 38.3%。[95,040 组对照](history/benchmarks.md#58-发布前性能复测)一致，另记录分级 `unique` 冲突耗时增加 1.4% 至 2.1%。

### P2 · 回放诊断

- [x] **P2.1 规则遮蔽**　[覆盖诊断](../tools/cases/README.md#规则遮蔽)区分整批与部分遮蔽，记录胜出下标、高等级与同级先声明的次数。只使用成功样例的解释。四种策略各 512 份输入和独立计算一致，覆盖[多赢家、反序、失败与截断](../tools/cases/tests/cli/coverage/shadow.rs)。

## 已完成 · 0.17.0 与 0.15.0 发布后复查

基线 `ca066b2`。本轮 6 项改动及发布前优化纳入 [`halo-rules 0.18.0` 和 `halo-flows 0.16.0`](release.md#halo-rules-0180-与-halo-flows-0160) 及同一提交的源码工具。优先处理可能让错误变更通过验收的问题，其次处理内存放大、编译漏检和配置诊断。以下 RSS 为本机 macOS arm64、Rust 1.101.0、release 独立进程的观测值，包含进程本身，用于复现，不设跨机器阈值。

**收尾核对**　本轮 6 项与发布前 5 项均已完成。Rust 1.97.0 和 1.101.0 分别通过 706 项全目标全特性测试及 48 个基准用例，两个版本的 `halo-cases` 68 项、`halo-table` 19 项均通过。两套工具链各通过 98 项源码契约与 98 项[候选包契约](release.md#构建隔离)。stable 默认 708 项、高精度保序 709 项、19 个示例和 35 项 CI 单测通过。五类[合成负载](load.md#五类场景)均完成测量，生产放量仍由宿主按[实际分布和服务目标](load.md#验收条件)验收。

### P0 · 验收结果

- [x] **P0.1 用例数字精度**　[用例工具](../tools/cases/README.md#数字精度)与决策表统一使用高精度 JSON。旧工具把 `18446744073709551616` 与 `18446744073709551617` 舍入成同一个值，事件断言误通过，版本对比返回 `changed = 0`，覆盖分析漏记命中。修复后，CSV 与手写规则输出一致时通过，末位加 1 时能分别定位事件和命令参数。11 个整数阈值各取前后 6 个邻值及本身，共 143 组断言，错误判定从 44 组降至 0。见[回归测试](../tools/cases/tests/cli/numbers.rs)和[升级说明](release.md#halo-rules-0180-与-halo-flows-0160)。

### P1 · 资源与正确性

- [x] **P1.1 报告总量**　[断言与对比](../tools/cases/README.md#报告上限)逐项编码，超过 1 MiB 转入自动清理的临时文件。`cases` 数组最多 32 MiB，包括规则 ID、路径、错误摘要和转义。超限后继续核对，退出码 2、标准输出为空，诊断含首个超限位置、准确字节数和最终计数。[480 个用例对照](history/benchmarks.md#55-p11-用例报告)中断言与对比的峰值 RSS 均下降约 83%，输出逐字节一致。已覆盖[临界字节](../tools/cases/src/report/tests.rs)、[末项差异、全部相同与暂存失败](../tools/cases/tests/cli/reports.rs)。
- [x] **P1.2 嵌套数组赋值**　[赋值检查](../src/inspect/check/assign.rs)逐层核对字面量、变量别名及下标取出的行。向 `Type::Number.array().array()` 赋 `[[],['x']]` 时，`then[i].value` 报 `InvalidSchema`。空行和未知类型保持动态，后续已知冲突仍会被发现。24 个表达式各测 4 种写法、文本与结构化输入、4 种 JSON 配置。提供清单的 768 组中，7 个表达式对应的 224 组漏检已修复，其余结果不变。未提供清单时再测 8 种事实输入，6,144 组结果逐字节一致。见[数组回归](../tests/fields/arrays.rs)和[Flow 错误信封](../ci/consumer/tests/api/fields.rs)。

### P2 · 配置体验

- [x] **P2.1 空动作列**　[决策表](../tools/table/README.md#赋值表头)在读入数据行前用 [`Compiler::validate_target`](../src/compiler/target.rs) 检查全部赋值目标。非法声明定位到第 1 行原列号，值错误仍指向实际生成的动作。四种策略下对照规则和映射，192 组合法输出逐字节一致，192 组非法空列均被拒绝，192 组有值的非法目标均改为定位到表头。已验证[合法空列、重复动作和顺序](../tools/table/tests/cli/headers.rs)、[表达式与动作限制](../tools/table/src/compile/tests.rs)及[编译一致性](../ci/consumer/tests/api/target.rs)。

### P3 · 性能

- [x] **P3.1 共享路由**　同一张图中的 `bind` 节点[共享声明索引](../flows/src/compile/routes.rs)，按节点保存实际连线，单条出边直接保存。工厂仍逐节点构建并校验。[512 节点、512 条声明对照](history/benchmarks.md#56-p31-flow-共享路由)中，计划保留堆从 26.50 MiB 降至 92.14 KiB，构建峰值 RSS 从 40.86 MiB 降至 4.16 MiB，预览分配次数下降 94.4%。4,320 组新旧结果逐字节一致。见[路由顺序与首错](../flows/tests/routes.rs)和[共享验证](../flows/src/compile/routes/tests.rs)。
- [x] **P3.2 回放绑定**　[命中采集](../tools/cases/src/compare/trace.rs)按规则复用[绑定布局和共享前缀](../tools/cases/src/compare/bindings.rs)。完整映射决定身份，保留命中、选择和动作顺序，每侧每个输入只执行一次。原始与选中批次分别按 [100 万逻辑项](../tools/cases/README.md#绑定预算)计费，超限退出 2 且无部分报告。[宽绑定对照](history/benchmarks.md#57-p32-回放绑定)中，256 个绑定、1,000 个命中的峰值 RSS 从 29.14 降至 4.50 MiB，满额组从 104.00 降至 8.26 MiB。9,408 组新旧输出与退出码一致。

## 已完成 · 0.16.0 与 0.14.0 发布后复查

基线 `32a5fa9`。本轮 9 项改动纳入 [`halo-rules 0.17.0` 和 `halo-flows 0.15.0`](release.md#halo-rules-0170-与-halo-flows-0150)。按受控生产接入、业务规则验证、负载与编排、配置体验排序。持久化、重试、幂等、监控和外部 I/O 仍由宿主负责。

### P0 · 生产接入

- [x] **P0.1 默认资源保护**　`max_pending_bytes` 编译默认 16 MiB，运行默认 32 MiB。按单个求值栈限制等待中的自有数据，进程总内存仍由宿主管理。1 MiB 输入、80 个变量的比较链提前拒绝，新增堆峰值从 79.0 MiB 降至 32.0 MiB。已验证[精确边界与宿主顺序](../tests/functions/pending/defaults.rs)、[短路、首错与缓存隔离](../tests/functions/pending.rs)。见[限制配置](api.md#限制配置)、[对照数据](history/benchmarks.md#53-p01-默认等待额度)和[迁移说明](release.md#halo-rules-0170-与-halo-flows-0150)。
- [x] **P0.2 超时与取消**　[调用等待](../flows/src/run/options/wait.rs)在挂起时监听绝对截止时间和显式取消，超时不触发共享取消。旧版设置 30 ms 期限，130 ms 后手动轮询仍挂起。改后本机 20 次均主动唤醒并返回 `DeadlineExceeded`，中位 38.1 ms。实际延迟取决于执行器和系统调度。已验证[错误顺序、释放与批次隔离](../flows/tests/scheduling/deadline.rs)、[取消监听](../flows/tests/cancellation.rs)和[外部错误信封](../ci/consumer/tests/api/controls.rs)。跨请求并发、阻塞工作、单次 I/O 超时和外部副作用由宿主处理。见[控制约定](error-contract.md#取消截止时间和批量)和[示例](../flows/examples/timeout.rs)。

### P1 · 业务规则验证

- [x] **P1.1 字段与类型检查**　宿主用 [`Compiler::with_fields`](api.md#规则字段检查) 按事实类型启用编译检查，能拦住 `is_missing(o.hlod)` 一类拼写错误和已知类型冲突。覆盖[可选字段、开放对象、数组与别名](../tests/fields/paths.rs)、[内置函数](../tests/fields/types.rs)、[赋值与嵌套模板](../tests/fields/actions.rs)和 [Flow 错误信封](../ci/consumer/tests/api/fields.rs)。配置后[绕过共享缓存](../tests/fields/isolation.rs)，宿主继续校验实际数据。未配置时，四种 JSON 特性组合下 17,280 组新旧决策、错误、观察事件及宿主调用记录逐项一致。见[订单示例](../examples/fields.rs)。
- [x] **P1.2 规则测试**　独立工具 [halo-cases](../tools/cases/README.md) 用固定函数替身编译一次，按用例独立核对选中规则与绑定、更新、事件、命令及编译或执行错误，不投递命令。JSON 报告包含用例名、可定位的规则 ID 和首处差异路径，退出码区分通过、断言失败和输入错误。[订单示例](../tools/cases/orders/cases.json) 4 项通过。将预期金额改为 999 后，准确定位到 `review` 的 `commands[0].args.items[0].amount`，其余 3 项仍通过。已验证[调用次数](../tools/cases/src/run/tests.rs)、[输出与顺序](../tools/cases/tests/cli/outputs.rs)、[错误阶段](../tools/cases/tests/cli/errors.rs)和[用例准入](../tools/cases/tests/cli/admission.rs)。
- [x] **P1.3 回放与版本对比**　[halo-cases compare](../tools/cases/README.md#版本对比) 在同一组事实和固定替身下分别编译两版规则，每个可执行版本按样例运行一次。利用[借用的命中批次](api.md#匹配与选择批次)区分原始命中和策略选择，对比动作顺序、实际输出、最终事实与错误。宿主负责固定时间与外部结果、审核及回滚。[订单候选版](../tools/cases/orders/candidate.json) 4 项中 2 项变化，识别了阈值边界和事件、命令交换顺序。已验证[执行次数](../tools/cases/src/compare/tests.rs)、[重复绑定和结果](../tools/cases/tests/cli/compare/results.rs)、[失败阶段](../tools/cases/tests/cli/compare/errors.rs)及[观察顺序](../ci/consumer/tests/api/hits.rs)。
- [x] **P1.4 规则覆盖**　[halo-cases coverage](../tools/cases/README.md#规则覆盖) 按成功样例将启用规则分为未触达、未命中、命中未选中和已执行。禁用声明与失败样例单列。规则按样例计数，命中与选中按绑定累计，模式记录到达、候选为空、通过及中断次数。[订单示例](../tools/cases/orders/coverage.json) 补入退款和大额审批样例后，已执行规则由 1/4 增至 3/4，`notify` 仍被策略过滤。已验证[单次编译与执行](../tools/cases/src/coverage/tests.rs)、[覆盖分类](../tools/cases/tests/cli/coverage.rs)和[失败隔离](../tools/cases/tests/cli/coverage/errors.rs)。四种策略各 512 组输入的计数与独立计算结果一致。

### P2 · 容量与流程检查

- [x] **P2.1 真实负载与故障测试**　[宿主工具](load.md)支持导入脱敏数值分布和可选服务目标，分别验证宽关联、计划冷启动、并发突发、慢依赖与版本回滚。按场景采集请求 p99、峰值 RSS、积压、拒绝率和重复写入。[三轮合成演练](history/benchmarks.md#54-p21-宿主负载与故障演练)每轮完成 125 次回滚，排空 250 个在途请求，拦截 125 次重复投递，内存日志无重复写入。已验证[场景行为](../ci/resource-bench/examples/load/tests.rs)和[报告与阈值](../ci/load_test.py)。上线验收仍需宿主提供脱敏分布和服务目标，在部署环境核验真实依赖和持久写入。
- [x] **P2.2 Flow 静态检查与预览**　[`inspect::graph` 和 `graph_with`](api.md#flow-静态检查与预览) 复用构建校验，按声明顺序展示节点、边、汇聚来源和出口，省略配置。无注册表时只查图结构，提供注册表后检查全部类型和固定处理器，工厂节点标为待构建确认。已验证[预览顺序和配置隔离](../flows/tests/inspect/main.rs)、[限制与首错](../flows/tests/inspect/errors.rs)、[工厂与宿主函数零调用](../flows/tests/inspect/factories.rs)及[外部契约](../ci/consumer/tests/api/inspect.rs)。324 组固定处理器组合的静态检查与构建结果一致。另用 20,736 组文本和值输入对照改动前后的正式构建，错误信封和工厂调用顺序完全一致。实际分流和汇聚结果由运行时决定。见[订单示例](../flows/examples/inspect.rs)。

### P3 · 配置体验

- [x] **P3.1 决策表**　独立工具 [halo-table](../tools/table/README.md) 把 CSV 按行转换为规则 JSON，用现有编译器校验。`map` 单独保留表头、行列、规则 ID 和生成路径。[订单样表](../tools/table/orders/rules.csv)与[手写定义](../tools/table/orders/rules.json)按四种策略各回放 6 组输入，命中、选择、动作顺序、决策与错误全部一致。另用 512 行合成表逐项核对 1,711 个动作位置。已验证[策略与更新可见性](../tools/table/tests/cli/policy.rs)、[空动作列与多事实条件](../tools/table/tests/cli/main.rs)、[错误定位与输入限制](../tools/table/tests/cli/errors.rs)。工作簿导出、业务审核和发布由宿主负责。

## 已完成 · 0.15.0 与 0.13.0 发布后复查

基线 `7f7f122`。本轮 7 项改动纳入 [`halo-rules 0.16.0` 和 `halo-flows 0.14.0`](release.md#halo-rules-0160-与-halo-flows-0140)。从宿主接入、JSON 往返、编译和缓存、表达式、匹配与动作、Flow 调度、诊断与资源边界复查。以下数据来自 macOS arm64、Rust 1.101.0、release 和独立消费工程。堆峰值从规则和输入准备完毕后开始计量。优先限制单次执行的内存放大，再处理同一数据产生不同结果、静默丢字段和接入诊断。

### P0 · 匹配资源

- [x] **P0.1 累计绑定上限**　[匹配预算](../src/runtime/match/budget.rs)在扩展或保留绑定之前，先检查单模式上限，再检查每次执行的 `run.max_total_bindings`，默认 1,000,000 行。2,048 条明细、1,024 个模式，旧版仅访问 3,071 个候选却累计输出 2,097,152 行。新默认在 `rules[0].when[488]` 早停，新增堆峰值从 117,522,657 降至 56,033,537 字节。显式允许全部行时与旧版峰值一致。未触及新增上限的 29,952 组行为对照一致。见[回归测试](../tests/bindings/total.rs)、[测量记录](history/benchmarks.md#48-p01-累计绑定上限)和[迁移说明](release.md#halo-rules-0160-与-halo-flows-0140)。

### P1 · 结果一致性与输入边界

- [x] **P1.1 对象比较的错误顺序**　[对象字段](../src/expression/equality/object.rs)先核对键集合，再按解码后的键名升序比较对应值。`==`、`!=`、`in`、`not in` 和 `list.contains` 统一首个差异与类型错误的优先级。保留数组顺序、嵌套短路、错误位置及原始事实字段顺序。四种 JSON 配置共通过 5,760 次排列验证。任一侧已有序时无需排序缓冲。见[比较规则](expression-language.md#对象比较)、[外部回归](../ci/consumer/tests/json/equality.rs)和[成本对照](history/benchmarks.md#49-p11-对象键比较)。
- [x] **P1.2 Flow 输出解码**　[Output](../flows/src/output.rs) 和 [Stats](../flows/src/stats.rs) 共用[记录读取器](../flows/src/record.rs)，单独或嵌套解码时均拒绝位置数组和未知键。未知键定位到字段，记录类型错误保留宿主路径和下标。四种 JSON 配置下，24 组原先误接收的输入均被拒绝，432 份合法输出和 24 份独立统计逐字节一致，64 份既有错误的路径、消息及行列保持不变。见[嵌套回归](../flows/tests/output.rs)、[外部契约](../ci/consumer/tests/json/output.rs)和[迁移说明](release.md#halo-rules-0160-与-halo-flows-0140)。
- [x] **P1.3 输入错误回显**　[事实校验](../src/runtime/input.rs)在格式化前分别检查类型和 ID，超过 64 个 UTF-8 字节的字段显示为 `<omitted>`。判重、计费和成功输出使用完整身份。1 MiB ID 配合 `data: null`，错误消息从 1,048,622 降至 55 字节，含规则来源的 Flow 信封从 2,097,573 降至 439 字节。14,784 组对照中，错误码、事实下标和校验顺序均保持不变。见[身份回归](../tests/input/identity.rs)、[信封回归](../ci/consumer/tests/api/input.rs)和[实测记录](history/benchmarks.md#50-p13-事实错误回显)。

### P2 · 接入诊断

- [x] **P2.1 重复键位置**　[文本读取器](../src/json/reader.rs)在读取第二个同名键时生成完整路径。同一对象内的 `qty` 和 `\u0071ty` 视为重名。规则与 Flow 的示例路径分别为 `rules[0].then[0].payload.qty` 和 `nodes[0].config.qty`。四种 JSON 配置共对照 6,512 组，6,336 组重复键保留原始行列和错误码，176 组语法、尾随内容及深度错误保持原结果。已有 `Value` 无法恢复被覆盖的键。见[嵌套与深度测试](../tests/input/json.rs)、[跨包信封](../ci/consumer/tests/json/duplicates.rs)和[定位契约](error-contract.md#重复键定位)。

### P3 · 执行开销

- [x] **P3.1 数组等值比较**　`==`、`!=` 与成员判断共用[借用比较](../src/expression/equality/list.rs)，保留已有 JSON 数组的直接比较。每侧两次引用 256 KiB 文本时，新增堆峰值从 1,049,969 降至 1,501 字节，完整执行延迟下降 2.9%。对象数组分配从 4,121 次降至 20 次，延迟下降 44.4%。四种 JSON 配置的 41,992 组对照保持决策、错误和宿主调用顺序一致。见[预算回归](../tests/functions/arrays.rs)、[类型与短路回归](../ci/consumer/tests/json/arrays.rs)和[配对实测](history/benchmarks.md#51-p31-数组等值比较)。
- [x] **P3.2 动作拒绝前的值复制**　[赋值](../src/runtime/action/assign.rs)在目标校验、深度和更新记录计费通过后才复制并写回。[事件和命令模板](../src/runtime/template.rs)逐字段计费，插值直接读取求值结果。1 KiB 决策上限下拒绝 256 KiB 文本时，赋值新增堆峰值从 525,929 降到 1,626 字节，整字段事件从 263,770 降到 1,650 字节。成功写入仍保留独立快照。四种 JSON 配置共 242,040 组对照一致。见[目标与回调测试](../tests/quota/values.rs)、[逐字节测试](../tests/quota/identity.rs)和[配对实测](history/benchmarks.md#52-p32-动作值复制)。

## 已完成 · 0.14.0 与 0.12.0 发布后复查

基线 `ab1116c`。本轮 8 项改动纳入 [`halo-rules 0.15.0` 和 `halo-flows 0.13.0`](release.md#halo-rules-0150-与-halo-flows-0130)。按输入、编译与缓存、匹配与动作、观察、Flow 调度和跨进程消费复查。优先处理单次请求的内存放大，再收紧可能丢失数据的边界。以下 JSON 复现使用独立消费工程，分别启用默认配置和高精度保序。性能项需先测量，再决定是否保留优化。

### P0 · 观察成本

- [x] **P0.1 重复保留规则 ID**　[内置收集器](../src/observer/collector.rs)直接共享编译计划的 ID，保留全部命中、动作下标、顺序和终态。64 KiB ID、512 次命中、16 字节决策上限时，新增堆峰值从 33,796,986 降到 242,554 字节。512 次赋值时从 33,836,037 降到 216,069 字节。3,584 组新旧记录逐字节一致。`observer::Event` 的两个 `rule_id` 字段改为 `Arc<str>`，原有字符串回调可继续使用。见[回归测试](../tests/collector.rs)、[测量记录](history/benchmarks.md#45-p01-观察事件规则-id)和[迁移说明](release.md#halo-rules-0150-与-halo-flows-0130)。

### P1 · 跨进程数据完整性

- [x] **P1.1 规则结果结构**　[统一解码](../src/json/record.rs)覆盖 `Decision`、`Matched`、`FactRef`、`Command`、`Event`、`Update` 和规则 `Stats`。单条与嵌套记录均拒绝位置数组和未知字段。命令 `args` 和事件 `payload` 必须是对象，内部成员与 `Update.value` 可取任意 JSON 值。默认、保序、高精度及组合配置下，576 组合法结果逐字节一致，40 组既有错误的路径、消息和行列一致。见[嵌套定位](../tests/decision/records.rs)、[外部契约](../ci/consumer/tests/json/records.rs)和[迁移说明](release.md#halo-rules-0150-与-halo-flows-0130)。
- [x] **P1.2 Flow 完成记录**　[完成记录解码](../flows/src/output/completion/wire.rs)按变体拒绝位置数组、未知字段和重复键。`complete` 禁止 `route`，`unhandled` 必须提供合法路由。无效路由值定位到 `completions[i].route`，缺失时在记录上注明字段名。输入字段可乱序。默认、保序、高精度及组合配置覆盖两种记录的全部字段排列，2,880 份完整输出与改动前逐字节一致。见[路径测试](../flows/tests/completion.rs)、[外部契约](../ci/consumer/tests/json/completion.rs)和[迁移说明](release.md#halo-rules-0150-与-halo-flows-0130)。
- [x] **P1.3 Flow 变量入口**　[Vars 解码](../flows/src/vars/wire.rs)只接受恰含一个 `variables` 对象的具名记录，拒绝位置数组和未知字段。表内复用[业务字段读取](../flows/src/fields.rs)，保留任意变量名、数字精度和重复键诊断。四组 JSON 配置下，672 组合法输入的输出字节和准入结果、64 组深度边界及 40 组既有错误均与改动前一致。见[路径测试](../flows/tests/vars/wire.rs)、[深度与释放](../flows/tests/depth/vars.rs)、[字节预算](../flows/tests/vars.rs)和[迁移说明](release.md#halo-rules-0150-与-halo-flows-0130)。

### P2 · 编译与诊断

- [x] **P2.1 出口声明预检**　[出口预检](../flows/src/compile/exits.rs)在图和汇聚校验后、查询注册表前，按节点和列表顺序拒绝空白、重名及与本节点出边冲突的标签。保留节点 ID 和 `nodes[i].unhandled[j]`。双节点图的末节点声明错误时，工厂调用从 2 次降到 0 次。32 组静态错误的信封与改动前一致，480 组[组件路由检查](../flows/src/compile/routes.rs)的结果和调用次数保持不变。见[多错与扇出回归](../flows/tests/factories/exits.rs)、[外部契约](../ci/consumer/tests/api/exits.rs)和[构建顺序](runtime-architecture.md#flow-构建与调度)。
- [x] **P2.2 错误信封拼写**　[规则](../src/error/info.rs)和 [Flow](../flows/src/error/info.rs) 只读声明的具名字段，递归检查 `source.location` 和 [汇聚详情](../flows/src/error/join/wire.rs)。未知新增字段和 `ruleID`、`sourcee` 等误拼均报错，保留缺省的可选字段。宿主扩展放在外层，框架新增字段时先升级读取端。四组 JSON 配置下，13 个异常样本的误接收数均从 12 降到 0，344 组合法结果逐字节一致。旧版两个库生成的 6 份快照也完整往返。见[版本边界](error-contract.md#错误信封)、[嵌套定位](../flows/tests/error_info/wire.rs)和[外部契约](../ci/consumer/tests/api/envelope.rs)。

### P3 · 常用路径成本

- [x] **P3.1 字面量列表成员判断**　`in`、`not in` 和 `list.contains` [借用已求值的元素](../src/expression/equality/list.rs)，已有 JSON 数组保留直接比较路径。默认配置下，64 项、每项 32 KiB 的列表在首项命中、末项命中和未命中时，两种运算均少 64 次分配，新增堆峰值从 2,100,625 降至 3,473 字节，完整执行延迟下降 5.6% 至 7.1%。四组 JSON 配置下，38,760 组决策或错误信封及宿主调用记录逐字节一致。见[顺序与限额回归](../tests/membership/literal.rs)、[样本](../ci/resource-bench/examples/list/literal.rs)和[实测记录](history/benchmarks.md#46-p31-字面量列表成员判断)。
- [x] **P3.2 空事件构造**　[事件动作](../src/runtime/action.rs)先查名额，省略 `payload` 和传入 `{}` 都跳过作用域和预算预检。[事件记录](../src/runtime/output/record.rs)按原字段顺序计费，通过后才复制规则 ID 和名称。默认配置下，128 个绑定、128 条空事件少 128 次分配，执行中位数降低约 91%。单绑定下 64 KiB 名称超出字节预算时，新增堆峰值从 67,172 降到 1,628 字节。四组 JSON 配置共 77,900 组结果、诊断、依赖和调用记录逐字节一致。见[名额优先级](../tests/quota/order.rs)、[字节边界](../tests/quota/identity.rs)、[事件与观察顺序](../tests/events.rs)和[实测记录](history/benchmarks.md#47-p32-空事件构造)。

## 已完成 · 0.13.0 与 0.11.0 发布后复查

基线 `e3fe0cf`。本轮 8 项改动纳入 [`halo-rules 0.14.0` 和 `halo-flows 0.12.0`](release.md#halo-rules-0140-与-halo-flows-0120)。从使用者的 JSON 接入、计算结果与错误诊断，以及框架的编译、缓存、匹配、动作、Flow 调度和资源限制两方面复查。优先控制单次请求可放大的内存，再处理静默数据变化和接入差异，最后优化常规执行成本。初查使用 macOS arm64、Rust 1.101.0、调试构建和 `serde_json/arbitrary_precision,preserve_order`。[分配计数器](../ci/resource-bench/src/meter.rs)从输入和引擎备好后开始，测量执行期间相对起点的堆分配峰值。结果不等于进程 RSS。

### P0 · 运行内存边界

- [x] **P0.1 变量结果留存**　[规则运行限制](../src/limits/run.rs)新增 `max_vars_bytes`，默认每个候选或动作 32 MiB。[变量槽](../src/expression/slots.rs)在复制局部子值前计费，借用输入和裸别名不重复收费，错误定位到实际超限的变量。单条含 1 MiB 文本的事实，48 次独立根投影原先额外分配峰值约 96 MiB，现在第 16 次写入超限，峰值约 32 MiB。直接读取字段仍全部通过，峰值增量 4,377 字节。见[边界与隔离](../tests/vars/bytes.rs)、[跨进程错误](../ci/consumer/tests/api/condition.rs)、[实测](history/benchmarks.md#40-p01-变量留存)和[迁移说明](release.md#halo-rules-0140-与-halo-flows-0120)。
- [x] **P0.2 等待求值的操作数**　[参数收集](../src/expression/items.rs)和[求值栈](../src/expression/eval/stack.rs)保留已经求出的字段引用，嵌套数组和宿主调用都按原位置检查逻辑大小。48 层 `list.contains([o.text], 前项)` 样本的新增堆峰值从 49,313,891 降至 32,801 字节，首个类型错误仍在 `vars[1]`。需要持有的转换结果可用编译和运行阶段各自的 [`max_pending_bytes`](expression-language.md#等待中的操作数) 限制，弹栈即释放额度。默认关闭额外上限，保留原首错。见[边界与顺序](../tests/functions/pending.rs)、[实测与新旧对照](history/benchmarks.md#41-p02-等待中的操作数)和[迁移说明](release.md#halo-rules-0140-与-halo-flows-0120)。

### P1 · 关联与身份

- [x] **P1.1 复合索引键放大**　[编译器](../src/compiler/condition/lookup.rs)合并重复和反向等式的索引描述，保留完整谓词。[复合桶](../src/runtime/match/lookup/table.rs)借用代表事实逐列复核，哈希冲突不扩大候选集。1,024 个 1,028 位整数键、24 列未命中时，重复等式的新增堆峰值从 26,512,893 降至 1,228,145 字节，共享候选路径和不同列均降至 163,261 字节。访问仍为 1,025 次，单条命中仍为 1,026 次。139,860 条新旧对照一致。见[回退与首错](../tests/lookup/keys.rs)、[冲突测试](../src/runtime/match/lookup/table/tests.rs)和[测量记录](history/benchmarks.md#42-p11-复合索引键)。
- [x] **P1.2 重复绑定名**　`Matched` 与 `Command` 共用[绑定读取器](../src/model/bindings.rs)。同一 `bindings` 对象内的 `"o"` 与 `"\u006f"` 在第二个键处报错，保留原始行列。使用路径追踪时可定位到 `matched[1].bindings.o` 或 `commands[1].bindings.o`。不同记录独立判重。默认 JSON 和高精度保序两组中，624 条有效输出逐字节一致，3,744 条原有引用错误的路径、行列及提示不变。见[嵌套回归](../tests/decision/bindings.rs)、[外部契约](../ci/consumer/tests/json/bindings.rs)和[接入说明](api.md#运行数据往返)。

### P2 · 接入契约

- [x] **P2.1 消息输入形状**　[消息读取器](../flows/src/record.rs)只接受恰含 `payload` 和 `metadata` 的对象，拒绝位置数组及外层 `meta`、`bytes` 等未知字段。嵌套消息沿用同一校验，保留业务字段、高精度数字和重复键诊断。四种 JSON 特性组合共 2,624 组合法输入的新旧输出逐字节一致。见[嵌套定位](../flows/tests/message.rs)、[外部契约](../ci/consumer/tests/json/runtime.rs)和[迁移说明](release.md#halo-rules-0140-与-halo-flows-0120)。
- [x] **P2.2 超大整数算术**　高精度输入 `o.a = 18446744073709551617` 时，`o.a + 0 == o.a` 已恢复为真，`o.a % 2` 返回整数 `1`。[整数运算](../src/expression/arithmetic/integer.rs)保留常规溢出检查，宽整数按 `i128` 精确求值，越界报错。非零余数与被除数同号。[浮点运算与除法](../src/expression/arithmetic.rs)拒绝有损的整数转换。38,345 组独立对照一致，覆盖整数、浮点结果及错误分支。见[算术边界](expression-language.md#字面量与算术)、[常规回归](../tests/arithmetic.rs)、[高精度契约](../ci/consumer/tests/precision/arithmetic.rs)和[升级说明](release.md#halo-rules-0140-与-halo-flows-0120)。

### P3 · 常用路径成本

- [x] **P3.1 未读取的变量槽**　[结果存储](../src/expression/slots/values.rs)按成功写入的源数分配。零读取和单源读取无需堆槽表。128 个非空关联前缀、1,024 个源、零读取时，分配从 282 次降至 154 次，延迟下降 58.88%。128 条赋值延迟下降 46.49%。宽规则读到第 9 个源时会多申请一次表，全量读取的关联延迟增加 1.28%。10,080 组新旧对照一致。见[宿主样本](../ci/resource-bench/examples/slots.rs)、[调用与隔离](../tests/functions/aliases/storage.rs)和[测量记录](history/benchmarks.md#43-p31-变量槽分配)。
- [x] **P3.2 命令绑定排序**　每个命中只解析和排序一次绑定。[命令](../src/runtime/output/actions.rs)借用当前命中的有序身份表，逐条计费，独立持有结果。参数按动作读取最新事实。128 个绑定、64 条命令时，身份构造从 65 次降至 1 次，空参数和读取字段的延迟分别下降 43.78% 和 18.28%。无命令的四组分配和峰值不变。7,568 组新旧对照逐字节一致。见[更新与顺序](../tests/commands.rs)、[预算与首错](../tests/quota/identity.rs)和[测量记录](history/benchmarks.md#44-p32-命令绑定复用)。

## 已完成 · 0.12.0 与 0.10.0 发布后复查

基线 `3bd9712`。本轮 7 项改动纳入 [`halo-rules 0.13.0` 和 `halo-flows 0.11.0`](release.md#halo-rules-0130-与-halo-flows-0110)，按进程资源风险、执行成本、接入一致性和局部性能排序。初查样本使用 macOS arm64、Rust 1.101.0、调试构建，开启 `serde_json/arbitrary_precision` 与 `preserve_order`。输入和执行器提前创建，使用[宿主分配计数器](../ci/resource-bench/src/meter.rs)测一次执行相对起点的堆分配峰值。数字用于复现问题，不代表进程 RSS 或跨机器性能承诺。

### P0 · 输出资源边界

- [x] **P0.1 Flow 输出字节**　原先单节点 ID 长 65,536 字节，向无下游的 `out` 返回 128 条 payload 为 `null` 的消息。消息合计 3,840 字节，恰好用完缓冲预算，运行时仍复制 128 份节点 ID，输出达到 8,399,692 字节。现在 [`max_output_bytes`](api.md#flow-输出字节) 默认每项 32 MiB。[输出预算](../flows/src/output/budget.rs)复用消息长度，先检查完成记录再复制节点名，最后核对完整结果，缓冲和暂存口径不变。见[边界测试](../flows/tests/scheduling/output.rs)、[批量隔离](../flows/tests/scheduling/observation.rs)和[迁移说明](release.md#halo-rules-0130-与-halo-flows-0110)。

  保持上述 128 条消息和缓冲设置，完整预算等于 8,399,692 字节时返回原结果，少 1 字节时在 `$` 报错。设为 4,096 字节时，第一条记录在第 1 步被拒绝，执行峰值从原先成功时的 8,426,928 降到拒绝时的 196,668 字节，仍包含错误上下文。另用默认配置发出 520 条消息，已发布的 `halo-flows 0.10.0` 返回 34,123,516 字节。当前工作区在记录累计到 33,598,463 字节时返回 `ResourceLimitExceeded`，上限为 33,554,432 字节。

### P1 · 规则执行内存

- [x] **P1.1 变量重复取值**　初查时，48 个变量分别读取同一 64 KiB 的 `o.text`，峰值为 3,150,061 字节，改成引用首个变量时为 66,109 字节。现在[求值器](../src/expression/operand.rs)让[变量槽](../src/expression/slots.rs)借用不可变事实和静态 `payloads` 的 JSON 字段。每个独立声明仍按需检查，候选切换清空结果，宿主调用不合并。[固定样本](benchmarks.md#变量字段借用)在 release 下测得 48 次字段读取的额外堆分配峰值从 3,148,225 降至 2,497 字节，列表从 4,721,089 降至 2,497 字节。7,056 组新旧结果和调用记录一致。见[回归测试](../tests/functions/aliases/fields.rs)。
- [x] **P1.2 宽关联的绑定复制**　初查时，`first` 策略下同一事实分别绑定 1 次和 64 次，再匹配 1,024 个候选，峰值从 241,878 增至 3,416,278 字节。现在[绑定行](../src/runtime/bindings/row.rs)只保存最新的名字和句柄，同一前缀的子行共享既有绑定。[索引探测](../src/runtime/match/lookup/probe.rs)在 P3.2 改为直接读取绑定行，输出仍按名字排序。候选访问、`max_bindings`、命中数和策略均按原逻辑计算。见[回归测试](../tests/bindings.rs)和[测量方法](benchmarks.md#宽关联绑定)。

  [固定样本](history/benchmarks.md#37-p12-宽关联绑定)在 release 下以 64 个前缀绑定匹配 1,024 个候选。`first` 的额外堆分配峰值从 3,416,284 降至 102,108 字节，耗时下降 29.8%。`all` 返回全部绑定，峰值下降 33.5%，耗时增加 1.5%。8,640 组新旧结果、诊断、解释和调用记录一致。

### P2 · 接入与诊断

- [x] **P2.1 事实输入形状**　原先独立 `Fact` 能按字段顺序读入 `["item","a",{}]`，Flow 决策节点会拒绝它。现在[事实解码](../src/fact/record.rs)统一要求具名对象。Serde 保留字段位置和业务 JSON 读取器。[决策节点](../flows/src/decision/input.rs)调用 `Fact::try_from` 移交原值，在 `payload[i]` 下定位结构错误，规则校验失败仍保留 `facts[i]` 的原始来源。见[迁移说明](release.md#halo-rules-0130-与-halo-flows-0110)、[记录回归](../tests/fact_contract.rs)、[节点诊断](../flows/tests/decision/input.rs)和[外部往返测试](../ci/consumer/tests/json/runtime.rs)。

  开启高精度和保序后对照 5,766 组输入。Flow 的输出和错误信封全部一致。直接解码只有两组原本被接受的位置数组改为拒绝，其余记录的值或错误路径、行列均相同。
- [x] **P2.2 深层数据跨进程往返**　127 层 payload 本地可用，套上 `Message` 后默认解码器会拒绝。宿主现在可以用 [`rules::json::encode`](../src/json/encode.rs) 一次检查最终 JSON 的深度和紧凑字节数，成功才取得完整字节。[实测上限](api.md#json-信封深度)为单条 `Fact.data` 和 `Message.payload` 各 126 层，`Decision` 里的事实数据 124 层，`Output` 里的 payload 123 层、metadata 值 122 层。额外包装也计入。见[宿主示例](../flows/examples/wire.rs)和[外部往返测试](../ci/consumer/tests/json/wire.rs)。

  用 1 至 127 层的七种记录对照默认解码器，普通模式和高精度保序模式各 889 组，全部与读回结果一致。发送被拒绝后，本地 127 层业务值仍能执行，20,000 层未经预检的数据能安全释放。见[规则测试](../tests/wire.rs)和 [Flow 测试](../flows/tests/depth/wire.rs)。

### P3 · 热路径

- [x] **P3.1 内置列表函数**　初查 16,384 个整数首项命中时，`1 in o.x` 分配 14 次，`list.contains(o.x, 1)` 分配 16,401 次。[参数组装](../src/expression/items.rs)现保留已有引用和临时结果，列表、字符串和日期内置函数按需读取。每次出现的实参仍按完整字节计费。宿主接口、从左到右的求值顺序、类型错误和短路规则保持不变。见[回归测试](../tests/functions/list.rs)。

  [固定样本](benchmarks.md#内置列表函数)的高精度保序首项命中从 16,402 次分配降至 16 次，新增堆峰值从 1,250,984 降至 1,541 字节，完整执行耗时下降 41.2%。默认模式峰值从 524,689 降至 1,501 字节，耗时下降 11.8%。两种模式共 14,352 组[新旧对照](history/benchmarks.md#38-p31-内置列表函数)一致。
- [x] **P3.2 关联未命中**　[关联执行](../src/runtime/match/join.rs)先从绑定行[探测索引](../src/runtime/match/lookup/probe.rs)，只在有候选需要检查时建立条件作用域。无法确定的键仍回退到有序扫描，`exists` 和 `not` 保留首个见证短路。见[回归测试](../tests/lookup/miss.rs)。

  [固定样本](benchmarks.md#关联未命中)用 1,024 个前缀、一个候选和 128 个未读变量。全部未命中时，分配从 1,061 次降至 37 次，访问仍为 1,025 次，默认模式和高精度保序模式的耗时分别下降 51.8% 和 38.5%，新增堆峰值保持 101,392 字节。宽前缀复合键未命中耗时分别下降 85.2% 和 84.2%，宽前缀单键全命中耗时分别增加 2.1% 和 5.2%。两种 JSON 模式共 22,464 组[新旧对照](history/benchmarks.md#39-p32-关联未命中)一致。

## 已完成 · 0.11.0 与 0.9.0 发布后复查

基线 `e2325e6`。本轮 8 项改动纳入 [`halo-rules 0.12.0` 和 `halo-flows 0.10.0`](release.md#halo-rules-0120-与-halo-flows-0100)。从使用者的输入、预检、错误与数据往返，以及框架的所有权、执行预算、缓存与匹配成本两个角度复查。先处理能终止宿主进程的问题，再处理静默数据变化和内存放大。初查的 RSS 来自 macOS arm64 上独立调试进程的峰值。修复前后的性能对照使用同机 release 构建，分配峰值与进程 RSS 分别记录。

### P0 · 进程稳定性

- [x] **P0.1 事实释放**　2 MiB 线程栈下直接构造 20,000 层数组，原来借用预检后自然析构、`batch` 和 `check_batch` 首错停止都会导致进程栈溢出。现在 [`Fact`](../src/model/fact.rs) 自行释放数据，[深度模块](../src/json/depth.rs)对超深值改用迭代器栈，三种情况均保留原错误并正常退出。[回归](../tests/input/release.rs)覆盖借用后复用、深层对象、首错、未开始和提前停止，尾项不会被额外拉取。Rust 移出字段改用 [`into_parts()`](release.md#halo-rules-0120-与-halo-flows-0100)，[消费工程](../ci/consumer/tests/surface.rs)已核对原始缓冲区和 JSON 格式。

  代价是析构时需要检查深度。macOS arm64、Rust 1.101.0、release 构建，修复前后交替运行 9 轮，每轮取 19 次的中位数，再取各轮中位数。三字段小对象、1,024 个布尔值的数组、16 层数组分别放在 `data.x` 下，提前构造各 12,000、256、3,000 条事实。仅释放时单条耗时分别从 89、1,174、203 ns 增至 102、1,651、239 ns。逐条执行空规则集并释放决策时，耗时分别变化 +1.6%、−8.1%、+4.3%。完整执行也受准入深度检查跳过标量递归的影响。对照修复前后的深度检查，2,334,948 组嵌套层数、父级深度和限额组合的通过结果及超限数值一致。

### P1 · 数据正确性与内存上限

- [x] **P1.1 运行数据解码**　高精度模式下，事实、事件、更新、命令、变量、消息、完成记录和 Flow 输出曾把 `{"$serde_json::private::Number":"21"}` 误读成数字。现在 [`json::field`](../src/json/reader.rs) 复用字面键识别，[元数据和变量](../flows/src/fields.rs)逐项解码，[完成记录](../flows/src/output/completion.rs)直接读取消息，避免将真实大数字误读成对象。已覆盖[业务数据往返](../ci/consumer/tests/json/runtime.rs)、转义键、1,024 位整数、高精度小数、两种完成类型和[路由校验](../flows/tests/contracts.rs)。重复业务键现在报错，已丢失的数据仍需从原文重新解码，见[接入说明](api.md#运行数据往返)。
- [x] **P1.2 变量链留存**　[编译时](../src/model/compiled/vars.rs)把直接引用前序变量的名字映射到同一来源，[运行时](../src/expression/slots.rs)只为独立表达式保留惰性结果。原始声明、依赖和错误路径不变。128 个名字引用 256 KiB 字符串时，峰值新增分配从 32.3 MiB 降至约 513 KiB，列表样本的分配从 262,293 次降至 2,065 次。[6,144 组差异对照](history/benchmarks.md#31-p12-规则变量链)一致，覆盖[短路、宿主调用和作用域隔离](../tests/functions/aliases.rs)及[单值预算、空值与声明数](../tests/vars.rs)。独立计算仍各自保留结果。累计预算会改变首错及后续调用，本次保留现有限制。
- [x] **P1.3 命中身份计费**　初查中同一条 256 KiB ID 的事实绑定 1 次和 128 次，决策限额均为 256 字节，均被拒绝，峰值 RSS 却从约 3.4 MiB 增至 35.7 MiB。现在按名称排列[借用的绑定](../src/runtime/bindings/refs.rs)，[命中和命令](../src/runtime/output/record.rs)逐条通过字节检查后才复制身份。128 次绑定的 release 样本新增存活分配峰值从 32.02 MiB 降至 13.24 KiB，耗时下降 74.7%。成功时仍按绑定逐项计费，多绑定需要临时排序空间。[12,288 组对照](history/benchmarks.md#32-p13-命中身份计费)和[回归测试](../tests/quota/identity.rs)核对转义、首次超限写入、命令名额、动作首错和观察事件。

### P2 · 接入与诊断

- [x] **P2.1 Flow 借用批量预检**　`Runner::check_batch(&inputs)` 可逐项借用消息、完整输入和变量消息对。[`run::Check`](../flows/src/run/check.rs) 复用单条准入，支持用 `run::View` 混合借用形式，自有项仍按请求转换。[调度回归](../flows/tests/scheduling/preflight.rs)和[超深输入测试](../flows/tests/depth/vars.rs)覆盖首错停止、继续读取、入口错误顺序与失败隔离。[外部消费工程](../ci/consumer/tests/surface.rs)验证原集合可直接移交执行。[128 项分配对照](history/benchmarks.md#33-p21-flow-批量借用预检)中，消息预检由 385 次降至 1 次，完整输入由 769 次降至 1 次，均与空流相同。
- [x] **P2.2 条件限额定位**　[匹配器](../src/runtime/match/failure.rs)按出错环节定位，直接求值超限指向 `when[i].where`，[候选访问和部分绑定超限](../tests/lookup/visits.rs)仍指向 `when[i]`，变量内部保留声明路径。[规则和 Flow 错误信封](../ci/consumer/tests/api/condition.rs)往返保留相同来源和限额名。10,368 组新旧对照中，只有 1,305 组求值超限补上 `.where`，5,020 组访问超限的位置、首错和调用顺序均保持不变。见[错误契约](error-contract.md#条件限额定位)。

### P3 · 性能测量与优化

- [x] **P3.1 热缓存编码**　[已排序定义](../src/json/document.rs)共用一次紧凑编码完成计费与[摘要计算](../src/cache/digest.rs)，乱序对象先按原顺序检查，排序后再生成摘要。[键](../src/cache/key.rs)仅在未命中时复制 ID 和 schema。六组预构造 `Value` 的命中均无新增堆分配。1 MiB 字符串样本峰值从约 2 MiB 降至 0，耗时降低 29.2%。[112,800 组对照](history/benchmarks.md#34-p31-热缓存编码)一致，[长期回归](../ci/consumer/tests/json/cache.rs)覆盖规范化、编译与执行限制隔离、逐字节超限及首错。
- [x] **P3.2 候选切换**　[求值槽](../src/expression/slots.rs)只记录首次成功写入的源槽号。换入候选时，未读则跳过，部分读取按记录释放，全部读取连续重置。[1,024 个变量只读一个](history/benchmarks.md#35-p32-候选切换)时，完整关联耗时降低 63.1%。32 个变量全部读取时增加 3.6%。11 组样本的分配次数和新增存活字节峰值不变。11,760 组新旧结果逐字节一致，[回归测试](../tests/functions/aliases/switch.rs)覆盖前缀和候选隔离、首错、预算、短路及宿主调用顺序。

## 已完成 · 0.10.0 与 0.8.0 发布后复查

基线 `8c8d14b`。从宿主接入、规则编译与执行、Flow 调度和资源使用四方面检查。先处理会让成功结果无法读回、输入被误解或内存显著放大的问题，再改善预检和执行成本。本轮未复现需要列为 P0 的进程退出问题。本轮 8 项改动纳入 [`halo-rules 0.11.0` 和 `halo-flows 0.9.0`](release.md#halo-rules-0110-与-halo-flows-090)。

### P1 · 数据正确性与资源边界

- [x] **P1.1 模板输出深度**　原复现中，`payload` 或 `args` 根对象内有 63 层数组，再嵌入 64 层表达式结果，引擎会成功返回无法单独解码的 128 层对象。现在[渲染器](../src/runtime/template.rs)对[每个业务对象](api.md#规则数据深度)单独计数。127 层能读回，第 128 层在嵌入处报 `template depth`，保留规则 ID、字段及下标，停止后续求值。已验证[两种动作、嵌套对象、插值、限额顺序、批次恢复](../tests/input/template.rs)和 [Flow 错误信封](../flows/tests/decision/errors.rs)。
- [x] **P1.2 具名记录**　[规则](../src/compiler/schema/records.rs)和 [Flow](../flows/src/definition/schema/records.rs) 在解码字段前检查具名对象。位置数组在根 `$` 或记录下标报错，规则保留具名父规则 ID，决策节点分别保留图路径和 `source.path`。已验证[文本、值、缓存、禁用规则和静态函数](../tests/definition.rs)、[错误信封](../flows/tests/definition.rs)及[工厂调用](../flows/tests/factories.rs)。非法图记录不会触发工厂。业务数组、模板数组与组件允许的数组配置均可用，见[迁移说明](release.md#halo-rules-0110-与-halo-flows-090)。
- [x] **P1.3 特殊键解码**　[键识别](../src/json/key.rs)区分真实字段与数字令牌，[读取器](../src/json/reader.rs)在构造对象时按解码后的键判重。开启高精度后，`{"$serde_json::private::Number":"21"}` 仍为对象，与数字 `21` 分别缓存。已覆盖[转义键、键顺序、嵌套对象、重复键、超大整数、缓存与内嵌决策](../ci/consumer/tests/precision/keys.rs)、[深度与错误路径](../tests/input/json.rs)和 [Flow 工厂配置](../flows/tests/factories.rs)。宿主应提供[原文或完整值](api.md#halo-rules)。
- [x] **P1.4 关联缓存占用**　[关联匹配](../src/runtime/match/join.rs)保留前缀遍历和访问计费，[单侧谓词缓存](../src/runtime/match/join/memo.rs)只保存每个实际到达的候选最后一次求值的位置与结果。单前缀不建表。10,000 个候选、48 个单侧谓词时，首个前缀的存活分配增量从约 25 MiB 降至单前缀 0 字节、四前缀约 400 KiB。四前缀、单谓词的耗时中位数增加约 1.5%。已核对[记录数量](../src/runtime/match/join/memo/tests.rs)、[短路、首错、调用顺序与预算](../tests/functions/join.rs)和[九组测量及 3,456 组差异对照](history/benchmarks.md#26-p14-关联缓存)。

### P2 · 接入和预检

- [x] **P2.1 借用事实预检**　[单条与批量预检](api.md#规则输入)支持 `&Fact`、`&[Fact]`、`&Vec<Fact>` 和数组引用。`fact::Check` 负责[输入分派](../src/fact/check.rs)，已有 `fact::Input` 自动适用。预检和执行复用[同一切片校验](../src/runtime/input.rs)，借用数据由宿主释放。已验证[首错与输入复用](../tests/preflight.rs)、[批次惰性与组内下标](../tests/batch.rs)、[超深数据](../tests/input/depth.rs)和[宿主转换路径](../ci/consumer/tests/api.rs)。[分配实测](history/benchmarks.md#27-p21-借用事实预检)中，单条 1 MiB 字符串借用预检无堆分配，128 条整组预检从 648 次降到 7 次。
- [x] **P2.2 文本准入**　[Source](../src/json/source.rs) 借用 `&str` 和 `&String`，移交 `String` 时复用原缓冲区。规则和 Flow 先检查 UTF-8 原文字节，再解析。已覆盖[等于上限、多字节、空白、重复键与热缓存](../tests/input/text.rs)、[Flow 根路径与工厂调用](../flows/tests/compile.rs)以及[原文释放后的计划复用](../ci/consumer/tests/json/text.rs)。[8 MiB 拒绝样本](history/benchmarks.md#28-p22-json-文本准入)的峰值新增分配降至规则 84 字节、Flow 91 字节。显式使用 `Source` 的调用方见[迁移说明](release.md#halo-rules-0110-与-halo-flows-090)。

### P3 · 执行开销

- [x] **P3.1 策略选择**　[策略模块](../src/runtime/policy.rs)复用匹配器的声明与绑定顺序。仅 `all` 稳定排序，`first` 和 `priority` 线性选择，`unique` 依据完整命中数判断冲突。[回归测试](../tests/policy.rs)核对并列、统计、解释、观察与动作顺序，以及匹配错误和限额优先级。[65,536 次命中对照](history/benchmarks.md#29-p31-策略选择)中，1,024 档时后三种策略的完整执行缩短约 78% 至 79%。全部同级时 `all` 和 `priority` 完整执行分别增加 1.2% 和 0.5%。
- [x] **P3.2 并发暂存**　[调度组](../flows/src/run/group.rs)负责收尾，[暂存](../flows/src/run/group/stage.rs)按完整回复计费。超限后释放已留存回复，省去排序与分发，继续核算有效回复以保留准确的 `actual`。[消息计数](../flows/src/message/count.rs)合并深度与字节检查，分发复用长度。[11 轮对照](history/benchmarks.md#30-p32-flow-并发暂存)中，8 路提前超限、单批 256 条、恰好达限的耗时分别降低 38.4%、39.4%、37.6%，已预检样本增加 0.2%。[回归测试](../flows/tests/scheduling/stage.rs)覆盖非法尾项、错误优先级、取消与深层释放，4,096 次差异对照一致。

## 已完成 · 0.9.0 与 0.7.0 发布后复查

基线为 `8fb609d`。本轮 8 项改动纳入 [`halo-rules 0.10.0` 和 `halo-flows 0.8.0`](release.md#版本迁移)。通过公开 API 检查规则编译、条件匹配、Flow 预检、调度和错误信封。以下进程退出结果来自本机 Rust 1.101.0 的独立调试程序，工作线程栈为 2 MiB。复现层数用于定位问题，不能推断其他平台的安全上限。

### P0 · 进程稳定性

- [x] **P0.1 Flow 变量深度**　修复前 128 和 256 层变量均能进入组件，释放 20,000 层数组会导致进程退出。现在[准入](../flows/src/run/view.rs)先预留消息，再检查每个 [Vars](../flows/src/vars.rs) 值的[127 层上限](api.md#flow-变量深度)。原复现中 127 层正常执行，128 和 256 层在入口第 1 步被拒绝，组件调用均为零。[深度模块](../flows/src/depth.rs)让消息和变量共用安全释放逻辑。已验证[20,000 层对象和数组、惰性预检、错误顺序、取消和未消费输入](../flows/tests/depth/vars.rs)。
- [x] **P0.2 表达式解析深度**　修复前 `max_expression_depth = 1202` 时，1,200 对括号包裹的 `true` 会使进程栈溢出。[解析器](../src/expression/parser.rs)已改为显式栈，解析嵌套和[树深度](../src/expression/parser/tree.rs)分别受[有效上限](expression-language.md#解析深度)保护，默认 64，最高 127。原复现现在在第 128 层返回 `ResourceLimitExceeded` 并指向 `rules[0].when[0].where`。已验证[小栈线程、数组、嵌套调用、一元与二元运算、模板和缓存恢复](../tests/input/parser.rs)，以及[内嵌规则的双层错误路径](../flows/tests/decision/errors.rs)。

### P1 · 结果与资源边界

- [x] **P1.1 大整数比较**　原复现中 `18446744073709551616` 和 `18446744073709551617` 被误判为相等。现在[数值比较](../src/expression/number.rs)与[关联索引](../src/runtime/match/lookup/key.rs)使用同一种键，`==` 和 `in` 均为假，`<` 为真，索引和顺序扫描均只命中原值。已验证[相邻正负整数、1,024 位整数、混合浮点、嵌套成员与缓存](../ci/consumer/tests/precision/compare.rs)、[单键、组合键及预算回退](../ci/consumer/tests/precision/join.rs)和[Flow 决策](../ci/consumer/tests/precision/flow.rs)。精度取决于[宿主解码](expression-language.md#整数比较)，已舍入的输入无法还原。
- [x] **P1.2 变量字节预算**　[`max_vars_bytes`](../flows/src/limits/run.rs) 默认每项 1 MiB。消息预留与各值深度检查通过后，按[非空变量表的紧凑 JSON](api.md#flow-变量字节)计费一次，含键名与转义，空表计零。节点和分支借用同一份变量。[批次窗口](../flows/src/run/batch.rs)拉取时释放超限项。每项 4 MiB、宽度 16 的[惰性样本](history/benchmarks.md#23-p12-flow-变量窗口)中，峰值分配从 67.65 MiB 降至 4.45 MiB，组件调用从 16 降至 0。输入构造、键数、跨请求并发和进程内存由宿主管理。已验证[字节边界与恢复](../flows/tests/vars.rs)、[分支与汇聚](../flows/tests/join.rs)和[外部契约](../ci/consumer/tests/surface.rs)。

### P2 · 诊断与接入

- [x] **P2.1 决策节点输入定位**　原复现中第二条事实缺少 `id`，现在[输入解码](../flows/src/decision/input.rs)返回 `InvalidMessage` 和 `payload[1].id`。具名对象按字段校验，拒绝位置数组。引擎拒绝事实时，[错误适配](../flows/src/decision/error.rs)保留 `source.path`、阶段和限额名，外层路径指向当前节点收到的消息。已验证[缺失、类型、额外键、预算和批次恢复](../flows/tests/decision/input.rs)，以及[下游节点和跨进程往返](../ci/consumer/tests/api/input.rs)。[信封格式](error-contract.md#决策节点输入)复用可选 `path`，图定义路径保持不变。
- [x] **P2.2 单条完整预检**　[`Runner::check`](../flows/src/run/runner.rs) 通过 [`run::View`](../flows/src/run/view.rs) 借用 `Message`、`run::Input` 或 `(Vars, Message)`。分开持有时传 `(&vars, &message)`，成功与失败均保留原值。[批量预检](../flows/src/run/batch.rs)按需调用同一检查，执行重新准入。已验证[20,000 层变量和错误优先级](../flows/tests/depth/vars.rs)、[精确字节边界及预检后修改](../flows/tests/vars.rs)与[外部调用](../ci/consumer/tests/surface.rs)。见[使用示例](api.md#输入预检)。

### P3 · 性能测量

- [x] **P3.1 长列表首项命中**　[路径读取](../src/expression/path.rs)和[求值器](../src/expression/eval.rs)借用只读操作数。[作用域](../src/expression/scope.rs)只复用最近一次通过完整单值检查的同一不可变数组。[11 轮配对](history/benchmarks.md#24-p31-长列表首项命中)中，128 条事实共用 4,096 项列表时，完整检查由 128 次降至 1 次，整表复制由 128 次降至 0 次，首项命中整批中位耗时由 4,912.000 µs 降至 102.375 µs。每条事实自带的数组仍分别检查。已验证[尾项超限、错误顺序、短路、惰性变量和缓存隔离](../tests/membership.rs)。
- [x] **P3.2 Flow 消息重复遍历**　[Message](../flows/src/message.rs) 只保存完整检查成功的编码长度，原样转发和克隆可复用。暂存、扇出及完成仍[逐份计费](../flows/tests/scheduling/bytes.rs)，重建、反序列化和汇聚重新检查。已验证[更低上限、超深输入](../flows/tests/depth/entry.rs)、[取消和提前退出](../flows/tests/depth/output.rs)及[原地反序列化](../flows/src/message/tests.rs)。[11 轮配对](history/benchmarks.md#25-p32-flow-消息计费)中，65,571 字节消息在 8 路并发下原样转发，编码由 34 次降至 1 次，缓冲计费仍为 18 次，中位耗时由 8.024 ms 降至 0.608 ms，峰值存活分配增加 448 字节。

## 已完成 · 0.8.0 与 0.6.0 发布后复查

基线为 `ae424e0`。本轮 10 项改动纳入 [`halo-rules 0.9.0` 和 `halo-flows 0.7.0`](release.md#版本迁移)。从使用者角度检查输入、结果一致性和定位成本，从架构角度检查资源上限、模块边界和发布验证。支持范围见[能力矩阵](capabilities.md)。以下复现数据取自改动前的独立调用程序。P0 优先处理可能终止进程的风险，P1 处理结果与预算，P2 改善诊断和交付，P3 记录测量与优化结果。

### P0 · 运行时 JSON 深度

- [x] **P0.1 规则数据**　改动前 `Engine::check` 和 `execute` 都接受 256 层数据，`assign` 可拼出 129 层事实。现在[预检与执行](../src/runtime/input.rs)共用[结构深度检查与迭代释放](../src/json/depth.rs)，[赋值](../src/runtime/action/assign.rs)在写入前检查目标路径与值的组合深度。已验证[127/128 层边界、20,000 层对象和数组、提前失败与批次恢复](../tests/input/depth.rs)以及[两阶段宿主返回值](../tests/functions/phases.rs)。[结构上限](api.md#规则数据深度)独立于按需生效的表达式预算。
- [x] **P0.2 Flow 消息**　改动前 256 层 payload 可通过 `check` 和 `run`。现在[消息](../flows/src/message.rs)在[字节计量](../flows/src/size.rs)前分别检查 payload 与各 metadata 值的[127 层上限](api.md#flow-消息深度)，入口、组件输出、并发暂存和汇聚共用同一检查。超深值[逐层释放](../flows/src/depth.rs)。已验证[借用预检、提前拒绝和批次恢复](../flows/tests/depth/entry.rs)，以及[20,000 层输入、取消、丢弃未完成批次、多条 Emit 和汇聚定位](../flows/tests/depth/output.rs)。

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
- [x] **P3.3 性能优化**　[求值栈](../src/expression/eval/stack.rs)就地保存首个操作，[绑定](../src/runtime/bindings/row.rs)借用计划中的名字，[Flow](../flows/src/run/buffer.rs)直接调度入口并按需分配完成结果。[同机配对](benchmarks.md#同机配对对照)共 31 组，规则每轮分配 2,961 → 2,200 次，Flow 每批 202 → 170 次。两组活跃堆峰值增量分别下降 5.0% 和 38.3%，p50 分别下降 21.3% 和 10.1%。[实测记录](history/benchmarks.md#20-p33-执行分配与延迟)含进程 RSS、独立计时和复测。已核对[错误归因](../tests/diagnostics.rs)、[完成顺序及预算](../flows/tests/run.rs)和[长序列运行](benchmarks.md#flow-长序列回归)。
