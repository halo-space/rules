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
Output
```

第一阶段只支持符合 Rule IR 规范的 JSON 输入，不实现 DSL、Decision Table、可视化编辑器。

## 2. MVP 范围

必须实现：

- JSON Rule IR 加载。
- `Raw` / `Typed` / `Compiled` 结构。
- 表达式解析为 AST。
- 表达式求值。
- Stateless WorkingMemory。
- 多事实匹配。
- Hit policy 排序。
- hitPolicy：`all`、`first`、`priority`、`unique`。
- Action：`assign`、`event`、`invoke`。
- Output。
- Plan 缓存接口预留。
- `fast/fastrace` 埋点预留。

暂不实现：

- DSL parser。
- Decision Table compiler。
- 可视化编辑器。
- Stateful WorkingMemory。
- Rete/Alpha-Beta 网络。
- 自研详细 Trace。
- 复杂 action error policy。

## 3. 对外 API

正常业务代码不应该感知 `Raw`、`Typed`、`Compiled`、`Plan` 这些内部阶段。

主入口：

```rust
let output = Engine::from_json(rule_json)?.execute(facts)?;
```

等价的两步写法：

```rust
let engine = Engine::from_json(rule_json)?;
let output = engine.execute(facts)?;
```

一次性执行可以提供便捷函数：

```rust
let output = rules::evaluate(rule_json, facts)?;
```

需要注册函数、action、缓存、执行选项时，用 builder：

```rust
let engine = Engine::builder()
    .function("string.contains", string_contains)
    .action("risk.notify", notify)
    .cache(cache)
    .from_json(rule_json)?;

let output = engine.execute(facts)?;
```

推荐公共 API：

```rust
pub struct Engine {
    plan: Arc<Plan>,
}

impl Engine {
    pub fn from_json(input: impl AsRef<str>) -> Result<Self, Error>;

    pub fn builder() -> Builder;

    pub fn execute(&self, facts: impl IntoFacts) -> Result<Output, Error>;

    pub fn execute_with(
        &self,
        facts: impl IntoFacts,
        options: ExecuteOptions,
    ) -> Result<Output, Error>;
}

pub fn evaluate(input: impl AsRef<str>, facts: impl IntoFacts) -> Result<Output, Error> {
    Engine::from_json(input)?.execute(facts)
}
```

API 取向：

- `from_json` 表达“从 JSON 规则定义构造引擎”，比 `load_json` 更符合 Rust 构造习惯。
- `Engine::from_json(rule_json)?.execute(facts)?` 作为最常用路径。
- `Plan` 是 `Engine` 内部持有的可复用执行结构，不作为常规业务入口暴露。
- `Raw`、`Typed`、`Compiled` 是编译管线内部结构，第一阶段最多 `pub(crate)`。
- `Output` 是执行结果，业务代码可以读取命中规则、事件、修改后的 facts、调用结果和错误。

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
    output.rs
    fact.rs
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
    working_memory.rs
    matcher.rs
    hit.rs
    policy.rs
    executor.rs
    context.rs
  action.rs
  action/
    registry.rs
    assign.rs
    event.rs
    invoke.rs
  observability.rs
  observability/
    fastrace.rs
  cache.rs
  cache/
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
| 执行结果 | `Output` | `RuleExecutionResult` / `ExecutionResult` / `Execution` |
| 错误 | `Error` | `RuleError` |
| 缓存存储 | `Cache` | `RuleSetCache` / `SetCache` |

实体本身仍然可以叫 `Rule`、`Pattern`、`Action`，因为它们表达的是领域对象，而不是重复命名前缀。

第一阶段内部可以直接使用这些核心类型：

```rust
Raw
Typed
Compiled
Plan
Output
```

如果实现放在单文件 `rules.rs`，这些类型就直接定义在 `rules.rs` 里；如果后续拆模块，也保持对外 API 名称不变。

### 5.1 Raw

Raw 结构直接对应 JSON Rule IR，用于 serde 反序列化。

```rust
// in rules.rs, or model/raw.rs if modules are split later
pub struct Raw {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub mode: Option<String>,
    pub hit_policy: Option<String>,
    pub globals: Vec<RawGlobalParam>,
    pub rules: Vec<RawRule>,
    pub metadata: serde_json::Value,
}
```

Raw 层尽量宽松，保留输入错误的上下文，方便返回清晰错误。该类型是内部编译结构，不作为常规业务 API 暴露。

### 5.2 Typed

Typed 结构是规范化后的规则集。

```rust
// in rules.rs, or model/typed.rs if modules are split later
pub struct Typed {
    pub schema_version: String,
    pub id: SetId,
    pub name: String,
    pub mode: ExecutionMode,
    pub hit_policy: HitPolicy,
    pub globals: Vec<GlobalParam>,
    pub rules: Vec<Rule>,
}

pub enum ExecutionMode {
    Stateless,
}

pub enum HitPolicy {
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

### 5.3 Expression AST

```rust
pub enum Expr {
    Null,
    Bool(bool),
    Number(Decimal),
    String(String),
    Array(Vec<Expr>),
    Object(Vec<(String, Expr)>),
    Identifier(String),
    FieldAccess(Box<Expr>, String),
    SafeFieldAccess(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Unary { op: UnaryOp, expr: Box<Expr> },
    Binary { op: BinaryOp, left: Box<Expr>, right: Box<Expr> },
    Invoke { name: String, args: Vec<Expr> },
}
```

第一版可以先不支持 object literal，如果 action payload 直接使用 JSON template 即可。

### 5.4 Compiled

```rust
// in rules.rs, or model/compiled.rs if modules are split later
pub struct Compiled {
    pub id: SetId,
    pub name: String,
    pub hit_policy: HitPolicy,
    pub globals: Vec<CompiledGlobalParam>,
    pub rules: Vec<CompiledRule>,
}

pub struct CompiledRule {
    pub id: RuleId,
    pub name: String,
    pub enabled: bool,
    pub salience: i32,
    pub sequence: usize,
    pub activation_group: Option<String>,
    pub patterns: Vec<CompiledPattern>,
    pub actions: Vec<CompiledAction>,
}

pub struct CompiledPattern {
    pub binding: BindingName,
    pub fact_type: FactType,
    pub where_expr: Expr,
    pub cardinality: Cardinality,
}
```

### 5.5 Plan

```rust
// in rules.rs, or runtime.rs if modules are split later
pub struct Plan {
    pub compiled: Arc<Compiled>,
    pub execution: ExecutionPlan,
}

pub struct ExecutionPlan {
    pub rules: Vec<PlannedRule>,
    pub policy_sort: PolicySort,
}
```

第一阶段 `ExecutionPlan` 可以很轻，不做复杂网络优化。

Plan 是 `Engine` 内部持有的可复用执行结构，不作为常规业务入口暴露。

### 5.6 Fact

```rust
pub struct Fact {
    pub fact_type: FactType,
    pub id: FactId,
    pub data: serde_json::Value,
}
```

第一阶段 facts 使用 JSON value 承载，后续再支持 Rust struct adapter。

### 5.7 ExecutionContext

```rust
pub struct ExecutionContext<'a> {
    pub set_id: &'a SetId,
    pub working_memory: WorkingMemory,
    pub globals: EvalScope,
    pub events: Vec<Event>,
    pub updated_facts: Vec<UpdatedFact>,
    pub action_registry: &'a ActionRegistry,
    pub function_registry: &'a FunctionRegistry,
}
```

fastrace context/span 通过 observability 模块接入，避免核心类型强依赖具体 tracing 实现。

## 6. 错误类型

建议统一错误结构：

```rust
pub struct Error {
    pub code: ErrorCode,
    pub message: String,
    pub path: Option<String>,
    pub rule_id: Option<RuleId>,
}
```

错误码先覆盖：

```text
RULESET_SCHEMA_INVALID
RULE_DUPLICATED_ID
PATTERN_DUPLICATED_BINDING
PATTERN_UNKNOWN_REFERENCE
EXPRESSION_PARSE_ERROR
EXPRESSION_EVAL_ERROR
ACTION_UNKNOWN_TYPE
ACTION_TARGET_NOT_FOUND
INVOKE_ACTION_NOT_REGISTERED
FACT_TYPE_NOT_FOUND
HIT_POLICY_CONFLICT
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

Engine { plan }
```

每个阶段都应该单独可测试。

## 8. 执行流程

对外执行入口是 `Engine::execute`：

```rust
impl Engine {
    pub fn execute(&self, facts: impl IntoFacts) -> Result<Output, Error>;

    pub fn execute_with(
        &self,
        facts: impl IntoFacts,
        options: ExecuteOptions,
    ) -> Result<Output, Error>;
}
```

执行步骤：

```text
1. 创建 ExecutionContext。
2. 构建 WorkingMemory。
3. 遍历规则并执行 matcher。
4. 生成 hits。
5. hit policy 排序和筛选。
6. 应用 hitPolicy。
7. 执行 actions。
8. 返回 Output。
```

## 9. 表达式实现顺序

第一版表达式引擎按以下顺序实现：

1. Lexer：标识符、数字、字符串、操作符、括号。
2. Parser：Pratt parser 或递归下降。
3. AST。
4. EvalValue。
5. 字段访问。
6. 比较和逻辑运算。
7. 函数注册表。
8. 模板表达式。

第一批必须支持表达式：

```text
order.amount >= 5000
user.level == 'vip'
order.userId == user.id && order.amount > 10000
user.address?.city == 'Shanghai'
list.contains(user.tags, 'vip')
```

## 10. Matcher 实现顺序

第一版使用朴素 matcher。

```rust
fn match_rule(rule: &PlannedRule, wm: &WorkingMemory, ctx: &ExecutionContext) -> Result<Vec<BindingSet>, Error>;
```

实现步骤：

1. 从 `factsByType` 获取候选 facts。
2. 按 pattern 顺序扩展 binding。
3. 对每个 binding 执行 where 表达式。
4. 输出 binding sets。

先实现 `cardinality = one`，再实现 `exists` 和 `not`。

## 11. Hit Policy 实现顺序

```rust
pub struct Hit {
    pub rule_index: usize,
    pub rule_id: RuleId,
    pub salience: i32,
    pub sequence: usize,
    pub binding_sequence: usize,
    pub bindings: BindingSet,
}
```

排序：

```text
salience desc
sequence asc
binding_sequence asc
```

hitPolicy：

- `all`：全部执行。
- `first`：取第一条。
- `priority`：取最高 salience 的所有 hit。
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
- 修改 WorkingMemory 中对应 fact 的 data。
- 记录 updatedFacts。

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

- name 必须注册。
- args 模板求值。
- 第一阶段同步调用。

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

第一阶段预留缓存接口：

```rust
// in cache.rs
pub trait Store {
    fn get(&self, key: &Key) -> Option<Arc<Plan>>;
    fn put(&self, key: Key, value: Arc<Plan>);
}
```

缓存 key：

```text
ruleset_id + schema_version + content_hash
```

先实现内存缓存即可，或者只预留 trait，不立刻使用。

## 15. 测试计划

### 15.1 编译测试

- 最小 JSON 可以通过 `Engine::from_json` 构建。
- 缺少必填字段报错。
- rule id 重复报错。
- pattern binding 重复报错。
- pattern 引用未知变量报错。
- action type 未知报错。
- invoke 未注册报错。

### 15.2 表达式测试

- 数字比较。
- 字符串比较。
- boolean 逻辑。
- 字段访问。
- 空值安全访问。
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

- salience 排序。
- 相同 salience 按 sequence 排序。
- hitPolicy all。
- hitPolicy first。
- hitPolicy priority。
- hitPolicy unique 冲突。
- activationGroup 互斥后续在完整 Agenda 语义中实现。

### 15.5 Action 测试

- assign 修改 fact。
- event 产生事件。
- invoke 调用注册动作。
- assign 目标不存在报错。
- event payload 模板求值。
- invoke args 模板求值。

### 15.6 端到端测试

- VIP 折扣规则。
- 高风险订单规则。
- 多订单多 hit。
- 执行结果包含 matched/events/updatedFacts。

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
- 内置函数注册表。

### M3：编译器

- 表达式编译。
- Compiled。
- Plan。

### M4：运行时

- WorkingMemory。
- Matcher。
- Hit policy。
- hitPolicy。
- 当前 matcher 保持朴素实现，hit policy 对齐 Drools Agenda 的冲突解决语义。
- 不在 M4 实现 Rete/Phreak；只保留替换 matcher 的边界。

### M5：Actions 和结果

- assign / event / invoke。
- Output。
- updatedFacts / events。

### M6：Action Registry

- `Engine::action(name, handler)`。
- `invoke` 调用注册动作。
- `invoke.args` 模板求值。
- Output.invocations 记录动作返回值。

### M7：观测和缓存

- Observer。
- fastrace adapter。
- Plan cache。

### M8：匹配算法优化

- WorkingMemory type index。
- Alpha condition cache。
- Beta join 优化。
- 增量匹配。
- 评估 Rete/Alpha-Beta 网络。
- 参考 Drools Phreak，但不影响 `Engine::execute` 对外 API。

### M9：外部表示和流程编排

- DSL parser，参考 gengine 的 DSL/AST 思路。
- Decision Table compiler。
- Flow runtime，参考 RuleGo 的节点、边、relation type 路由。
- Flow runtime 调用规则引擎，不进入 `runtime/matcher.rs`。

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
- 返回 updatedFacts，订单 discount 为 `0.8`。
- 通过 observer/fastrace 记录关键阶段。
