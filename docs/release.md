# 发布与接入

## 包与依赖

| Cargo 包 | Rust 库 | 候选版本 | 使用范围 |
|---|---|---|---|
| `halo-rules` | `rules` | `0.3.0` | 单独执行规则、生成决策和命令 |
| `halo-flows` | `flows` | `0.1.0` | 调度宿主提供的异步组件，可注册 `decision` 执行规则 |

Flow 使用 `rules::json::parse` 校验重复键，依赖 `halo-rules = "0.3"`。规则引擎可单独使用。只使用流程 API 的应用只需直接声明 Flow 依赖。

两份包都包含源码、示例、测试、基准、根 README 和 Cargo 生成的清单等文件。CI、OpenSpec 和内部文档留在仓库中。文档解析、Embedding、存储、重试和消息投递由宿主实现。

## 独立工程验证

在仓库根目录执行。脚本使用 Python 3.12 或更高版本和标准库。

```bash
cargo run --manifest-path ci/consumer/Cargo.toml
python3 ci/quickstart.py registry
cargo package --workspace
python3 ci/quickstart.py archives
cargo publish --workspace --dry-run
```

- 本地工程验证路径依赖及公开类型。
- 注册表检查使用[规则快速入门](../README.md#quick-start)中的依赖和 Rust 代码，核对独立工程锁文件中的注册表来源及校验和。当前固定为 `halo-rules 0.2.0`。
- 候选包检查在临时目录解压两个 `.crate`，逐个运行包内 README 的源码接入示例。仅在 Flow 的临时工程里用 `[patch.crates-io]` 将传递依赖指向解压后的规则包。锁文件必须解析到候选版本，且不能混入已发布的同名包。
- 发布预演检查两个包的构建和依赖顺序，不上传文件。

## 正式发布顺序

先发布 `halo-rules 0.3.0`，等注册表可解析后再发布 `halo-flows 0.1.0`。发布后更新两个 README 的注册表依赖示例，并从空工程验证新版本。

[Flow 快速入门](../flows/README.md#quick-start)演示简单函数注册。按节点校验配置、初始化资源时使用 [Factory 示例](../flows/examples/pipeline.rs)。
