# 发布与接入

## 包与依赖

| Cargo 包 | Rust 库 | 发布版本 | 使用范围 |
|---|---|---|---|
| `halo-rules` | `rules` | [0.7.0](https://crates.io/crates/halo-rules/0.7.0) | 单独执行规则、生成决策和命令 |
| `halo-flows` | `flows` | [0.5.0](https://crates.io/crates/halo-flows/0.5.0) | 调度宿主提供的异步组件，可注册 `decision` 执行规则 |

两个包均从本次发布提交发布。Flow 依赖 `halo-rules = "0.7"`。规则引擎可单独使用。只使用流程 API 的应用只需直接声明 Flow 依赖。

直接构造 `Limits` 可用 `..Limits::default()` 补齐新增字段。默认规则节点用 `decision::register`，单独注册工厂时用 `decision::Factory::default()` 或 `decision::Factory::new(compiler)`。

升级到 0.4 时，删除 `Limits` 初始化中的 `max_evaluations`、`max_frontiers`、`max_dependencies`。它们只用于内部增量实验，公开扫描执行不受影响。计划缓存改用链式 LRU，容量和字节上限的语义不变。性能样本及限制见[实测结果](benchmarks.md#17-发布后复查)。

0.4 的 Event 新增必填 `rule_id`，JSON 对应 `ruleId`。宿主需更新手动构造的事件、旧事件数据和完整决策的字节预算。`Engine::explain` 的错误类型改为 `rules::explain::Failure`，通过 `failure.error` 读取装箱的原始错误，`failure.steps` 仅保留已到达的模式。`execute` 的错误类型不变。模板错误路径细化到字段和数组下标，表达式预算错误的 `location()` 标记预算名。

升级到 0.5 时，移除重复的 `rules::evaluate` 和 `rules::evaluate_with_limits`。使用
`Engine::from_json*` 或 `Engine::from_value*` 构建后调用 `execute`。

升级到 0.6 时，新增 `Engine::validate_value` 和 `Compiler::validate_value`，用于在不
保留引擎的情况下校验结构化 JSON 定义。

升级到 0.7 时，新增 `Engine::check` 和 `Engine::limits`，以及 `Runner::check` 和
`Runner::limits`。预检只处理执行开始前必然失败的事实、消息大小和初始 pending
限制，动态分支、汇聚、组件调用和输出限制仍在运行阶段检查。

Flow 0.4 可通过 `Options::with_observer` 观察节点与路由，通过 `Runner::explain` 获取调用步骤。汇聚错误的目标与输入来源可分别从 `node()`、`join()` 读取。[观察示例](../flows/examples/observe.rs)展示了如何取回底层规则错误。

两份包都包含源码、示例、测试、基准、根 README 和 Cargo 生成的清单等文件。CI、OpenSpec 和内部文档留在仓库中。文档解析、Embedding、存储、重试和消息投递由宿主实现。

0.4 版已采用[六项公开命名变更](naming.md)，没有兼容别名。完整决策的命令数组使用 `commands`，策略筛选后的命中数使用 `stats.selected`。这两个字段均为必填项。升级前请同步调整宿主中的 Rust 导入、历史决策数据和 JSON 查询。规则定义和 Flow 的 `"facts"` 投影保持不变。

## Rust 版本

两个包声明的最低版本均为 Rust 1.97.0，开发工具链为 stable。本轮在 1.100.0 上运行工作区检查，同一消费工程也在 1.97.0 上通过验证。

[CI](../.github/workflows/rust.yml) 从两份清单读取 `rust-version`，选取能同时编译两个包的最低版本，单独运行消费工程。已具备对应工具链时，可以在仓库根目录复现，无需切换默认工具链。

```bash
cargo +1.97.0 run --manifest-path ci/consumer/Cargo.toml
cargo +1.97.0 test --manifest-path ci/consumer/Cargo.toml --all-features
```

## 独立工程验证

在仓库根目录执行。脚本使用 Python 3.12 或更高版本和标准库。

```bash
cargo run --manifest-path ci/consumer/Cargo.toml
python3 ci/quickstart.py registry
python3 ci/registry_contract.py --require
cargo package --workspace
python3 ci/quickstart.py archives
cargo publish --workspace --dry-run
```

- 本地工程验证路径依赖及公开类型。
- 注册表检查分别运行[规则快速入门](../README.md#quick-start)和 [Flow 快速入门](../flows/README.md#quick-start)，核对独立工程锁文件中的注册表来源及校验和。Flow 工程还会检查传递依赖 `halo-rules`。
- 候选包检查在临时目录解压两个 `.crate`，逐个运行包内 README 的源码接入示例。仅在 Flow 的临时工程里用 `[patch.crates-io]` 将传递依赖指向解压后的规则包。锁文件必须解析到工作区候选版本，且不能混入已发布的同名包。
- 发布预演检查两个包的构建和依赖顺序，不上传文件。

## 版本规则

所有包使用 `major.minor.patch` 三段版本。当前项目保持 `0.x.y`，修复增加 patch 位，新能力增加 minor 位。发布前同步更新根包、Flow 包、README 和接入工程中的版本。

## 正式发布顺序

发布前更新两个 README 的注册表依赖示例。先发布 `halo-rules`，等注册表可解析后再发布依赖它的 `halo-flows`。发布后执行 `python3 ci/quickstart.py registry`，从空工程验证两个包。

[Flow 快速入门](../flows/README.md#quick-start)演示简单函数注册。按节点校验配置、初始化资源时使用 [Factory 示例](../flows/examples/pipeline.rs)。
