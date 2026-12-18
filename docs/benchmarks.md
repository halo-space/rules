# Matcher 性能基线

## 1. 目标

Matcher benchmark 用于观察 fact 数量增长时的执行成本，并比较 M9.3-M9.3.4 Beta equality
lookup 与有序 fallback。它不作为功能测试，也不在生产运行时加入计数器。

## 2. 运行方式

编译 benchmark：

```bash
CRITERION_HOME=target/criterion RUSTUP_TOOLCHAIN=stable \
  cargo bench --bench matcher --no-run
```

快速执行每个 case 一次，验证 fixture 和规则可以运行：

```bash
CRITERION_HOME=target/criterion RUSTUP_TOOLCHAIN=stable \
  cargo test --bench matcher
```

运行全部 matcher benchmark：

```bash
CRITERION_HOME=target/criterion RUSTUP_TOOLCHAIN=stable \
  cargo bench --bench matcher
```

只运行一组：

```bash
CRITERION_HOME=target/criterion RUSTUP_TOOLCHAIN=stable \
  cargo bench --bench matcher -- matcher/beta_join
```

Criterion 默认把结果写到 Cargo target 下的 `criterion` 目录；在相同环境重复运行时会展示
与已有 baseline 的变化。CI 可以把该目录作为性能任务 artifact 保存，不提交到 Git。

这里显式设置 `CRITERION_HOME`，避免 Criterion 为定位 target 目录再次启动 `cargo metadata`。
在 Cargo 1.97 下，嵌套 Cargo 可能等待外层 benchmark 持有的 package-cache lock。

## 3. 计时边界

每个 Engine 在 benchmark iteration 外完成 JSON 编译。Facts 也预先生成，并通过
`iter_batched` 在 setup 阶段 clone。计时区间只包含：

```text
Engine::execute(owned facts) -> Decision
```

因此结果包含 Memory/type index 构建、matcher、hit policy、空 action traversal 和 Decision
构建，不包含 Rule IR 编译和测试数据 clone。

## 4. 数据集

每组使用 `100 / 1,000 / 10,000` 个候选 facts，并报告 candidate throughput。

| Group | 场景 | 预期工作量 |
|---|---|---|
| `matcher/alpha_filter` | 单 order Alpha 条件，半数命中 | `N` 次 Alpha 判断 |
| `matcher/beta_join/indexed_string` | 32 users，字符串 ID 等值 lookup | `N` 次建 key，约 `N` 次 Join |
| `matcher/beta_join/indexed_number` | 32 users，数值业务键等值 lookup | `N` 次建 key，约 `N` 次 Join |
| `matcher/beta_join/fallback_number` | 相同数值 facts，Alpha 在 Join 前使 lookup 不适用 | `32 * N` 次候选访问 |
| `matcher/composite_join/indexed_composite` | 4 tenants / 32 users，tenant + user key | `N` 次建 key，约 `N` 次 Join |
| `matcher/composite_join/indexed_single_component` | 相同 facts/predicates，仅 tenant key | 约 `8 * N` 次候选访问 |
| `matcher/quantified_alpha/exists_match_last` | 最后一个 signal 命中 | `N` 次 Alpha 判断 |
| `matcher/quantified_alpha/not_no_match` | 没有 signal 命中 | `N` 次 Alpha 判断 |

`indexed_number` 与 `fallback_number` 使用同一份 user/order facts、相同 active 分布和相同
命中数量。前者以数值等式作为首个谓词，后者把无副作用的 Alpha 谓词放在等式前，按当前
有序谓词规则明确不生成 lookup。fallback 仍访问约 `32 * N` 个候选，Alpha 结果按候选复用，
只有 active 的一半候选继续计算数值等式。

单个 lookup 分量支持字符串、布尔键，以及与表达式数字等值语义一致的整数/浮点键。
组合 lookup 按谓词顺序组合这些标量 key，不同分量可以使用不同类型。

`indexed_composite` 与 `indexed_single_component` 使用完全相同的 facts、谓词和命中数量，
只交换 `active` 与 user-key 等式的顺序。前者索引 `(tenant, userKey)`；后者遇到中间 Alpha
后停止提取，只索引 tenant。4 个 tenant、32 个 user 时，单分量场景跨 user 累计访问约
`8 * N` 个 order 候选。

## 5. 结果使用

- 不设置跨机器 wall-clock 断言，避免 CI 硬件差异造成不稳定失败。
- 对比结果时固定 Rust toolchain、构建模式和机器负载。
- 重点观察规模增长趋势和 indexed/fallback 比率，而不是单次绝对耗时。
- Criterion 输出保存在 `target/criterion`，不提交生成结果。
- 扩展 range lookup 前，先保存当前 baseline。

## 6. M9.3.4 快照

2026-07-10 使用 Rust/Cargo 1.97.0、aarch64 macOS、Criterion 0.8.2、bench profile
得到以下中位估计。该表只作为趋势起点，不是跨机器性能门禁。

| Scenario | 100 | 1,000 | 10,000 |
|---|---:|---:|---:|
| Alpha filter | 50.607 us | 499.01 us | 4.8862 ms |
| Beta indexed string | 119.20 us | 1.0584 ms | 11.232 ms |
| Beta indexed number | 109.68 us | 999.27 us | 10.435 ms |
| Beta fallback number | 872.65 us | 8.7634 ms | 101.40 ms |
| Beta indexed composite | 134.77 us | 1.1852 ms | 12.320 ms |
| Beta indexed single component | 453.41 us | 4.4761 ms | 54.763 ms |
| Alpha exists, match last | 29.347 us | 293.44 us | 2.8858 ms |
| Alpha not, no match | 31.928 us | 295.16 us | 2.9073 ms |

Beta numeric indexed/fallback 的中位耗时比：

| Candidates | Indexed speedup |
|---:|---:|
| 100 | 8.0x |
| 1,000 | 8.8x |
| 10,000 | 9.7x |

Beta composite/single-component 的中位耗时比：

| Candidates | Composite speedup |
|---:|---:|
| 100 | 3.4x |
| 1,000 | 3.8x |
| 10,000 | 4.4x |

结果符合复杂度预期：Alpha 和 quantified full scan 接近线性；固定 32 users 时，数值
fallback 需要访问约 `32 * N` 个候选，而字符串和数值 lookup 都只选择对应 bucket。组合
lookup 进一步缩小低选择性的 tenant bucket，并随 candidate 规模增长保持接近线性。

## 7. M9.4.7 生命周期基线

生命周期 benchmark 通过非默认 `internal-bench` feature 编译，默认库构建不暴露增量匹配器：

```bash
CRITERION_HOME=target/criterion RUSTUP_TOOLCHAIN=stable \
  cargo bench --features internal-bench --bench lifecycle -- --quick
```

计时边界如下：

- cold scan：预编译 Engine 对完整 Facts 执行一次；
- cold incremental：预编译 path index 加载完整 Facts 并 snapshot；
- incremental mutation：setup 阶段建立 settled state，计时区间只包含一次 update/retract 和
  snapshot；
- scan mutation：setup 阶段生成 mutation 后的完整 Facts，计时区间执行全量 scan。

2026-07-12 使用 Rust/Cargo 1.97.0、aarch64 macOS、Criterion 0.8.2 quick mode 得到：

| Scenario | 100 | 1,000 | 10,000 diagnostic |
|---|---:|---:|---:|
| Cold scan | 121 us | 1.09 ms | 11.25 ms |
| Cold incremental | 23.9 ms | 3.02 s | 379 s |
| Incremental update | 5.36 ms | 84.7 ms | 7.01 s |
| Scan recompute after update | 118 us | 1.05 ms | 10.3 ms |
| Incremental retract | 4.99 ms | 85.8 ms | 7.21 s |
| Scan recompute after retract | 120 us | 1.06 ms | 11.6 ms |

`10,000` 是一次性诊断数据，不在日常 lifecycle benchmark 规模中。结果明确阻止当前增量匹配器
进入生产路径：M9.4.6 mutation 会精确清除旧 revision 依赖，但随后仍按所有 live handles
执行确定性全量重放。下一阶段必须实现真正的 affected-path localized propagation，并重新测量；
在此之前不采用 lazy propagation、segment linking 或其他 Phreak 技术，也不替换 scan matcher。

## 8. M9.4.8 affected-path 基线

M9.4.8 删除 whole-State clone 和全局 `rebuild()`，冷加载改为批量建立 Memory 后每条 rule
path 只构建一次；生命周期操作只替换引用变更 Fact type 的路径。2026-07-12 在相同机器和
quick mode 下得到：

| Scenario | 100 | 1,000 |
|---|---:|---:|
| Cold scan | 123 us | 1.09 ms |
| Cold bulk incremental | 5.07 ms | 82.5 ms |
| Affected-path update | 5.75 ms | 94.6 ms |
| Scan recompute after update | 125 us | 1.12 ms |
| Affected-path retract | 5.77 ms | 91.4 ms |
| Scan recompute after retract | 120 us | 1.11 ms |

批量加载相对 M9.4.7 的 `23.9 ms / 3.02 s` 分别改善约 `4.7x / 36.6x`。固定 32 users
和 100 orders，只增加无关 `noise` Facts 时，incremental update 从 100 个 noise 的约
`5.89 ms` 变化到 1,000 个 noise 的约 `6.18 ms`，证明 mutation 不再遍历所有 live handles。

该结果也继续阻止增量匹配器进入生产：相关 Join path 仍维护 BTree evaluation 和
reverse-dependency 记录。当前已加入 path-local equality lookup，按 path/stage 选择相关
candidate 并在 lifecycle rebuild 时失效；传播过程也已对已消费插入位置的下游 prefix
做 rebuild-local 去重。重新测量前不切换 matcher，也不引入 Phreak。

## 9. M9.4.9 path-owned derived state

M9.4.8 的复核发现，虽然 lifecycle mutation 不再重建无关 path，但 checkpoint 仍通过
`extract_if` 遍历 State 级 evaluations、frontiers、Alpha results 和 dependency sets。
M9.4.9 将这些记录改为每条 path 独立拥有，并使用 checked aggregate usage；事务只直接移动
Fact-type index 选中的 path 容器。

2026-07-12 quick mode 固定 32 users、100 orders 和同一个 order update，同时增加实际编译的
无关 exists paths、对应 Facts 及其 evaluation/frontier/Alpha/dependency records：

| Unrelated paths | Incremental update |
|---:|---:|
| 10 | 5.45 ms |
| 100 | 5.65 ms |

无关派生 path 增加 10 倍时 mutation 只增加约 3.5%，说明 checkpoint 不再扫描全局派生记录。
该结果只关闭跨 path 事务成本；path-local Join lookup 已在同一 ownership 边界内实现，仍需
重新测量相关 order path 的收益。生产 matcher 不变。

为避免 `matched()` snapshot 遍历所有 rule paths 干扰 checkpoint 结论，另设
`lifecycle/checkpoint`，计时区间只包含一次 mutation，并在结束时把完整 runtime 交给
`black_box`。相同 quick mode 结果为：

| Unrelated derived paths | Update | Retract |
|---:|---:|---:|
| 10 | 5.06 ms | 5.09 ms |
| 100 | 5.45 ms | 4.99 ms |
| 1,000 | 5.05 ms | 5.00 ms |

update/retract 都未随无关 path 数量单调增长。剩余约 5 毫秒来自固定的相关 order Join path
完整传播；该 benchmark 后续用于单独观察 path-local Join lookup 是否降低相关 path 成本。

## 10. 持久化 path-local lookup

本次优化让已建立的 equality lookup bucket 跨 lifecycle mutation 保持有效。insert、update
和 retract 只修改变化 Fact 对应的 bucket，key shape 不兼容时关闭该 slot 并回退有序候选扫描。
lookup、Memory 和 affected-path records 使用同一事务回滚边界。

2026-12-01 使用 `cargo bench --bench lifecycle --features internal-bench -- --quick` 得到：

| Scenario | 100 | 1,000 |
|---|---:|---:|
| Cold scan | 140 us | 1.22 ms |
| Cold incremental | 971 us | 10.09 ms |
| Incremental update | 942 us | 10.30 ms |
| Scan recompute after update | 140 us | 1.26 ms |
| Incremental retract | 929 us | 10.16 ms |
| Scan recompute after retract | 139 us | 1.22 ms |

bucket 维护没有改变当前增量后端的主要成本，受影响 Join path 的派生记录重建仍占主导。
无关 Fact 和无关 path 的稳定性继续保持，生产 matcher 仍使用 scan。随后对 affected-path
propagation 的入口传播去重继续进行了单独测量。

## 11. 入口传播去重

affected-path rebuild 现在每条 path 只从 Pattern 位置 `0` 启动一次完整传播。后续
Pattern 由同一条有序 walk 继续处理，避免以前按每个 Pattern 位置重复建立完整入口。连续
leading `not` 保持同样的量词语义：入口前沿先按候选顺序结算，前沿仍 active 时只从下一个
位置继续一次空前缀传播。

2026-12-01 使用同一台机器、同一组 `cargo bench --bench lifecycle --features internal-bench
-- --quick` 参数得到：

| Scenario | 100 | 1,000 |
|---|---:|---:|
| Cold scan | 137 us | 1.19 ms |
| Cold incremental | 264 us | 2.46 ms |
| Incremental update | 238 us | 2.29 ms |
| Scan recompute after update | 138 us | 1.20 ms |
| Incremental retract | 232 us | 2.26 ms |
| Scan recompute after retract | 140 us | 1.19 ms |

相对上一节持久化 lookup 的结果，cold incremental 在 100 / 1,000 Facts 约改善 3.7x / 4.1x，
update 约改善 4.0x / 4.5x，retract 约改善 4.0x / 4.5x。scan recompute 基本保持不变，
说明收益来自增量 affected-path propagation。该 matcher 仍是 test-only，生产路径继续使用
scan，后续仍需针对派生记录生命周期和真实负载评估是否切换后端。

## 12. Join scope reuse

2026-11-12 对生产 scan matcher 的 fallback numeric Join 复测，采用当前机器、Criterion
默认采样配置。每个 incoming binding 现在只构造一次基础 `Scope`，候选 Fact 切换时复用并
移除当前 binding：

| Scenario | 100 | 1,000 | 10,000 |
|---|---:|---:|---:|
| Fallback numeric Join | 785 us | 7.88 ms | 82.69 ms |

相对优化前的本地基线，100 和 1,000 candidate 分别改善约 4.4% 和 5.9%；10,000 candidate
的差异落在 Criterion 的无显著变化区间。scan oracle、候选顺序、strict error 和 mode
测试全部保持通过，因此该优化可以进入生产 scan matcher；增量 matcher 仍不切换为生产后端。

## 13. M9.4.12 局部派生状态复用

本阶段让 lifecycle mutation 只移除包含变更 `FactHandle` 的 evaluation、frontier 和 Alpha
结果。未受影响的前缀继续复用原记录。量词 frontier 只有在变更 handle 对当前前缀仍然可见时
才回退到该候选位置。记录、反向依赖、Memory 和 lookup bucket 共用一个事务回滚边界。

benchmark 仍然通过内部 `internal-bench` feature 运行：

```bash
CRITERION_HOME=target/criterion RUSTUP_TOOLCHAIN=stable \
  cargo bench --features internal-bench --bench lifecycle -- --quick lifecycle/mutation
```

2026-12-01 在当前工作区运行 quick mode 得到以下中位估计。数值只用于观察趋势，不作为
跨机器性能门禁：

| Scenario | 100 | 1,000 |
|---|---:|---:|
| Incremental insert | 183 us | 1.33 ms |
| Scan insert | 328 us | 1.25 ms |
| Incremental update | 138 us | 1.37 ms |
| Scan recompute after update | 392 us | 2.84 ms |
| Incremental retract | 130 us | 1.40 ms |
| Scan recompute after retract | 299 us | 3.03 ms |

update 和 retract 的局部传播成本低于同规模 scan 重算。insert 需要维护已有 derived state，
在该 fixture 下与 scan 接近。`lifecycle/unrelated` 和 `lifecycle/unrelated_paths` 继续
用于观察无关 Facts 与无关 rule paths 的成本变化。实现仍保持 test-only，生产 matcher 继续
使用 scan。

## 14. P2 编译与复用

2026-12-17 在同一台 `aarch64-apple-darwin` 机器上用 Rust 1.100.0、Criterion 和
release 构建对比。基线是完成 P0、P1 的工作区，含相同的基准代码。每个场景预热 1 秒，
测量至少 3 秒，采集 30 组样本。表中使用 Criterion 的中心时间估计。

| 场景 | 操作 | P1 | P2 | 耗时变化 |
|---|---|---:|---:|---:|
| 64 个依次引用的 payload | 构建 Engine | 91.029 µs | 72.944 µs | −19.9% |
| 同上 | 执行 1 次 | 184.09 µs | 1.933 µs | −98.9% |
| 同上 | 执行 32 次 | 5932 µs | 61.514 µs | −99.0% |
| 128 条路由 | 构建 Plan | 67.400 µs | 69.479 µs | +3.1% |
| 同上 | 执行 1 次 | 600.58 ns | 413.09 ns | −31.2% |
| 同上 | 执行 32 次 | 19.325 µs | 13.212 µs | −31.6% |

- [payloads](../benches/payloads.rs) 从数值 1 开始，后续 63 个表达式依次加 1。
  单次执行包括复制一个订单 Fact、匹配、生成事件和结果校验。
- [routes](../flows/benches/routes.rs) 构造 128 个标签指向同一个终点，每次只发出最后一个标签。
  单次执行包括创建消息、异步调度两个节点和处理完成结果。
- 编译计时包括解析 JSON、构建和释放计划。执行计时复用已有的 Engine 或 Runner。
  连续 32 次的结果按整组报告。各场景没有外部 I/O。
- 路由索引把分发查找移到编译期。仅扇出时分配目标数组，使这个样本的编译时间从最初版本的
  72.696 µs 降到 69.479 µs。按中心值估算，约 12 次复用可抵消增加的构建耗时。
  静态值较少或路由较少的配置要用自己的数据复测。

在工作区根目录运行以下命令。先在待比较的实现上保存基线，再用相同样本复测。

```bash
CRITERION_HOME="$PWD/target/criterion" cargo bench --workspace --bench payloads --bench routes -- \
  --warm-up-time 1 --measurement-time 3 --sample-size 30 --noplot --save-baseline p1
CRITERION_HOME="$PWD/target/criterion" cargo bench --workspace --bench payloads --bench routes -- \
  --warm-up-time 1 --measurement-time 3 --sample-size 30 --noplot --baseline p1
```

## 15. P4 校验、查看与解释

本地 Rust 1.100.0，Criterion 的区间中心估计，单位为微秒。[tools](../benches/tools.rs) 使用同一条订单事实和 32 条规则，每条规则含一个条件和一个事件动作。32 条规则都命中，`first` 按排序值选中一条。执行计时包含输入复制和结果校验，复用已编译的引擎。

| 操作 | 耗时 | 测量内容 |
|---|---:|---|
| `validate` | 142.89 | 解析并编译完整定义，释放计划 |
| `compile` | 138.62 | 构建并释放引擎 |
| `inspect` | 6.70 | 收集静态依赖，不执行条件 |
| `execute` | 13.64 | 普通决策 |
| `explain` | 14.69 | 决策和 32 条规则的解释 |
| `custom` | 15.11 | 以自定义函数代替比较运算，含 32 次回调和返回值计费 |

这个样本的解释开销约为 1.05 µs（7.7%），额外记录随规则和实际到达的模式数增长。校验与编译共用执行路径，校验计时有离群值，不能据此推断校验一定更慢。若接下来就要执行，建议直接编译并保留引擎。

同机复测 [payloads](../benches/payloads.rs) 的 64 个静态声明样本，以 P3 工作区为基线。

| 操作 | P3 | P4 |
|---|---:|---:|
| 构建 | 73.393 | 70.302 |
| 普通执行一次 | 1.933 | 1.932 |
| 普通执行 32 次 | 62.095 | 61.298 |

该样本下普通执行一次未检测到显著变化。数字仅用于对照本机相同输入，不能作为服务延迟承诺。

```bash
cargo bench -p halo-rules --bench tools -- --warm-up-time 1 --measurement-time 2 --sample-size 25 --noplot
cargo bench -p halo-rules --bench payloads -- --warm-up-time 0.4 --measurement-time 1 --sample-size 15 --baseline pre-p4
```

第二条命令依赖 P3 版本使用相同参数和 `--save-baseline pre-p4` 保存的基线。只看当前版本时去掉 `--baseline pre-p4`。

## 16. P5 批量执行与增量匹配

本地使用 Rust 1.100.0、Criterion 和构造的订单与文档样本。以下是每组 15 次采样的中心估计。结果用于选择接口与默认值，实际延迟取决于业务输入和宿主组件。

### 文档分支与批次

[调度基准](../flows/benches/schedule.rs) 使用同一份计划。每份文档扇出到正文和标签两个分支，再按显式声明汇聚一次。单条运行的宽度作用于分支，四条批次的宽度作用于文档，批次计时包括收集全部结果。单线程 Tokio 仅用于提供计时器，等待场景的每个分支通过异步定时器请求等待 2 ms，实际唤醒存在额外开销。

| 每个分支 | 输入 | 宽度 1 | 宽度 2 |
|---|---|---:|---:|
| 立即返回 | 单条 | 1.373 µs | 1.637 µs |
| 立即返回 | 四条批次 | 5.970 µs | 5.220 µs |
| 异步等待 | 单条 | 7.444 ms | 3.727 ms |
| 异步等待 | 四条批次 | 29.567 ms | 15.181 ms |

异步等待可以重叠。立即返回的单条任务开启并发多花约 0.26 µs，四条批次在微秒量级有波动。保留默认串行，独立且有等待的分支或输入可按宿主容量显式调高宽度。并发组须等待全部成员结束，慢分支可能延迟后续分发。

### 订单增量匹配

[差异测试](../src/runtime/incremental/tests/orders.rs) 使用 8 个用户和 32 笔订单，在 `all`、`first`、`priority`、`unique` 下各对比初始快照和 32 轮、每轮 9 次变更后的快照，共 1,156 次。覆盖插入、更新、撤回、重新插入、关联键变化、`exists`、`not`、变量短路、除零和恢复。增量状态与扫描的有序绑定或错误均一致。

[订单基准](../benches/orders.rs) 使用 32 个用户，按固定间隔将订单设为活跃，再将第一笔从活跃改为停用。每组先验证变更前后两种匹配结果一致。表中单位为 µs。

| 订单数 | 初始活跃比例 | 变更后全量扫描 | 变更后冷加载 | 已加载后更新一笔 |
|---:|---:|---:|---:|---:|
| 100 | 50% | 87.35 | 201.40 | 37.44 |
| 1,000 | 50% | 769.61 | 1,916.92 | 284.07 |
| 100 | 1% | 76.52 | 187.82 | 20.30 |
| 1,000 | 1% | 724.80 | 2,017.32 | 111.12 |

三列均复用编译结果，生成完整有序匹配快照，排除输入克隆、动作和决策序列化。冷加载包含状态创建和销毁。热更新在计时区间外准备初始状态，计时包括更新和快照。

**接口决策**　当前保留内部增量匹配器。样本中冷加载耗时为全量扫描的 2.3 至 2.8 倍，反复只改一笔时有收益。增量快照仅覆盖匹配选择，尚未验证自定义函数调用预算、动作、完整决策输出预算及长期状态占用。公开入口继续使用扫描。对外提供增量接口前还需在包含这些能力的长序列上验证一致性和资源上限。

### 复现

```bash
cargo test -p halo-rules --lib order_replay
cargo bench -p halo-rules --features internal-bench --bench orders -- --warm-up-time 0.4 --measurement-time 1 --sample-size 15 --noplot
cargo bench -p halo-flows --bench schedule -- --warm-up-time 0.4 --measurement-time 1 --sample-size 15 --noplot
```

## 17. 发布后复查

本轮使用 macOS aarch64、Rust 1.100.0 和 release 模式。基线为完成 P2 的工作区，前后使用相同输入和测量方法。耗时受机器负载、线程调度和输入分布影响。

### 17.1 编译

[编译样本](../benches/compile.rs)包含 300 条规则，每条仅有条件 `o.amount > 1000`，没有动作。规则均未使用 `payloads`。对同一份文本调用 `Engine::from_json` 七次，取中位数。计时结束后再执行并断言零命中。

| 未使用的声明数 | 原耗时 µs | 借用名称后 µs |
| ---: | ---: | ---: |
| 0 | 1,052 | 999 |
| 100 | 4,472 | 824 |
| 500 | 20,836 | 1,011 |
| 1,000 | 40,611 | 1,276 |

1,000 个声明时由 40.611 ms 降到 1.276 ms。条件、变量、动作和模板借用同一份预计算表，只为本地作用域维护名字引用。仍需解析和准备每个声明。七次样本不足以推断 0 和 100 个声明时的稳定排序。

### 17.2 扫描存储

4,096 条 Fact，每个 Fact 在本机占 80 字节。原事实槽数组占 327,680 字节，另有 32,768 字节版本号。直接接管输入数组后，事实槽容量不变，省去 32 KiB 版本号。测试核对构建和交回数组时的地址与输入相同，并检查输出容量。

这里只按两个数组的容量计量，排除了 JSON 内容、字符串、类型索引、分配器和进程峰值内存。增量实验仍需版本号。[订单回放](../src/runtime/incremental/tests/orders.rs)对照四种策略下 1,156 次有序匹配快照及错误，另有测试验证回滚、上限和溢出。

### 17.3 缓存

[竞争样本](../src/cache/tests/cost.rs)先用等长键和同一份预编译 Plan 填满缓存，每线程执行 2,000 次请求。命中访问同一热键，未命中使用互不重复的键。计时从首次取锁到查询或插入完成。未命中再次取锁，等待列为每个请求取锁耗时之和的均值。排除键构造、解析、编译以及不同 Plan 的销毁成本。

时间单位为纳秒，箭头从锁内扫描最旧项指向链式 LRU。每个配置记录一轮样本。

| 容量 | 线程 | 命中率 | 平均耗时 | P95 | 平均锁等待 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | 1 | 100% | 144 → 138 | 167 → 167 | 22 → 22 |
| 64 | 4 | 100% | 2,414 → 2,252 | 13,000 → 10,916 | 1,759 → 1,647 |
| 64 | 1 | 90% | 236 → 194 | 917 → 625 | 25 → 24 |
| 64 | 4 | 90% | 3,123 → 3,021 | 17,666 → 16,667 | 2,273 → 2,198 |
| 64 | 1 | 0% | 906 → 647 | 959 → 750 | 45 → 44 |
| 64 | 4 | 0% | 10,851 → 7,656 | 48,125 → 31,417 | 7,839 → 5,535 |
| 4,096 | 1 | 100% | 172 → 142 | 209 → 167 | 22 → 22 |
| 4,096 | 4 | 100% | 2,440 → 2,175 | 12,958 → 11,917 | 1,774 → 1,585 |
| 4,096 | 1 | 90% | 1,672 → 199 | 14,542 → 625 | 24 → 25 |
| 4,096 | 4 | 90% | 8,113 → 2,504 | 19,875 → 13,375 | 5,917 → 1,846 |
| 4,096 | 1 | 0% | 14,816 → 652 | 15,458 → 750 | 44 → 44 |
| 4,096 | 4 | 0% | 70,493 → 7,025 | 30,292 → 34,667 | 51,794 → 5,184 |

容量 4,096、单线程、全部未命中时，平均耗时从 14,816 ns 降至 652 ns。同容量下使用四线程，全部未命中的平均锁等待从 51,794 ns 降至 5,184 ns，但 P95 从 30,292 ns 升到 34,667 ns。该样本不能证明所有尾延迟都有改善。链式 LRU 消除了淘汰时的全表扫描，字节上限需要连续淘汰时仍逐项处理。链表节点的额外内存未纳入字节估算。

### 17.4 分支调度

[调度样本](../flows/benches/window.rs)在单线程 Tokio 运行时执行九个异步任务，依次等待 1、1、15、1、15、1、15、1、1 ms，每个成功结果持有 1 KiB。宽度为 3，按输入顺序提交。取九次成功运行的中位耗时和最大占用，再单独令第 3 个任务失败，统计报错前已启动的任务。只测调度，未包含 DAG、路由、序列化或业务 I/O。

| 策略 | 中位耗时 | 同时运行峰值 | 待提交结果峰值 | 失败时已启动 |
| --- | ---: | ---: | ---: | ---: |
| 分组 | 55.124 ms | 3 | 3,072 B | 3 |
| 滑动窗口 | 35.484 ms | 3 | 3,072 B | 5 |

滑动窗口在前两个任务提交后启动了第 4、5 个任务。即使最终返回第 3 个任务的错误，宿主也可能已经执行写入。单次 Flow 继续分组执行。[运行时测试](../flows/tests/scheduling/branches.rs)验证快分支先成功、慢分支后失败时不会启动下一组，同时覆盖 FIFO、逻辑步号、取消、截止时间和暂存上限。独立消息的 `batch` 仍按窗口调度。

### 17.5 复现当前实现

```bash
cargo bench -p halo-rules --bench compile
cargo test --release -p halo-rules --lib -- slot_storage cache::tests::cost --nocapture --test-threads=1
cargo test -p halo-rules --test visibility
cargo test -p halo-rules --lib order_replay
cargo bench -p halo-flows --bench window
cargo test -p halo-flows --test scheduling
```
