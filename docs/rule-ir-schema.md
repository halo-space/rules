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
2. JSON Schema 校验。
3. JSON 反序列化为强类型 RuleSet 结构。
4. 表达式字符串解析为 Expression AST。
5. RuleSet 编译为执行计划。
6. 运行时执行计划并返回结果。
```

这样 JSON 是存储和交换格式，强类型结构和 AST 是运行时执行格式。

```json
{
  "schemaVersion": "1.0",
  "id": "order_risk_rules",
  "name": "订单风控规则集",
  "description": "订单风控相关规则",
  "mode": "stateless",
  "hitPolicy": "all",
  "imports": [],
  "globals": [],
  "rules": [],
  "metadata": {}
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `schemaVersion` | string | 是 | 无 | Rule IR schema 版本 |
| `id` | string | 是 | 无 | 规则集唯一标识 |
| `name` | string | 是 | 无 | 规则集名称 |
| `description` | string | 否 | `""` | 描述 |
| `mode` | enum | 否 | `stateless` | 执行模式，第一阶段只支持 `stateless` |
| `hitPolicy` | enum | 否 | `all` | 规则集命中策略 |
| `imports` | array | 否 | `[]` | 类型/函数引用声明，第一阶段可为空 |
| `globals` | array | 否 | `[]` | 全局参数声明 |
| `rules` | array | 是 | 无 | 规则列表 |
| `metadata` | object | 否 | `{}` | 扩展元数据 |

## 3. RuleSet.mode

第一阶段支持：

| 值 | 说明 |
|---|---|
| `stateless` | 每次执行构建新的 Working Memory，执行结束后丢弃状态 |

后续预留：

| 值 | 说明 |
|---|---|
| `stateful` | Working Memory 可持续存在，支持 insert/update/retract 后增量触发 |

## 4. RuleSet.hitPolicy

`hitPolicy` 描述规则集级别的命中策略。

第一阶段支持：

| 值 | 说明 |
|---|---|
| `all` | 执行所有命中的规则 |
| `first` | 按 hit policy 排序后只执行第一条命中规则 |
| `priority` | 执行最高优先级规则；若同优先级多条命中，按稳定排序继续执行 |

后续可扩展：

| 值 | 说明 |
|---|---|
| `unique` | 期望最多一条规则命中，超过一条视为冲突 |
| `collect` | 只收集命中结果，不执行 action |

## 5. GlobalParam

全局参数用于规则集内复用表达式或常量。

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
| `name` | string | 是 | 参数名 |
| `type` | string | 否 | 类型声明 |
| `value` | any | 否 | 静态值 |
| `expression` | string | 否 | 表达式值 |

约束：

- `value` 和 `expression` 至少提供一个。
- 同名 global 不允许重复。
- global 只读，规则 action 不允许修改 global。

## 6. Rule

```json
{
  "id": "high_risk_order",
  "name": "高风险订单",
  "description": "新用户大额订单标记为高风险",
  "enabled": true,
  "salience": 100,
  "agendaGroup": "risk",
  "activationGroup": null,
  "noLoop": true,
  "localParams": [],
  "when": [],
  "then": [],
  "metadata": {}
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `id` | string | 是 | 无 | 规则唯一标识，规则集内唯一 |
| `name` | string | 是 | 无 | 规则名称 |
| `description` | string | 否 | `""` | 规则描述 |
| `enabled` | boolean | 否 | `true` | 是否启用 |
| `salience` | integer | 否 | `0` | 优先级，数值越大越先执行 |
| `agendaGroup` | string/null | 否 | `null` | Agenda 分组 |
| `activationGroup` | string/null | 否 | `null` | 互斥激活组 |
| `noLoop` | boolean | 否 | `false` | 防止规则因自身 action 更新 fact 后重新激活 |
| `localParams` | array | 否 | `[]` | 规则级本地参数 |
| `when` | array | 是 | 无 | Pattern 列表 |
| `then` | array | 是 | 无 | Action 列表 |
| `metadata` | object | 否 | `{}` | 扩展元数据 |

约束：

- `id` 在 RuleSet 内必须唯一。
- `when` 至少包含一个 Pattern。
- `then` 可以为空，但空 action 规则必须显式标注用途，例如只做命中检测。
- `salience` 相同时，按规则在 RuleSet 中出现顺序稳定排序。

## 7. LocalParam

LocalParam 用于拆分复杂表达式。

```json
{
  "name": "isLargeOrder",
  "expression": "order.amount >= highRiskAmount"
}
```

字段说明：

| 字段 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `name` | string | 是 | 参数名 |
| `expression` | string | 是 | 表达式 |

约束：

- LocalParam 只在当前规则内可见。
- LocalParam 可以引用 globals 和已绑定的 facts。
- LocalParam 不允许递归引用自身。

## 8. Pattern

Pattern 描述一个 fact 绑定和匹配条件。

```json
{
  "as": "order",
  "type": "Order",
  "where": "order.userId == user.id && order.amount > 10000",
  "cardinality": "one"
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `as` | string | 是 | 无 | 绑定变量名 |
| `type` | string | 是 | 无 | fact 类型 |
| `where` | string | 否 | `true` | 匹配表达式 |
| `cardinality` | enum | 否 | `one` | 匹配基数 |

`cardinality` 第一阶段支持：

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
- 第一阶段只允许修改 fact `data` 下的字段或结构化 fact 的公开字段。
- 不允许修改 globals。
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
- event 不中断规则执行。
- event 产生的事件在规则集执行结束后随结果返回。

### 9.3 invoke

调用白名单动作。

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
| `name` | string | 是 | 注册动作名 |
| `args` | object | 否 | 参数模板 |

约束：

- `name` 必须存在于 Action Registry。
- 第一阶段 invoke 默认同步执行。
- invoke 的错误处理策略后续通过 `onError` 扩展。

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
| `id` | string | 否 | fact 标识；缺省时由运行时生成 |
| `data` | object | 是 | fact 数据 |

表达式访问规则：

- `user.id` 访问 fact id。
- `user.type` 访问 fact type。
- `user.level` 优先访问 `data.level`。
- `user.data.level` 可显式访问 data 字段。

## 11. Hit

当一条规则的 `when` 产生一组绑定时，生成一个 Hit。

```json
{
  "ruleId": "high_risk_order",
  "ruleName": "高风险订单",
  "salience": 100,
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
| `ruleName` | 规则名称 |
| `salience` | 优先级 |
| `sequence` | 规则在 RuleSet 中的位置 |
| `bindings` | 变量到 fact 的绑定 |

排序规则：

```text
1. salience 降序。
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
6. 根据 hitPolicy 选择要执行的 Hits。
7. 执行 then actions。
8. 记录业务结果，并通过 fastrace 采集执行链路。
9. 返回 Output。
```

### 12.2 assign 后是否重新匹配

第一阶段不重新匹配。

也就是说：

```text
规则 A assign 了 order.riskLevel
规则 B 的条件依赖 order.riskLevel
规则 B 不会因为 A 的 assign 在同一轮重新激活
```

如果需要依赖链，第一阶段建议拆到流程层多次执行 RuleSet，或者后续引入 stateful/incremental 模式。

### 12.3 一条规则多组绑定

如果同一条规则匹配多组 facts，则每组绑定生成一个 hit。

示例：

```text
3 个 Order 满足规则
=> 生成 3 个 hits
=> 默认执行 3 次 then
```

### 12.4 activationGroup

同一个 `activationGroup` 内，如果某个 hit 被执行，则取消同组其他未执行 hit。

第一阶段语义：

```text
按 policy 顺序遍历。
当执行 activationGroup = X 的 hit 后，跳过后续 activationGroup = X 的 hit。
```

## 13. 执行结果

```json
{
  "rulesetId": "order_risk_rules",
  "success": true,
  "matchedRules": [],
  "failedRules": [],
  "events": [],
  "updatedFacts": [],
  "errors": []
}
```

字段说明：

| 字段 | 说明 |
|---|---|
| `rulesetId` | 规则集 ID |
| `success` | 执行是否成功；规则未命中不等于失败 |
| `matchedRules` | 命中并执行的规则结果 |
| `failedRules` | 条件未满足的规则诊断信息 |
| `events` | event 产生的事件 |
| `updatedFacts` | 被 assign 修改过的 facts |
| `errors` | 执行错误列表 |

详细执行链路不放入 Output，统一通过 `fast/fastrace` 采集。

## 14. 错误码建议

| 错误码 | 说明 |
|---|---|
| `RULESET_SCHEMA_INVALID` | RuleSet schema 不合法 |
| `RULE_DUPLICATED_ID` | 规则 ID 重复 |
| `PATTERN_DUPLICATED_BINDING` | Pattern 绑定变量重复 |
| `PATTERN_UNKNOWN_REFERENCE` | Pattern 引用了未知变量 |
| `EXPRESSION_PARSE_ERROR` | 表达式解析失败 |
| `EXPRESSION_EVAL_ERROR` | 表达式执行失败 |
| `ACTION_UNKNOWN_TYPE` | 未知 action 类型 |
| `ACTION_TARGET_NOT_FOUND` | assign 目标不存在 |
| `INVOKE_ACTION_NOT_REGISTERED` | invoke 动作未注册 |
| `FACT_TYPE_NOT_FOUND` | 找不到指定 fact type |

## 15. 版本演进

Rule IR 使用 `schemaVersion` 控制兼容性。

兼容原则：

- 小版本新增可选字段。
- 不删除已有字段。
- 不改变已有字段语义。
- 破坏性变更升级主版本。

示例：

```text
1.0：stateless + JSON/DSL + 多事实匹配 + 基础 actions
1.1：Decision Table 编译字段扩展
1.2：Flow Node 引用信息扩展
2.0：stateful/incremental 语义
```
