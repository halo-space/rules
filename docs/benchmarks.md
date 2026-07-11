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
Engine::execute(owned facts) -> Output
```

因此结果包含 Memory/type index 构建、matcher、hit policy、空 action traversal 和 Output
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
