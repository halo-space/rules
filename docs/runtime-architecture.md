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

    pub fn from_value(value: Value) -> Result<Self, Error>;

    pub fn from_value_with_limits(value: Value, limits: Limits) -> Result<Self, Error>;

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

    pub fn explain(&self, facts: impl fact::Input) -> Result<explain::Report<'_>, explain::Failure>;

    pub fn execute(&self, facts: impl fact::Input) -> Result<Decision, Error>;
}
```

Engine 的职责：

- 从 JSON Rule IR 构建内部 `Plan`，或显式复用 Cache 中的 Plan。
- 持有只读 Plan。表达式只调用编译时确定的纯函数，invoke 只产生命令。
- 每次执行创建独立的 `Context` 和 `Memory`。
- 编译表达式和执行 Matcher 时应用有限资源预算；默认入口使用 `Limits::default()`。
- 返回业务可读的 `Decision`。

宿主持有结构化定义时，可直接调用 `Engine::from_value`、`Compiler::compile_value` 或
`flows::Plan::from_value`，跳过字符串编码和二次解析。结构化入口检查紧凑 JSON 字节数，
文本入口检查原始长度和转义后的重名键。已构造的 Value 无法还原被覆盖的键。
两种入口都拒绝第 128 层容器，递归排序对象键，保留数组顺序，进入相同的类型校验和编译流程。
[规则批次](../examples/batch.rs)和[按步骤组装的文档流程](../flows/examples/document/plan.rs)
可直接使用 `json!`，当前场景无需额外的 Builder。

`Limits` 属于宿主运行配置，不属于 Canonical JSON Rule IR，也不写入 Plan。它同时约束
编译输入和一次执行的增长，包含 Rule JSON 字节数、规则/Pattern/Action/payload/vars 数量、
表达式解析预算、Fact 数量和大小、matcher 访问量、binding/hit 数量、
事件/命令/更新数量以及最终 Decision 字节数。

表达式限制逐表达式执行，覆盖 Pattern、vars、assign、event payload 和 invoke args。规则
聚合限制在表达式编译前检查，执行限制在构建 Memory、匹配和 action 输出时检查。

构建 Memory 和通知 Observer 之前，`max_facts` 限制输入条数，`max_fact_bytes` 仅检查单条
Fact 的 `data`（默认 4 MiB）。`max_input_bytes` 默认 32 MiB，计算整个 Fact 数组的紧凑 JSON 字节数，
包含 `type`、`id`、`data`、方括号和分隔符。空数组也占两个字节。批量执行对每项单独计量。

运行时每个表达式值受 `max_value_bytes`（8 MiB）和 `max_value_depth`（64 层容器）约束。
每次收集参数时按 `max_args_bytes`（8 MiB）累计检查。作用域共享当前阶段的调用预算，
按需计算变量，短路跳过的表达式不消耗预算。具体口径见[求值预算](expression-language.md#62-求值预算)。

`max_visits` 跨本次执行的
全部规则累计 matcher 检查 candidate 和构建 Join lookup 的次数。`max_bindings` 限制单条
规则每个 Pattern 后的中间 binding 集合，`max_hits` 限制 Policy 之前所有规则的聚合 Hit。
`Stats.bindings` 累加各个已执行 Pattern 的输出数量，包括被后续条件淘汰的中间绑定。
`max_events`、`max_commands` 和 `max_updates` 分别限制动作输出的条数。引擎在追加匹配、事件、
命令和更新前累计检查 `max_decision_bytes`。模板使用剩余额度的副本，预留事件或命令的外层结构，
按片段检查 UTF-8 文本、JSON 转义、键和容器标点。超限立即停止求值，完整动作只入账一次。
动作结束后连同最终 Facts 和统计信息精确核对整个 Decision 的紧凑 JSON 大小。
超限返回 `ResourceLimitExceeded`，不返回部分结果。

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

### 3.7 单次执行

每次执行都借用只读的 Plan。批量执行时，各项独立创建下列状态。

| 模块 | 职责 |
| --- | --- |
| [Engine](../src/engine/execute.rs) | 把输入转换为 Fact 数组，选择普通执行、观察或解释 |
| [input](../src/runtime/input.rs) | 按顺序检查数量、身份、数据结构、单项与整体大小 |
| [run](../src/runtime/run.rs) | 串联校验、匹配、策略选择、动作和最终校验 |
| [Context](../src/runtime/context.rs) | 持有可写的 Memory 和本次求值预算，借用 Plan 的 `payloads` |
| [executor](../src/runtime/executor.rs) | 按选中顺序执行动作，给失败的动作补充规则和路径 |
| [Output](../src/runtime/output.rs) | 收集命中、事件、更新和命令，根据成功写入的结果生成统计，组装并校验完整 Decision |
| [output/budget](../src/runtime/output/budget.rs) | 先检查数量和计数溢出，再扣除字节，成功后才追加记录 |
| [Hooks](../src/runtime/hooks.rs) | 分发观察回调或记录解释。普通执行不创建解释记录 |

渲染模板时，使用剩余字节预算的副本预留外层字段。写入完成的记录时才从累计预算扣费。
`assign` 可能让事实变小，完整决策在动作全部成功后再按最终事实、统计和 JSON 标点检查一次。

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

[`Memory`](../src/runtime/memory.rs) 接管输入 `Vec<Fact>`，完成后将同一数组移交给 Decision。
[`Types`](../src/runtime/memory/types.rs) 维护类型到有序句柄的索引。句柄是输入位置，
`assign` 仅修改数据，不能改类型和标识，所以匹配和动作执行期间索引始终有效。

只有测试和 `internal-bench` 构建包含 [`Slots`](../src/runtime/memory/slots.rs)。
它为增量更新保留版本号和撤回后的空位，供回滚恢复原句柄。
增量记录的上限由内部 [`Bounds`](../src/runtime/incremental/budget.rs) 管理，
求值记录、前沿和依赖关系分别限 1,000,000、100,000 和 4,000,000 条。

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

[`Names`](../src/compiler/names.rs) 只读借用预计算的 `payloads`、当前作用域的绑定及变量，无需为每个条件和动作合并名字集合。
声明 `vars` 时只允许引用更早的变量。条件校验沿依赖链检查绑定可见性，`exists` 和 `not` 的候选仅在当前条件生效。
动作和模板只可引用最终可见的名字，错误按表达式遍历顺序返回。[作用域测试](../tests/visibility.rs)覆盖直接、间接引用和首错路径。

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

`Compiler` 在编译期绑定自定义函数。函数实现由宿主提供，具体限制见[求值预算](expression-language.md#62-求值预算)。默认缓存只接收内置函数计划，避免同名函数跨宿主复用。

## 5. 执行流程

1. 转换并校验输入。此时失败不会触发观察回调。
2. 校验通过后通知 `on_start`，建立本次执行的 Memory 和求值预算。
3. 按规则顺序扫描初始事实，生成全部候选命中。按 `rank` 降序、规则声明顺序、绑定顺序排序，再按 `policy` 选择。
4. 对所有选中的命中依次通知 `on_hit`，然后按命中顺序执行每条规则的 `then`。每个成功动作触发一次 `on_action`。
5. 汇总并校验完整决策。开始后只发一次终态通知，成功为 `on_complete`，失败为 `on_error`。失败不返回部分决策。

`assign` 不触发重新匹配，后续动作可以读到已写入的值。[生命周期测试](../tests/lifecycle.rs)对照普通执行、观察和解释的结果及错误顺序。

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

`not` 在没有对应类型事实时会保留已有绑定。最后到达的模式若产出零个绑定，后续模式不会执行。`first` 可能保留同一条规则的第一个命中并淘汰其余命中。普通执行的 `stats.patterns` 统计启用规则声明的模式总数。两段模式中首段无匹配时，该值为 2，`report.reached()` 为 1。实际到达数由解释行计算，无需在每次执行时增加计数或扩大 Decision。

匹配、策略、动作或输出校验失败时，[规则解释](../src/explain/failure.rs)返回 `explain::Failure`。其中 `error` 保留原始规则错误，`steps` 按执行顺序列出规则和模式的原始下标、候选数及绑定数。模式执行中断时绑定数为 `None`，正常完成且无匹配时为 `Some(0)`。输入校验失败时列表为空。禁用规则与尚未到达的模式不计入步骤，失败类型没有 Decision 字段。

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
- `event` 将事件写入 `Output`。`rule_id` 取自产生事件的命中规则，在模板求值前与事件名称一同预留字节。
- `invoke` 将渲染后的调用命令写入 `Output`，最终由 `Decision.commands` 返回。
- 动作失败时立即结束本次执行。

规则内核不执行 `invoke` 对应的外部副作用。宿主或后续 Flow Runtime 消费
`Decision.commands`，并负责调用、超时、重试、幂等和失败策略。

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
  "commands": [],
  "facts": [{"type": "Order", "id": "order_001", "data": {"amount": 10000}}],
  "stats": {
    "rules": 1, "patterns": 1, "visits": 1, "bindings": 1,
    "hits": 1, "selected": 1, "actions": 0,
    "events": 0, "commands": 0, "updates": 0
  }
}
```

字段说明：

| 字段 | 说明 |
|---|---|
| `id` | 规则集 ID |
| `version` | 规则集版本 |
| `matched` | 已执行的规则及其 fact bindings |
| `events` | 每个事件包含 `ruleId`、`name` 和 `payload` |
| `updates` | 每次 `assign` 的字段写入记录 |
| `commands` | invoke 产生的调用命令，包含 name、args、ruleId、bindings |
| `facts` | action 执行后的最终 facts |
| `stats` | `hits` 和 `selected` 分别统计策略筛选前后的命中数，`stats.commands` 等于命令数组长度 |

失败通过 `Result<Decision, Error>` 返回，Decision 只表示成功执行后的业务结果。

## 10. 链路追踪

规则引擎通过 `Observer` 提供同步生命周期事件，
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
rulesetId + schema::Version + BLAKE3(canonicalJson) + canonicalBytes + compile_limits
```

定义解析先逐层拒绝解码后重名的键，再由 `serde_json` 解码数值并递归排序对象键。
同一份规范化结果用于编译和计算缓存键，数组保留原顺序。缓存使用有界 LRU，
只保存成功编译后的 `Arc<Plan>`。Cache clone 共享存储，但 Engine 构建后不持有 Cache。
并发 miss 可以在锁外重复编译，写入时统一返回先进入缓存的 Plan。

缓存键包含影响编译的 `max_payload_bytes`、`max_expression_depth` 和 `max_args_bytes` 等配置。
`max_input_bytes`、`max_value_bytes`、`max_value_depth` 和匹配限制由每个 Engine 独立持有，
因此不同执行预算可以共享同一个 Plan。

`Cache::new(capacity)` 默认另设 64 MiB 的估算上限。通过 `Cache::with_bytes(capacity, max_bytes)`
配置两项正数上限。每项估算为规范化规则文档加上预计算的 `payloads` 各值的紧凑 JSON 字节数，
不含 AST 和分配器开销。通过 `bytes()` 和 `max_bytes()` 查看当前估算和上限。检查重复键、
按 LRU 淘汰和计量都在同一把锁内完成。单条超限时跳过缓存，保留已有条目，编译结果仍可执行。
[`State`](../src/cache/state.rs) 使用有序哈希表。命中时将条目移到队尾，空间不足时从队首弹出最旧条目。
访问顺序由锁内操作确定，无需时钟。键长固定时每次命中和淘汰一项的预期成本为 O(1)，腾出字节空间需淘汰 k 项时为 O(k)。

以下对象不缓存：

- 无效输入或编译错误。
- Context / Memory。
- Decision。

## 12. 执行与并发

### 12.1 执行提交与诊断

一次 `Engine::execute` 使用执行私有的 Context。匹配先基于输入 Fact 快照完成，随后按
hit policy 选中的 hit 顺序执行 action。action 修改对后续 action 可见；如果任意 action
失败，整个执行返回错误，不返回部分事件、命令、更新或 Fact。成功的 `Decision`
包含 `stats`，记录规则、Pattern、Hit、Action 和输出数量。`Error` 还会携带 phase 和稳定
路径，便于定位具体的 `when` 或 `then` 位置。

模板编译和渲染使用同一个[路径类型](../src/error/path.rs)。遍历对象或数组时借用父路径，仅出错时拼接完整字符串，例如 `rules[0].then[0].payload.detail[0].price`。带标点的键用 JSON 字符串下标表示。变量内部错误保留变量声明路径。预算超限时，`path()` 指向表达式或模板字段，`location()` 保留 `Phase::Limit` 与预算名。

宿主可以通过 `Engine::execute_with_observer` 接收同步生命周期回调。回调顺序固定为
开始、选中 Hit、成功 Action、失败或完成；observer 不参与匹配和 action 决策，也不能改变
执行结果。

### 12.2 并发模型

第一阶段建议：

- Engine 可多线程共享。
- Plan 只读，可多线程共享。
- Context 每次执行独立创建。
- Memory 每次执行独立创建。
- Decision 不跨执行共享。
- invoke 不在规则内核执行副作用，因此不引入宿主 handler 的并发约束。

### 12.3 批量执行与汇聚

- `Engine::batch` 按需迭代，每项沿用 `execute` 的校验和预算。一组相关 Fact 放在同一项。
  单次执行仍使用扫描匹配。增量接口的评估见[基准结果](benchmarks.md#16-p5-批量执行与增量匹配)。
- `run/batch` 按输入顺序返回独立的 Flow 结果。`batch_with` 逐项接收 `(Context, Message)`，
  `batch` 为每条消息创建空上下文。每项独立持有业务变量与运行预算，共用取消令牌和截止时间。
  最多同时处理一个窗口的消息，每条消息内部串行。单项失败后可继续读取，丢弃流时释放未完成的任务。
- `run/session` 管理单次运行的步骤、调用和结果分发。`run/group` 只负责并发轮询、暂存和恢复步骤顺序。
  `Options::with_concurrency` 默认宽度为 1，`max_concurrency` 默认上限为 16。
  同组任务全部结束后按 FIFO 处理，失败时停止后续组。整组暂存超限优先报告在组首，否则按逻辑顺序报告错误。
  取消和截止时间在调用前、分发前检查，长耗时组件可主动调用 `ctx.check()`。副作用由宿主管理。
  同一次运行不按空闲位置提前补入下一组分支。[调度对照](benchmarks.md#17-发布后复查)显示滑动窗口会在慢分支报错前启动额外调用。
- `run::Cancellation` 通过 `cancelled().await` 通知所有等待者。组件可同时等待宿主操作和
  `ctx.cancelled()`，收到取消后自行退出。未配置令牌时通知一直挂起。截止时间独立检查，
  宿主仍需为外部操作设置超时。
- `compile/joins` 将至少两个不同的直接上游映射到指定位置，校验来源集合与入边一致。
  `run/joins` 按运行收集消息，按声明顺序组织 payload 数组并保留相同的 metadata。
  重复消息、metadata 冲突和部分到达后队列耗尽均报错，完全未到达时跳过该节点。
  未声明 `join` 时，每条消息分别触发下游。

汇聚拒收时 `error.node()` 指向目标，`error.step()` 为空。通过 `error.join()` 区分 `Join::Input` 的来源节点和步骤，以及 `Join::Missing` 按声明顺序列出的未到达来源。详细用例见[汇聚测试](../flows/tests/join.rs)。

### 12.4 规则节点

- `decision::register` 注册默认工厂。宿主可改用 `decision::Factory::new(compiler)` 注册带有自定义函数和限制的工厂。
- [config](../flows/src/decision/config.rs) 只接受具有命名字段的对象，拒绝多余字段。
- [factory](../flows/src/decision/factory.rs) 按节点编译一次规则，复用编译结果，不查询共享缓存。
- [run](../flows/src/decision/run.rs) 接收 Fact 数组，按命中情况选择路由，保留输入 metadata。配置了 `with_observer` 时，每次调用都从当前组件上下文创建独立的规则观察器。
- [error](../flows/src/decision/error.rs) 将规则编译与执行失败分别映射为 `InvalidConfiguration` 和 `ComponentExecution`。两者都可通过 `source()` 取回原始规则错误。Flow 标注节点，执行期间还会标注步骤。普通配置格式和消息格式错误没有底层规则错误。
- [output](../flows/src/decision/output.rs) 只接受字符串 `"decision"` 和 `"facts"`。默认传递完整 Decision。
  串联规则时可显式传递最终 Fact 数组。此模式丢弃中间事件、命令、更新记录、命中记录和统计，
  并且仍需通过完整决策的大小检查。需要消费中间产物时，使用完整输出并由宿主组件处理。

见[校验、风险和优惠的串联示例](../flows/examples/orders/flow.json)。

### 12.5 Flow 观察与解释

`run::Options::with_observer` 接收 `Arc<dyn flows::Observer>`。单次运行的 `Call.item` 为 `None`，批次从 0 编号，每项的逻辑步骤从 1 开始。回调在执行线程内同步运行，宿主应避免阻塞、抛出 panic 或在回调中执行耗时操作。

- [调用](../flows/src/run/invoke.rs)通过准入检查后触发 `on_start`，组件返回时按实际完成顺序触发 `on_finish`。丢弃未完成的 future 可能只有开始通知。
- [路由](../flows/src/run/dispatch.rs)按 FIFO 顺序分发。每次成功发送触发一次 `on_route`，扇出目标数为零表示未处理的完成消息。组件返回成功后仍可能因暂存、路由或汇聚失败。
- `on_error` 对每个失败的运行只通知一次最终错误。并发组件失败可在各自的 `on_finish` 中观察。整个批次的并发度配置被拒绝时，错误不带输入下标。

[Runner::explain](../flows/src/run/explain.rs) 与普通运行共用调度路径，按逻辑步号记录实际启动的调用，包括同组已启动的其他分支。成功返回 `Report { output, steps }`，失败返回 `Failure { error, steps }`。记录上限为 `max_steps`，同一节点复用名称。取消、超时或超限阻止启动的调用无记录。普通执行和批次均不创建解释历史。示例见 [observe](../flows/examples/observe.rs)。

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
