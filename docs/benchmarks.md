# 基准与资源测量

本页只列工作区可运行的目标和测量口径。历次数据、对照实验和旧版命令见[性能测量记录](history/benchmarks.md)。比较前固定机器、工具链、构建模式、输入和负载，避免用跨机器的绝对耗时作为 CI 门槛。

## 运行基准

从仓库根目录执行。显式设置 `CRITERION_HOME` 可避免 Criterion 为推断输出目录再次启动 Cargo，等待外层进程持有的包缓存锁。

```bash
export CRITERION_HOME="$PWD/target/criterion"
cargo test --workspace --benches
cargo bench -p halo-rules --bench matcher -- matcher/beta_join
cargo bench -p halo-flows --bench schedule
```

第一条 Cargo 命令逐项验证数据集。正式计时用 `cargo bench -p <包名> --bench <目标>`，可在 `--` 后加过滤条件。生成结果保留在本地。

工作区的 Criterion 只显式启用 `cargo_bench_support`，保留命令行结果和采样文件。默认关闭 Plotters 绘图后端和 Rayon 并行统计。统计分析串行执行，Flow 负载的并发宽度和异步计时方式保持不变。比较两次结果时应固定 Criterion 特性。

| 包 | 目标 | 关注点 |
|---|---|---|
| `halo-rules` | [matcher](../benches/matcher.rs) | 扫描、条件复用和关联索引 |
| `halo-rules` | [compile](../benches/compile.rs) | 不同规模的定义编译 |
| `halo-rules` | [payloads](../benches/payloads.rs) | 静态值准备与计划复用 |
| `halo-rules` | [tools](../benches/tools.rs) | 校验、检查、执行、观察和解释 |
| `halo-flows` | [routes](../flows/benches/routes.rs) | 图构建与路由 |
| `halo-flows` | [schedule](../flows/benches/schedule.rs) | 分支、批次、等待和观测开销 |
| `halo-flows` | [window](../flows/benches/window.rs) | 分组调度与窗口方案的实验对照，公开调度语义见 [Flow](../flows/README.md#concurrency-and-batches) |

## 用例报告

[`halo-cases`](../tools/cases/README.md#报告上限) 在独立进程中验证断言和版本对比。以下命令在临时目录生成数据，避免将 Cargo 编译计入报告内存。首个参数改为 `160`、`480`、`514` 可复现[对照数据](history/benchmarks.md#55-p11-用例报告)。示例采用 macOS 的 `/usr/bin/time -l`，Linux 可改用 `/usr/bin/time -v` 并将峰值 RSS 的 KiB 换算为字节。

```bash
work=$(mktemp -d)
CARGO_TARGET_DIR="$work/build" cargo build --release --manifest-path tools/cases/Cargo.toml
python3 - 480 "$work" <<'PY'
from pathlib import Path
import json, sys

n, root = int(sys.argv[1]), Path(sys.argv[2])
def save(name, value):
    (root / name).write_text(json.dumps(value), encoding="utf-8")

for x in (1, 2):
    rule = {"id": "r" * 65536, "when": [{"type": "order", "as": "o"}],
            "then": [{"type": "event", "event": "note", "payload": {"x": x}}]}
    save(f"v{x}.json", {"schemaVersion": "1.0", "id": "test", "rules": [rule]})
cases = [{"name": f"c{i}", "facts": [{"type": "order", "id": "o", "data": {}}]}
         for i in range(n)]
save("inputs.json", {"cases": cases})
for case in cases:
    case["expect"] = {"events": []}
save("checks.json", {"cases": cases})
PY
bin="$work/build/release/halo-cases"
/usr/bin/time -l "$bin" "$work/v1.json" "$work/checks.json" > "$work/check.json"
/usr/bin/time -l "$bin" compare "$work/v1.json" "$work/v2.json" "$work/inputs.json" > "$work/change.json"
```

两条命令均故意制造差异。160 和 480 个用例返回 1，逐字节比较新旧标准输出。514 个用例触发 32 MiB 明细上限，返回 2，检查标准输出为空、首个超限下标和最终计数。测量完毕后删除本次生成的临时目录。

## 回放绑定

用[宿主脚本](../ci/replay_bench.py)在 macOS 或 Linux 上启动已构建的 `halo-cases compare`。只传一个二进制时自检并测量该版本。传入旧版和新版时，脚本交替启动两者，逐次核对标准输出、标准错误和退出码。旧版二进制应在更新前另存，使用相同 Rust 工具链和依赖。

```bash
work=$(mktemp -d)
CARGO_TARGET_DIR="$work/build" cargo build --release --manifest-path tools/cases/Cargo.toml
python3 -B ci/replay_bench.py "$work/build/release/halo-cases"
# 有旧版二进制时执行配对测量
if [ -n "${before:-}" ]; then
  python3 -B ci/replay_bench.py "$before" "$work/build/release/halo-cases"
fi
```

两侧读取相同规则和事实。`width` 是每个宽命中的绑定数，`wide_hits` 是该规则的命中数。每个固定模式匹配同一条 `Root` 事实，`Tail` 模式依次匹配不同事实，`trailing` 是 `Tail` 后的固定模式数。`entries` 为每侧原始批次的逻辑绑定总数，超限组额外命中一个单绑定规则。策略固定为 `first`，成功时每侧只选中一行，无动作。

每组每版预热一次，单绑定测 32 轮，其余测 8 轮，取中位数。`rss_bytes` 来自 `wait4` 的独立子进程峰值，`elapsed_ns` 从启动进程前计到子进程结束。两者包括读取输入、编译、两侧执行、比较和写出报告。生成输入、Cargo 构建与宿主核对均在窗口外。测量后可删除本次临时目录。见[配对记录](history/benchmarks.md#57-p32-回放绑定)。

## 匹配数据集

`matcher` 在计时区间外构建引擎，预先生成事实，在 `iter_batched` 的准备阶段复制输入。计时覆盖 `Engine::execute`，包含输入校验、类型索引、匹配、策略、空动作遍历和决策构建。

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

## 等值与成员比较

[独立样本](../ci/resource-bench/examples/equality.rs)使用同一个 `Engine::execute` 入口。默认构建测整批耗时（`ns`），开启宿主工程的 `alloc` 特性后用[分配计数器](../ci/resource-bench/src/meter.rs)测成功分配与重新分配的次数（`calls`）。两个版本分别构建，计时版不加载计数器。

```bash
manifest=ci/resource-bench/Cargo.toml
cargo run --manifest-path "$manifest" --release --example equality
cargo run --manifest-path "$manifest" --release --example equality --features alloc
```

每组预先编译一条规则，左值从 128 个独立事实读取。右值默认来自同一份 `payloads`，`in/fact/first` 则在每条事实上放一份独立数组。每个样本在测量前复制输入，测量包括执行、校验访问数和命中数、释放结果。预热 3 次，输出随后 31 次的中位数。`eq` 覆盖标量和嵌套对象。`in` 覆盖空表以及 1、8、64、256、4,096 项数字列表，按长度区分首项、末项和未命中。`in/nested/first` 与 `in/fact/first` 使用 256 项列表，分别检查嵌套静态值和逐条输入的成本。另测 `not in`、`list.contains` 和嵌套对象。

做配对对照时，两边使用相同的宿主工程、依赖锁文件和工具链。默认产物路径是 `ci/resource-bench/target/release/examples/equality`。每次构建后先复制该文件以免被下一次构建覆盖。交替运行前后两版的计时程序，单独核对计数结果。比较同一行的改动前后值，首项命中与未命中的输出成本不同。具体数据见[等值与成员比较](history/benchmarks.md#21-p31-等值与成员比较)和[长列表首项命中](history/benchmarks.md#24-p31-长列表首项命中)。

### 对象键比较

```bash
manifest=ci/resource-bench/Cargo.toml
cargo run --release --locked --offline --manifest-path "$manifest" --example equality -- objects
cargo run --release --locked --offline --manifest-path "$manifest" --example equality --features alloc -- objects
cargo run --release --locked --offline --manifest-path "$manifest" --example equality --features serde_json/preserve_order -- objects
cargo run --release --locked --offline --manifest-path "$manifest" --example equality --features alloc,serde_json/preserve_order -- objects
```

[对象样本](../ci/resource-bench/examples/equality/objects.rs)复用前一节的 128 条事实和采样方式。对象均由运行时输入提供。`eq/sorted` 的两个对象按键名升序写入，`eq/right` 只有右侧升序，`eq/both` 两侧均降序。每个对象有 32 个键。默认 JSON 配置下，三组读取时均已升序。成员判断使用 1 或 16 个三字段对象，分别检查首项、末项及未命中。对照改动前的版本时，在独立目录复制相同的 `examples/equality.rs` 和 `examples/equality/objects.rs` 到宿主工程。见[测量记录](history/benchmarks.md#49-p11-对象键比较)。

### 数组等值比较

[数组样本](../ci/resource-bench/examples/list/arrays.rs)复用[单条执行测量](../ci/resource-bench/examples/list.rs)。对照旧实现时，两侧使用同一份 `list.rs`、`list/`、依赖锁文件及工具链。分别构建计时版和启用 `alloc` 的分配版。

```bash
manifest=ci/resource-bench/Cargo.toml
precision=serde_json/arbitrary_precision,serde_json/preserve_order
cargo run --release --manifest-path "$manifest" --example list -- arrays
cargo run --release --manifest-path "$manifest" --example list --features alloc -- arrays
cargo run --release --manifest-path "$manifest" --example list --features "$precision" -- arrays
cargo run --release --manifest-path "$manifest" --example list --features "alloc,$precision" -- arrays
```

每行预热 5 次，取 31 次的中位数。每次执行一条订单，包含事实准入、条件求值、命中数校验和结果释放。规则编译和原始输入构造在测量外。普通版输出纳秒，分配版输出分配次数（含重分配）与相对起点的新增存活堆峰值字节。对照时保存两版二进制，逐轮交换运行次序，计时期间暂停编译，另行复测分配。见[配对实测](history/benchmarks.md#51-p31-数组等值比较)。

| 样本 | 输入与操作 |
|---|---|
| `equal`、`nested` | 两侧各引用同一文本两次，嵌套版把首项再包一层数组 |
| `first`、`length` | 用 `!=` 检查首项不同或长度不同，尾部均含文本 |
| `in`、`scalar` | 单项列表成员判断和直接字段等值对照 |
| `wide` | 每侧 64 次引用同一段 32 KiB 文本 |
| `objects` | 每侧两次引用同一组 256 个对象，每个对象含数字和嵌套数组 |
| `left`、`right`、`json` | 仅左侧或仅右侧为字面量，或两侧均为输入中的独立 JSON 数组 |

行名末尾的数字是单个文本字段的 UTF-8 字节数。`equal` 与 `in` 的数组层级和预算检查次数不同，按同一行对照修改前后的数据。

## 内置列表函数

[宿主样本](../ci/resource-bench/examples/list.rs)分别测量耗时和分配。普通版输出纳秒，`alloc` 版输出分配次数和相对测量起点的新增存活堆字节峰值。分别构建默认 JSON 和高精度保序两种组合。

```bash
manifest=ci/resource-bench/Cargo.toml
precision=serde_json/arbitrary_precision,serde_json/preserve_order
cargo run --manifest-path "$manifest" --release --example list
cargo run --manifest-path "$manifest" --release --example list --features alloc
cargo run --manifest-path "$manifest" --release --example list --features "$precision"
cargo run --manifest-path "$manifest" --release --example list --features "alloc,$precision"
```

一次执行传入一条订单。`x` 是从 1 到 4 或 16,384 的连续整数数组。`first`、`last` 和 `miss` 分别用 `list.contains` 查找 1、末项或 0。`length` 检查长度，`twice` 先检查长度再查找首项。`in` 直接用 `1 in o.x`，`skip` 用 `true ||` 跳过调用。另用 1,024 个 64 字节字符串测长度（`text`），并把整表作为第二个参数执行 `list.contains([], o.x)`（`needle`）。

编译和事实构造在测量前完成。测量包含完整执行、命中数校验和结果释放。每个样本预热 5 次，取随后 31 次的中位数。对照时固定同一份样本、工具链和依赖。分别保存优化前后的二进制，按轮交换运行顺序，单独复测分配。见[测量记录](history/benchmarks.md#38-p31-内置列表函数)。

### 字面量列表成员判断

同一条 `list` 命令还运行[字面量列表样本](../ci/resource-bench/examples/list/literal.rs)。输出行名为 `literal/数据集/位置/操作`。每条事实只有 `key` 和 `other` 两个字段，表达式中多次读取它们。按同一位置、同一运算比较前后结果。

| 数据集 | 项数 | 字段及构造 |
|---|---:|---|
| `small` | 4 | 两个 8 字节字符串 |
| `wide` | 64 | 两个 32 KiB 字符串，逻辑列表中的文本共 2 MiB |
| `nested` | 64 | `key` 为含一个 8 KiB 字符串的数组，其余项用 `[o.other]` 构造 |
| `object` | 64 | 两个单字段对象，分别含数字 1 和 0 |

三个位置为 `first`、`last`、`miss`。命中时在相应位置使用 `o.key`，未命中时全部读取另一字段。每个位置分别执行 `in`、`not in`（标为 `not`）和 `list.contains`（标为 `contains`），按预期布尔结果核对命中数。后者还要对整个参数数组计费。普通 JSON 数组对照使用上面的[等值与成员比较](#等值与成员比较)。

对照旧实现时，保持两边的 `ci/resource-bench/examples/list.rs`、`list/literal.rs` 和宿主依赖锁文件一致。各自使用独立的构建目录，分别保存计时和分配程序。每轮交换两个计时程序的运行顺序，取六轮中位数。分配版重复执行并核对输出，计时过程中不要运行编译任务。见[实测记录](history/benchmarks.md#46-p31-字面量列表成员判断)。

## JSON 文本准入

[独立样本](../ci/resource-bench/examples/text.rs)将上限设为 256 字节，分别传入 1 KiB 和 8 MiB 的空白文本。输入本身无法解析，样本逐次断言优先报告原文字节超限，并核对实际字节数和空缓存。`decode`、`cache` 传 `&String`，`rules`、`flow` 传 `&str`。

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example text
```

输入、配置、缓存、注册表和预期字节数字符串均在测量前准备。每组预热一次，随后运行 9 次，输出中位样本的分配次数及窗口内峰值新增存活字节。窗口只包含拒绝请求、断言和释放错误。见[文本准入对照](history/benchmarks.md#28-p22-json-文本准入)。

## 事实预检

[独立样本](../ci/resource-bench/examples/preflight.rs)比较为了保留原值而复制后预检与直接借用预检。单条数据有一个 1 MiB 字符串，分组样本含 128 条事实，每条有一个 8 KiB 字符串。分别整组检查、逐条检查、按 16 条一组检查。

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example preflight
```

构造输入和编译在测量前完成。每组预热 1 次，随后测量 9 次。每次从保留原值所需的复制或借用开始，至所有检查完成，包含复制品释放。输出分配调用次数和相对开始时的峰值新增存活字节。记录见[事实预检对照](history/benchmarks.md#27-p21-借用事实预检)。

### 事实错误回显

[错误样本](../ci/resource-bench/examples/preflight/errors.rs)用 16、64、65 字节和 1 MiB 的 ASCII 字符串分别触发三种情况。`data` 使用长 ID 和空值 `null`，`id` 与 `type` 分别在 ID 和类型上放入测试字符串，再提交两条身份相同的事实。规则输入上限为 1 KiB，用于核对形状和重复身份错误仍优先于字节超限。

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example preflight -- errors
```

对照两版时复用相同的 `ci/resource-bench/Cargo.lock`。每个阶段预热一次，取九次测量的中位数。`check` 从借用事实切片到返回错误，`bytes` 为错误消息的 UTF-8 字节数。`rule` 和 `flow` 从已有错误构造 `info()` 并编码为紧凑 JSON，`bytes` 为信封长度。Flow 信封含规则错误来源。三段独立测量，均排除编译、输入构造和 Flow 执行。`calls` 含重分配，`peak_bytes` 为该阶段相对起点的新增存活堆峰值。见[实测记录](history/benchmarks.md#50-p13-事实错误回显)。

## Flow 批量预检

```bash
cargo run --release --offline --manifest-path ci/resource-bench/Cargo.toml --example preflight
```

[Flow 样本](../ci/resource-bench/examples/preflight/flow.rs)复用事实预检的分配计数器。消息组包含 128 条消息，每条有 8 KiB 字符串和一项数字元数据。完整输入组还为每项添加一个 8 KiB 变量。两种路径事先都已测量消息长度，变量表在每次准入时独立校验。

`clone` 使用 `iter().cloned()` 逐项复制，`borrow` 直接借用集合，`flow/empty` 运行同一空流。流以 `try_collect::<()>()` 消费，无需保存结果向量。每组预热一次，取九次的中位数，包含 `pollster::block_on` 和复制品释放，排除图构建与原始输入构造。见[分配对照](history/benchmarks.md#33-p21-flow-批量借用预检)。

## 关联缓存

[宿主样本](../ci/resource-bench/examples/join.rs)固定 10,000 个候选和零命中。在不成立的 `a.id == b.a` 前放 1、16 或 48 个均为真的 `b.ok`。`one` 和 `four` 分别扫描 1 个和 4 个前缀。`bucket` 先按 `a.group == b.group` 建 100 个桶，4 个前缀都选中同一桶的 100 条记录。每次检查总访问数分别为 10,001、40,004、10,404，最后一项包括建桶。

```bash
manifest=ci/resource-bench/Cargo.toml
for name in one four bucket; do
  for n in 1 16 48; do
    cargo run --quiet --release --manifest-path "$manifest" --example join -- "$name" "$n"
    cargo run --quiet --release --manifest-path "$manifest" --example join --features alloc -- "$name" "$n"
  done
done
```

每行先输出场景、谓词数和访问数。预热 2 次，取随后 9 次的中位数。计时版的末列是纳秒。计量版依次输出分配与重新分配次数、相对进入 `execute` 前的峰值新增存活字节、第一轮前缀扫描的存活字节净增量。计时和峰值都含输入校验、匹配、结果检查和释放，排除编译与输入构造。

净增量来自[另一次执行](../ci/resource-bench/examples/join/probe.rs)。两个短路保护条件只在首个前缀的首个候选进入 Alpha 前、最后一个候选离开 Alpha 后各调用一次宿主采样函数。保护条件属于 Join，采样数组预留两个位置。两次读取之间没有命中输出，前缀和索引桶均已建立。差值反映该场景的缓存留存，未包含扩容时新旧表短暂共存的峰值。对照时交替运行两版独立进程，进程 RSS 使用计时版二进制单独读取，见[关联缓存记录](history/benchmarks.md#26-p14-关联缓存)。

## 复合索引键

```bash
cargo run --offline --manifest-path ci/resource-bench/Cargo.toml --example keys \
  --features serde_json/arbitrary_precision,serde_json/preserve_order
```

[样本](../ci/resource-bench/examples/keys.rs)准备 1 个前缀和 1,024 个候选，列值为 1,028 位整数。重复等式（`Repeated`）、相同候选字段关联多个前序字段（`Shared`）、不同字段逐一关联（`Distinct`）分别执行。24 列的后两组在未命中时仅最后一列与中间候选不符。命中时校验选中的候选 ID。

每行输出场景、等式数、分配与重新分配次数、相对起点的新增在用堆峰值字节、访问次数和命中数。引擎和输入准备好后重置计数，在 `execute` 返回后读取。对照时在独立基线目录放入同一份样本，使用相同工具链、依赖版本和特性。见[测量记录](history/benchmarks.md#42-p11-复合索引键)。

## 发布前复测

按下文[关联未命中](#关联未命中)、[候选切换](#候选切换)、[策略选择](#策略选择)的命令构建相同样本。每次构建后先保存独立可执行文件。计时使用普通 release 构建，分配使用单独的 `alloc` 构建。每组交替运行两版 8 轮，奇数轮旧版先跑，偶数轮新版先跑。策略样本再反转首轮顺序重复 8 轮。取各轮样本中位数的中位数。

复原本轮对照时，从 0.18.0 发布提交导出两个独立副本。仅在对照副本用 `ca066b2` 的 `src/expression/scope/facts.rs`、`src/model/plan.rs`、`src/runtime/match/join.rs`、`src/runtime/output.rs`、`src/runtime/policy.rs`、`src/runtime/policy/cost.rs` 和 `src/runtime/run.rs` 替换相应文件。使用相同依赖锁和构建参数。历史发布版参照点和本轮对照分开列在[复测记录](history/benchmarks.md#58-发布前性能复测)。

## 关联未命中

[宿主样本](../ci/resource-bench/examples/miss.rs)固定 1,024 个用户前缀、`first` 策略和最多一条订单。场景名后的数字为未读取的变量数。每次执行都校验访问数和命中数。普通版报告纳秒，`alloc` 版报告分配次数与相对起点的新增存活堆字节峰值。

```bash
manifest=ci/resource-bench/Cargo.toml
precision=serde_json/arbitrary_precision,serde_json/preserve_order
cargo run --manifest-path "$manifest" --release --example miss
cargo run --manifest-path "$manifest" --release --example miss --features alloc
cargo run --manifest-path "$manifest" --release --example miss --features "$precision"
cargo run --manifest-path "$manifest" --release --example miss --features "alloc,$precision"
```

| 场景 | 路径 | 访问数 | 命中数 |
|---|---|---:|---:|
| `miss` | 订单的 owner 不匹配任何用户 ID | 1,025 | 0 |
| `empty` | 没有订单 | 1,024 | 0 |
| `sparse` | 订单 ID 只匹配一个用户 | 1,026 | 1 |
| `full` | 按用户类型匹配全部前缀 | 2,049 | 1,024 |
| `scan` | 直接扫描，不等式成立 | 2,048 | 1,024 |
| `fallback` | 候选的第二个键为 null，建桶时回退，首个条件为假 | 2,049 | 0 |
| `exists`、`not` | 按 owner 逐前缀扫描，全部无见证 | 2,048 | 0、1,024 |
| `wide`、`wide-pair` | 加 64 个单行前序绑定，分别以单键和复合键查找，全部未命中 | 1,089 | 0 |
| `wide-hit` | 相同宽度，按最早绑定的 ID 全部命中 | 2,113 | 1,024 |

每组在测量前编译规则、构造和复制输入，计入完整执行、校验及释放。先预热 3 次，再取 15 次中位数。对照时固定工具链、依赖与宿主样本，保存前后两个计时程序，逐轮交换先后顺序。分配另测，见[测量记录](history/benchmarks.md#39-p32-关联未命中)。

## 宽关联绑定

```bash
cargo run --manifest-path ci/resource-bench/Cargo.toml --example bindings --release --offline
cargo run --manifest-path ci/resource-bench/Cargo.toml --example bindings --release --offline --features alloc
cargo run --manifest-path ci/resource-bench/Cargo.toml --example bindings --offline --features alloc,serde_json/arbitrary_precision,serde_json/preserve_order
```

[样本](../ci/resource-bench/examples/bindings.rs)按“场景 / 前缀宽度 / 候选数”输出。前缀用不同名字绑定同一条 `root` 事实，随后匹配全部 `item` 候选。`first` 固定 1,024 个候选比较 0、1、8、64 个前缀绑定，再固定宽度 64 改变候选数。`alpha` 加入只读当前候选的条件，`lookup` 在展开后再用最早绑定的 `a0.key` 探测一个关联桶。这三组均只选首个命中。`all` 返回全部命中。

每组预热 2 次，取 9 次的中位数。完整执行包含输入校验、匹配、策略、输出构造、核对命中数和首条身份、释放决策。编译与准备输入在测量外。默认报告纳秒，`alloc` 另测分配次数和相对起点的峰值存活字节。第三条命令复测高精度保序调试构建。对照旧实现时，在改动前的独立检出目录放入相同的 `bindings.rs`，保持工具链、特性和依赖版本一致。见[实测记录](history/benchmarks.md#37-p12-宽关联绑定)。

### 累计绑定

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --locked --offline --example bindings --features alloc -- total
```

[样本](../ci/resource-bench/examples/bindings/total.rs)先绑定 2,048 条明细，后续每个模式各自匹配同一条辅助事实。固定 `first`，比较 1、64、512 和 1,024 个模式，再对最长链分别设 65,536 和 2,097,152 行上限。一次预热后取五次样本的中位数。输出 `total/模式数/累计上限` 和 `(分配次数, 新增堆峰值字节)`。编译、输入准备和每轮复制在测量外，计入执行、核对结果与释放。去掉 `--features alloc` 可单独测量耗时。

成功样本核对候选访问、累计绑定、命中和选中数。拒绝样本核对错误码、资源名和首个超限位置。比较时分开看提前终止和完整执行，见[同机记录](history/benchmarks.md#48-p01-累计绑定上限)。

## 变量槽分配

```bash
cargo run --release --locked --manifest-path ci/resource-bench/Cargo.toml --example slots
cargo run --release --locked --manifest-path ci/resource-bench/Cargo.toml --example slots --features alloc
```

[宿主样本](../ci/resource-bench/examples/slots.rs)按“场景 / 独立变量数 / 读取数”输出。每条变量声明直接读取同一字段 `o.qty`。零读取直接使用字段，单读取使用编号最大的变量。多读取用 `list.length` 读取末尾指定数量的变量，包含构造参数和检查字节的开销。8 和 9 用于比较小表与索引表的切换点。

- `join` 用 128 条用户事实分别检查同一个订单，核对 256 次访问和零命中。`skip` 在同样的关联条件后追加一个因短路而跳过的变量。
- `action` 用 128 条订单各执行一次赋值，核对 128 次访问、命中和更新。

执行前编译并准备输入。每组预热 3 次，取 15 次完整执行的中位样本，包含输出检查和释放。默认输出纳秒，`alloc` 单独输出分配及重新分配次数和相对执行前的新增堆峰值字节。比较旧版时将同一份 `slots.rs` 放入旧检出目录，保持工具链和依赖一致，交替运行两个版本。重复切换候选另用下节的 `switch` 样本。见[变量槽分配实测](history/benchmarks.md#43-p31-变量槽分配)。

## 候选切换

```bash
cargo test --release -p halo-rules --lib expression::slots::cost::switches -- --exact --nocapture
cargo run --release --locked --manifest-path ci/resource-bench/Cargo.toml --example switch
cargo run --release --locked --manifest-path ci/resource-bench/Cargo.toml --example switch --features alloc
```

[单独计时](../src/expression/slots/cost.rs)使用 128 个独立作用域。每轮先读最后 `k` 个变量并核对当前事实，再计时替换同名事实，下一轮使用另一个值。只计时换入事实和清理上轮变量。预热 3 轮后取 31 轮中位数。`switch` 行依次输出源槽数、读取数、作用域数、整批纳秒数。最后两列相除得到每次切换的平均纳秒数。调试构建缩小批次和轮数。

[完整关联](../ci/resource-bench/examples/switch.rs)使用 4 条用户事实作为前缀，每条遍历 256 个订单。执行前构建事实和引擎。每次执行检查 1,028 次访问、零命中，包含输入准入、关联、结果检查和释放。每个独立变量都读取 `o.qty`。每组预热 3 次后取 21 次中位样本。默认输出纳秒，`alloc` 构建输出分配及重新分配次数和相对执行前的新增存活字节峰值。

| 场景 | 每个候选的变量读取 |
|---|---|
| `plain/0` | 未声明变量 |
| `skip/n` | 条件在首次读取前短路 |
| `one/n` | 读取最后一个变量 |
| `half/n` | 偶数订单读取最后一个变量，奇数订单跳过 |
| `all/32` | 逐个读取全部 32 个独立变量 |

`n` 取 1、32、1,024。比较时按相同场景交替启动新旧二进制，分配计数与计时分开执行。调整 `CANDIDATES` 可以复测每个前缀的候选数对结果的影响。见[候选切换实测](history/benchmarks.md#35-p32-候选切换)。

## 策略选择

用 1,024 条规则分别匹配 64 条事实，每次产生 65,536 次命中。每条规则只有一个模式，无条件和动作。第 `i` 条规则从零开始，`rank = (i × 641) % ranks`。`ranks` 分别为 1,024、4、1，覆盖等级打散、四档交错和全部并列。每组分别运行 `all`、`first`、`priority` 和 `unique`。

```bash
cargo test --release -p halo-rules --lib policy::cost::selection -- --nocapture
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example policy
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example policy --features alloc
```

- [选择计时](../src/runtime/policy/cost.rs)每次重新匹配，只计从传入完整命中向量到返回选择结果或冲突的时间，包含释放未选中项。计时后按独立计算的规则顺序逐个检查绑定或核对冲突数量。预热 2 次后，`select` 行输出 15 次计时的中位数，单位为纳秒。调试构建自动缩小数据集。
- [宿主样本](../ci/resource-bench/examples/policy.rs)排除编译与输入构造，包含 `execute`、完整统计或冲突检查及释放。预热 2 次后取 9 次的中位样本。`run` 行默认输出纳秒，启用 `alloc` 后分别输出分配与重新分配次数、相对执行前的峰值新增存活字节。

比较时分别保存两个版本的可执行文件，交替运行，计时与分配分开测量。不同策略的输出规模不同，按同等级分布、同策略比较。见[策略选择对照](history/benchmarks.md#29-p31-策略选择)。

## 热缓存命中

[宿主样本](../ci/resource-bench/examples/hot.rs)对同一定义连续调用 `Compiler::compile_cached`。使用容量为 2 的独立缓存，先填充一次，再通过计划 ID 的地址确认复用。每组另预热 3 次，小定义取 501 次调用的中位数，其余组取 25 次的中位数。每组结束时核对条目数和预估字节数。

```bash
cargo run --release --locked --manifest-path ci/resource-bench/Cargo.toml --example hot
cargo run --release --locked --manifest-path ci/resource-bench/Cargo.toml --example hot --features alloc
```

每行前两列为场景和紧凑 JSON 字节数。默认构建的第三列为纳秒。`alloc` 构建的第三、四列为分配及重新分配次数、相对调用前的峰值新增存活字节。分配计数不包含栈空间。保序和高精度对照分别使用 `--features serde_json/preserve_order,serde_json/arbitrary_precision` 和 `--features alloc,serde_json/preserve_order,serde_json/arbitrary_precision`。

| 场景 | 负载 |
|---|---|
| `small` | 含单个数值的元数据，整份定义 67 字节 |
| `string` | 1 MiB 无转义字符串 |
| `escaped` | 含换行、双引号、反斜线和中文的片段重复 65,536 次 |
| `numbers` | 0 到 32,767 的整数数组 |
| `rules` | 1,024 条规则，每条一个模式和一个比较条件 |
| `reordered` | 数组内对象的 `z` 键在 `a` 之前，`z` 的值为 256 KiB 字符串。保序模式下触发重排 |

`/value` 在计量前克隆输入，`/text` 借用预先编码的文本。计量包含准入、查询、输入释放及返回句柄释放。文本还包含解码。未测首次编译和规则执行。对照时先分别保存新旧二进制，再交替启动，避免同时计量两版。见[热缓存实测](history/benchmarks.md#34-p31-热缓存编码)。

## 缓存并发等待

[宿主样本](../ci/resource-bench/examples/cache.rs)测量大计划失去最后一个引用时的并发请求。[共享计划对照](../src/cache/tests/cost.rs)保留计划引用，单独统计查找与写入时获取锁的等待时间。

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example cache
cargo test --release -p halo-rules --lib cache::tests::cost::contention -- --exact --nocapture
```

每个旧计划的静态值含 32,768 个字符串，测量前释放构建它的 `Engine`。每个样本使用独立缓存和一对读写线程。

| 写入场景 | 写线程 | 并发 `compile_cached` |
|---|---|---|
| `Clear` | 清空只含一份旧计划的缓存 | 未命中，编译并写入一份小定义 |
| `Capacity` | 容量为 2，插入新定义淘汰一份旧计划 | 命中保留的近期条目 |
| `Bytes` | 容量为 4，新定义触发字节上限，连续淘汰两份旧计划 | 命中保留的近期条目 |

[宿主分配器](../ci/resource-bench/examples/cache/watch.rs)记录旧计划 ID 字符串的地址，释放该分配时发出原子信号。读线程收到信号后才开始计时。它分别调用 `len()` 和 `compile_cached`，每次只测一个请求。写线程不等待读线程。该方式依赖当前计划先释放 ID 再释放静态值，适合能让两个线程并行的主机。

每组预热 2 次，测量 21 次。`overlap` 统计写调用返回前启动的请求，`early` 统计其中先于写调用完成的请求。`reader_ns` 与 `writer_ns` 分别取重叠样本排序后下标 `n / 2` 的耗时。读调用包含调度与请求自身工作，写调用包含同步回收及淘汰场景的新定义编译。只在共享计划对照中单独读取 `wait`。配对方式和局限见[实测记录](history/benchmarks.md#22-p32-缓存并发等待)。

## 规则变量链

```bash
cargo run --manifest-path ci/resource-bench/Cargo.toml --example aliases --release --offline
cargo run --manifest-path ci/resource-bench/Cargo.toml --example aliases --release --offline --features alloc
```

[样本](../ci/resource-bench/examples/aliases.rs)预先编译一个规则并在每次测量前准备一条事实。`text` 读取 256 KiB 字符串并取长度，`list` 比较包含 2,048 个 64 字节字符串的列表首项，`host` 调用一次宿主函数复制该字符串并比较首尾变量。分别声明 1、16、128 个变量，第一个是来源，其余直接引用上一项。`skip` 短路跳过整条链，`sum` 逐步加一，`single` 只读取一个整数。每次检查命中数和宿主调用次数。

每组预热两次，取九次完整执行的中位数，包含决策释放。默认报告纳秒，`alloc` 单独报告分配调用次数和相对起点的峰值存活字节，额外测量 `computed` 对照，第一项读取字符串，其余 127 项分别执行 `string.upper`。结果不包含计划构建、输入准备和进程其他常驻内存。见[测量记录](history/benchmarks.md#31-p12-规则变量链)。

## 等待中的操作数

[独立样本](../ci/resource-bench/examples/pending.rs)只读取变量链的最后一项。第一项为 `true`，后续每一项在右操作数或后续参数中读取前一项。每次执行提供一个含 1 MiB ASCII 文本的订单。

```bash
cargo run --manifest-path ci/resource-bench/Cargo.toml --locked --example pending \
  --features serde_json/arbitrary_precision,serde_json/preserve_order
```

编译、注册函数和构造事实在测量前完成。输出依次是场景、变量数、分配次数、相对起点的在用堆峰值字节、命中数或错误来源。48 层样本覆盖列表、比较、嵌套数组、宿主调用、短路与字符串。80 层样本分别使用运行默认值、显式 64 MiB 和显式关闭。比较时先看错误和命中是否一致，再比较内存。见[原始测量](history/benchmarks.md#41-p02-等待中的操作数)和[默认值调整](history/benchmarks.md#53-p01-默认等待额度)。

[两阶段样本](../ci/resource-bench/examples/budget.rs)分别测量静态 `payloads` 与执行期变量。计时和分配采集分开构建，避免计数器干扰计时。

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example budget
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example budget --features alloc
```

每行依次为场景、预期是否成功、耗时中位数（纳秒）或分配次数及新增在用堆峰值（字节）。样本断言执行命中或准确的 `pending bytes` 超限。计时预热一次后取九次中位数。分配模式额外检查 8、16、32、64 MiB 和关闭五档。

- `compile` 包含从 JSON 文本编译和释放计划，文本构造在计量外。`run` 复用已编译引擎，计入复制一条事实、执行、结果检查和释放。
- 每层等待一个大写转换结果。`small` 为三层各 32 字节。`normal` 编译 12 层、执行 24 层，`deep` 编译 24 层、执行 80 层，后两组每层含引号恰好 1 MiB。另测数字比较、借用字段比较和含大写转换的比较，后两者的输入文本均为 64 KiB。
- `max_pending_bytes` 只约束当前表达式等待中的自有数据。堆峰值还含当前操作数、输入和求值栈。进程 RSS 和并发总量由宿主另测。

## 变量留存

[独立样本](../ci/resource-bench/examples/retained.rs)从同一条含 1 MiB 文本的事实读取 48 个变量。对照借用字段、完整事实投影、单元素数组和自有数组的子值，分别使用 128 MiB 与默认 32 MiB 额度。

```bash
cargo run --manifest-path ci/resource-bench/Cargo.toml --example retained \
  --features serde_json/arbitrary_precision,serde_json/preserve_order
```

输出依次为样本、字节上限、分配次数、相对起点的堆峰值字节和结果。引擎和输入提前构造，测量在返回决策或错误后、释放结果前结束。额度按保留结果的紧凑编码计算，分配峰值还包含正在求值的临时对象。见[实测记录](history/benchmarks.md#40-p01-变量留存)。

## 变量字段借用

```bash
cargo run --manifest-path ci/resource-bench/Cargo.toml --example fields --release --offline
cargo run --manifest-path ci/resource-bench/Cargo.toml --example fields --release --offline --features alloc
cargo run --manifest-path ci/resource-bench/Cargo.toml --example fields --offline --features alloc,serde_json/arbitrary_precision,serde_json/preserve_order
```

[样本](../ci/resource-bench/examples/fields.rs)用一条订单和 1 或 48 个变量，条件按顺序检查 `exists(v0) && …`。`field` 分别读取同一 64 KiB 字符串，`alias` 让其余变量直接引用 `v0`，`nested` 通过额外声明的 `root = o.data` 读取同一字段，`payload` 从静态配置中读取。`list` 读取含 1,024 个 64 字节字符串的数组，`scalar` 读取整数，`skip` 用 `true ||` 跳过变量。

每组预热 3 次，报告 15 次完整执行的中位数。计入命中检查与决策释放，排除编译和事实构造。默认报告纳秒，`alloc` 报告分配次数和相对起点的峰值存活字节。第三条命令单独复测调试构建和高精度保序组合。对照旧版时，将同一份 `fields.rs` 复制到 `3bd9712` 的独立检出目录，使用相同工具链和依赖版本，分开构建。见[测量记录](history/benchmarks.md#36-p11-变量字段借用)。

## 命中身份计费

```bash
cargo run --manifest-path ci/resource-bench/Cargo.toml --example identity --release --offline
cargo run --manifest-path ci/resource-bench/Cargo.toml --example identity --release --offline --features alloc
```

[宿主样本](../ci/resource-bench/examples/identity.rs)每组只编译一次，给同一条事实按逆序设置不同绑定名。`reject` 使用 256 KiB 的 ID 和 256 字节的决策上限。`accept` 用 12 字节 ID 和 1 MiB 上限，核对成功返回的绑定数。两组都测 1、16、128 个绑定。`command/16` 的上限为 `16 × (262144 + 64) + 256` 字节，允许命中记录通过，拒绝随后携带相同身份的命令。拒绝场景核对限额、规则和动作位置。

每组预热两次，再执行九次取中位数。每次在测量前准备好输入，测量包含校验、匹配、计费和结果释放。默认报告纳秒。`alloc` 构建分别报告分配调用次数和相对起点的存活分配峰值（字节）。在命令末尾追加 `-- reject/128` 可单独执行一组。macOS 上测进程峰值 RSS 时，先构建不带 `alloc` 的版本，再执行 `/usr/bin/time -l ci/resource-bench/target/release/examples/identity reject/128`。若自定义 Cargo 输出目录，使用实际产物路径。见[测量记录](history/benchmarks.md#32-p13-命中身份计费)。

## 观察事件规则 ID

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example collector
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example collector --features alloc
```

[宿主样本](../ci/resource-bench/examples/collector.rs)标签依次表示执行方式、规则 ID 字节数、命中数和每个命中的动作数。`silent` 使用普通执行，`collect` 使用内置收集器。规则 ID 为 8 或 65,536 字节。一次选中 512 个命中时设置 16 字节的决策上限，所有命中都应通知，第一条记录计费失败。单次命中执行 512 次赋值时使用默认限额，并检查成功动作数。另有短 ID、单命中、单动作对照。

每组在编译和准备输入之后开始测量，包含执行、结果和事件数量检查及释放。预热 2 次，再取 9 次中位数。默认构建报告纳秒，`alloc` 另测分配次数（含重新分配）和新增存活堆峰值字节。比较旧版时，将同一宿主样本复制到对应检出的 `ci/resource-bench/examples/` 目录，两份代码使用相同依赖版本和独立构建目录。见[测量记录](history/benchmarks.md#45-p01-观察事件规则-id)。

## 空事件构造

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example events
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example events --features alloc
```

[宿主样本](../ci/resource-bench/examples/events.rs)每行依次给出场景、绑定数、事件数和名称字节数。同一条事实绑定 1 或 128 次，只产生一个选中命中。`Omitted` 省略 `payload`，`Empty` 使用 `{}`，`Field` 渲染 `{{x0.qty}}`。零事件用作对照。长名称组含 16 条 64 KiB 名称的事件。拒绝组只发一条，决策上限 16 KiB，`Quota` 同时设置零个事件名额，`Bytes` 保留默认名额。两者均检查首错资源和动作下标。

每组预热 4 次，取 21 次完整执行的中位数。编译和事实构造在测量外，计入输入校验、匹配、动作、结果计量、断言和释放。默认报告纳秒，`alloc` 单独报告分配调用次数（含重新分配）和相对起点新增的存活堆峰值字节。高精度保序对照将特性设为 `serde_json/arbitrary_precision,serde_json/preserve_order`，分配测试再加 `,alloc`。见[分项与版本对照](history/benchmarks.md#47-p32-空事件构造)。

## 动作值复制

```bash
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example actions
cargo run --release --manifest-path ci/resource-bench/Cargo.toml --example actions --features alloc
```

[动作样本](../ci/resource-bench/examples/actions.rs)每次执行一个命中和一个动作。`assign` 写入 `i.dest`，`event` 和 `command` 将 `i.src` 放入 `payload.value` 或 `args.value`，`text` 插值 `x={{i.src}}`，`list` 渲染 `{{[i.src,i.src]}}`。每行的后一段标明输入和预算。

| 样本后缀 | 输入 | 决策字节上限与预期 |
|---|---|---|
| `small` | 数字 42 | 1 KiB，成功 |
| `text/ok`、`rows/ok` | 256 KiB ASCII 文本，或 512 个 `{"id":i,"data":[i]}` | 4 MiB，成功 |
| `text/reject`、`rows/reject` | 同上 | 1 KiB，更新记录或模板字段超限 |
| `final` | 256 KiB 文本 | 300,000 字节，动作成功后完整决策超限 |
| `target` | 256 KiB 文本 | 1 KiB，`i.missing.dest` 的父对象缺失，先报目标错误 |

每组预热 5 次，取 31 次中位数。编译和准备输入在计量外，计入完整执行、检查结果和释放。默认输出纳秒，`alloc` 单独输出分配次数和相对起点新增的存活堆峰值字节。高精度保序模式使用 `--features serde_json/arbitrary_precision,serde_json/preserve_order`，分配测试再加 `,alloc`。见[新旧版本配对结果](history/benchmarks.md#52-p32-动作值复制)。

## 命令绑定复用

```bash
cargo test --release -p halo-rules --lib runtime::bindings::refs::cost::resolve -- --exact --nocapture
cargo run --release --locked --manifest-path ci/resource-bench/Cargo.toml --example commands
cargo run --release --locked --manifest-path ci/resource-bench/Cargo.toml --example commands --features alloc
```

[单次构造测量](../src/runtime/bindings/refs/cost.rs)在计时前准备计划、事实和命中。每批构造并释放 256 次绑定引用，包含句柄解析、按名称排序及条数校验。单绑定走内联路径。预热 3 批，取随后 31 批的中位数。每行依次给出 `refs`、绑定数、每批次数和整批纳秒数。

[宿主样本](../ci/resource-bench/examples/commands.rs)让同一条事实生成一个命中，用 `(i × 37) % 绑定数` 打乱别名顺序。每行标签为 `场景/绑定数/命令数`。`none` 没有动作，`empty` 省略参数，`read` 每条命令读取 `x0.qty`。绑定数为 1、16、128、512，命令数为 0、1、16，128 个绑定时加测 64 条命令。

每组预热 3 次，取随后 15 次的中位数。编译和输入构造在计时外，执行包含输入校验、匹配、动作、完整决策计量、条数断言和结果释放。默认报告纳秒，`alloc` 另测分配调用次数（含重新分配）和相对起点新增的存活堆峰值字节。比较两个版本时用同一份样本交替运行，分开测量分配和延迟。见[测量记录](history/benchmarks.md#44-p32-命令绑定复用)。

## Flow 变量窗口

```bash
cargo run --manifest-path ci/resource-bench/Cargo.toml --example vars --release --offline
```

[宿主样本](../ci/resource-bench/examples/vars.rs)按需构造两倍窗口宽度的输入，只轮询一次。组件挂起，已通过准入的项继续占用窗口。消息为 `Message::new(1)`，消息和缓冲上限都恰好容纳这一条。每个样本检查实际拉取数、组件启动数和拒绝原因。

变量键为 `k00000` 起的连续编号，值为重复的 `x`。紧凑表长为 `B` 字节、键数为 `N` 时，每个值长 `B / N - 12`，首个值再减一字节。构造与编码长度校验样本在测量前释放。测量从创建批次流开始，包含惰性构造、窗口预取、准入及首次轮询。`alloc.peak_bytes` 记录相对起点的峰值存活分配，不含分配器额外开销。它不能推算进程 RSS。见[测量记录](history/benchmarks.md#23-p12-flow-变量窗口)。

## Flow 消息计费

```bash
manifest=ci/resource-bench/Cargo.toml
cargo run --manifest-path "$manifest" --release --example message
cargo run --manifest-path "$manifest" --release --example message --features alloc
```

[宿主样本](../ci/resource-bench/examples/message.rs)的输出行依次标明组件行为、整条消息编码字节数、扇出数和并发宽度。`pass` 让入口向各分支发送同一条消息，各分支原样转发至终点，终点逐条完成。`rebuild` 让每个分支先取出两部分，再用原值构造新消息。节点均立即返回，测量不含业务 I/O。

消息用 128、4,096 或 32,768 个零构造。四分之三放在 payload 数组，四分之一放在 `metadata.tags` 数组。每条消息的上限恰好等于编码长度，缓冲上限恰好等于扇出数乘以编码长度。预热 3 次，再取 21 次运行的中位数。在计时前编译图和复制未测量的输入。测量包括准入、调度、扇出复制、暂存、计费、步数与完成数校验和释放输出。

默认构建记录耗时（ns）。开启 `alloc` 的独立构建记录分配与重新分配次数及相对起点的峰值存活分配（字节），无法据此推断进程 RSS。对照时分别保存两版相同构建参数的二进制，交替调整运行先后顺序，详见[实测数据](history/benchmarks.md#25-p32-flow-消息计费)。

## Flow 并发暂存

```bash
manifest=ci/resource-bench/Cargo.toml
cargo run --manifest-path "$manifest" --release --example stage
cargo run --manifest-path "$manifest" --release --example stage --features alloc
```

[宿主样本](../ci/resource-bench/examples/stage.rs)把一条输入扇出给 8 个并发节点。默认每个节点返回 32 条 `Emit` 消息，`payload` 和 `metadata.tags` 分别为含 192 和 64 个零的数组。默认暂存上限为一份 32 条回复的一半。

| 样本 | 变化与预期 |
|---|---|
| `complete` | 每路返回一个含 8,192 个零的数组，上限恰好容纳一条完整消息 |
| `peers` | 默认配置，第一份回复已超限，余下 7 份仍贡献诊断总数 |
| `batch` | 第一路一次发出 256 条，其余各完成一条标量消息 |
| `text`、`small` | 每路 32 条 4 KiB 纯文本或 512 条整数消息，上限均为一路的一半 |
| `warm` | 预检默认消息后复制，已有长度仍逐条计费 |
| `invalid` | 在 `batch` 第一路追加第 257 条消息，128 层数组使整份回复无效，返回单条深度错误 |
| `late`、`fit` | 上限分别比 256 条消息的总量少 1 字节或恰好相等，后者分发并完成全部消息 |

计时前编译图、准备输入和所有回复。计时包括 `run_with`、从宿主槽位移出回复、调度、计量、结果检查和释放。计时后核对所有槽位已取空。失败检查错误码、节点、步号和完整诊断，成功检查步数和完成数。预热 2 次，随后取 15 次的中位样本。默认输出纳秒，开启 `alloc` 时输出分配与重新分配次数、相对开始时的峰值新增存活字节。组件生成回复的开销和原有消息占用不计入窗口。见[并发暂存对照](history/benchmarks.md#30-p32-flow-并发暂存)。

## Flow 共享路由

```bash
manifest=ci/resource-bench/Cargo.toml
for stage in build preview run; do
  for width in 1 64 512; do
    cargo run --release --manifest-path "$manifest" --example routes -- "$stage" 512 "$width"
    cargo run --release --manifest-path "$manifest" --example routes --features alloc -- "$stage" 512 "$width"
  done
done
```

[路由样本](../ci/resource-bench/examples/routes.rs)的三个参数依次为阶段、节点数和每个处理器的声明数。所有节点复用一个 `bind` 处理器，只有 `route0` 连向链中的下一节点，最后一次发出该路由时产生未处理完成记录。另用 `1 1`、`16 4` 检查小图。

- `build` 从文本构建计划，`preview` 从同一文本和注册表生成静态预览。输入与注册表提前准备，窗口包含共享索引的构建。每次新进程只测一次。
- `run` 在准备好的计划上预热一次，测量第二次运行，包含消息构造。此时注册表已释放。
- 输出前四列为阶段、节点数、声明数、定义的 UTF-8 字节数。默认版本最后一列为纳秒。`alloc` 版本最后三列为分配调用数（含重分配）、新增堆峰值字节和结果仍存活时的净新增堆字节。结果断言和释放在窗口外。

测量 RSS 时直接启动构建好的 release 二进制，单独记录子进程的资源使用，避开 Cargo 编译进程。见[新旧对照](history/benchmarks.md#56-p31-flow-共享路由)。

## Flow 长序列回归

[`soak` 集成测试](../flows/tests/soak/main.rs)从宿主侧调用公开接口。工作区测试默认执行四个场景，每个场景 1,024 轮。需要长时间运行时，设置正整数 `FLOW_SOAK_ROUNDS`。该值只影响本测试目标。依赖已缓存时可离线复跑。

```bash
cargo test -p halo-flows --test soak --offline
FLOW_SOAK_ROUNDS=1000000 cargo test -p halo-flows --release --test soak --offline -- --test-threads=1
```

| 场景 | 每轮检查 |
|---|---|
| [重复执行](../flows/tests/soak/repeat.rs) | 串行和双分支并发交替。汇聚收到部分输入后触发错误，随后复用同一 Runner，核对本次变量、元数据、汇聚顺序和计数 |
| [取消恢复](../flows/tests/soak/cancel.rs) | 在组件等待时重复取消，仅唤醒一次。旧令牌仍拒绝执行，换新令牌后同一 Runner 成功 |
| [丢弃批次](../flows/tests/soak/cancel.rs) | 持续复用同一令牌，每批挂起四个任务后丢弃流，检查任务和唤醒器引用回到基线。最后取消，确认已丢弃的任务没有再被唤醒 |
| [版本切换](../flows/tests/soak/switch.rs) | 暂停旧批次的第一项，第二项尚未取出。验证构建失败后仍能服务，切换成功后新请求使用新规则，旧批次两项仍使用旧规则。交替覆盖缓存淘汰与主动清空，排空并释放旧句柄后检查绑定引擎的弱引用失效 |

测试通过显式轮询和事件控制执行顺序。断言针对被跟踪的对象、等待任务和缓存记账。分配量和进程 RSS 另用[资源测量](#资源测量)评估。

## 负载与故障演练

[宿主负载工具](load.md)分别检查宽关联、计划冷启动与热缓存、突发准入、慢依赖恢复和版本回滚。它使用独立的 release 进程测量请求 p99、场景峰值 RSS、积压、拒绝率和内存写入次数。默认使用合成订单，可替换成脱敏分布并按宿主阈值判断。见[三轮测量](history/benchmarks.md#54-p21-宿主负载与故障演练)。

## 资源测量

在 macOS 或 Linux 上使用独立的[宿主工程](../ci/resource-bench)。以下命令使用默认构建目录，自定义目标目录时给脚本传入 `--binary` 指定可执行文件。

```bash
cargo build --manifest-path ci/resource-bench/Cargo.toml --release
python3 ci/resource_measure.py
```

每组预热 2 次，采集 24 个样本。规则每次构造并执行 256 个事实，Flow 每批 32 条消息，并发宽度 8，组件的协作轮次由消息 ID 决定。引擎和图在测量前构建，样本包含宿主输入构造与执行。脚本直接启动已构建的二进制，子进程 RSS 不含 Cargo 编译过程。

### 同机配对对照

在变更前后各运行一次以下构建命令，分别把 `label` 设为 `before` 和 `after`。两个版本使用相同的工具链、锁文件和宿主负载。把二进制保存在同一目录，测量期间暂停其他构建与基准。

```bash
label=before
export CARGO_TARGET_DIR="$PWD/target/perf"
cargo build --manifest-path ci/resource-bench/Cargo.toml --locked --release --offline
cp "$CARGO_TARGET_DIR/release/resource-bench" "$CARGO_TARGET_DIR/$label"
```

从根目录运行下列脚本。每一对交替改变先后顺序。每个二进制都由独立的 Python 进程启动，使子进程 RSS 只覆盖本次报告。脚本按字段取中位数，保留原始报告供复查。

```bash
python3 - target/perf <<'COMPARE'
import json, subprocess, sys
from pathlib import Path
from statistics import median

directory = Path(sys.argv[1])

def measure(label):
    command = [sys.executable, "ci/resource_measure.py", "--binary", str(directory / label)]
    return json.loads(subprocess.check_output(command))

def metrics(report):
    values = {"rss": report["host"]["rss_peak_bytes"]}
    for run in report["runs"]:
        for group in ("alloc", "latency_ns"):
            for key, value in run[group].items():
                values[run["name"] + "." + key] = value
    return values

def config(r):
    runs = sorted((run["name"], run["samples"], run["workload"]) for run in r["runs"])
    return r["schema"], r["tool"], r["measure"], r["host"]["os"], r["host"]["arch"], runs

labels = ["before", "after"]
pairs = [{k: measure(k) for k in (labels if i % 2 == 0 else labels[::-1])} for i in range(31)]
(directory / "pairs.json").write_text(json.dumps(pairs, indent=2) + "\n")
baseline = pairs[0]["before"]
if any(config(report) != config(baseline) for pair in pairs for report in pair.values()):
    raise ValueError("workload or host changed")
for key in metrics(baseline):
    print(key, *(median(metrics(pair[k])[key] for pair in pairs) for k in labels))
COMPARE
```

核对原始报告的 `measure`、`workload`、平台、工具和格式版本一致后再比较。`calls` 包含重新分配，除以 `samples` 得每次执行或每批的平均调用次数。`peak_bytes` 为测量窗口内活跃堆字节相对预热结束时的最大增量，不除以样本数。分位数取每份报告内的排序值，再跨报告取中位数。另用不带分配计数器的 Criterion 复查延迟，见[配对实测](history/benchmarks.md#20-p33-执行分配与延迟)。

## 观测格式

[宿主报告](../ci/resource_measure.py)使用 `halo-space.resource.v1`。以下零值用于展示字段布局，实际数字随机器和负载变化。

```json
{
  "schema": "halo-space.resource.v1",
  "tool": "halo-space-resource-bench-v1",
  "measure": {
    "profile": "release",
    "clock": "monotonic_ns",
    "warmups": 2,
    "samples": 24
  },
  "runs": [
    {
      "name": "rule",
      "samples": 24,
      "workload": {"unit": "facts", "items": 256, "width": 1},
      "latency_ns": {"p50": 0, "p95": 0, "p99": 0},
      "alloc": {"calls": 0, "frees": 0, "peak_bytes": 0}
    },
    {
      "name": "flow",
      "samples": 24,
      "workload": {"unit": "messages", "items": 32, "width": 8},
      "latency_ns": {"p50": 0, "p95": 0, "p99": 0},
      "alloc": {"calls": 0, "frees": 0, "peak_bytes": 0}
    }
  ],
  "host": {
    "os": "Darwin",
    "arch": "arm64",
    "rss_peak_bytes": 0,
    "binary": ".../resource-bench"
  }
}
```

`measure` 固定测量配置，`runs[].workload` 说明输入规模，`latency_ns` 只表示已记录样本的
分位数，`alloc` 记录局部分配器的调用、释放和峰值分配字节。`host.rss_peak_bytes` 是
Python 宿主读取的子进程峰值 RSS，不属于规则或 Flow 运行时的分配统计。

`ci/resource_measure.py` 会在加入 `host` 前检查信封版本、必填字段、整数范围、样本数和分位数
顺序。缺字段或类型错误时返回非零状态，不输出部分报告。宿主可以保存完整信封并自行增加
采集时间、服务版本、实例或告警字段，这些字段不进入框架 API，也不设跨机器绝对阈值。
