# Rule IR 结构规范

## 1. 目标

Rule IR 是规则引擎的统一中间表示。DSL Rule、JSON Rule、Decision Table 都必须先转换为 Rule IR，再交给统一运行时执行。

设计目标：

- 一套语义，多种外部表示。
- 支持多事实匹配。
- 支持可解释执行。
- 支持后续演进到 stateful、增量匹配、流程编排。
- 避免 DSL、JSON、Decision Table 各自拥有不同执行语义。

## 2. 顶层结构

Rule IR 顶层单位是 `RuleSet`。

Rule IR 的规范序列化格式是 JSON。本文档定义的 JSON 结构就是 Canonical JSON Rule IR。

第一阶段可以只支持这一种输入：用户直接提交符合本规范的 JSON，系统校验后加载执行。此时不存在额外转换步骤，`JSON Rule` 就是 `Canonical JSON Rule IR`。

后续如果增加 DSL Rule、Decision Table、在线可视化配置，它们也只需要转换为同一份 Canonical JSON Rule IR，再由代码层加载。

```text
DSL Rule ─────────┐
Decision Table ───┼── Canonical JSON Rule IR ── typed RuleSet ── execution plan
Visual Editor ────┘
JSON Rule ────────────────┘
```

代码层不直接解释 DSL 或表格，也不为多种输入分别实现执行逻辑。代码层只关心 Rule IR。

第一阶段推荐加载流程：

```text
1. 接收符合本规范的 JSON Rule IR。
2. 严格结构和语义校验，重复 JSON key 和未知字段直接报错。
3. JSON 反序列化为强类型 RuleSet 结构。
4. 表达式字符串解析为 Expression AST。
5. RuleSet 编译为执行计划。
6. 运行时执行计划并返回结果。
```

规则和 Flow 定义对每层对象的键先解码再判重，例如 `"a"` 与 `"\u0061"` 重名。
解析后递归按键排序，保留数组顺序。直接编译和缓存编译采用相同的模板字段顺序。
[外部消费工程](../ci/consumer/tests/json.rs)覆盖默认配置、`preserve_order`、`arbitrary_precision` 及两者组合，检查小数类型、重复键、完整决策和首个错误。

```json
{
  "schemaVersion": "1.0",
  "id": "order_risk_rules",
  "name": "订单风控规则集",
  "description": "订单风控相关规则",
  "mode": "stateless",
  "policy": "all",
  "imports": [],
  "payloads": [],
  "rules": [],
  "metadata": {}
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `schemaVersion` | string | 是 | 无 | Rule IR schema 版本，内部类型为 `schema::Version` |
| `id` | string | 是 | 无 | 规则集唯一标识 |
| `version` | string | 否 | 无 | 规则集业务版本 |
| `name` | string | 否 | 无 | 规则集名称 |
| `description` | string | 否 | `""` | 描述 |
| `mode` | enum | 否 | `stateless` | 执行模式，第一阶段只支持 `stateless` |
| `policy` | enum | 否 | `all` | 规则集命中策略 |
| `imports` | array | 否 | `[]` | 预留字段，当前必须为空 |
| `payloads` | array | 否 | `[]` | 规则集只读共享值 |
| `rules` | array | 是 | 无 | 规则列表 |
| `metadata` | object | 否 | `{}` | 扩展元数据 |

除类型明确写为 `string/null` 的字段外，“非必填”只表示字段可以省略，不表示可以
显式填写 JSON `null`。例如 `mode`、`policy`、`enabled`、`where`、
`payload` 和 `args` 填写 `null` 都会返回 `InvalidSchema`。

## 3. RuleSet.mode

第一阶段支持：

| 值 | 说明 |
|---|---|
| `stateless` | 每次执行构建新的 Working Memory，执行结束后丢弃状态 |

后续预留：

| 值 | 说明 |
|---|---|
| `stateful` | Working Memory 可持续存在，支持 insert/update/retract 后增量触发 |

## 4. RuleSet.policy

`policy` 描述规则集级别的命中策略。

第一阶段支持：

| 值 | 说明 |
|---|---|
| `all` | 执行所有命中的规则 |
| `first` | 按 hit policy 排序后只执行第一条命中规则 |
| `priority` | 执行最高优先级规则；若同优先级多条命中，按稳定排序继续执行 |
| `unique` | 期望最多一条规则命中，超过一条视为冲突 |

后续可扩展：

| 值 | 说明 |
|---|---|
| `collect` | 只收集命中结果，不执行 action |

## 5. Payload

编译器按声明顺序计算 `payloads`，并将只读结果保存到 Plan。条件、变量和动作可以复用这些值。
配置中的除零、类型不匹配等错误会在构建 Plan 时返回，失败的 Plan 不会进入缓存。

```json
{
  "name": "highRiskAmount",
  "type": "number",
  "value": 10000
}
```

字段说明：

| 字段 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `name` | string | 是 | payload 名称 |
| `type` | string | 否 | 类型声明 |
| `value` | any | 否 | 静态值 |
| `expression` | string | 否 | 表达式值 |

约束：

- `value` 和 `expression` 必须且只能提供一个。表达式只能引用此前声明的 payload。
- `max_payload_bytes` 默认 4 MiB，按各值的紧凑 JSON 字节数合计，名称不计入。计算期间构造的单个临时数组也受此上限约束。
- 表达式结果的 JSON 容器嵌套层数受 `max_expression_depth` 限制，跨声明引用也会计入。
- 同名 payload 不允许重复。
- payload 只读，规则 action 不允许修改 payload。

## 6. Rule

```json
{
  "id": "high_risk_order",
  "name": "高风险订单",
  "description": "新用户大额订单标记为高风险",
  "enabled": true,
  "rank": 100,
  "when": [],
  "then": [],
  "metadata": {}
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `id` | string | 是 | 无 | 规则唯一标识，规则集内唯一 |
| `name` | string | 否 | 无 | 规则名称 |
| `description` | string | 否 | `""` | 规则描述 |
| `enabled` | boolean | 否 | `true` | 是否启用 |
| `rank` | integer | 否 | `0` | 优先级，数值越大越先执行 |
| `agendaGroup` | string/null | 否 | `null` | 预留字段，当前必须为 `null` 或省略 |
| `activationGroup` | string/null | 否 | `null` | 预留字段，当前必须为 `null` 或省略 |
| `noLoop` | boolean | 否 | `false` | 预留字段，当前只能为 `false` 或省略 |
| `vars` | array | 否 | `[]` | 当前规则内只读表达式参数 |
| `when` | array | 是 | 无 | Pattern 列表 |
| `then` | array | 是 | 无 | Action 列表 |
| `metadata` | object | 否 | `{}` | 扩展元数据 |

约束：

- `id` 在 RuleSet 内必须唯一。
- `when` 至少包含一个 Pattern。
- `then` 可以为空，但空 action 规则必须显式标注用途，例如只做命中检测。
- `rank` 相同时，按规则在 RuleSet 中出现顺序稳定排序。

## 7. Var

`vars` 用于拆分当前规则的复杂表达式。编译器按声明顺序校验引用，运行时只计算实际访问的变量。
例如 `price` 定义为 `order.amount / order.qty`，条件 `order.qty != 0 && price > 10` 在数量为零时会跳过除法。

```json
{
  "name": "isLargeOrder",
  "expression": "order.amount >= highRiskAmount"
}
```

字段说明：

| 字段 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `name` | string | 是 | var 名称 |
| `expression` | string | 是 | 表达式 |

约束：

- 每个变量可以引用 `payloads`、此前声明的变量和使用位置可见的 Fact。禁止自引用和前向引用。
- `exists` 和 `not` 的候选只在当前 Pattern 内可见，依赖该候选的变量也遵守此限制。
- 计算结果只在当前候选或当前动作内复用。后续动作会基于前面 `assign` 写入的最新值重新求值。

## 8. Pattern

Pattern 描述一个 fact 绑定和匹配条件。

```json
{
  "as": "order",
  "type": "Order",
  "where": "order.userId == user.id && order.amount > 10000",
  "mode": "one"
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `as` | string | 是 | 无 | 绑定变量名 |
| `type` | string | 是 | 无 | fact 类型 |
| `where` | string | 否 | `true` | 匹配表达式 |
| `mode` | enum | 否 | `one` | 匹配基数 |

`mode` 第一阶段支持：

| 值 | 说明 |
|---|---|
| `one` | 每个匹配 fact 生成一个绑定 |
| `exists` | 只判断是否存在，不暴露具体集合 |
| `not` | 不存在满足条件的 fact 时匹配成功 |

后续可扩展：

| 值 | 说明 |
|---|---|
| `many` | 绑定一组 facts |
| `collect` | 聚合匹配 facts |

约束：

- `as` 在同一条 Rule 的 `when` 内必须唯一。
- `as` 必须符合表达式标识符语法，且不能使用保留关键字。
- Pattern 可以引用前面已经绑定的变量。
- Pattern 不允许引用后续尚未绑定的变量。
- Pattern 执行顺序即 `when` 数组顺序。

示例：

```json
{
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
  ]
}
```

## 9. Action

Action 是规则命中后的动作。第一阶段支持 `assign`、`event`、`invoke`。

### 9.1 assign

修改已绑定 fact 的字段。

```json
{
  "type": "assign",
  "target": "order.riskLevel",
  "value": "'high'"
}
```

字段说明：

| 字段 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `type` | string | 是 | 固定为 `assign` |
| `target` | string | 是 | 目标字段路径 |
| `value` | string | 是 | 表达式，求值后写入 target |

约束：

- `target` 必须指向已绑定 fact。
- `order.riskLevel` 是 `order.data.riskLevel` 的简写。
- 点号后只能写标识符，特殊键使用引号下标，例如 `order.items[0]['unit-price']`。数组下标必须是非负整数，允许连续下标 `order.grid[0][1]`。
- 编译时拒绝算术表达式、可选路径、单独的绑定名和整段 `order.data`。错误定位到对应动作的 `target`。
- 执行时检查父容器和数组边界。对象末级字段可以新增，数组下标必须已存在。`updates` 保留原始目标路径。
- `order.id` 和 `order.type` 是只读 envelope 字段；`order.data.id` 和
  `order.data.type` 明确指向业务 data，可以修改。
- 不允许修改 payloads。
- 不允许修改未绑定变量。

### 9.2 event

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

字段说明：

| 字段 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `type` | string | 是 | 固定为 `event` |
| `event` | string | 是 | 事件类型 |
| `payload` | object | 否 | 事件载荷模板 |

约束：

- `payload` 中 `{{...}}` 使用表达式求值。
- 任意文本段中未配对的 `}}` 在规则加载阶段直接拒绝。
- event 不中断规则执行。
- event 产生的事件在规则集执行结束后随结果返回。

### 9.3 invoke

产生交给宿主或 Flow Runtime 的调用命令。

```json
{
  "type": "invoke",
  "name": "risk.notify",
  "args": {
    "orderId": "{{order.id}}",
    "riskLevel": "{{order.riskLevel}}"
  }
}
```

字段说明：

| 字段 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `type` | string | 是 | 固定为 `invoke` |
| `name` | string | 是 | 调用命令名 |
| `args` | object | 否 | 参数模板 |

约束：

- `name` 不能为空，由宿主或 Flow Runtime 解释。
- 规则引擎渲染 `args` 后追加调用命令，不执行外部副作用。
- 调用的超时、重试、幂等和错误策略由宿主负责。

## 10. Fact 输入格式

建议第一阶段支持统一 fact envelope：

```json
{
  "type": "User",
  "id": "user_001",
  "data": {
    "level": "new",
    "tags": ["mobile"]
  }
}
```

字段说明：

| 字段 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `type` | string | 是 | fact 类型 |
| `id` | string | 是 | fact 标识 |
| `data` | object | 是 | fact 数据 |

表达式访问规则：

- `user.id` 访问 fact id。
- `user.type` 访问 fact type。
- `user.level` 优先访问 `data.level`。
- `user.data.level` 可显式访问 data 字段。

## 11. Hit

当一条规则的 `when` 产生一组绑定时，生成一个 Hit。

本节描述运行时内部 Hit；当前公共 `Decision.matched` 只序列化 `ruleId` 和
`bindings`，不返回规则名称、rank 或 sequence。

```json
{
  "ruleId": "high_risk_order",
  "rank": 100,
  "sequence": 0,
  "bindings": {
    "user": "User:user_001",
    "order": "Order:order_001"
  }
}
```

字段说明：

| 字段 | 说明 |
|---|---|
| `ruleId` | 规则 ID |
| `rank` | 优先级 |
| `sequence` | 规则在 RuleSet 中的位置 |
| `bindings` | 变量到 fact 的绑定 |

排序规则：

```text
1. rank 降序。
2. sequence 升序。
3. 同一规则多组绑定时，按 fact 输入顺序稳定排序。
```

## 12. 执行语义

### 12.1 Stateless 执行

```text
1. 校验 RuleSet。
2. 构建 Working Memory。
3. 按规则顺序评估 when。
4. 生成 Hits。
5. 按 hit policy 排序。
6. 根据 policy 选择要执行的 Hits。
7. 执行 then actions。
8. 记录业务结果；宿主可以通过 `Observer` 或 `TracingObserver` 接收执行事件。
9. 返回 Decision。
```

### 12.2 assign 后是否重新匹配

第一阶段不重新匹配。

也就是说：

```text
规则 A assign 了 order.riskLevel
规则 B 的条件依赖 order.riskLevel
规则 B 不会因为 A 的 assign 在同一轮重新激活
```

所有 hits 都基于执行开始时的输入 facts 生成。进入 Action 阶段后，hits 按 policy
顺序执行，后续 Action 会读取到前序 `assign` 修改后的当前 facts；这种可见性不会触发
条件重新求值或产生新 hit。

如果需要依赖链，第一阶段建议拆到流程层多次执行 RuleSet，或者后续引入 stateful/incremental 模式。

### 12.3 一条规则多组绑定

如果同一条规则匹配多组 facts，则每组绑定生成一个 hit。

示例：

```text
3 个 Order 满足规则
=> 生成 3 个 hits
=> 默认执行 3 次 then
```

### 12.4 activationGroup（后续能力）

同一个 `activationGroup` 内，如果某个 hit 被执行，则取消同组其他未执行 hit。当前版本尚未实现该能力，非空配置会在加载阶段被拒绝。

后续预期语义：

```text
按 policy 顺序遍历。
当执行 activationGroup = X 的 hit 后，跳过后续 activationGroup = X 的 hit。
```

## 13. 执行结果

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
    {"ruleId":"high_risk_order","name":"RiskDetected","payload":{"orderId":"order_001"}}
  ],
  "updates": [],
  "commands": [
    {
      "name": "risk.notify",
      "args": { "orderId": "order_001" },
      "ruleId": "high_risk_order",
      "bindings": {
        "order": { "type": "Order", "id": "order_001" }
      }
    }
  ],
  "facts": [{"type": "Order", "id": "order_001", "data": {"amount": 10000}}],
  "stats": {
    "rules": 1, "patterns": 1, "visits": 1, "bindings": 1,
    "hits": 1, "selected": 1, "actions": 2,
    "events": 1, "commands": 1, "updates": 0
  }
}
```

字段说明：

| 字段 | 说明 |
|---|---|
| `id` | 规则集 ID |
| `version` | 规则集版本 |
| `matched` | 命中规则及其 fact bindings |
| `events` | 事件含 `ruleId`、`name` 和 `payload`，同名事件可按来源规则区分 |
| `updates` | 每次 `assign` 的字段写入记录 |
| `commands` | invoke 产生的调用命令，包含 name、args、ruleId、bindings |
| `facts` | action 执行后的最终 facts |
| `stats` | 匹配和动作计数。`patterns` 统计启用规则声明的全部模式，`bindings` 累加每个已执行 Pattern 的输出，`hits` 和 `selected` 分别统计策略筛选前后的命中数，`stats.commands` 是命令条数 |

执行失败通过 `Result<Decision, Error>` 返回，不在成功的 Decision 中混入 `success/errors`。详细执行链路不放入 Decision，通过 `Observer` 和可选的 `tracing` 适配器采集。

## 14. 规则错误码 `error::Code`

| 错误码 | 说明 |
|---|---|
| `InvalidJson` | JSON 语法不合法 |
| `InvalidSchema` | RuleSet schema 不合法 |
| `DuplicateRuleId` | 规则 ID 重复 |
| `DuplicatePatternBinding` | Pattern 绑定变量重复 |
| `UnknownPatternReference` | Pattern 引用了未知变量 |
| `UnknownExpressionReference` | Action 或模板表达式引用了未知变量 |
| `ExpressionParse` | 表达式解析失败 |
| `ExpressionEvaluation` | 表达式执行失败 |
| `UnknownActionType` | 未知 action 类型 |
| `ActionTargetNotFound` | assign 目标不存在 |
| `InvalidFact` | fact envelope 不合法 |
| `DuplicateFactId` | 同一 fact type 下存在重复 id |
| `PolicyConflict` | policy 约束与实际命中数量冲突 |
| `InvalidCacheCapacity` | Plan 缓存条目上限或字节上限为零 |
| `ResourceLimitExceeded` | 编译或执行超过宿主配置的资源边界 |

## 15. 版本演进

Rule IR 使用 `schemaVersion` 标识格式版本。当前 `1.0` 是仓库开发阶段使用的格式号，
尚未形成对外发布的兼容承诺；项目早期发现结构或语义问题时直接修正规范和实现，不保留
兼容分支。首次正式发布后再制定版本兼容策略。

示例：

```text
1.0（开发中）：stateless + JSON Rule IR + 多事实匹配 + 基础 actions
1.1：Decision Table 编译字段扩展
1.2：Flow Node 引用信息扩展
2.0：stateful/incremental 语义
```
