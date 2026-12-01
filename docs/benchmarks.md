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
