# 发布与接入

## 版本迁移

本次发布 `halo-rules 0.8.0` 和 `halo-flows 0.6.0`。从 0.7.0 和 0.5.0 升级时，请同步更新构建调用、限制配置和类型导入。新版本提供批量预检与[跨进程错误信封](error-contract.md)，执行开销对照见[性能记录](history/benchmarks.md#20-p33-执行分配与延迟)。

移除实验特性 `internal-bench`、隐藏模块 `rules::benchmark` 和专用基准 `orders`、`lifecycle`。使用过这些入口的内部工程需删除相应特性和调用，没有兼容别名。此次移除不改变普通规则执行、Flow 接口或 JSON 格式。旧基准见[实验记录](history/benchmarks.md#16-p5-批量执行与增量匹配)。

### 规则接入迁移

`Engine::build` 同时接受 JSON 文本和拥有所有权的 `serde_json::Value`。单独校验、显式限制和缓存由 `Compiler` 负责。

| 0.7.0 调用 | 0.8.0 调用 |
|---|---|
| `Engine::from_json(source)` 或 `Engine::from_value(source)` | `Engine::build(source)` |
| `Engine::validate(source)` 或 `Engine::validate_value(source)` | `Compiler::new().validate(source)` |
| `Engine::from_json_with_limits(source, limits)` 或 `Engine::from_value_with_limits(source, limits)` | `Compiler::with_limits(limits).compile(source)` |
| `Engine::from_json_cached(source, &cache)` | `Compiler::new().compile_cached(source, &cache)` |
| `Engine::from_json_cached_with_limits(source, &cache, limits)` | `Compiler::with_limits(limits).compile_cached(source, &cache)` |
| `compiler.validate_value(value)` 或 `compiler.compile_value(value)` | `compiler.validate(value)` 或 `compiler.compile(value)` |

同一份配置可复用一个 `Compiler`。注册任意宿主函数后，缓存编译会跳过缓存读写。规则 JSON 格式不变。

输入检查收紧了三处边界。规则文本解析后的紧凑编码也计入 `max_rule_bytes`。开启高精度 JSON 时，超出有限浮点范围的十进制表达式字面量会在编译时失败。Flow 预检会拒绝首条消息已超过 `max_buffer_bytes` 的请求。详见[输入预检](api.md#输入预检)和[表达式](expression-language.md)。

### Flow 接入迁移

`Runner` 是持有已编译图的可复用句柄。`Plan` 已成为内部类型。示例见 [Flow 快速开始](../flows/README.md#quick-start)。

| 0.5.0 调用 | 0.6.0 调用 |
|---|---|
| `Runner::new(Plan::from_json(graph, &registry)?)` 或同样使用 `Plan::from_value` | `Runner::build(graph, &registry)?` |
| 先传入图与限制创建计划，再包装成 Runner | `Runner::build_with(graph, &registry, limits)?` |
| `plan.id()` | `runner.id()` |
| `runner.run_with(vars, message)` | `runner.run((vars, message))` |
| `runner.run_with_options(vars, message, options)` | `runner.run_with((vars, message), options)` |
| `runner.explain(vars, message, options)` | `runner.explain((vars, message), options)` |
| `runner.batch_with(pairs, options)` | `runner.batch(pairs, options)` |

没有业务变量时直接传入 `message`。旧版的业务变量 `Context` 改为 `Vars`。`Registry::bind` 保留异步处理器路径，`Registry::register` 可以直接传配置构造函数或已有的工厂对象。图定义与消息的 JSON 格式不变。以上 Rust 接口按新签名迁移，不提供旧入口别名。

### 公开路径迁移

以下 Rust 入口没有保留旧名别名。图定义、决策、消息和错误信封的 JSON 字段保持不变。

| 原路径或调用 | 当前入口 |
|---|---|
| 两个库的 `error::Error`、`limits::Limits`、`observer::Observer` | 分别从 crate 根导入 `Error`、`Limits`、`Observer` |
| `rules::fact::Fact`、`flows::run::Runner` | `rules::Fact`、`flows::Runner` |
| `rules::Collector`、`rules::TracingObserver` | `rules::observer::Collector`、`rules::observer::Tracing`（需要 `tracing` 特性） |
| `rules::json::parse(text)` | `rules::json::decode(text, max_bytes)`，错误类型改为 `rules::Error` |
| `flows::Context::from_variables(map)` | `flows::Vars::from(map)`，JSON 中保留 `variables` 字段 |
| `flows::flow::Context`、`flows::BoxFuture` | `flows::flow::Node`、`flows::flow::BoxFuture` |
| `node.context()` | `node.vars()` |
| `node.node_id()` | `node.id()` |
| `node.get(key)`、`node.variables()` | `node.vars().get(key)`、`node.vars().values()` |
| `output.steps()` | `output.stats().steps` |
| `*rule_error.code()` | `rule_error.code()`，两个库的错误和快照均按值返回各自的 `error::Code` |
| `Error::with_location`、`Error::with_rule_id` | 规则引擎负责标注阶段和规则 ID。自定义 `fact::Input` 可用 `Error::new(...).with_path(...)` 提供输入字段路径 |

[外部消费测试](../ci/consumer/tests/surface.rs)覆盖自定义组件和观察器，[错误契约测试](../ci/consumer/tests/api.rs)覆盖输入字段路径、阶段和嵌套错误码。

### 限制配置迁移

两个库都移除了 `Limits` 的平铺字段，默认数值不变。原配置按[字段归属](api.md#限制配置)移入 `compile` 和 `run`。例如 `limits.max_rules` 改为 `limits.compile.max_rules`，`limits.max_facts` 改为 `limits.run.max_facts`，`limits.max_steps` 改为 `limits.run.max_steps`。`Engine::limits()` 与 `Runner::limits()` 只返回各自的 `limits::Run`。

原来设置过 `max_calls`、`max_call_bytes` 或 `max_args_bytes` 的宿主，若要维持两阶段相同的上限，需在两组中分别赋值。运行时函数返回值的深度现在只受 `run.max_value_depth` 限制。原先依赖较小 `max_expression_depth` 的宿主需显式调整运行深度，调整后也会约束其他运行时值。函数返回值超深时，预算名为 `function result depth`。

## 包与依赖

| Cargo 包 | Rust 库 | 发布版本 | 使用范围 |
|---|---|---|---|
| `halo-rules` | `rules` | [0.8.0](https://crates.io/crates/halo-rules/0.8.0) | 单独执行规则、生成决策和命令 |
| `halo-flows` | `flows` | [0.6.0](https://crates.io/crates/halo-flows/0.6.0) | 调度宿主提供的异步组件，可注册 `decision` 执行规则 |

上表与两份 README 的注册表示例一致，接口见[公开 API](api.md)。Flow 在工作区依赖本地规则库，打包后使用 `halo-rules = "0.8.0"`。两个包分别包含源码、示例、测试、基准和 README。

- [能力矩阵](capabilities.md)说明可用功能与宿主职责。
- [计划生命周期](plan-lifecycle.md)说明切换、失效和旧请求排空。
- [已发布版本迁移记录](history/migrations.md)保留旧版 Rust 和 JSON 字段的变化。

## Rust 版本

两个包声明的最低版本均为 Rust 1.97.0，开发工具链为 stable。[CI](../.github/workflows/rust.yml) 从两份清单读取 `rust-version`，按数字选择较高者。最低版本任务核对实际编译器版本，先运行本地外部契约，再运行工作区全部目标和特性。stable 任务独立运行。

本机已有对应工具链时，可在仓库根目录复现。以下命令仅为当前进程选择工具链。

```bash
minimum=$(python3 ci/check.py minimum)
RUSTUP_TOOLCHAIN="$minimum" python3 ci/check.py local --output target/contract-minimum.json
RUSTUP_TOOLCHAIN="$minimum" cargo test --workspace --all-targets --all-features
```

## 独立工程验证

[统一入口](../ci/check.py) 使用 Python 3.12 及以上版本和标准库。日常 CI 在 stable 下执行以下检查。依赖均已缓存时，可给校验命令追加 `--offline`。

```bash
python3 -m unittest discover -s ci -p '*_test.py'
python3 ci/check.py local --matrix --output target/contract-local.json
python3 ci/check.py published
python3 ci/check.py package --output target/contract-package.json
```

| 命令 | 依赖来源 | 覆盖范围 |
| --- | --- | --- |
| `local` | 当前源码 | 独立客户端和三组契约。`--matrix` 额外验证默认、`ordered`、`precision`，全特性组合只跑一次 |
| `package` | 本次生成的两个归档 | 归档内容、两个包内 README 示例、独立客户端和三组契约 |
| `published` | 两份 README 各自锁定的 crates.io 版本 | [规则](../README.md#quick-start)和 [Flow](../flows/README.md#quick-start) 的已发布示例、来源与校验和 |
| `registry` | 两份清单声明的精确 crates.io 版本 | 发布后的独立客户端和三组契约，缺包、解析失败或接口不符均失败 |

`local`、`package` 和 `registry` 共用[消费工程](../ci/consumer/Cargo.toml)。`halo-space.contract.v1` 记录来源、包版本、声明和实际 Rust 版本，以及全特性下公开 API、JSON 字段和错误信封的通过数。每组至少运行一项测试。`--output` 会先移除指定位置的旧报告，全部检查通过后再写入。

### 构建隔离

[候选包检查](../ci/package.py)每次创建临时目录。打包与消费端分别设置 Cargo 的产物目录和中间构建目录，覆盖继承的 `CARGO_TARGET_DIR`、`CARGO_BUILD_TARGET_DIR` 和 `CARGO_BUILD_BUILD_DIR`。进程退出时清理临时目录，工作区原有 `target` 保留。直接执行 `cargo package` 可能把同版本归档构建的库写到工作区，日常验证请使用 `package` 入口。

解包后逐文件核对原清单、源码、示例、测试、基准和 README。Flow 示例和完整契约客户端通过 `[patch.crates-io]` 指向本次解包的规则库。Cargo 元数据和锁文件必须同时符合所选来源及版本。[回归测试](../ci/package_test.py)在同一版本下更换源码并连续打包，检查已有归档、库和依赖文件，最后用 `rustc --extern` 直接链接原库。

发布预演可另用 `cargo publish --workspace --dry-run` 检查依赖顺序。手动预演同样应把 `CARGO_TARGET_DIR` 和 `CARGO_BUILD_BUILD_DIR` 设置到新建的临时目录。

## 版本规则

所有包使用 `major.minor.patch` 三段版本。当前项目保持 `0.x.y`，修复增加 patch 位，新能力增加 minor 位。发布前同步更新根包、Flow 包、README 和接入工程中的版本。

## 正式发布顺序

验证 `local` 和 `package` 后，先发布 `halo-rules`，等注册表可解析后再发布依赖它的 `halo-flows`。两份 README 的注册表依赖和 `Run from crates.io` 示例应与对应的已发布版本保持一致。

两个版本都可解析后执行以下命令。GitHub Release 发布事件和手动触发 Rust 工作流都会单独运行 `registry`。仅向 crates.io 上传时需手动触发或在本地执行。README 示例通过不能替代精确版本契约。

```bash
python3 ci/check.py published
python3 ci/check.py registry --output target/contract-registry.json
```

[Flow 快速入门](../flows/README.md#quick-start)演示简单函数注册。按节点校验配置、初始化资源时使用[组件构造函数示例](../flows/examples/pipeline.rs)。
