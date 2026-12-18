# 规则引擎设计草案

## 1. 目标

本规则引擎希望同时吸收几类成熟项目的优点：

- Drools：多事实匹配、复杂决策、Agenda、规则优先级、可解释执行。
- RuleGo：流程/节点编排，使用 JSON 规则链描述业务流程。
- Microsoft RulesEngine：JSON 化规则、表达式规则、嵌套规则、规则执行结果树。
- gengine：动态 DSL、运行时加载规则、和宿主语言函数/对象集成。

核心方向是：DSL、JSON Rule、Decision Table 都只是规则的不同外部表示，最终统一编译为 Rule IR，由同一个规则内核执行。

```text
DSL Rule ─────────┐
JSON Rule ────────┼── Rule IR ── Matcher ── Policy ── Executor ── Result / Events / Updated Facts
Decision Table ───┘
```

第一阶段优先建设规则决策内核，流程/节点编排作为第二层能力接入。

## 2. 非目标

第一阶段暂不追求以下能力：

- 完整 Rete/Phreak 级别的推理网络。
- Truth Maintenance System。
- 长事务工作流和人工审批流。
- 任意脚本执行能力。
- 复杂 BPMN 语义。
- 完整可视化编辑器。
- 多租户规则管理平台。

这些能力可以预留扩展点，但不进入 MVP 范围。

## 3. 核心概念

### 3.1 Fact

Fact 是规则引擎处理的业务事实，可以是用户、订单、商品、风控信息、支付信息等。

示例：

```json
{
  "type": "Order",
  "id": "order_001",
  "data": {
    "userId": "user_001",
    "amount": 12000,
    "riskLevel": null
  }
}
```

规则不只面对一条输入 JSON，而是面对一组 facts。

### 3.2 Working Memory

Working Memory 是一次规则执行中的事实集合。

第一阶段使用 stateless 模式：

```text
输入 facts
  ↓
构建 Working Memory + fact type index
  ↓
执行规则
  ↓
返回结果
  ↓
销毁 Working Memory
```

后续可以扩展 stateful 模式，支持 facts 持续 insert、update、retract。

当前 stateless Memory 每次执行创建一次，并按 fact type 保存输入位置索引。matcher
只遍历 pattern type 对应的候选 facts；索引不跨执行共享，也不进入 Plan Cache。

### 3.3 RuleSet

RuleSet 是一组规则的集合，是规则执行的基本单位。

### 3.4 Rule

Rule 由条件和动作组成：

```text
when: 哪些 facts 满足什么条件
then: 满足后执行什么动作
```

### 3.5 Pattern

Pattern 描述一类 fact 的匹配条件，并可以绑定变量。

示例：

```text
user: User(user.level == "vip")
order: Order(order.userId == user.id && order.amount > 10000)
```

### 3.6 Hit Policy

Hit policy 负责对 matcher 产出的 hits 排序和筛选。

当多条规则同时满足时，matcher 先产出 hits，再按优先级和冲突策略决定后续执行范围。

### 3.7 Action

Action 是规则命中后执行的动作。第一阶段只支持受控动作，不允许任意代码执行。

内置动作：

- `assign`：修改 fact 字段。
- `event`：产生事件。
- `invoke`：产生交给宿主或 Flow Runtime 的调用命令。

## 4. 总体架构

```text
┌──────────────────────────────────────────┐
│ Rule Frontends                            │
│ - JSON Rule                               │
│ - DSL Rule                                │
│ - Decision Table                          │
└───────────────────┬──────────────────────┘
                    │ parse / compile
                    ▼
┌──────────────────────────────────────────┐
│ Rule IR                                   │
│ 统一规则中间表示                           │
└───────────────────┬──────────────────────┘
                    │
                    ▼
┌──────────────────────────────────────────┐
│ Runtime                                  │
│ - Working Memory                          │
│ - Expression Engine                       │
│ - Matcher                                 │
│ - Policy                                  │
│ - Executor                                │
│ - Observability Hooks                     │
└───────────────────┬──────────────────────┘
                    │
                    ▼
┌──────────────────────────────────────────┐
│ Results                                  │
│ - Decision                                │
│ - Updated Facts                           │
│ - Events                                  │
│ - Observer / tracing events                │
└──────────────────────────────────────────┘
```

## 5. Rule IR

Rule IR 是系统最核心的数据结构。JSON、DSL、Decision Table 都必须能映射到 Rule IR。

建议结构：

```json
{
  "id": "high_risk_order",
  "name": "高风险订单",
  "description": "新用户大额订单标记为高风险",
  "enabled": true,
  "rank": 100,
  "when": [
    {
      "as": "user",
      "type": "User",
      "where": "user.level == 'new'"
    },
    {
      "as": "order",
      "type": "Order",
      "where": "order.userId == user.id && order.amount > 10000"
    }
  ],
  "then": [
    {
      "type": "assign",
      "target": "order.riskLevel",
      "value": "'high'"
    },
    {
      "type": "event",
      "event": "RiskDetected",
      "payload": {
        "orderId": "{{order.id}}",
        "riskLevel": "{{order.riskLevel}}"
      }
    }
  ],
  "metadata": {
    "owner": "risk-team",
    "version": "1.0.0"
  }
}
```

字段说明：

| 字段 | 说明 |
|---|---|
| `id` | 规则唯一标识 |
| `name` | 规则名称 |
| `description` | 规则描述 |
| `enabled` | 是否启用 |
| `rank` | 优先级，数值越大越先执行 |
| `agendaGroup` | 后续 Agenda 分组能力；当前必须省略或为 null |
| `activationGroup` | 后续互斥执行能力；当前必须省略或为 null |
| `noLoop` | 后续循环抑制能力；当前必须省略或为 false |
| `when` | fact pattern 列表 |
| `then` | action 列表 |
| `metadata` | 扩展元数据 |

## 6. JSON Rule

JSON Rule 是机器友好的规则格式，适合 API、存储、可视化编辑器生成。

示例：

```json
{
  "id": "vip_discount",
  "name": "VIP 大额订单折扣",
  "rank": 100,
  "when": [
    {
      "as": "user",
      "type": "User",
      "where": "user.level == 'vip'"
    },
    {
      "as": "order",
      "type": "Order",
      "where": "order.userId == user.id && order.amount >= 5000"
    }
  ],
  "then": [
    {
      "type": "assign",
      "target": "order.discount",
      "value": "0.8"
    },
    {
      "type": "event",
      "event": "DiscountApplied",
      "payload": {
        "orderId": "{{order.id}}",
        "discount": "{{order.discount}}"
      }
    }
  ]
}
```

JSON Rule 可以直接作为 Rule IR，也可以是 Rule IR 的序列化格式。

## 7. DSL Rule

DSL Rule 是人类友好的规则格式，适合开发者、技术运营手写，适合代码仓库管理。

示例：

```text
rule "VIP 大额订单折扣" rank 100
when
  user: User(user.level == "vip")
  order: Order(order.userId == user.id && order.amount >= 5000)
then
  order.discount = 0.8
  event("DiscountApplied", {
    orderId: order.id,
    discount: order.discount
  })
end
```

DSL 的边界：

- DSL 第一阶段是规则声明语言，不是完整脚本语言。
- 不支持任意 `for`、`while`、动态 import、反射调用。
- 所有能力必须可以映射到 Rule IR。
- DSL 中的函数调用必须走白名单。

DSL 与 JSON Rule 的关系：

```text
DSL Rule ── parse ── Rule IR ── serialize ── JSON Rule
JSON Rule ── parse ── Rule IR ── render ── DSL Rule
```

只要 DSL 不超出 Rule IR 能力边界，二者可以互相转换。

## 8. Decision Table

Decision Table 是业务友好的规则格式，适合大量同结构规则的维护。

Decision Table 本质上也是规则的一种外部表示：

```text
Decision Table ── compile ── Rule IR
```

适合场景：

- 价格规则。
- 折扣规则。
- 风控分级。
- 准入规则。
- 赔付规则。
- 费用计算。
- 税率匹配。
- 客服分流。

示例表：

| 规则名 | 优先级 | user.level | order.amount | order.discount | 事件 |
|---|---:|---|---|---:|---|
| VIP 大额订单折扣 | 100 | vip | >= 5000 | 0.8 | DiscountApplied |
| 普通用户折扣 | 50 | normal | >= 1000 | 0.95 | DiscountApplied |

等价 Rule IR：

```json
[
  {
    "name": "VIP 大额订单折扣",
    "rank": 100,
    "when": [
      {
        "as": "user",
        "type": "User",
        "where": "user.level == 'vip'"
      },
      {
        "as": "order",
        "type": "Order",
        "where": "order.amount >= 5000"
      }
    ],
    "then": [
      {
        "type": "assign",
        "target": "order.discount",
        "value": "0.8"
      },
      {
        "type": "event",
        "event": "DiscountApplied"
      }
    ]
  }
]
```

Decision Table 的规则：

- 每一行默认编译为一条规则。
- 条件列映射到 `when`。
- 结果列映射到 `then`。
- 空值默认表示“不限制”，具体语义需要在表规范中明确。
- 区间表达如 `>= 5000`、`1000..5000` 需要统一解析。
- 命中策略需要显式定义，例如 `first-hit`、`all-hit`、`priority-hit`。
- 需要提供冲突检测，例如同一条件范围下产生互斥结果。

第一阶段可以先定义 Decision Table 规范，等 Rule IR 稳定后再实现编译器。

## 9. 表达式引擎

表达式引擎是 JSON Rule、DSL Rule、Decision Table、Flow Edge Condition 的共同基础。

当前已实现能力：

- 字段访问：`order.amount`。
- 比较：`>`, `>=`, `<`, `<=`, `==`, `!=`。
- 逻辑：`&&`, `||`, `!`。
- 算术：`+`, `-`, `*`, `/`, `%`。
- 数组字面量和 `in` / `not in`。
- 内置字符串、列表和 RFC 3339 日期纯函数。
- 变量引用：`order.userId == user.id`。

已实现显式空值安全访问和数组、对象下标访问。后续目标能力包括高阶集合函数和受控
扩展函数。

不支持：

- 任意代码执行。
- 文件、网络、系统命令访问。
- 反射。
- 动态加载外部模块。
- 修改宿主运行时对象，除非通过受控 action。

## 10. 多事实匹配

多事实匹配是区别于普通表达式规则的核心能力。

示例：

```text
user: User(user.level == "new")
order: Order(order.userId == user.id && order.amount > 10000)
product: Product(product.id == order.productId && product.category == "high-risk")
```

当前执行策略使用 type index、有序 Alpha / Join predicates 和受控 Beta lookup：

```text
1. Memory 按 fact type 建立执行级索引。
2. 编译期按顶层 `&&` 拆分并逐个分类 Alpha / Join predicate。
3. Alpha-only 条件提前过滤，混合条件中的 Alpha predicate 保持源码顺序并惰性复用。
4. 条件开头连续的安全路径等值 Join 使用单键或组合 execution-local lookup。
5. lookup 选出的候选仍执行完整 predicates。
6. 每个最终 binding 生成一条 rule hit。
```

后续优化方向：

- range index。
- 可复用的 Alpha/Beta node。
- 增量匹配。

## 11. Hit Policy 和冲突解决

当规则条件满足时，不立即执行 action，而是先生成 hit，再由 hit policy 排序和筛选。

Hit 包含：

```json
{
  "ruleId": "high_risk_order",
  "rank": 100,
  "bindings": {
    "user": "User:user_001",
    "order": "Order:order_001"
  }
}
```

第一阶段支持：

- `rank`：优先级排序。
- `enabled`：规则启停。

后续支持：

- `noLoop`：防止自身重复激活。
- `activationGroup`：互斥组，组内一条规则执行后取消其他 hit。
- `agendaGroup` focus。
- `ruleflowGroup`。
- timer。
- calendar。
- lock-on-active。

## 12. Action 设计

第一阶段内置三类 action。

### 12.1 assign

修改 fact 字段。

```json
{
  "type": "assign",
  "target": "order.riskLevel",
  "value": "'high'"
}
```

### 12.2 event

产生事件。

```json
{
  "type": "event",
  "event": "RiskDetected",
  "payload": {
    "orderId": "{{order.id}}",
    "riskLevel": "{{order.riskLevel}}"
  }
}
```

### 12.3 invoke

产生定向调用命令。

```json
{
  "type": "invoke",
  "name": "risk.notify",
  "args": {
    "orderId": "{{order.id}}"
  }
}
```

规则引擎只渲染 `args` 并把命令写入 `Decision.commands`，不直接调用宿主函数。
宿主或后续 Flow Runtime 负责执行副作用以及超时、重试和幂等控制。

## 13. Decision 和链路追踪

规则执行结果保留业务必要输出；详细链路、性能和调试信息通过 `Observer` 和可选的 `tracing` 适配器采集，不在规则引擎中自研完整 Trace 结构。

Decision 示例：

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
  "events": [
    {
      "ruleId": "high_risk_order",
      "name": "RiskDetected",
      "payload": {
        "orderId": "order_001",
        "riskLevel": "high"
      }
    }
  ],
  "updates": [],
  "commands": [],
  "facts": [{"type": "Order", "id": "order_001", "data": {"amount": 10000}}],
  "stats": {
    "rules": 1, "patterns": 1, "visits": 1, "bindings": 1,
    "hits": 1, "selected": 1, "actions": 1,
    "events": 1, "commands": 0, "updates": 0
  }
}
```

失败通过 `Result<Decision, Error>` 返回；当前 Decision 不包含失败条件诊断，详细诊断交给 Observer 或 tracing 系统。

Observer 或 tracing 埋点需要覆盖：

- 哪些规则被评估。
- 哪些规则命中。
- 哪些条件失败。
- 失败原因是什么。
- 哪些 action 被执行。
- facts 被如何修改。
- 产生了哪些事件。

## 14. 流程/节点编排

独立的 `flows` crate 负责流程编排。`decision` 节点根据 `rules::Engine` 的执行结果，沿 `matched` 或 `unmatched` 路由选择后续节点。
默认输出完整 Decision。多个规则节点直接串联时，在中间节点设置 `"output": "facts"`，
下游接收更新后的 Fact 数组和原始 metadata。需要事件或命令时保留完整输出交给宿主消费。
见[订单流程](../flows/examples/orders/flow.json)。

示例：

```json
{
  "id": "order_flow",
  "entry": "risk_rules",
  "nodes": [
    {
      "id": "risk_rules",
      "kind": "decision",
      "config": {
        "rules": {
          "schemaVersion": "1.0",
          "id": "order_risk_rules",
          "rules": []
        }
      }
    },
    {
      "id": "manual_review",
      "kind": "review"
    },
    {
      "id": "auto_approve",
      "kind": "approve"
    }
  ],
  "edges": [
    {
      "from": "risk_rules",
      "to": "manual_review",
      "route": "matched"
    },
    {
      "from": "risk_rules",
      "to": "auto_approve",
      "route": "unmatched"
    }
  ]
}
```

职责划分：

```text
规则引擎：判断和推导。
流程引擎：步骤和动作。
表达式引擎：条件和计算。
```

流程定义、组件配置和边在执行前编译为不可变 `Plan`。`max_definition_bytes` 限制文本的原始字节数或结构化值的紧凑 JSON 字节数。
文本入口还会拒绝重复键。图结构校验通过后再构建组件。组件显式返回
`Outcome`，由 `Runner` 以 FIFO 顺序负责路由、fan-out、运行隔离和资源限制。
默认串行，可显式开启有界并发或用 `join` 声明汇聚来源。重试和持久化由宿主负责。

## 15. MVP 范围

第一阶段建议交付：

- Stateless Engine。
- Rule IR。
- JSON Rule。
- DSL Rule 语法预留，不在第一阶段实现 parser。
- 表达式引擎。
- 多事实匹配。
- rank 优先级。
- assign / event / invoke 三类 action。
- Decision。
- 调用方持有的有界 Plan 缓存。
- 逐表达式编译限制，以及 facts、candidate visits、bindings、hits 的执行预算。
- 独立的 `flows` 运行时和 `decision` 节点。
- Decision Table 规范草案。

暂不实现：

- Stateful Working Memory。
- 完整 Rete。
- Truth Maintenance。
- 任意脚本 DSL。
- 可视化编辑器。
- 决策表 Excel 导入器。
- 复杂流程编排运行时。
- 更完整的 tracing 集成能力。

## 16. 演进路线

### 阶段一：轻量规则内核

- JSON Rule。
- Stateless 执行。
- fact type index、有序 Alpha / Join predicates 与受控 Beta equality lookup。
- Expression AST。
- Hit policy 排序。
- assign / event / invoke action。
- 调用方持有的 Plan 缓存。
- 业务结果可解释，详细链路追踪交给 Observer 或 tracing 系统。

### 阶段二：规则治理和决策表

- Decision Table 编译器。
- DSL Rule parser。
- 规则冲突检测。
- 规则版本。
- 规则测试用例。
- 规则模拟运行。

### 阶段三：匹配算法优化

- 已完成：编译期有序 Alpha / Join predicates 与 execution-local Alpha 结果复用。
- 已完成：安全字符串/布尔/数值单键与组合路径等值 Beta lookup 和有序扫描回退。
- 已完成：Alpha、单键/组合 Beta lookup/fallback、exists/not 的 Criterion 性能基线。
- 已完成 M9.4.1：Memory 内部 FactHandle 和 scan oracle，为增量生命周期测试提供基线。
- 已完成 M9.4.2：test-only insert Alpha 增量匹配，并验证 canonical error/Hit order parity。
- 已完成 M9.4.3：test-only 多 Pattern mode one、有序 Join propagation 和 prefix 去重，
  并验证迟到 Fact、错误顺序和资源边界 parity。
- 已完成 M9.4.4：test-only exists/not ordered frontier、首 witness 短路、空 not 输出和
  prefix-local Join 量词，并验证 not 下游逻辑失效与 ScanOracle parity。
- 已完成 M9.4.5：内部模块、测试、benchmark 和文档职责重构。
- 已完成 M9.4.6：内部 update/retract、revision、反向依赖失效、frontier rewind 和
  lifecycle differential；仍保持 test-only。
- 已完成 M9.4.7：aggregate live-state limits、transactional rollback 和 lifecycle
  Criterion baseline；当前全量重放性能不满足生产切换条件。
- 已完成 M9.4.8：bulk load、affected-path replacement、Memory undo 和 propagation budget；
  cold load 不再逐 Fact clone State，无关 Facts 不触发 path rebuild，但相关 Join path 仍需 lookup。
- 已完成 M9.4.9：每条 rule path 独立拥有派生记录，事务 checkpoint 不再扫描无关 path；
  aggregate dependency/revision overflow 保持原子失败，并补齐真实无关 path 测量。
- 已完成 M9.4.10：业务结果使用 `Decision`，内部实验实现使用 incremental、Index、State、
  Records 的上下文命名，移除容易误导的旧实验术语。
- 已完成入口传播去重：affected-path rebuild 每条 path 只从 Pattern 位置 `0` 启动完整
  propagation，连续 leading `not` 在入口前沿 active 时从下一个位置继续一次空前缀传播，
  保持量词、错误顺序、资源限制和事务回滚语义。
- 已完成局部派生状态复用：变更 FactHandle 只失效依赖它的 evaluation、frontier 和 Alpha
  结果，其他前缀继续复用已有记录。update、retract 和 insert 分别执行局部重算、候选位置
  回退和新入口传播，State-owned undo log 保证资源限制或传播错误时恢复记录、依赖、Memory
  与 lookup。补充多前缀 joined rule、exists/not、strict error 和 rollback differential 测试。
- 后续：range lookup。
- 增量匹配。
- 按实际负载设计 path-local index、增量失效和传播调度。

说明：

- 当前 matcher 已优化单事实 Alpha，以及条件开头连续的单键/组合路径等值 Join；其余 Join
  保持有序扫描。
- Drools 的 Working Memory、Pattern Matching、Agenda、Rule Execution 是核心参考模型。
- Drools 的 Rete/Phreak 属于后续性能优化，不在第一阶段强行实现。

### 阶段四：流程编排

- 已完成 M10.1：独立 `flows` crate、JSON DAG、注册式组件、relation type 路由、FIFO
  fan-out、运行隔离、资源限制、截止时间/取消控制和规则节点集成。
- 已完成 P5 的批量执行、有界并发和显式汇聚。宿主提供外部组件、重试与持久化。

说明：

- RuleGo 作为流程/节点编排参考，不进入规则 matcher 核心。
- 规则引擎只作为流程节点能力被调用，例如 `rules/execute`。
- 流程层按逻辑步骤分发结果，`join` 只合并同一次运行中指定来源的消息。
  批量执行时，并发额度用于不同输入，单条输入内部串行。

### 阶段五：高级推理

- Stateful Working Memory。
- insert / update / retract。
- Agenda group。
- activation group 完整语义。
- 增量匹配。
- Truth Maintenance。

### 参考项目吸收点

| 项目 | 吸收点 | 放置位置 |
|---|---|---|
| Drools | Working Memory、Pattern Matching、Agenda、rank、policy、后续 Rete/Phreak 优化 | 规则运行时 |
| Microsoft RulesEngine | JSON 化规则、表达式规则、执行结果树、轻量 API | JSON Rule IR / Decision / Engine API |
| gengine | DSL 到 AST、运行时加载、rank | DSL parser / Expression |
| RuleGo | JSON 规则链、节点编排、relation type 路由 | `flows` crate |

明确边界：

- `runtime/match.rs` 只负责 rule condition matching。
- `runtime/policy.rs` 负责 hit 排序和 policy 冲突解决。
- `runtime/executor.rs` 负责 action 执行。
- 流程编排由独立 `flows` crate 承担，不和 matcher 混在一起。

## 17. 设计原则

- 一套语义，多种表示：DSL、JSON、Decision Table 共享 Rule IR。
- 规则负责判断和推导，流程负责步骤和动作。
- 表达式能力受控，默认不允许任意代码执行。
- 多事实匹配是一等能力。
- 执行结果保留业务解释信息，执行链路通过 observer 接入的 tracing 系统观测。
- 先做 stateless，再做 stateful。
- 先做 type index 和 Alpha 过滤，再优化 Join，最后评估网络化。
- 扩展点必须显式注册，避免隐式调用宿主能力。
