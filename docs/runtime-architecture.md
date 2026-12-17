# 运行时架构

## 1. 目标

运行时负责把符合 Rule IR 规范的 JSON 规则加载为 `Engine`，并在输入 facts 上执行规则。

第一阶段只支持 JSON Rule IR 输入，不实现 DSL、Decision Table、可视化编辑器输入。

核心链路：

```text
JSON Rule IR
  ↓ validate
Raw
  ↓ deserialize
Typed
  ↓ compile expressions
Compiled
  ↓ build execution plan
Plan
  ↓ wrap
Engine
  ↓ execute with facts
Decision
```

其中：

- JSON 是存储、传输、配置格式。
- 强类型结构和 Expression AST 是运行时格式。
- `Engine` 是对外入口，持有可复用的执行计划。
- `Plan` 是高频执行时复用的只读对象，可由调用方持有的 `Cache` 跨 Engine 共享。
- 链路追踪不在规则引擎中自研，关键阶段通过 `Observer` 回调交给宿主；启用
  `tracing` feature 时使用 `TracingObserver` 适配器。

对外主 API：

```rust
let decision = Engine::from_json(rule_json)?.execute(facts)?;
```

重复加载同一规则定义时显式使用缓存：

```rust
let cache = Cache::new(128)?;
let decision = Engine::from_json_cached(rule_json, &cache)?.execute(facts)?;
```

## 2. 分层

```text
┌──────────────────────────────────────────┐
│ Input Layer                               │
│ - JSON Rule IR                            │
│ - Facts                                   │
└───────────────────┬──────────────────────┘
                    │
                    ▼
┌──────────────────────────────────────────┐
│ Compile Layer                             │
│ - Schema validation                       │
│ - Deserialize                             │
│ - Expression parse                        │
│ - Rule validation                         │
│ - Plan build                              │
└───────────────────┬──────────────────────┘
                    │
                    ▼
┌──────────────────────────────────────────┐
│ Runtime Layer                             │
│ - Working Memory                          │
│ - Matcher                                 │
│ - Policy                                  │
│ - Executor                                │
└───────────────────┬──────────────────────┘
                    │
                    ▼
┌──────────────────────────────────────────┐
│ Decision Layer                            │
│ - Decision                                │
│ - Events                                  │
│ - Updated Facts                           │
└──────────────────────────────────────────┘
```

## 3. 关键结构

命名约定：如果项目、crate 或模块已经叫 `rules`，公共运行时类型避免重复携带 `Rule` 前缀。业务侧主要使用 `Engine`、`Fact`、`Decision`、`Error`，重复加载规则时可选用 `Cache`，需要调整资源边界时使用 `Limits`。`Raw`、`Typed`、`Compiled`、`Plan` 是内部阶段名，实体对象仍然可以叫 `Rule`、`Pattern`、`Action`。

### 3.1 Engine

Engine 是对外执行入口。

```rust
pub struct Engine {
    plan: Arc<Plan>,
    limits: Limits,
}

impl Engine {
    pub fn validate(input: impl AsRef<str>) -> Result<(), Error>;

    pub fn from_json(input: impl AsRef<str>) -> Result<Self, Error>;

    pub fn from_json_with_limits(
        input: impl AsRef<str>,
        limits: Limits,
    ) -> Result<Self, Error>;

    pub fn from_json_cached(
        input: impl AsRef<str>,
        cache: &Cache,
    ) -> Result<Self, Error>;

    pub fn from_json_cached_with_limits(
        input: impl AsRef<str>,
        cache: &Cache,
        limits: Limits,
    ) -> Result<Self, Error>;

    pub fn inspect(&self) -> inspect::Plan<'_>;

    pub fn explain(&self, facts: impl IntoFacts) -> Result<explain::Report<'_>, Error>;

    pub fn execute(&self, facts: impl IntoFacts) -> Result<Decision, Error>;
}
```

Engine 的职责：

- 从 JSON Rule IR 构建内部 `Plan`，或显式复用 Cache 中的 Plan。
- 持有只读 Plan。表达式只调用编译时确定的纯函数，invoke 只产生命令。
- 每次执行创建独立的 `Context` 和 `Memory`。
- 编译表达式和执行 Matcher 时应用有限资源预算；默认入口使用 `Limits::default()`。
- 返回业务可读的 `Decision`。

`Limits` 属于宿主运行配置，不属于 Canonical JSON Rule IR，也不写入 Plan。它同时约束
编译输入和一次执行的增长，包含 Rule JSON 字节数、规则/Pattern/Action/payload/vars 数量、
表达式解析预算、Fact 数量和大小、matcher 访问量、binding/hit 数量、增量运行时状态、
事件/命令/更新数量以及最终 Decision 字节数。

表达式限制逐表达式执行，覆盖 Pattern、vars、assign、event payload 和 invoke args。规则
聚合限制在表达式编译前检查，执行限制在构建 Memory、匹配和 action 输出时检查。

`max_facts` 和 `max_fact_bytes` 在构建 Memory 前限制一次输入；`max_visits` 跨本次执行的
全部规则累计 matcher 检查 candidate 和构建 Join lookup 的次数。`max_bindings` 限制单条
规则每个 Pattern 后的中间 binding 集合，`max_hits` 限制 Policy 之前所有规则的聚合 Hit。
`Stats.bindings` 累加各个已执行 Pattern 的输出数量，包括被后续条件淘汰的中间绑定。
`max_events`、`max_commands` 和 `max_updates` 分别限制动作输出的条数。引擎在追加匹配、事件、
命令和更新前累计检查 `max_decision_bytes`，动作结束后连同最终 Facts 和统计信息精确核对整个
Decision 的紧凑 JSON 大小。超限返回 `ResourceLimitExceeded`，不返回部分结果。

当前默认执行值为 `max_facts = 1_000_000`、`max_visits = 10_000_000`、
`max_bindings = 100_000`、`max_hits = 100_000`；宿主可以按部署资源显式覆盖。

### 3.2 Raw

Raw 是 JSON 反序列化后的原始结构。

特点：

- 字段和 Rule IR JSON 一一对应。
- 表达式仍然是字符串。
- action payload 仍然是模板结构。
- 主要用于 schema 校验和基础字段校验。

示意：

```text
Raw
  schema: schema::Version
  id: string
  policy: string
  rules: raw::Rule[]

raw::Rule
  id: string
  rank: int
  when: JSON[]
  then: JSON[]
```

### 3.3 Typed

Typed 是经过基础校验后的强类型结构。

特点：

- enum 字段已转成内部枚举。
- 默认值已补齐。
- 规则 ID、binding 名称、action 类型等已校验。
- 表达式还可以是字符串，等待下一阶段编译。

### 3.4 Expression AST

表达式字符串必须在执行前解析为 AST。

示例：

```text
order.amount >= 5000 && user.level == 'vip'
```

解析为：

```text
And(
  Gte(Field(order.amount), Number(5000)),
  Eq(Field(user.level), String("vip"))
)
```

运行时只执行 AST，不重复解析表达式字符串。

### 3.5 Compiled

Compiled 是表达式已经编译后的规则集。

特点：

- Pattern.where 已从字符串变成 Expression AST。
- Pattern.where 的顶层 `&&` 已拆成保持源码顺序的 Alpha / Join predicates。
- 条件开头连续且可安全优化的 path equality 已提取为有序静态 Lookup 描述。
- Action.value 已变成 Expression AST 或模板 AST。
- `assign` 目标已拆成绑定、字段和下标。执行时按这些步骤写入并检查实际容器和数组边界。
- 可以进行表达式依赖字段提取。

`compiler/payloads` 按声明顺序校验和计算静态值，直接保存到 Plan。执行上下文与增量匹配索引
通过 `Arc` 共享只读结果。各候选和动作的 Scope 借用这张表，无需复制所有键或值。
`vars` 按声明顺序编译。条件与动作只计算实际访问的变量，短路跳过的分支不会触发变量求值。
每个候选和每个动作都有独立的缓存，保证后续动作可见前序 `assign` 写入。编译器校验变量依赖链上
每个绑定在使用处的可见性。

### 3.6 Plan

Plan 是最终执行计划。

特点：

- 保存原始 rule sequence，供 hit policy 稳定排序和错误路径定位。
- hit policy 已转换为内部枚举。
- rules 中的表达式与模板已经是 AST。
- 可缓存复用。

第一阶段 `Plan` 是运行时直接消费的只读结构，持有：

```text
rule set identity + typed hit policy + payloads + compiled rules
```

当前 Plan 保存有序 Alpha / Join predicates 和静态 Lookup 描述列表，但不保存 Alpha 求值结果
或 fact 相关 lookup bucket；后续再加入更复杂的 Alpha/Beta 节点网络。

### 3.7 Context

Context 表示一次规则执行。

包含：

```text
Context
  memory
  payloads
  matched
  events
  updates
  invocations
```

Context 不保存可长期复用的规则结构。

### 3.8 Expression Scope

Scope 是一次表达式求值可见的 binding 集合。它可以持有 owned JSON Value，也可以借用
Context / Memory 中的 Fact。Matcher 和 Executor 使用借用 Fact 的来源，路径解析直接读取
Fact envelope 和 data：

```text
binding.id        -> Fact.id
binding.type      -> Fact.type
binding.data.x    -> Fact.data.x
binding.x         -> Fact.data.x
```

中间路径只借用 JSON 值，表达式返回时才 clone 最终结果。只有表达式直接返回整个 binding
根对象时，才构造包含扁平 data 字段以及 `id`、`type`、`data` 的兼容投影。每个 Action
单独创建 Scope，因此后续 Action 仍能看到前序 assign 的修改。Fact 路径解析属于表达式
边界，Matcher 不提供通用投影函数。

### 3.9 Memory

Memory 是一次执行中的 fact 容器，对应经典规则引擎中的 Working Memory 概念。

第一阶段 stateless：

```text
facts: Fact[]
facts_by_type: map<string, FactHandle[]>
```

内部 `Memory` 在创建 Context 时一次性构建索引，并保持同类型 fact 的输入顺序。
matcher 只从 Memory 查询 pattern type 对应的候选索引，不再拥有或重建索引。assign
发生在匹配完成后，且不能修改 fact type/id，因此索引在本次执行期间保持有效。

后续 stateful 可扩展：

```text
insert(fact)
update(factId, patch)
retract(factId)
```

### 3.9 Hit

Hit 表示一条规则的一组 fact 绑定已经命中，等待 hit policy 筛选。

```text
Hit
  ruleId
  rank
  sequence
  bindingSequence
  bindings: map<string, FactRef>
```

## 4. 编译流程

### 4.1 Validate JSON

输入：JSON Rule IR。

处理：

- JSON 格式校验。
- 严格 JSON 结构校验，包含重复 key 和未知字段检查。
- schemaVersion 校验。

输出：Raw。

错误示例：

- `InvalidSchema`
- `DuplicateRuleId`
- `UnknownActionType`

### 4.2 Normalize Defaults

补齐默认值：

```text
mode = stateless
policy = all
rule.enabled = true
rule.rank = 0
rule.noLoop = false
pattern.where = true
pattern.mode = one
```

输出：Typed。

### 4.3 Validate Semantics

执行语义校验：

- rule id 唯一。
- pattern binding 唯一。
- pattern 不引用后面尚未绑定的变量。
- assign target 必须指向已绑定 fact。
- invoke name 非空，args 中的表达式只能引用当前及前序 binding。
- 函数由内置集合和当前 Compiler 的注册表解析。未知函数和参数数量错误在表达式编译阶段返回错误。

### 4.4 Compile Expressions

把所有表达式字符串编译为 AST：

- Pattern.where。
- Action.assign.value。
- event payload / invoke args 模板中的表达式。
- Flow edge condition 后续也走同一编译器。
- 拆分顶层 `&&`，并根据 binding 引用逐个分类 Alpha / Join predicate。
- 从条件开头连续的 direct path equality 提取有序 Lookup 描述，遇到其他谓词停止。

`Var.expression` 编译为 AST，可以引用 `payloads`、可见的规则绑定和此前声明的变量。
`Payload.expression` 在构建 Typed 时求值。Plan 保存结果和直接依赖，不保留静态表达式 AST。

输出：Compiled。

### 4.5 Build Plan

构建执行计划：

- 保存规则集 id、version 和 typed hit policy。
- 保存已编译的 rules、conditions、actions 和 templates。
- 记录 rule sequence。
- 不保存 Context、Memory、fact 相关 Alpha 求值结果或 lookup bucket。

输出：Plan。

### 4.6 校验与依赖查看

`Engine::validate` 和 `Compiler::validate` 复用构建入口的解析、校验和静态值求值，返回首个错误。禁用规则也参与校验。它们适合编辑器和发布前检查。需要继续执行时直接构建引擎，避免重复编译和调用静态函数。

`Engine::inspect` 返回借用当前引擎的 `inspect::Plan`。按声明顺序列出静态值、启用规则的变量、模式和动作，禁用规则单独保留原始下标、ID 和排序值。每个 `deps` 都列出直接读取的路径和调用的函数名，按字典序去重。静态依赖包括短路分支和未使用的变量。赋值目标、事件名和命令名由对应动作提供。查看计划不会执行回调或返回配置中的字面量。

`Compiler` 在编译期绑定自定义函数。函数实现由宿主提供，具体限制见[函数调用预算](expression-language.md#62-调用预算)。默认缓存只接收内置函数计划，避免同名函数跨宿主复用。

## 5. 执行流程

第一阶段 stateless 执行流程：

```text
1. 检查 fact 数量并校验 facts。
2. 创建 Context，并构建 Memory、内部 FactHandle 和 fact type index。
3. 遍历 Plan.rules，对每条 rule 执行有 candidate visit 预算的多事实匹配。
4. 生成 Hits。
5. 根据 policy 和 policy 排序选择 Hits。
6. 执行 Actions，并通过可选 `Observer` 发出生命周期事件。
7. 返回 Decision。
```

Matcher 基于执行开始时的 facts 一次性生成 hits，不因 `assign` 重新匹配。Action
阶段按选定 hit 的顺序读取和修改当前 facts，因此后续 Action 可见前序修改。

### 5.1 解释一次决策

`Engine::explain(facts)` 在正常执行路径上收集 `explain::Report`。每条规则按原始下标占一行，`patterns` 仅记录实际到达的模式。`candidates` 是该类型的事实总数，`bindings` 是当前模式处理后剩余的绑定数。具体选中的事实 ID 可从 `report.decision.matched` 查看。

| `reason` 的 JSON 值 | 含义 |
|---|---|
| `disabled` | 规则禁用，没有进行匹配 |
| `noFacts` | 当前模式需要的事实类型不存在 |
| `noMatch` | 有该类型的事实，条件或关联没有保留绑定 |
| `excluded` | `not` 模式找到了排除项 |
| `policy` | 策略淘汰了部分或全部命中，可比较 `hits` 和 `selected` |
| `null` | 所有命中均被选中 |

`not` 在没有对应类型事实时会保留已有绑定。最后到达的模式若产出零个绑定，后续模式不会执行。`first` 可能保留同一条规则的第一个命中并淘汰其余命中。`unique` 冲突和其他执行失败直接返回错误。

普通执行与 Observer 路径均不分配解释记录。解释和依赖视图可序列化。解释额外存储由 `max_rules` 和 `max_patterns` 限制，每次候选访问都不会复制事实。原有 `max_decision_bytes` 约束 `report.decision`，额外的解释行按规则和模式数量控制。示例见 [explain.rs](../examples/explain.rs)。

## 6. 多事实匹配

当前使用 fact type index、有序 Alpha / Join predicates 和受控 Beta 等值 lookup，不实现
Rete。

算法：

```text
matchRule(rule, memory):
  bindings = [{}]

  for pattern in rule.when:
    nextBindings = []
    candidates = memory.handles_by_type[pattern.type]

    predicates = pattern.condition.predicates
    lookup = buildSafeLookup(pattern.lookups, candidates)

    for binding in bindings:
      selected = lookupCandidates(binding) or candidates
      for fact in selected:
        newBinding = binding + { pattern.as: factHandle }
        if evalPredicatesInOrder(predicates, newBinding, alphaCache):
          nextBindings.append(newBinding)

    bindings = nextBindings
    if bindings is empty:
      break

  return bindings
```

说明：

- Pattern 按 `when` 顺序执行。
- Memory 为每个输入 Fact 分配执行内稳定的 FactHandle；Bindings、candidate bucket 和 Hit
  只保存 handle，通过 Memory 解析真实 Fact。
- Pattern 可以引用前面已绑定变量。
- 顶层 `&&` 保持从左到右拆分，`||`、`!`、函数和比较内部 AST 不拆分。
- 只引用当前 binding 或不引用 binding 的 predicate 标记为 Alpha；引用任一前序 binding
  的 predicate 标记为 Join。
- 混合条件按源码顺序执行，Alpha predicate 只在原短路流程到达时按候选惰性复用。
- `one` pattern 开头连续的 current/previous direct path equality 可以共同生成 Beta lookup。
- 单分量使用标量 key，多分量按谓词顺序构造 composite key；各位置可以分别使用字符串、
  布尔或符合表达式等值语义的数字键。
- 缺失路径、不支持的值或同一分量位置的异构候选会使整个 lookup 回退扫描。
- lookup 选出的候选仍执行完整 predicates，bucket 保持 Memory 输入顺序。
- Alpha 求值结果和 bucket 只在本条 rule 的本次匹配中存在，不写入 Plan 或 Cache；Memory
  只负责本次执行的 Fact 与 handle 解析。
- `exists` / `not` 的 Alpha 判断保持候选顺序和短路行为。
- 每组最终 binding 生成一个 Hit。
- fact 数量在 Memory 建索引前检查 `max_facts`。
- candidate 检查和 Join lookup 建 bucket 跨全部规则累计检查 `max_visits`。
- binding 展开使用 checked arithmetic，并在分配和成功追加前检查 `max_bindings`。

### M9.4 test-only incremental matcher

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

## 7. Hit Policy

Policy 输入是 Hits。

排序规则：

```text
1. rank 降序。
2. rule sequence 升序。
3. binding sequence 升序。
```

policy 处理：

| policy | 处理方式 |
|---|---|
| `all` | 执行全部 hits |
| `first` | 只执行排序后的第一个 hit |
| `priority` | 执行最高 rank 的 hits |
| `unique` | 如果命中数量大于 1，返回冲突错误 |

activationGroup 处理：

```text
activationGroup 属于后续能力；当前非空配置在加载阶段直接拒绝。
```

说明：`policy.rs` 对齐 Drools Agenda 的冲突解决语义，但首版代码不命名为完整 Agenda。

## 8. Action Executor

Action Executor 负责执行 then actions。

第一阶段内置：

- `assign`。
- `event`。
- `invoke`。

执行规则：

- action 按规则中 `then` 数组顺序执行。
- `assign` 修改当前 Context 中的 fact。
- `assign` 不允许修改 envelope 的 `id` / `type`，显式 `data.id` / `data.type`
  仍属于业务 data。
- `event` 追加事件到 Context.events。
- `invoke` 把渲染后的调用命令追加到 Context.invocations。
- action 失败默认使当前规则执行失败，是否继续执行后续规则后续通过 error policy 扩展。

规则内核不执行 `invoke` 对应的外部副作用。宿主或后续 Flow Runtime 消费
`Decision.invocations`，并负责调用、超时、重试、幂等和失败策略。

## 9. Decision

第一阶段结果结构重点放在业务输出，不自研详细 Trace。

```json
{
  "id": "order_risk_rules",
  "version": "2026-07-10",
  "matched": [
    {
      "ruleId": "high_risk_order",
      "bindings": {
        "order": { "type": "Order", "id": "order_001" }
      }
    }
  ],
  "events": [],
  "updates": [],
  "invocations": [],
  "facts": []
}
```

字段说明：

| 字段 | 说明 |
|---|---|
| `id` | 规则集 ID |
| `version` | 规则集版本 |
| `matched` | 已执行的规则及其 fact bindings |
| `events` | event 产生的事件 |
| `updates` | assign 修改过的 facts |
| `invocations` | invoke 产生的调用命令，包含 name、args、ruleId、bindings |
| `facts` | action 执行后的最终 facts |
| `stats` | 本次执行的匹配、策略筛选和动作计数 |

失败通过 `Result<Decision, Error>` 返回，Decision 只表示成功执行后的业务结果。

## 10. 链路追踪

规则引擎不自研 Trace 结构。当前版本通过 `Observer` 提供同步生命周期事件，
`TracingObserver` 在启用 `tracing` feature 时负责适配 tracing。

建议在以下阶段埋点：

```text
rules.compile.validate
rules.compile.deserialize
rules.compile.expression
rules.compile.plan
rules.execute.start
rules.execute.working_memory
rules.execute.match_rule
rules.execute.policy
rules.execute.action
rules.execute.finish
```

建议 span attributes：

| 属性 | 说明 |
|---|---|
| `ruleset.id` | 规则集 ID |
| `ruleset.version` | 规则集版本 |
| `rule.id` | 当前规则 ID |
| `rule.name` | 当前规则名 |
| `fact.count` | 输入 fact 数量 |
| `hit.count` | hit 数量 |
| `action.type` | action 类型 |
| `policy` | 命中策略 |
| `error.code` | 错误码 |

说明：

- Decision 保留业务必要结果。
- 调试、性能分析、链路定位交给宿主的 Observer 或 tracing 系统。
- 不在规则结果中塞入完整表达式求值过程，避免结果过重。

## 11. 缓存策略

Plan 缓存由调用方显式创建和持有，不使用进程共享状态。`Engine::from_json` 始终走
无缓存构建；`Engine::from_json_cached` 才会查询和写入 Cache。

缓存 key：

```text
rulesetId + schema::Version + BLAKE3(canonicalJson) + compile_limits
```

Canonical JSON 忽略空白和 object key 顺序，保留数组顺序和值表示。缓存使用有界 LRU，
只保存成功编译后的 `Arc<Plan>`。Cache clone 共享存储，但 Engine 构建后不持有 Cache。
并发 miss 可以在锁外重复编译，写入时统一返回先进入缓存的 Plan。

所有编译限制都进入缓存键，包括 `max_payload_bytes` 和 `max_expression_depth`。
`max_facts`、`max_visits`、`max_bindings` 和 `max_hits` 不改变 Plan，由每个
Engine 独立持有，因此不同执行预算可以共享同一个 Plan。

以下对象不缓存：

- 无效输入或编译错误。
- Context / Memory。
- Decision。

## 12.1 执行提交与诊断

一次 `Engine::execute` 使用执行私有的 Context。匹配先基于输入 Fact 快照完成，随后按
hit policy 选中的 hit 顺序执行 action。action 修改对后续 action 可见；如果任意 action
失败，整个执行返回错误，不返回部分事件、invocation、更新或 Fact。成功的 `Decision`
包含 `stats`，记录规则、Pattern、Hit、Action 和输出数量。`Error` 还会携带 phase 和稳定
路径，便于定位具体的 `when` 或 `then` 位置。

宿主可以通过 `Engine::execute_with_observer` 接收同步生命周期回调。回调顺序固定为
开始、选中 Hit、成功 Action、失败或完成；observer 不参与匹配和 action 决策，也不能改变
执行结果。

## 12. 并发模型

第一阶段建议：

- Engine 可多线程共享。
- Plan 只读，可多线程共享。
- Context 每次执行独立创建。
- Memory 每次执行独立创建。
- Decision 不跨执行共享。
- invoke 不在规则内核执行副作用，因此不引入宿主 handler 的并发约束。

### 12.1 批量执行与汇聚

- `Engine::batch` 按需迭代，每项沿用 `execute` 的校验和预算。一组相关 Fact 放在同一项。
  单次执行仍使用扫描匹配。增量接口的评估见[基准结果](benchmarks.md#16-p5-批量执行与增量匹配)。
- `run/batch` 按输入顺序返回独立的 Flow 结果。每条消息使用空业务上下文，共用取消和截止时间。
  最多同时处理一个窗口的消息，每条消息内部串行。单项失败后可继续读取，丢弃流时释放未完成的任务。
- `run/session` 管理单次运行的步骤、调用和结果分发。`run/group` 只负责并发轮询、暂存和恢复步骤顺序。
  `Options::with_concurrency` 默认宽度为 1，`max_concurrency` 默认上限为 16。
  同组任务全部结束后按 FIFO 处理，失败时停止后续组。整组暂存超限优先报告在组首，否则按逻辑顺序报告错误。
  取消和截止时间在调用前、分发前检查，长耗时组件可主动调用 `ctx.check()`。副作用由宿主管理。
- `compile/joins` 将至少两个不同的直接上游映射到指定位置，校验来源集合与入边一致。
  `run/joins` 按运行收集消息，按声明顺序组织 payload 数组并保留相同的 metadata。
  重复消息、metadata 冲突和部分到达后队列耗尽均报错，完全未到达时跳过该节点。
  未声明 `join` 时，每条消息分别触发下游。

## 13. MVP 范围

第一阶段实现：

- Engine 默认和显式 Limits 构建入口，以及 Engine::execute。
- JSON Rule IR 加载。
- 严格 JSON 结构和语义校验。
- Raw / Typed / Compiled / Plan 内部管线；Typed 已完成结构枚举化，Compiled
  持有表达式与模板 AST，Plan 是运行时入口结构。
- 表达式 AST 编译。
- Stateless Memory 与 fact type index。
- 基于 type 候选集、有序 predicates 和受控 Beta equality lookup 的多事实匹配。
- Hit policy 排序。
- assign / event / invoke action executor。
- Decision。
- Plan 缓存。
- 逐表达式编译以及 Rule JSON、facts、candidate visits、中间 bindings、aggregate hits 和
  action 输出的有限预算。
- 独立 `flows` crate 提供不可变 Plan、注册式 Component、FIFO 路由、fan-out、运行隔离、
  取消/截止时间控制和 decision 适配器。Flow 定义在解析前受 `max_definition_bytes` 限制，
  单条消息的 payload 和 metadata 受 `max_message_bytes` 限制。`max_buffer_bytes` 默认 32 MiB，
  限制排队、执行中、等待汇聚和已完成消息的序列化总大小。扇出前先检查全部副本，按逻辑顺序处理
  结果时释放该输入的额度。等待汇聚的每条消息占用一个待执行名额，合并后重新校验单条和总量限制。
  并发组额外使用最多一份 `max_buffer_bytes` 暂存返回消息。批量执行的预算按窗口内各次运行独立计算。
  规则和流程通过 `rules::json::parse` 拒绝各层级重复 JSON 键。
- Flow 的 `compile/graph` 验证图结构和重复连线，`compile/routes` 为每个节点建立按路由分组的有序目标列表。
  `strict` 默认关闭。开启后每条已声明的路由必须有下游或显式列入节点的 `unhandled`。
  `run/dispatch` 解析组件输出，`run/buffer` 管理队列、完成结果和字节预算。

暂不实现：

- DSL 编译器。
- Decision Table 编译器。
- 可视化编辑器。
- Stateful Memory。
- Rete/Alpha-Beta 网络。
- 自研详细 Trace 结构。
- 隐式 Join、重试、持久化、插件、热更新和复杂 action error policy。
