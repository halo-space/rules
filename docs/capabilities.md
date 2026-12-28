# 能力矩阵

本页维护工作区的能力范围。实现见[运行时架构](runtime-architecture.md)，接入和发布信息见[发布与接入](release.md)。

下表列出当前工作区接口。从旧版本升级时的入口变化见[迁移说明](release.md#版本迁移)。

## 当前支持

| 能力 | 所属 | 公开入口 | 边界 |
| --- | --- | --- | --- |
| JSON 定义准入 | 两个库 | `json::decode`、`Engine::build`、`Compiler::compile`、`Runner::build` | [借用原文](api.md#json-文本准入)先检查字节再解析。已有值共用结构、紧凑字节检查与排序 |
| JSON 发送检查 | `halo-rules` | `json::encode` | 借用规则、Flow 或宿主记录，按[完整信封](api.md#json-信封深度)限制深度和紧凑字节数，宿主负责收发 |
| 规则校验、检查和计划查看 | `halo-rules` | `Compiler::validate`、`Engine::check`、`Engine::inspect` | [规则预检](api.md#规则输入)可借用单条事实或整组切片，不执行规则动作 |
| 字段与类型检查 | `halo-rules` | `Compiler::with_fields`、`inspect::Fields`、`inspect::Type` | [按事实类型选择启用](api.md#规则字段检查)。编译时识别未知路径和已知类型冲突，宿主校验实际数据 |
| CSV 决策表 | 独立宿主工具 | [halo-table](../tools/table/README.md) | 用 [`Compiler::validate_target`](api.md#赋值目标预检) 检查赋值表头。每行生成一条规则，另存单元格映射。宿主负责导出工作表、审核与部署 |
| 规则测试 | 独立宿主工具 | [halo-cases](../tools/cases/README.md) | 按用例比较选中结果、更新、事件、命令及错误。三个命令统一[保留 JSON 大整数](../tools/cases/README.md#数字精度)。断言与对比共用[报告上限](../tools/cases/README.md#报告上限)。自定义函数使用固定替身，宿主负责真实业务验收 |
| 版本对比 | 独立宿主工具 | [halo-cases compare](../tools/cases/README.md#版本对比) | 对比命中、选择、动作顺序、输出、事实及错误。宿主负责冻结输入和外部结果、评审、发布及回滚 |
| 规则覆盖 | 独立宿主工具 | [halo-cases coverage](../tools/cases/README.md#规则覆盖) | 汇总触达、命中与执行，按模式定位缺口。按样例解释[规则遮蔽](../tools/cases/README.md#规则遮蔽)和胜出顺序。禁用声明与失败单列，宿主决定验收阈值 |
| 负载与故障演练 | 独立宿主工具 | [ci/load.py](load.md) | 检查宽关联、冷启动、并发准入、慢依赖恢复和版本回滚。宿主提供脱敏分布、服务目标和生产环境的真实写入核验 |
| 无状态规则执行 | `halo-rules` | `Engine::execute` | 每次执行独立创建 Memory 和预算 |
| policy、assign、event、invoke | `halo-rules` | Rule IR 和 `Decision` | invoke 只生成 `commands`，不执行副作用 |
| 规则批量执行和惰性预检 | `halo-rules` | `Engine::batch`、`Engine::check_batch` | 预检可逐项借用事实或切片，每项独立计费，结果按输入顺序返回 |
| 编译限制与计划缓存 | `halo-rules` | `Compiler::with_limits`、`Compiler::compile_cached` | 缓存只按编译配置区分，注册宿主函数或提供字段清单后跳过缓存 |
| 错误信封 | `halo-rules` | `Error::info` | 由宿主决定传输与记录方式 |
| 观察和解释 | `halo-rules` | `Observer`、`Engine::explain` | 详细链路交给宿主观察器或 `tracing` |
| Flow 限制 | `halo-flows` | `Runner::build_with`、`Runner::limits` | [编译与运行限制](api.md#限制配置)独立于规则节点，[变量](api.md#flow-变量字节)和[完整输出](api.md#flow-输出字节)按批次中的每项单独计量 |
| Flow 静态检查与预览 | `halo-flows` | `inspect::graph`、`inspect::graph_with` | [检查图结构和固定路由](api.md#flow-静态检查与预览)，不创建组件。工厂配置与动态路由由构建确认 |
| Flow DAG、组件注册和路由 | `halo-flows` | `Registry::bind`、`Registry::register`、`Runner::build` | 组件由宿主实现，默认串行 |
| Flow 预检、批量和有界并发 | `halo-flows` | `Runner::check`、`Runner::check_batch`、`Runner::batch`、`run::Input`、`run::View`、`run::Check`、`run::Options` | [单条与批量预检](api.md#flow-输入)均可借用消息和变量，批量逐项按需检查，执行窗口有界，结果按输入顺序返回 |
| Flow 截止时间与取消 | `halo-flows` | `run::Options`、`run::Cancellation`、`flow::Node` | [挂起时唤醒](error-contract.md#取消截止时间和批量)，宿主负责持续轮询、单次 I/O 超时与外部副作用 |
| 显式汇聚和 Decision 节点 | `halo-flows` | `join`、`decision::Factory` | 汇聚来源显式声明，规则错误保留 `source()` |
| Flow 观察、解释和错误信封 | `halo-flows` | `Observer`、`Runner::explain`、`Error::info` | 只记录运行事实，不推断重试或恢复 |

## 宿主负责

宿主根据公开结果和错误快照管理以下工作。

| 能力 | 宿主边界 |
| --- | --- |
| 持久化和状态恢复 | 保存规则版本、业务状态、消息和结果 |
| 重试、幂等和死信 | 根据 `error::Code`、业务键和投递协议编排 |
| 网络、消息、对象存储和数据库 | 组件、命令消费者和业务服务负责 I/O |
| Embedding、向量检索和文档解析 | 业务组件负责外部服务调用和数据格式转换 |
| 输入与进程资源 | 控制解码前的请求大小、变量键数、上游缓存、跨请求并发和实际内存 |
| 生产监控和资源观测 | 采集日志、指标、追踪、RSS 和分配数据。仓库提供宿主侧 [`resource_measure.py`](../ci/resource_measure.py) 及版本化观测信封 |
| Plan 发布、切换和排空 | 宿主持有版本、缓存失效和并发切换策略，遵循[生命周期契约](plan-lifecycle.md) |

## 已结束的实验

[增量匹配实验](history/incremental.md)已移除。执行入口统一使用扫描匹配，宿主负责保存和更新事实，每次提交完整输入。

## 当前未纳入核心

下列能力没有公开入口。

- 通用 DSL 解析器和内置决策表编译器，CSV 转换由独立工具处理
- 可视化编辑器和 Excel 导入器
- Stateful Memory、Rete 或完整 Truth Maintenance
- 隐式 Join、插件系统、热更新和复杂 action error policy
- 框架内重试、持久化、消息投递和生产监控协议

早期方案见[历史记录](README.md#历史记录)。后续工作以[问题清单](issues.md)为准。
