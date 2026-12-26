# 性能测量记录

> 历史快照。保留原章节号、数据集、工具链与当时命令。已移除的功能只能在相应历史版本复现。工作区可运行目标和测量边界见[基准指南](../benchmarks.md)。现行范围见[能力矩阵](../capabilities.md)，接入与维护见[文档索引](../README.md)。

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

第 7–13 节记录不同阶段的测量。增量匹配实验已结束，第 12 节的扫描优化保留。以下 `internal-bench` 命令仅适用于历史源码。可在单独工作树中运行[移除前的生命周期基准](https://github.com/halo-space/rules/blob/c54135d0bf16abb81527659382c9a9603cf7a17f/benches/lifecycle.rs)和第 16 节的订单样本。该提交保留了实验的最终实现，早期各阶段的具体数值取决于当时的代码和机器。

```bash
git worktree add --detach ../rules-history c54135d0bf16abb81527659382c9a9603cf7a17f
cd ../rules-history
```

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

- [payloads](../../benches/payloads.rs) 从数值 1 开始，后续 63 个表达式依次加 1。
  单次执行包括复制一个订单 Fact、匹配、生成事件和结果校验。
- [routes](../../flows/benches/routes.rs) 构造 128 个标签指向同一个终点，每次只发出最后一个标签。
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

本地 Rust 1.100.0，Criterion 的区间中心估计，单位为微秒。[tools](../../benches/tools.rs) 使用同一条订单事实和 32 条规则，每条规则含一个条件和一个事件动作。32 条规则都命中，`first` 按排序值选中一条。执行计时包含输入复制和结果校验，复用已编译的引擎。

| 操作 | 耗时 | 测量内容 |
|---|---:|---|
| `validate` | 142.89 | 解析并编译完整定义，释放计划 |
| `compile` | 138.62 | 构建并释放引擎 |
| `inspect` | 6.70 | 收集静态依赖，不执行条件 |
| `execute` | 13.64 | 普通决策 |
| `explain` | 14.69 | 决策和 32 条规则的解释 |
| `custom` | 15.11 | 以自定义函数代替比较运算，含 32 次回调和返回值计费 |

这个样本的解释开销约为 1.05 µs（7.7%），额外记录随规则和实际到达的模式数增长。校验与编译共用执行路径，校验计时有离群值，不能据此推断校验一定更慢。若接下来就要执行，建议直接编译并保留引擎。

同机复测 [payloads](../../benches/payloads.rs) 的 64 个静态声明样本，以 P3 工作区为基线。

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

[调度基准](../../flows/benches/schedule.rs) 使用同一份计划。每份文档扇出到正文和标签两个分支，再按显式声明汇聚一次。单条运行的宽度作用于分支，四条批次的宽度作用于文档，批次计时包括收集全部结果。单线程 Tokio 仅用于提供计时器，等待场景的每个分支通过异步定时器请求等待 2 ms，实际唤醒存在额外开销。

| 每个分支 | 输入 | 宽度 1 | 宽度 2 |
|---|---|---:|---:|
| 立即返回 | 单条 | 1.373 µs | 1.637 µs |
| 立即返回 | 四条批次 | 5.970 µs | 5.220 µs |
| 异步等待 | 单条 | 7.444 ms | 3.727 ms |
| 异步等待 | 四条批次 | 29.567 ms | 15.181 ms |

异步等待可以重叠。立即返回的单条任务开启并发多花约 0.26 µs，四条批次在微秒量级有波动。保留默认串行，独立且有等待的分支或输入可按宿主容量显式调高宽度。并发组须等待全部成员结束，慢分支可能延迟后续分发。

### 订单增量匹配（历史）

[差异测试](https://github.com/halo-space/rules/blob/c54135d0bf16abb81527659382c9a9603cf7a17f/src/runtime/incremental/tests/orders.rs) 使用 8 个用户和 32 笔订单，在 `all`、`first`、`priority`、`unique` 下各对比初始快照和 32 轮、每轮 9 次变更后的快照，共 1,156 次。覆盖插入、更新、撤回、重新插入、关联键变化、`exists`、`not`、变量短路、除零和恢复。增量状态与扫描的有序绑定或错误均一致。

[订单基准](https://github.com/halo-space/rules/blob/c54135d0bf16abb81527659382c9a9603cf7a17f/benches/orders.rs) 使用 32 个用户，按固定间隔将订单设为活跃，再将第一笔从活跃改为停用。每组先验证变更前后两种匹配结果一致。表中单位为 µs。

| 订单数 | 初始活跃比例 | 变更后全量扫描 | 变更后冷加载 | 已加载后更新一笔 |
|---:|---:|---:|---:|---:|
| 100 | 50% | 87.35 | 201.40 | 37.44 |
| 1,000 | 50% | 769.61 | 1,916.92 | 284.07 |
| 100 | 1% | 76.52 | 187.82 | 20.30 |
| 1,000 | 1% | 724.80 | 2,017.32 | 111.12 |

三列均复用编译结果，生成完整有序匹配快照，排除输入克隆、动作和决策序列化。冷加载包含状态创建和销毁。热更新在计时区间外准备初始状态，计时包括更新和快照。

**结论**　冷加载耗时为扫描的 2.3 至 2.8 倍。重复更新单笔订单有收益，但实验只生成匹配快照，未覆盖动作、函数调用预算、完整决策的输出限制和长期内存占用。现已移除实验实现，只保留扫描路径。

### 复现

以下命令在第 7 节的历史工作树中运行。

```bash
cargo test -p halo-rules --lib order_replay
cargo bench -p halo-rules --features internal-bench --bench orders -- --warm-up-time 0.4 --measurement-time 1 --sample-size 15 --noplot
```

当前工作区通过[订单回放](../../tests/replay.rs)从业务数据计算期望结果，逐次检查 `Engine::execute` 返回的有序绑定或错误。每次重新提交完整输入。

```bash
cargo test -p halo-rules --test replay order_replay
cargo bench -p halo-flows --bench schedule -- --warm-up-time 0.4 --measurement-time 1 --sample-size 15 --noplot
```

## 17. 发布后复查

本轮使用 macOS aarch64、Rust 1.100.0 和 release 模式。基线为完成 P2 的工作区，前后使用相同输入和测量方法。耗时受机器负载、线程调度和输入分布影响。

### 17.1 编译

[编译样本](../../benches/compile.rs)包含 300 条规则，每条仅有条件 `o.amount > 1000`，没有动作。规则均未使用 `payloads`。对同一份文本调用 `Engine::build` 七次，取中位数。计时结束后再执行并断言零命中。

| 未使用的声明数 | 原耗时 µs | 借用名称后 µs |
| ---: | ---: | ---: |
| 0 | 1,052 | 999 |
| 100 | 4,472 | 824 |
| 500 | 20,836 | 1,011 |
| 1,000 | 40,611 | 1,276 |

1,000 个声明时由 40.611 ms 降到 1.276 ms。条件、变量、动作和模板借用同一份预计算表，只为本地作用域维护名字引用。仍需解析和准备每个声明。七次样本不足以推断 0 和 100 个声明时的稳定排序。

### 17.2 扫描存储

4,096 条 Fact，每个 Fact 在本机占 80 字节。原事实槽数组占 327,680 字节，另有 32,768 字节版本号。直接接管输入数组后，事实槽容量不变，省去 32 KiB 版本号。测试核对构建和交回数组时的地址与输入相同，并检查输出容量。

这里只按两个数组的容量计量，排除了 JSON 内容、字符串、类型索引、分配器和进程峰值内存。旧实验曾为每个事实分配版本号。当前[存储测试](../../src/runtime/memory.rs)检查输入、执行和输出复用同一数组，[回放测试](../../tests/replay.rs)检查四种策略下的 1,156 次快照。

### 17.3 缓存

[竞争样本](../../src/cache/tests/cost.rs)先用等长键和同一份预编译 Plan 填满缓存，每线程执行 2,000 次请求。命中访问同一热键，未命中使用互不重复的键。计时从首次取锁到查询或插入完成。未命中再次取锁，等待列为每个请求取锁耗时之和的均值。排除键构造、解析、编译以及不同 Plan 的销毁成本。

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

[调度样本](../../flows/benches/window.rs)在单线程 Tokio 运行时执行九个异步任务，依次等待 1、1、15、1、15、1、15、1、1 ms，每个成功结果持有 1 KiB。宽度为 3，按输入顺序提交。取九次成功运行的中位耗时和最大占用，再单独令第 3 个任务失败，统计报错前已启动的任务。只测调度，未包含 DAG、路由、序列化或业务 I/O。

| 策略 | 中位耗时 | 同时运行峰值 | 待提交结果峰值 | 失败时已启动 |
| --- | ---: | ---: | ---: | ---: |
| 分组 | 55.124 ms | 3 | 3,072 B | 3 |
| 滑动窗口 | 35.484 ms | 3 | 3,072 B | 5 |

滑动窗口在前两个任务提交后启动了第 4、5 个任务。即使最终返回第 3 个任务的错误，宿主也可能已经执行写入。单次 Flow 继续分组执行。[运行时测试](../../flows/tests/scheduling/branches.rs)验证快分支先成功、慢分支后失败时不会启动下一组，同时覆盖 FIFO、逻辑步号、取消、截止时间和暂存上限。独立消息的 `batch` 仍按窗口调度。

### 17.5 当时的复现命令

```bash
cargo bench -p halo-rules --bench compile
cargo test --release -p halo-rules --lib -- reuses_input cache::tests::cost --nocapture --test-threads=1
cargo test -p halo-rules --test visibility
cargo test -p halo-rules --test replay order_replay
cargo bench -p halo-flows --bench window
cargo test -p halo-flows --test scheduling
```

## 资源报告格式变更

P3.1 的初版报告用 `rule` 和 `flow` 两个对象，分别记录 `p50_ns`、`p95_ns`、`p99_ns`、`alloc_calls`、`dealloc_calls` 和 `peak_alloc_bytes`。P3.3 起使用 `halo-space.resource.v1`，把工作负载放入 `runs`，延迟与分配字段分别归入 `latency_ns` 和 `alloc`。读取新报告请按[现行格式](../benchmarks.md#观测格式)解析。

## 19. P1.3 诊断开销

macOS arm64，Rust 1.101.0，release。基线使用完成 P1.2 的本地工作区，在修改运行时代码前加入同一组基准。两个版本都复用已构建的计划。以下为 Criterion 20 个样本的中心估计，单位为微秒。

| 场景 | 改动前 | 改动后 |
|---|---:|---:|
| 规则普通执行 | 13.128 | 12.729 |
| 规则观察回调 | 13.199 | 12.706 |
| 规则解释 | 14.053 | 13.593 |
| 重复身份输入被解释入口拒绝 | 0.60351 | 0.44251 |
| Flow 串行执行 | 1.3845 | 1.3562 |
| Flow 串行解释 | 1.8262 | 1.5415 |
| Flow 宽度 2 执行 | 1.6621 | 1.6394 |
| Flow 宽度 2 解释 | 2.0868 | 1.7961 |

[规则样本](../../benches/tools.rs)使用 32 条单模式规则、一个订单和 `first` 策略。观察器只计数并读取终态统计，拒绝样本输入两个身份相同的订单。[Flow 样本](../../flows/benches/schedule.rs)使用分支与汇聚组成的四节点图，组件无定时等待。运行前核对决策、输出与回调计数。Flow 为整个计划共享节点名，创建共享名称的成本发生在编译时，表中未计入。

```bash
export RUSTUP_TOOLCHAIN=stable CRITERION_HOME="$PWD/target/criterion"
cargo bench -p halo-rules --bench tools -- 'tools/(execute|observe|explain|reject)' \
  --warm-up-time 0.4 --measurement-time 1 --sample-size 20 --noplot
cargo bench -p halo-flows --bench schedule -- 'delay0/(single|explain)' \
  --warm-up-time 0.4 --measurement-time 1 --sample-size 20 --noplot
cargo build --release --manifest-path ci/resource-bench/Cargo.toml
python3 ci/resource_measure.py
```

另用[宿主工具](../benchmarks.md#资源测量)测量普通执行。分配次数累计 24 个样本，峰值为测量窗口内的峰值分配字节。规则每次处理 256 个事实，Flow 每批处理 32 条消息、并发宽度为 8。

| 负载 | 分配次数（前 → 后） | 峰值字节（前 → 后） | 单轮 p50 纳秒（前 → 后） |
|---|---:|---:|---:|
| 规则 | 74,088 → 71,064 | 344,717 → 339,173 | 215,416 → 226,250 |
| Flow | 4,848 → 4,848 | 23,088 → 22,864 | 18,875 → 27,833 |

规则每次少 126 次分配，与候选命中数一致。两组宿主负载的单轮 p50 均上升。改动后另起进程复测 9 次，规则与 Flow 的 p50 中位数分别为 216,500 和 19,417 纳秒，分配次数和峰值与表中改动后相同。宿主工具统计分配并包含输入构造，负载也与 Criterion 不同。这些结果只能说明当前样本的分配变化，无法据此推断生产延迟一定下降。

## 20. P3.3 执行分配与延迟

2026-12-26，macOS arm64，Rust 1.101.0。基线取自完成 P3.2 后、本轮修改前的工作区，含当时尚未提交的改动。两侧使用相同锁文件、宿主程序和基准输入，保留各自的 release 二进制交替运行。两个库的版本号相同，仅凭版本号无法还原这一基线。

### 分配定位

在临时宿主中复用[计数器和输入](../../ci/resource-bench/src/main.rs)，分开运行各条路径。每条路径预热 6 轮再执行 200 轮，表中为每轮分配调用次数，包含重新分配。各行是独立负载，不能相加。

| 规则路径 | 基线 | 仅改求值栈 | 再改绑定 |
|---|---:|---:|---:|
| 构造 256 个事实 | 1,025 | 1,025 | 1,025 |
| 构造并预检 | 1,033 | 1,033 | 1,033 |
| 执行空规则集 | 1,044 | 1,044 | 1,044 |
| 扫描 256 条，全部未命中 | 1,302 | 1,046 | 1,045 |
| 命中 126 条，无动作 | 2,325 | 2,069 | 1,690 |
| 命中 126 条并逐条赋值 | 2,961 | 2,705 | 2,200 |

[求值栈](../../src/expression/eval/stack.rs)就地保存首个操作，简单比较每个候选少一次堆分配。后续减少的 505 次来自[借用绑定名和单项存储](../../src/model/bindings.rs)、[作用域与结果转换](../../src/runtime/bindings.rs)。初始事实构造仍有 1,025 次分配，属于这组宿主输入成本。

Flow 初版把首个工作项放进队列结构，单次路由耗时增加 5.1%，未保留。最终方案让[调度器](../../flows/src/run/session.rs)直接接收已预留的入口，后续路由沿用 FIFO。单节点执行从 6 次分配降到 5 次。[缓冲区](../../flows/src/run/buffer.rs)只为单个完成结果预留所需容量，单节点额外活跃堆峰值从 760 降至 168 字节。

### 宿主对照

按[同机配对步骤](../benchmarks.md#同机配对对照)运行 31 对子进程。每次每种负载预热 2 次，采集 24 次。规则每次构造 256 个订单，126 条命中并赋值。Flow 每批 32 条消息，宽度 8，组件按消息编号协作让出执行权。分配和释放次数累计 24 个样本，各列取 31 份报告中同一字段的中位数。

| 指标 | 规则改动前 | 规则改动后 | 变化 | Flow 改动前 | Flow 改动后 | 变化 |
|---|---:|---:|---:|---:|---:|---:|
| 分配调用 | 71,064 | 52,800 | −25.7% | 4,848 | 4,080 | −15.8% |
| 释放调用 | 70,536 | 52,272 | −25.9% | 4,752 | 3,984 | −16.2% |
| 活跃堆峰值增量，字节 | 339,173 | 322,145 | −5.0% | 22,864 | 14,104 | −38.3% |
| p50，纳秒 | 216,750 | 170,500 | −21.3% | 20,250 | 18,208 | −10.1% |
| p95，纳秒 | 224,583 | 178,791 | −20.4% | 21,500 | 18,709 | −13.0% |
| p99，纳秒 | 226,875 | 180,083 | −20.6% | 21,709 | 19,417 | −10.6% |

两种负载都在同一个子进程内完成。该进程的峰值 RSS 中位数从 3,473,408 降至 3,407,872 字节，下降 1.9%，31 对中有 29 对下降。RSS 包括程序、库和运行时占用，不能按负载拆分。每份报告只有 24 个样本，p95 和 p99 只作本机观察，无法据此推断线上长尾。

### 独立计时

Criterion 0.8.2，bench 构建，关闭分配计数。每轮取 `new/estimates.json` 中的 `median.point_estimate`。匹配基准每组 1,000 个候选，运行一对，组内预热 1 秒、测量 3 秒。其他基准每组运行三对，交替先后顺序，表中取三轮中位数。每次 20 个样本。单位为微秒。

| 场景 | 改动前 | 改动后 | 耗时变化 |
|---|---:|---:|---:|
| 单条件筛选 | 677.364 | 500.749 | −26.1% |
| 字符串单键关联 | 1,098.643 | 986.536 | −10.2% |
| 组合键关联 | 1,371.297 | 1,235.080 | −9.9% |
| 32 条规则普通执行 | 12.680 | 7.837 | −38.2% |
| 自定义函数 | 13.909 | 9.065 | −34.8% |
| 规则解释 | 13.675 | 8.789 | −35.7% |
| 单次路由 | 0.5471 | 0.4911 | −10.2% |
| 路由重复 32 次 | 17.399 | 15.691 | −9.8% |
| 无等待分支，串行 | 1.4124 | 1.3654 | −3.3% |
| 无等待分支，宽度 2 | 1.6853 | 1.6385 | −2.8% |
| 无等待分支，4 条消息，宽度 2 | 5.7590 | 5.6569 | −1.8% |

中间版本先为一个结果保留容量，再执行通用追加，4 条消息的批次耗时上升 1.8%。改为直接构造首条结果后，三轮配对都低于对应基线。该场景的改善较小，应结合实际图复测。另按文档脚本复跑 31 对宿主报告，分配次数和峰值与首轮一致，规则 p50 从 216,084 降至 172,834 纳秒，Flow p50 从 20,250 降至 18,416 纳秒。

以下命令在每个版本分别执行。交替测量时可先用 `--no-run --message-format=json` 构建并保存各自的可执行文件，随后分别传入 `--bench` 和相同过滤条件、采样参数。每个版本和轮次使用独立的 `CRITERION_HOME`。

```bash
export CRITERION_HOME="$PWD/target/criterion"
cargo bench --locked --offline -p halo-rules --bench matcher -- \
  '^matcher/(alpha_filter|beta_join/indexed_string|composite_join/indexed_composite)/1000$' --noplot
cargo bench --locked --offline -p halo-rules --bench tools -- \
  '^tools/(execute|custom|explain)$' --warm-up-time 0.25 --measurement-time 0.6 --sample-size 20 --noplot
cargo bench --locked --offline -p halo-flows --bench routes -- \
  '^routes/(once|repeat32)$' --warm-up-time 0.25 --measurement-time 0.6 --sample-size 20 --noplot
cargo bench --locked --offline -p halo-flows --bench schedule -- \
  '^schedule/delay0/(single/1|single/2|batch4/2)$' --warm-up-time 0.25 --measurement-time 0.6 --sample-size 20 --noplot
```

## 21. P3.1 等值与成员比较

2026-12-26，Apple M1 Max，macOS arm64，Rust 1.101.0，release。基线保留本轮 P0 至 P2 的工作区改动。两版使用同一份[宿主样本](../../ci/resource-bench/examples/equality.rs)和依赖锁文件，按[测量说明](../benchmarks.md#等值与成员比较)各构建计数版与无计数器的计时版。

每次执行 128 个事实，单条规则，动作列表为空。数字数组从 0 开始连续递增。`miss` 搜索数组长度，`first` 搜索 0，`last` 搜索末项。`not_in`、`contains` 都搜索 64 项数组中不存在的数字。`in/objects/last` 在 16 个内含数组的对象中搜索最后一个。每组校验访问数与结果。

每个计时进程预热 3 次，取 31 次执行的中位数。两版交替先后运行 31 对，表中耗时为这 31 个中位数的中位数，单位为微秒。末列为改动后更快的对数。分配次数来自单独的计数进程，计时前后复测一致。表中均为整批数据。

| 样本 | 原分配次数 | 新分配次数 | 原耗时 µs | 新耗时 µs | 耗时变化 | 更快轮次 / 31 |
|---|---:|---:|---:|---:|---:|---:|
| eq/null | 801 | 673 | 79.667 | 77.250 | -3.0% | 29 |
| eq/bool | 801 | 673 | 78.041 | 77.375 | -0.9% | 21 |
| eq/number | 801 | 673 | 78.416 | 77.458 | -1.2% | 24 |
| eq/text | 1,057 | 929 | 86.083 | 84.375 | -2.0% | 25 |
| eq/object | 1,697 | 1,569 | 134.500 | 129.625 | -3.6% | 28 |
| eq/miss | 146 | 18 | 46.000 | 45.125 | -1.9% | 25 |
| in/0/miss | 18 | 18 | 45.583 | 45.458 | -0.3% | 19 |
| in/1/miss | 274 | 146 | 53.209 | 50.458 | -5.2% | 31 |
| in/1/first | 929 | 801 | 85.417 | 82.292 | -3.7% | 26 |
| in/8/miss | 1,170 | 146 | 86.000 | 61.375 | -28.6% | 31 |
| in/8/first | 929 | 801 | 92.625 | 89.667 | -3.2% | 29 |
| in/8/last | 1,825 | 801 | 120.625 | 93.666 | -22.3% | 31 |
| in/64/miss | 8,338 | 146 | 359.459 | 162.084 | -54.9% | 31 |
| in/64/first | 929 | 801 | 158.166 | 154.500 | -2.3% | 27 |
| in/64/last | 8,993 | 801 | 391.291 | 193.250 | -50.6% | 31 |
| not_in/64 | 8,993 | 801 | 390.125 | 192.667 | -50.6% | 31 |
| contains/64 | 8,466 | 274 | 408.292 | 207.708 | -49.1% | 31 |
| in/256/miss | 32,914 | 146 | 1288.958 | 503.042 | -61.0% | 31 |
| in/256/first | 929 | 801 | 381.583 | 377.125 | -1.2% | 23 |
| in/256/last | 33,569 | 801 | 1315.583 | 535.000 | -59.3% | 31 |
| in/objects/last | 11,425 | 7,457 | 565.750 | 444.458 | -21.4% | 31 |

标量判断每次少分配一次遍历栈。数字列表未命中时，64 项和 256 项分别减少 `128 × 64` 和 `128 × 256` 次分配。非空数组仍有操作数复制和预算检查，即使只比较第一项，耗时也会随数组长度增加。嵌套值仍需遍历存储，每次搜索只在深度增加时扩容。分配次数无法推断分配字节、峰值内存或 RSS。

长列表末项和未命中场景在全部 31 对中均有改善。数字相等和长列表首项命中的耗时变化较小，不能据此承诺线上延迟。结果只用于同机对照，不设跨机器门槛。

## 22. P3.2 缓存并发等待

2026-12-26，Apple M1 Max，macOS arm64，Rust 1.101.0，release。基线包含本轮 P3.1。两版使用相同的宿主代码、依赖锁文件和编译配置。在同一台机器上提前构建两版程序，暂停其他构建，交替先后顺序运行 15 对。命令、输入和计时边界见[基准指南](../benchmarks.md#缓存并发等待)。

### 大计划失去最后一个引用

每个场景单独预热 2 次，再采集 21 次。每组每版的 315 个请求均与写调用重叠。先取每个进程内的中位数，再取 15 轮的中位数。表中耗时单位为微秒，末列为读请求早于写调用返回的次数。`Len` 读取条目数，`Compile` 执行一次小定义的 `compile_cached`，清空后需重新编译，淘汰时命中已有条目。

| 写入 | 请求 | 请求原耗时 | 请求新耗时 | 请求变化 | 写入原耗时 | 写入新耗时 | 提前完成 / 315 |
|---|---|---:|---:|---:|---:|---:|---:|
| Clear | Len | 290.500 | 0.125 | -99.96% | 287.834 | 280.708 | 1 → 315 |
| Clear | Compile | 294.000 | 5.584 | -98.10% | 288.792 | 283.125 | 0 → 315 |
| Capacity | Len | 287.791 | 0.125 | -99.96% | 290.000 | 286.958 | 0 → 315 |
| Capacity | Compile | 287.250 | 2.500 | -99.13% | 288.167 | 292.583 | 0 → 315 |
| Bytes | Len | 572.000 | 0.166 | -99.97% | 1011.834 | 1004.042 | 0 → 315 |
| Bytes | Compile | 575.458 | 3.166 | -99.45% | 1025.791 | 1015.042 | 0 → 315 |

六组读请求在 15 对中均缩短。移动最后一个引用的释放时机后，读请求可以在旧计划释放期间完成。写线程仍负责同步回收，写调用耗时有小幅升降。字节淘汰场景还要编译更大的替换定义，因而写调用明显长于单条淘汰。

样本刻意选在旧计划开始析构时发起请求，读调用时间包含调度、解析和锁等待等开销。它衡量重叠时的阻塞影响，不能推算线上请求重叠频率、吞吐量或纯锁等待。新旧计划的内存可能短时重叠，本次没有测量峰值内存。

### 共享计划对照

[锁等待测试](../../src/cache/tests/cost.rs)让不同键共用同一份已编译计划，淘汰时始终另有引用。每个线程执行 2,000 次请求，每轮计算获取互斥锁的平均等待和请求平均耗时，再取 15 轮中位数。未命中会累计查找和写入两次等待。单位为纳秒，计时不含解析和编译。

| 容量 | 线程 | 命中率 | 原等待 | 新等待 | 原请求耗时 | 新请求耗时 |
|---:|---:|---:|---:|---:|---:|---:|
| 64 | 1 | 0% | 47 | 47 | 722 | 713 |
| 64 | 1 | 90% | 24 | 24 | 221 | 213 |
| 64 | 1 | 100% | 22 | 22 | 155 | 154 |
| 64 | 4 | 0% | 5,955 | 6,079 | 8,221 | 8,360 |
| 64 | 4 | 90% | 2,140 | 2,162 | 2,943 | 2,981 |
| 64 | 4 | 100% | 1,768 | 1,729 | 2,432 | 2,399 |
| 4096 | 1 | 0% | 47 | 47 | 711 | 712 |
| 4096 | 1 | 90% | 24 | 25 | 222 | 217 |
| 4096 | 1 | 100% | 22 | 22 | 154 | 152 |
| 4096 | 4 | 0% | 5,360 | 5,469 | 7,288 | 7,461 |
| 4096 | 4 | 90% | 2,032 | 2,042 | 2,793 | 2,773 |
| 4096 | 4 | 100% | 1,795 | 1,818 | 2,461 | 2,489 |

共享计划时没有一致的提速。4 线程且全未命中时，两个容量的平均等待分别上升约 2.1% 和 2.0%。这组结果限制了结论的适用范围，收益主要体现在释放大计划最后一个引用的竞争窗口。
