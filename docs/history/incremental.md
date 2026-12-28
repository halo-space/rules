# 增量匹配实验记录

[增量匹配提案](../../openspec/changes/archive/2026-07-11-design-incremental-matching-m9/proposal.md)中替换扫描匹配器的计划已随[实验移除](../../openspec/changes/archive/2026-12-25-retire-incremental/proposal.md)撤销。以下内容保留移除前的设计、约束和阶段性测量结果，文中“当前”指当时的实现。
可查阅[历史源码](https://github.com/halo-space/rules/blob/c54135d0bf16abb81527659382c9a9603cf7a17f/src/runtime/incremental.rs)、[耗时与测量边界](benchmarks.md#16-p5-批量执行与增量匹配)和[现行匹配架构](../runtime-architecture.md#匹配模块)。

当前通过[订单回放](../../tests/replay.rs)校验公开执行行为。宿主每次提交完整的事实集合，更新、撤回和重插由测试数据模拟。

## M9.4 实验设计

`runtime/incremental.rs` 只在 crate unit tests 和内部 benchmark 中编译，当前支持一个或多个
`one / exists / not` Pattern，以及按源码顺序执行的 Alpha/Join predicate。Index 只保存
不可变的 rule-local path；State 保存 execution-owned Memory、FactHandle、candidate evaluation
和 quantified frontier。

只有 mode one 会把 handle 追加到 bound prefix。`exists/not` 使用
`rule index + Pattern position + ordered one-handle prefix` 标识独立 frontier，状态为 open cursor、
首个 witness 或首个 strict failure；witness 不进入后续 binding 或 Hit。纯 Alpha 量词共享候选
结果，Join 量词按 incoming prefix 独立推进。

insert 按 Fact type 和 Pattern position 路由。`exists` 在首个 witness 到达时激活下游；`not`
在空候选时生效，首个 witness 到达后让已有下游结果在下一次 snapshot 中不可达。witness 或
strict error 之后的候选保持未求值，避免暴露本应被短路的错误。连续的 leading `not` frontier
在 State 初始化时建立，因此空 Fact 集也保持扫描器语义。

snapshot 按扫描器的规则顺序和 Pattern 展开顺序结算 `max_visits`、
`max_bindings`、`max_hits`，然后复用现有 hit policy。ScanOracle 覆盖初始插入、后续插入、
迟到的前后 Pattern、量词激活/失效、重复类型、错误顺序和资源边界。

M9.4.6 在该 test-only 增量匹配器上增加稳定 handle revision、update/retract、反向依赖失效和
frontier rewind。当前 mutation 在修改 Memory 前移除旧 revision 依赖，再按稳定 handle 顺序
重放 live Facts，以确定性全量 settling 验证生命周期正确性。它仍不做节点共享、aggregate
live-state limits 或生产传播预算，也不回退到 scan。`Engine::execute` 继续使用现有 matcher；
当时仍需定义 live-state limits 和 mutation benchmark 才能评估生产切换。

M9.4.7 已为 evaluations、frontiers 和 reverse-dependency links 增加独立 aggregate 上限，
并以 checkpoint/rollback 保证构造及 lifecycle mutation 失败时不暴露部分状态。Criterion
baseline 显示当前全量重放增量匹配器在 1,000 个 order 时 cold load 约 3.02 秒、单次 mutation
约 85 毫秒，而 scan recompute 约 1.1 毫秒。因此该实现继续保持 test-only，下一阶段必须
先实现 affected-path localized propagation，再重新评估生产切换。

M9.4.8 已删除 whole-State clone 和共享 `rebuild()`：批量 cold load 每条 path 构建一次，
insert/update/retract 通过 Fact-type index 只替换受影响路径，并使用 Memory undo 和移动的
派生记录做精确回滚。1,000 Facts 的 cold load 降至约 82.5 毫秒，无关 Facts 扩大 10 倍时
mutation 基本稳定；但相关 Join path mutation 仍约 91-95 毫秒，下一步需要 path-local Join
lookup，生产仍使用 scan matcher。

M9.4.9 进一步把 evaluations、frontiers、Alpha results 和 reverse dependencies 改为每条
rule path 独立拥有。lifecycle checkpoint 直接移动选中的 path 容器，并通过 checked aggregate
usage 维护共享 live-state limits，不再从 State 级 map 中扫描和筛选记录。Memory update 也会在
移动旧 Fact 前检查 revision 是否可增长。固定相关 order path、将实际无关派生 paths 从 10 增加
到 100 时，quick benchmark 约从 5.45 毫秒变为 5.65 毫秒。随后在同一个 path ownership
边界内让 stage-local equality Join lookup 跨 lifecycle mutation 持久化，insert、update 和
retract 只维护变化 Fact 对应的 bucket。key shape 不兼容时 slot 关闭并回退有序候选扫描，
lookup、Memory 和 affected-path records 共享事务回滚。snapshot 和 lifecycle propagation
共用该候选选择语义，`max_visits` 统计实际 predicate candidate。当前基准显示相关 Join path
的派生记录重建仍占主导，生产 matcher 继续使用 scan。

M9.4.11 将 affected-path rebuild 的完整传播收敛到每条 path 的入口 Pattern。Pattern 位置 `0`
的候选只启动一次完整有序 walk，后续位置通过同一条 walk 生成 evaluation、frontier、依赖和
终端前缀，移除按每个 Pattern 位置重复启动的完整传播。连续 leading `not` 会先完成入口前沿，
再从仍 active 的下一个位置传播一次空前缀，保留空 Fact、量词短路、错误顺序、资源限制和
事务回滚语义。2026-12-01 quick benchmark 中，100 / 1,000 Facts 的 cold incremental 为
264 us / 2.46 ms，affected update 为 238 us / 2.29 ms，生产 matcher 仍保持 scan。

M9.4.12 让 lifecycle mutation 复用受影响 path 中未依赖变更 `FactHandle` 的派生状态。反向
依赖索引支持 evaluation 和 frontier 的精确移除，Alpha 结果按 candidate handle 单独失效。
update 会把变更 handle 重新路由到对应 Pattern，retract 会从受影响前缀的候选位置恢复传播，
insert 只扩展新 handle 相关的入口。对于同一 fact type 的其他前缀，只有 lookup 仍把变更
handle 选为候选时才回退 frontier。所有记录变化由 State-owned undo log 记录一次，失败时按
逆序恢复记录、依赖计数、usage、Memory 和 lookup bucket。测试覆盖 joined prefix、重复类型、
exists/not、strict error、资源限制和失败回滚。当前实现仍为 test-only。
