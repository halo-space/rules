# 实现计划

## 1. 目标

第一阶段实现一个最小可用的规则引擎内核：

```text
JSON Rule IR
  ↓ validate / deserialize
Raw
  ↓ normalize / validate
Typed
  ↓ compile expressions
Compiled
  ↓ build execution plan
Plan
  ↓ execute with facts
Decision
```

第一阶段只支持符合 Rule IR 规范的 JSON 输入，不实现 DSL、Decision Table、可视化编辑器。

## 2. MVP 范围

必须实现：

- JSON Rule IR 加载。
- `Raw` / `Typed` / `Compiled` 结构。
- 表达式解析为 AST。
- 表达式求值。
- Stateless Memory。
- 多事实匹配。
- Hit policy 排序。
- policy：`all`、`first`、`priority`、`unique`。
- Action：`assign`、`event`、`invoke`。
- Decision。
- 调用方持有的有界 Plan 缓存。
- `fast/fastrace` 埋点预留。

暂不实现：

- DSL parser。
- Decision Table compiler。
- 可视化编辑器。
- Stateful Memory。
- 生产共享节点增量执行。
- 自研详细 Trace。
- 复杂 action error policy。

## 3. 对外 API

正常业务代码不应该感知 `Raw`、`Typed`、`Compiled`、`Plan` 这些内部阶段。

主入口：

```rust
let decision = Engine::from_json(rule_json)?.execute(facts)?;
```

等价的两步写法：

```rust
let engine = Engine::from_json(rule_json)?;
let decision = engine.execute(facts)?;
```

一次性执行可以提供便捷函数：

```rust
let decision = rules::evaluate(rule_json, facts)?;
```

推荐公共 API：

```rust
pub struct Engine {
    plan: Arc<Plan>,
    limits: Limits,
}

impl Engine {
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

    pub fn execute(&self, facts: impl IntoFacts) -> Result<Decision, Error>;
}

pub fn evaluate(input: impl AsRef<str>, facts: impl IntoFacts) -> Result<Decision, Error> {
    Engine::from_json(input)?.execute(facts)
}
```

API 取向：

- `from_json` 表达“从 JSON 规则定义构造引擎”，比 `load_json` 更符合 Rust 构造习惯。
- `Engine::from_json(rule_json)?.execute(facts)?` 作为最常用路径。
- 重复加载场景显式使用调用方持有的 `Cache` 和 `Engine::from_json_cached`，不使用全局缓存。
- 默认入口使用有限的 `Limits::default()`；需要调整边界时使用显式 Limits 入口。
- `Plan` 是 `Engine` 内部持有的可复用执行结构，不作为常规业务入口暴露。
- `Raw`、`Typed`、`Compiled` 是编译管线内部结构，第一阶段最多 `pub(crate)`。
- `Decision` 是执行结果，业务代码可以读取命中规则、事件、修改后的 facts 和调用命令。

## 4. 推荐模块结构

如果当前项目是单 crate，可以先按 Rust module 划分：

```text
src/
  lib.rs
  api.rs
  error.rs
  model.rs
  model/
    raw.rs
    typed.rs
    compiled.rs
    result.rs
    fact.rs
    mode.rs
    policy.rs
  schema.rs
  schema/
    version.rs
  expression.rs
  expression/
    ast.rs
    lexer.rs
    parser.rs
    eval.rs
    functions.rs
    template.rs
  compiler.rs
  compiler/
    normalize.rs
    validate.rs
    compile.rs
    plan.rs
  runtime.rs
  runtime/
    memory.rs
    match.rs
    hit.rs
    policy.rs
    executor.rs
    context.rs
  observability.rs
  observability/
    fastrace.rs
  cache.rs
  tests/
```

Rust 2024 风格下不使用 `mod.rs`。顶层模块文件如 `runtime.rs` 负责声明 `runtime/` 目录下的具体子模块。

如果后续变成 workspace，可以再拆成 crates：

```text
rules-core
rules-expression
rules-runtime
rules-json
rules-observability
```

第一阶段不建议过早拆 workspace，先保持单 crate 内部模块清晰。

## 5. 核心类型

### 5.0 命名约定

如果项目、crate、模块或文件已经叫 `rules` / `rules.rs`，公共类型名不再重复携带 `Rule` 前缀。阶段语义直接放在短类型名里。

推荐：

| 含义 | 推荐命名 | 避免命名 |
|---|---|---|
| 原始规则集 | `Raw` | `RawRuleSet` / `RawSet` |
| 规范化规则集 | `Typed` | `TypedRuleSet` / `TypedSet` |
| 已编译规则集 | `Compiled` | `CompiledRuleSet` / `CompiledSet` |
| 执行计划 | `Plan` | `ExecutableRuleSet` / `ExecutableSet` |
| 执行结果 | `Decision` | `RuleExecutionResult` / `ExecutionResult` / `Execution` |
| 错误 | `Error` | `RuleError` |
| 缓存存储 | `Cache` | `RuleSetCache` / `SetCache` |

实体本身仍然可以叫 `Rule`、`Pattern`、`Action`，因为它们表达的是领域对象，而不是重复命名前缀。

阶段内实体通过模块表达阶段，不在类型名中重复：

```text
raw::Rule
typed::Rule / typed::Pattern / typed::Action
compiled::Rule / compiled::Pattern / compiled::Action
```

第一阶段内部可以直接使用这些核心类型：

```rust
Raw
Typed
Compiled
Plan
Decision
```

当前根阶段类型由 `model.rs` 汇总，阶段内实体保留在 `model/raw.rs`、`model/typed.rs`
和 `model/compiled.rs` 中，不扁平导出带阶段前缀的别名。

### 5.1 Raw

Raw 结构直接对应 JSON Rule IR，用于 serde 反序列化。

```rust
pub(crate) struct Raw {
    pub schema: schema::Version,
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub mode: Option<String>,
    pub policy: Option<String>,
    pub imports: Vec<serde_json::Value>,
    pub payloads: Vec<serde_json::Value>,
    pub rules: Vec<raw::Rule>,
    pub metadata: serde_json::Map<String, serde_json::Value>,
}
```

Raw 层严格对应 Canonical JSON Rule IR，未知字段直接拒绝；它保留尚未规范化的
字符串和 JSON action/pattern，方便返回输入错误上下文。该类型不作为业务 API 暴露。

### 5.2 Typed

Typed 结构是规范化后的规则集。

```rust
pub(crate) struct Typed {
    pub id: String,
    pub version: Option<String>,
    pub policy: Policy,
    pub payloads: Vec<typed::Payload>,
    pub rules: Vec<typed::Rule>,
}

pub(crate) enum Policy {
    All,
    First,
    Priority,
    Unique,
}
```

Typed 层应该已经完成：

- 默认值补齐。
- enum 转换。
- rule id 唯一性检查。
- binding 名称检查。
- action 类型检查。
- Pattern 和 Action 已转换为强类型 enum，不再保存 `Vec<Value>`。

### 5.3 Expression AST

```rust
pub(crate) enum Expr {
    Literal(serde_json::Value),
    Array(Vec<Expr>),
    Path(Path),
    Call { function: Builtin, args: Vec<Expr> },
    Unary { op: UnaryOp, expr: Box<Expr> },
    Binary { left: Box<Expr>, op: BinaryOp, right: Box<Expr> },
}
```

对象字面量仍属于后续能力；安全访问和下标已经进入表达式 AST。action payload
继续使用预编译 JSON template。

### 5.4 Compiled

```rust
pub(crate) struct Compiled {
    pub id: String,
    pub version: Option<String>,
    pub policy: Policy,
    pub payloads: Vec<compiled::Payload>,
    pub rules: Vec<compiled::Rule>,
}

pub(crate) mod compiled {
    pub struct Rule {
        pub id: String,
        pub rank: i32,
        pub sequence: usize,
        pub when: Vec<Pattern>,
        pub actions: Vec<Action>,
        pub vars: Vec<Var>,
    }

    pub struct Payload {
        pub name: String,
        pub type_name: Option<String>,
        pub value: Expr,
    }

    pub struct Var {
        pub name: String,
        pub value: Expr,
    }

    pub struct Pattern {
        pub fact_type: String,
        pub binding: String,
        pub mode: Mode,
        pub condition: Option<Condition>,
    }

    pub struct Condition {
        pub predicates: Vec<Predicate>,
        pub lookups: Vec<Lookup>,
    }

    pub enum Predicate {
        Alpha(Expr),
        Join(Expr),
    }

    pub struct Lookup {
        pub current: Vec<String>,
        pub binding: String,
        pub previous: Vec<String>,
    }
}
```

### 5.5 Plan

```rust
pub(crate) struct Plan {
    id: String,
    version: Option<String>,
    policy: Policy,
    payloads: Vec<compiled::Payload>,
    rules: Vec<compiled::Rule>,
}
```

第一阶段 `Plan` 不做复杂网络优化，但它是运行时直接消费的最终结构，不再包一层
无行为的 `Compiled`。

Plan 是 `Engine` 内部持有的可复用执行结构，不作为常规业务入口暴露。

### 5.6 Fact

```rust
pub struct Fact {
    pub fact_type: String,
    pub id: String,
    pub data: serde_json::Value,
}
```

第一阶段 facts 使用 JSON value 承载，后续再支持 Rust struct adapter。

### 5.7 Context 和 Memory

```rust
pub(crate) struct Context {
    memory: Memory,
    matched: Vec<Matched>,
    events: Vec<Event>,
    updates: Vec<UpdatedFact>,
    invocations: Vec<Invocation>,
}

pub(crate) struct Memory {
    facts: Vec<Fact>,
    facts_by_type: HashMap<String, Vec<usize>>,
}
```

fastrace context/span 通过 observability 模块接入，避免核心类型强依赖具体 tracing 实现。

## 6. 错误类型

建议统一错误结构：

```rust
pub struct Error {
    code: ErrorCode,
    message: String,
    path: Option<String>,
    rule_id: Option<String>,
}
```

错误码先覆盖：

```text
InvalidJson
InvalidSchema
DuplicateRuleId
DuplicatePatternBinding
UnknownPatternReference
UnknownExpressionReference
ExpressionParse
ExpressionEvaluation
UnknownActionType
ActionTargetNotFound
InvalidFact
DuplicateFactId
PolicyConflict
InvalidCacheCapacity
ResourceLimitExceeded
```

## 7. 编译流程

对外编译入口是 `Engine::from_json`：

```rust
impl Engine {
    pub fn from_json(input: impl AsRef<str>) -> Result<Self, Error>;
}
```

内部流程：

```text
parse_json(input)
  -> Raw

normalize(raw)
  -> Typed

validate(typed)
  -> Typed

compile_expressions(typed)
  -> Compiled

build_plan(compiled)
  -> Plan

Engine { plan, limits }
```

每个阶段都应该单独可测试。

## 8. 执行流程

对外执行入口是 `Engine::execute`：

```rust
impl Engine {
    pub fn execute(&self, facts: impl IntoFacts) -> Result<Decision, Error>;
}
```

执行步骤：

```text
1. 检查 fact 数量，创建 Context，并构建 execution-local Memory 与 fact type index。
2. 遍历规则并执行 matcher，累计 candidate visits 并限制每个 Pattern 后的 partial bindings。
3. 生成 hits，并在 Policy 前限制所有规则的 aggregate hits。
4. hit policy 排序和筛选。
5. 应用 policy。
6. 执行 actions。
7. 返回 Decision。
```

## 9. 表达式实现顺序

第一版表达式引擎按以下顺序实现：

1. Lexer：标识符、数字、字符串、操作符、括号。
2. Parser：Pratt parser 或递归下降。
3. AST。
4. JSON Value 类型规则。
5. 字段访问。
6. 比较和逻辑运算。
7. 内置纯函数。
8. 模板表达式。

第一批必须支持表达式：

```text
order.amount >= 5000
user.level == 'vip'
order.userId == user.id && order.amount > 10000
user.level in ['vip', 'svip']
string.contains(user.name, 'risk')
```

显式空值安全访问（`?.`）和数组、对象下标访问已经实现，并覆盖 missing 与 null
的区分测试。

## 10. Matcher 实现顺序

当前 matcher 使用 fact type index、有序 Alpha / Join 谓词和受控 Beta 等值 lookup。

```rust
fn match_rule(rule: &compiled::Rule, memory: &Memory) -> Result<Vec<Bindings>, Error>;
```

实现步骤：

1. 从 `Memory` 的 type index 获取候选 facts。
2. 编译期按顶层 `&&` 拆成有序谓词，并分别分类为 Alpha 或 Join。
3. Alpha-only 条件按候选 fact 求值一次；混合条件中的 Alpha 谓词按需缓存。
4. 从条件开头连续提取安全的 current/previous path 等式，并构建单键或组合键 lookup。
5. lookup 不适用时回退有序候选扫描，并始终执行完整谓词序列。
6. 输出 binding sets。
7. binding 数量使用 checked growth，并在分配、追加前执行 `max_bindings` 检查。
8. candidate 检查和 Join lookup 构建跨一次执行累计 `max_visits`。

当前已实现 `mode = one / exists / not`。Alpha 结果和 lookup bucket 只在单条规则的
本次匹配中复用，不进入 Memory、Plan 或 Cache。Plan 只保存有序静态 `Lookup` 描述。

表达式 Scope 由表达式模块拥有。Matcher 和 Executor 只把 binding 对应的 Fact 引用注册到
Scope；路径解析直接读取 Fact envelope/data，只 clone 最终求值结果。Executor 每个 Action
重新创建 Scope，避免借用跨越 assign 修改，并保持后续 Action 可见前序修改。

## 11. Hit Policy 实现顺序

```rust
pub(crate) struct Hit {
    pub rule_index: usize,
    pub rule_id: String,
    pub rank: i32,
    pub sequence: usize,
    pub binding_sequence: usize,
    pub bindings: Bindings,
}
```

排序：

```text
rank desc
sequence asc
binding_sequence asc
```

policy：

- `all`：全部执行。
- `first`：取第一条。
- `priority`：取最高 rank 的所有 hit。
- `unique`：超过一条报错。

## 12. Action 实现顺序

### 12.1 assign

实现目标：

```json
{
  "type": "assign",
  "target": "order.riskLevel",
  "value": "'high'"
}
```

规则：

- target 第一段必须是 binding name。
- 修改 Memory 中对应 fact 的 data。
- 记录 updates。

### 12.2 event

实现目标：

```json
{
  "type": "event",
  "event": "RiskDetected",
  "payload": {
    "orderId": "{{order.id}}"
  }
}
```

规则：

- payload 模板求值。
- 追加到 events。

### 12.3 invoke

实现目标：

```json
{
  "type": "invoke",
  "name": "risk.notify",
  "args": {
    "orderId": "{{order.id}}"
  }
}
```

规则：

- name 是由宿主或 Flow Runtime 识别的命令名。
- args 模板求值。
- 规则引擎只把命令追加到 `Decision.invocations`，不执行外部副作用。

## 13. Observability

不自研详细 Trace，接入 `fast/fastrace`。

建议封装一个内部 trait，避免核心逻辑直接散落 fastrace 调用：

```rust
pub trait Observer {
    fn on_compile_start(&self, rule_set_id: &str);
    fn on_compile_finish(&self, rule_set_id: &str);
    fn on_execute_start(&self, rule_set_id: &str, fact_count: usize);
    fn on_rule_matched(&self, rule_id: &str, hit_count: usize);
    fn on_action_execute(&self, rule_id: &str, action_type: &str);
    fn on_execute_finish(&self, rule_set_id: &str);
}
```

默认实现可以是 no-op，fastrace 实现在 `observability/fastrace.rs`。

## 14. 缓存

第一阶段实现调用方持有的有界内存缓存：

```rust
let cache = Cache::new(128)?;
let engine = Engine::from_json_cached(rule_json, &cache)?;
```

缓存 key：

```text
ruleset_id + schema::Version + BLAKE3(canonical_json) + compile_limits
```

缓存只保存成功编译后的 `Arc<Plan>`，使用 LRU 淘汰。`Cache` 的 clone 共享同一存储；
`Engine` 构造完成后不持有 Cache。无效规则、Context、Memory 和 Decision
不进入缓存。表达式编译限制进入 key，避免严格构建请求复用宽松配置下的 Plan；
`max_facts`、`max_visits`、`max_bindings` 和 `max_hits` 不改变 Plan。当前只有
一种存储实现，因此不引入没有实际替换需求的 Store trait。

## 15. 测试计划

### 15.1 编译测试

- 最小 JSON 可以通过 `Engine::from_json` 构建。
- 缺少必填字段报错。
- rule id 重复报错。
- pattern binding 重复报错。
- pattern 引用未知变量报错。
- action type 未知报错。
- invoke name 为空报错。

### 15.2 表达式测试

- 数字比较。
- 字符串比较。
- boolean 逻辑。
- 字段访问。
- 缺失字段和 `null` 路径访问。
- 函数调用。
- 表达式解析错误。
- 表达式执行错误。

### 15.3 Matcher 测试

- 单 fact 命中。
- 单 fact 不命中。
- 多 fact join 命中。
- 多 fact join 不命中。
- 一条规则多组 binding。
- 缺少 fact type。

### 15.4 Hit Policy 测试

- rank 排序。
- 相同 rank 按 sequence 排序。
- policy all。
- policy first。
- policy priority。
- policy unique 冲突。
- activationGroup 互斥后续在完整 Agenda 语义中实现。

### 15.5 Action 测试

- assign 修改 fact。
- event 产生事件。
- invoke 产生带 name、args、ruleId、bindings 的调用命令。
- assign 目标不存在报错。
- event payload 模板求值。
- invoke args 模板求值。

### 15.6 端到端测试

- VIP 折扣规则。
- 高风险订单规则。
- 多订单多 hit。
- 执行结果包含 matched/events/updates。

### 15.7 Matcher benchmark

- Criterion benchmark 使用预编译 Engine，facts clone 位于计时区间外。
- candidate 规模覆盖 `100 / 1,000 / 10,000`。
- 覆盖 Alpha filter、单键/组合 Beta equality lookup、fallback、exists 和 not。
- 不设置跨机器 wall-clock 断言，使用 baseline 比较趋势和 indexed/fallback 比率。
- 具体命令和复杂度模型见 `docs/benchmarks.md`。

## 16. 实现里程碑

### M1：模型和加载

- Engine::from_json。
- Raw / Typed。
- JSON 反序列化。
- normalize defaults。
- 基础校验。

### M2：表达式引擎

- Lexer / Parser / AST。
- 基础求值。
- 字段访问。
- 比较与 boolean 逻辑。

### M3：编译器

- 表达式编译。
- Compiled。
- Plan。

### M4：运行时

- Memory。
- Matcher。
- Hit policy。
- policy。
- 当前 matcher 保持朴素实现，hit policy 对齐 Drools Agenda 的冲突解决语义。
- 不在 M4 实现 Rete/Phreak；只保留替换 matcher 的边界。

### M5：Actions 和结果

- assign / event / invoke。
- Decision。
- updates / events。

### M6：Invocation Command

- `invoke` 只产生调用命令，不执行宿主函数。
- `invoke.args` 模板求值。
- `Decision.invocations` 记录 name、args、ruleId、bindings。
- 外部副作用、重试、超时和幂等由宿主或 Flow Runtime 负责。

### M6.1：运行时加固

- Canonical JSON 严格字段校验。
- schemaVersion / mode 校验。
- enabled 与 one / exists / not。
- 表达式引用编译期校验。
- event / invoke 模板预编译。
- Fact envelope 校验和精确整数比较。

### M7：表达式扩展

- 数值算术与一元负号。
- 数组字面量与 `in` / `not in`。
- 内置字符串、列表和 RFC 3339 日期纯函数。
- 不引入动态 Function Registry。

### M8.1：Plan 缓存

- 调用方持有、线程安全的有界 LRU Cache。
- Canonical JSON content hash。
- `Engine::from_json_cached`，不改变默认无缓存入口。

### M8.2：观测

- 同步 `Observer` 生命周期回调。
- 内置 `Collector`。
- 可选 `TracingObserver` adapter。

### M9.1：Memory type index

- execution-local Memory 持有 facts 和 fact type index。
- matcher 只查询对应 type 的候选 fact，并保持输入顺序。
- 不改变单次匹配、mode、hit policy 和 action 语义。

### M9.2：Alpha condition filtering

- 编译期按 binding 引用把 pattern condition 分类为 Alpha / Join。
- current-binding-only 与常量条件作为 Alpha 条件。
- Alpha 条件在 binding 展开前按候选 fact 求值并在本次规则匹配中复用。
- 保持 candidate、binding、one / exists / not 和短路语义。
- 不把 fact 相关结果放进 Plan Cache；M9.2 阶段尚不拆分混合谓词。

### M9.3：Beta join 优化

- 顶层 `&&` 拆成保持源码顺序的 Alpha / Join 谓词。
- 混合条件中的 Alpha 谓词按候选 fact 惰性复用，保持短路和错误语义。
- 为 `one` pattern 的首个 current/previous path 等式生成静态 Lookup 描述。
- 执行时为同类型字符串或布尔键构建有序 bucket。
- 路径、类型或 mode 不满足安全条件时回退有序扫描。
- 完整谓词仍在 lookup 选出的候选上执行。

### M9.3.1：Matcher 性能基线

- Criterion 只测 `Engine::execute`，排除 Rule IR 编译和 fixture clone。
- Alpha、indexed/fallback Beta Join、exists/not 覆盖三档 candidate 规模。
- benchmark 使用公开 API，不向 Engine、Memory 或 Decision 增加计数器。
- 复杂度模型和 baseline 流程记录在 `docs/benchmarks.md`。

### M9.3.2：编译与执行资源预算

- `Limits::default()` 为现有入口提供有限默认值，并允许宿主显式覆盖。
- 表达式 source bytes、tokens、parser nesting、AST depth 和 nodes 在编译阶段受限。
- 编译限制逐表达式应用，并限制 Rule JSON、规则数量、Pattern、Action、payloads 和
  vars 总量。
- fact 数量、Matcher candidate visits、partial bindings 和 Policy 前 aggregate hits 受限。
- 编译限制进入 Plan Cache key，执行限制由 Engine 独立持有。
- 超限统一返回 `ResourceLimitExceeded`。

### M9.3.3：数值等值 Join lookup

- expression 层提供与现有数字比较一致的内部等值键，matcher 不重复定义数字语义。
- JSON 整数与同值 integral float 共用 key，`2^53`、`2^63` 和 `u64::MAX` 边界保持精确。
- 同质数字候选使用 execution-local lookup；异构类型或无法安全取 key 时回退有序扫描。
- lookup 命中的候选仍执行完整谓词，保持严格类型错误、顺序、预算和执行隔离。
- Criterion 使用同一套数值 facts 对比 indexed 与故意不满足提取条件的 fallback。

### M9.3.4：组合等值 Join lookup

- 编译期收集条件开头连续且可安全索引的 direct path equality，遇到其他谓词立即停止。
- `Condition.lookups` 按源码顺序保存静态路径描述，不把运行时组合 key 放进 Plan。
- 单分量继续使用标量 key；多分量按顺序构造 composite key，不同位置可以使用不同标量类型。
- 任一分量路径、值或对应位置类型不安全时回退完整有序扫描，并保留严格错误语义。
- 支持组合分量引用不同的前序 binding，保持 candidate、binding、Hit 和执行隔离语义。
- Criterion 使用相同 facts 和谓词对比 composite 与仅首分量 lookup。

### M9.4：增量网络（后续）

- 已完成 M9.4.1：内部 FactHandle、handle-based scan binding 和 scan oracle 测试基础设施。
- 已完成 M9.4.2：test-only 单 Pattern Alpha 增量匹配、insert propagation、canonical settle
  和 scan differential；不接入 Engine。
- 已完成 M9.4.3：test-only 多 Pattern mode one、有序 Join propagation、prefix 去重、
  迟到 Fact 扩展和 ScanOracle differential；不接入 Engine。
- 已完成 M9.4.4：test-only exists/not ordered frontier、首 witness 短路、空 not 输出、
  prefix-local Join 量词和 not 下游逻辑失效；不接入 Engine。
- 已完成 M9.4.5：compiler、expression、matcher、incremental、executor、测试和文档职责重构。
- 已完成 M9.4.6：内部 update/retract、revision、反向依赖失效、frontier rewind 和
  lifecycle differential；不接入 Engine。
- 已完成 M9.4.7：aggregate live-state limits、transactional rollback、cold/mutation
  Criterion baseline；测量结果阻止当前全量重放增量匹配器接入生产。
- 已完成 M9.4.8：bulk load、affected-path replacement、Memory undo、传播期预算和重新测量；
  cold load 与无关 Fact scaling 已改善，但相关 Join mutation 仍显著慢于 scan。
- 已完成 M9.4.9：per-path derived ownership、O(selected paths) checkpoint、checked aggregate
  usage、revision overflow 原子性和真实无关 path scaling；跨 path 事务扫描已消除。
- 已完成 M9.4.10：公共业务结果统一为 `Decision`，内部实验实现统一使用 incremental、Index、
  State 和 Records 的上下文命名，移除容易误导的旧实验术语。
- 已完成 path-local Join lookup：增量 State 按 path/stage 惰性建立 equality buckets，生命周期
  mutation 只维护变化 Fact 对应的 bucket，key shape 不兼容时回退有序候选扫描，snapshot 与
  propagation 共用候选选择和 fallback 语义。
- 已完成重复 prefix propagation 消除：一次 path rebuild 内对已消费插入位置的下游
  `(path, Pattern position, prefix)` 只传播一次。
- 已完成入口传播去重：affected-path rebuild 每条 path 只从 Pattern 位置 `0` 启动完整
  propagation，连续 leading `not` 在入口前沿 active 时从下一个位置继续一次空前缀传播，
  保持量词、错误顺序、资源限制和事务回滚语义；100 / 1,000 Facts 的 cold incremental
  quick benchmark 为 264 us / 2.46 ms，affected update 为 238 us / 2.29 ms。
- 已完成局部派生状态复用：按 FactHandle 精确失效 evaluation、frontier 和 Alpha 结果，保留
  未受影响的前缀记录，按候选位置回退量词 frontier，并通过 State-owned undo log 恢复派生
  记录、反向依赖、usage、Memory 和 lookup bucket。补充 joined prefix、量词、strict error、
  资源限制和事务回滚测试，并加入 incremental insert/update/retract 与 scan 对照 benchmark。
- 下一步：继续针对派生记录生命周期和真实负载评估增量后端，生产 matcher 继续保持 scan 实现。
- 增量匹配。
- 根据业务负载评估 path-local index、增量失效和传播调度，不预设外部引擎架构。

### M10：外部表示和流程编排

- DSL parser，参考 gengine 的 DSL/AST 思路。
- Decision Table compiler。
- 已完成 M10.1：独立 `flows` crate、JSON DAG 编译、typed component factory、
  relation type 路由、FIFO fan-out、运行隔离、资源限制和 `decision` 适配器。
- Flow runtime 调用 `rules::Engine`，不进入 `runtime/match.rs`。
- 后续 Flow 能力：显式并发策略、显式分支聚合、重试和外部组件；各自需要独立
  OpenSpec 和资源/取消语义。

## 17. 第一版验收标准

给定如下输入：

```text
RuleSet:
  user.level == 'vip'
  order.userId == user.id
  order.amount >= 5000
  then order.discount = 0.8

Facts:
  User:user_001 level=vip
  Order:order_001 userId=user_001 amount=6000
```

系统应能：

- 成功编译 JSON Rule IR。
- 成功执行多事实匹配。
- 生成一条 hit。
- 执行 assign action。
- 返回 updates，订单 discount 为 `0.8`。
- `Observer` 已记录关键执行阶段，fastrace 作为可选宿主集成继续接入。
