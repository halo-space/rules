# 文档索引

接入前先确定依赖来源。使用 crates.io 时，按[规则示例](../README.md#from-cratesio)或 [Flow 示例](../flows/README.md#from-cratesio)中的精确版本运行。使用本地路径时，按[规则源码示例](../README.md#from-source)或 [Flow 源码示例](../flows/README.md#from-source)运行。从旧版升级时，先核对[迁移表](release.md#版本迁移)。

## 现行契约

以下文档面向当前工作区。维护时只在所属页面修改约定，其他页面引用相应章节。

| 要回答的问题 | 维护位置 |
|---|---|
| 哪些功能已实现，哪些工作由宿主承担 | [能力矩阵](capabilities.md) |
| Rust 入口、限制分组、预检和诊断如何选择 | [公开 API](api.md) |
| 规则定义、事实、命中策略和决策字段如何解释 | [规则 JSON](rule-ir-schema.md) |
| 表达式、缺失值、函数、模板和求值预算如何工作 | [表达式](expression-language.md) |
| 如何注册组件、定义图、路由、并发和汇聚 | [Flow 使用指南](../flows/README.md#structured-definitions) |
| 如何定位错误、传输错误快照、处理取消及重试 | [错误与控制](error-contract.md) |
| 如何替换活动版本、清空缓存、排空旧请求 | [计划生命周期](plan-lifecycle.md) |

## 实现与维护

| 任务 | 维护位置 |
|---|---|
| 理解内部模块、数据流和对象生命周期 | [运行时架构](runtime-architecture.md) |
| 运行基准和采集宿主资源报告 | [基准与资源测量](benchmarks.md) |
| 核对版本、迁移入口、打包和校验 | [发布与接入](release.md) |
| 查找可运行示例 | [规则示例](../examples/README.md)、[Flow 示例](../flows/README.md#examples) |
| 跟踪工作和验收证据 | [当前问题清单](issues.md) |
| 修改实现 | [工程规范](rust-guidelines.md)、[OpenSpec 现行要求](../openspec/specs) |

## 历史记录

以下材料保留当时的背景、编号和数据。历史提案不代表交付计划，旧接口和旧命令应按对应版本查阅。

- [早期设计](history/design.md)、[阶段计划](history/plan.md)、[未实现的决策表提案](history/table.md)
- [增量匹配实验](history/incremental.md)、[性能测量记录](history/benchmarks.md)
- [已发布版本迁移](history/migrations.md)、[历轮问题与验收](history/issues.md)、[OpenSpec 归档](../openspec/changes/archive)
