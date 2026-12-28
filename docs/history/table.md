# 决策表提案

> 早期提案，保留当时的设想。已实现的 CSV 语法、空值约定和位置映射见[独立导入器](../../tools/table/README.md)。可执行定义见[规则 JSON](../rule-ir-schema.md)。现行范围见[能力矩阵](../capabilities.md)，接入与维护见[文档索引](../README.md)。

## 1. 目标

Decision Table 是业务友好的规则表示形式，适合大量同结构规则的维护。

它和 DSL Rule、JSON Rule 一样，都只是 Rule IR 的外部表示：

```text
Decision Table ── compile ── Rule IR ── Matcher ── Policy ── Executor
```

设计目标：

- 让业务人员可以用表格维护规则。
- 每一行规则都能稳定编译为 Rule IR。
- 规则语义和 JSON/DSL 保持一致。
- 支持冲突检测、空值语义、命中策略。
- 后续可支持 Excel、CSV、在线表格等输入形式。

## 2. 适用场景

Decision Table 适合条件列固定、规则数量多、每行只是参数不同的场景。

典型场景：

- 折扣规则。
- 价格规则。
- 风控分级。
- 准入规则。
- 税率匹配。
- 赔付规则。
- 费用计算。
- 客服分流。
- 标签命中规则。

不适合：

- 每条规则结构差异很大。
- 动作非常复杂。
- 需要大量自定义流程控制。
- 需要任意脚本执行。

这类规则更适合使用 DSL 或 JSON Rule。

## 3. 基本模型

Decision Table 由元信息、列定义、规则行组成。

```text
Table Metadata
  - table id
  - table name
  - hit policy
  - default rank

Column Definitions
  - condition columns
  - action columns
  - metadata columns

Rows
  - each row compiles to one Rule
```

后续实现 Decision Table 编译器时，建议先采用“每行一条规则”的模型。

## 4. 表格结构

推荐表格由三部分组成：

1. 元信息区。
2. 列定义区。
3. 数据区。

示例：

| RuleSet | order_discount_rules |  |  |  |  |
|---|---|---|---|---|---|
| Policy | all |  |  |  |  |
| DefaultSalience | 0 |  |  |  |  |
| ColumnType | metadata | condition | condition | action | action |
| Field | rule.name | user.level | order.amount | assign:order.discount | event:DiscountApplied |
| Type | string | string | number | number | event |
| Operator |  | == | range |  |  |
| VIP 大额订单折扣 | vip | >= 5000 | 0.8 | true |
| 普通用户折扣 | normal | >= 1000 | 0.95 | true |

为了便于产品实现，也可以在系统内部把表格规范化为 JSON 描述：

```json
{
  "id": "order_discount_rules",
  "name": "订单折扣规则",
  "policy": "all",
  "defaultSalience": 0,
  "columns": [],
  "rows": []
}
```

Excel/CSV/在线表格最终都应先解析成这个中间结构，再编译成 Rule IR。

## 5. 规范化结构

### 5.1 DecisionTable

```json
{
  "schemaVersion": "1.0",
  "id": "order_discount_rules",
  "name": "订单折扣规则",
  "description": "按用户等级和订单金额计算折扣",
  "policy": "all",
  "defaultSalience": 0,
  "columns": [],
  "rows": [],
  "metadata": {}
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `schemaVersion` | string | 是 | 无 | Decision Table schema 版本 |
| `id` | string | 是 | 无 | 表唯一标识，也是 RuleSet id 的候选值 |
| `name` | string | 是 | 无 | 表名称 |
| `description` | string | 否 | `""` | 描述 |
| `policy` | enum | 否 | `all` | 命中策略 |
| `defaultSalience` | integer | 否 | `0` | 默认规则优先级 |
| `columns` | array | 是 | 无 | 列定义 |
| `rows` | array | 是 | 无 | 数据行 |
| `metadata` | object | 否 | `{}` | 扩展元数据 |

### 5.2 Column

```json
{
  "id": "c_order_amount",
  "title": "订单金额",
  "kind": "condition",
  "fact": "order",
  "factType": "Order",
  "field": "amount",
  "valueType": "number",
  "operator": "auto",
  "required": false
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `id` | string | 是 | 无 | 列唯一标识 |
| `title` | string | 是 | 无 | 展示名称 |
| `kind` | enum | 是 | 无 | 列类型 |
| `fact` | string | 否 | 无 | 绑定变量名 |
| `factType` | string | 否 | 无 | fact 类型 |
| `field` | string | 否 | 无 | 字段路径 |
| `valueType` | enum | 否 | `string` | 单元格值类型 |
| `operator` | enum/string | 否 | `auto` | 条件操作符 |
| `required` | boolean | 否 | `false` | 单元格是否必填 |
| `metadata` | object | 否 | `{}` | 扩展元数据 |

`kind` 支持：

| kind | 说明 |
|---|---|
| `metadata` | 规则元信息列，例如规则名、优先级、描述 |
| `condition` | 条件列，编译到 `when` |
| `action` | 动作列，编译到 `then` |
| `ignore` | 忽略列，供备注使用 |

`valueType` 支持：

| valueType | 说明 |
|---|---|
| `string` | 字符串 |
| `number` | 数字 |
| `boolean` | 布尔 |
| `date` | 日期，建议 ISO 8601 |
| `enum` | 枚举 |
| `array` | 数组 |
| `expression` | 直接作为表达式 |

### 5.3 Row

```json
{
  "id": "row_001",
  "enabled": true,
  "cells": {
    "c_rule_name": "VIP 大额订单折扣",
    "c_user_level": "vip",
    "c_order_amount": ">= 5000",
    "c_discount": "0.8",
    "c_event": "true"
  },
  "metadata": {}
}
```

字段说明：

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|---|---|---:|---|---|
| `id` | string | 是 | 无 | 行 ID |
| `enabled` | boolean | 否 | `true` | 是否启用 |
| `cells` | object | 是 | 无 | 列 ID 到单元格值的映射 |
| `metadata` | object | 否 | `{}` | 扩展元数据 |

## 6. Column.kind 语义

### 6.1 metadata

metadata 列用于生成 Rule 字段。

常见映射：

| field | 映射 Rule 字段 |
|---|---|
| `rule.id` | `Rule.id` |
| `rule.name` | `Rule.name` |
| `rule.description` | `Rule.description` |
| `rule.rank` | `Rule.rank` |
| `rule.agendaGroup` | `Rule.agendaGroup` |
| `rule.activationGroup` | `Rule.activationGroup` |
| `rule.enabled` | `Rule.enabled` |

示例：

```json
{
  "id": "c_rule_name",
  "title": "规则名",
  "kind": "metadata",
  "field": "rule.name",
  "valueType": "string",
  "required": true
}
```

### 6.2 condition

condition 列编译为 Pattern 的 `where` 条件。

示例列：

```json
{
  "id": "c_user_level",
  "title": "用户等级",
  "kind": "condition",
  "fact": "user",
  "factType": "User",
  "field": "level",
  "valueType": "string",
  "operator": "auto"
}
```

单元格 `vip` 编译为：

```text
user.level == 'vip'
```

### 6.3 action

action 列编译为 Rule Action。

第一阶段支持三种 action column：

| action 格式 | 编译结果 |
|---|---|
| `assign:<target>` | `assign` action |
| `event:<event>` | `event` action |
| `invoke:<name>` | `invoke` action |

示例：

```json
{
  "id": "c_discount",
  "title": "折扣",
  "kind": "action",
  "field": "assign:order.discount",
  "valueType": "number"
}
```

单元格 `0.8` 编译为：

```json
{
  "type": "assign",
  "target": "order.discount",
  "value": "0.8"
}
```

## 7. 条件单元格语义

条件单元格的值会根据列定义编译为表达式。

### 7.1 auto operator

当列 `operator = auto` 时，按单元格内容推断。

| 单元格 | 编译结果 |
|---|---|
| 空 | 不生成条件 |
| `*` | 不生成条件 |
| `vip` | `field == 'vip'` |
| `>= 5000` | `field >= 5000` |
| `> 5000` | `field > 5000` |
| `<= 5000` | `field <= 5000` |
| `< 5000` | `field < 5000` |
| `!= vip` | `field != 'vip'` |
| `1000..5000` | `field >= 1000 && field <= 5000` |
| `[1000,5000]` | `field >= 1000 && field <= 5000` |
| `(1000,5000]` | `field > 1000 && field <= 5000` |
| `vip,svip` | `field in ['vip', 'svip']` |
| `!forbidden` | `field != 'forbidden'` |
| `expr:order.amount > 1000` | `order.amount > 1000` |

### 7.2 explicit operator

如果列定义提供 `operator`，则单元格只提供右侧值。

| operator | 单元格 | 编译结果 |
|---|---|---|
| `==` | `vip` | `field == 'vip'` |
| `>=` | `5000` | `field >= 5000` |
| `in` | `vip,svip` | `field in ['vip', 'svip']` |
| `range` | `1000..5000` | `field >= 1000 && field <= 5000` |
| `expression` | `field > 1000` | `field > 1000` |

支持的 operator：

```text
auto
==
!=
>
>=
<
<=
in
notIn
range
expression
```

## 8. 空值语义

空值必须明确，否则表格规则容易产生歧义。

第一阶段建议：

| 单元格值 | 语义 |
|---|---|
| 空单元格 | 不生成条件或 action |
| `*` | 任意值，不生成条件 |
| `null` | 字段等于 null |
| `missing` | 字段缺失，后续可支持 |
| `""` | 空字符串 |

注意：

- 空单元格不等于 `null`。
- 如果需要匹配 null，必须显式写 `null`。
- 如果 action 单元格为空，则不生成该 action。

## 9. Action 单元格语义

### 9.1 assign action

列定义：

```json
{
  "kind": "action",
  "field": "assign:order.discount",
  "valueType": "number"
}
```

单元格：

```text
0.8
```

编译：

```json
{
  "type": "assign",
  "target": "order.discount",
  "value": "0.8"
}
```

如果 `valueType = string`，单元格 `high` 编译为：

```json
{
  "type": "assign",
  "target": "order.riskLevel",
  "value": "'high'"
}
```

### 9.2 event action

列定义：

```json
{
  "kind": "action",
  "field": "event:DiscountApplied",
  "valueType": "boolean",
  "metadata": {
    "payload": {
      "orderId": "{{order.id}}",
      "discount": "{{order.discount}}"
    }
  }
}
```

单元格：

```text
true
```

编译：

```json
{
  "type": "event",
  "event": "DiscountApplied",
  "payload": {
    "orderId": "{{order.id}}",
    "discount": "{{order.discount}}"
  }
}
```

规则：

- 单元格为空或 `false` 时不生成 event。
- 单元格为 `true` 时生成 event。
- 后续可以支持单元格直接覆盖 payload 字段。

### 9.3 invoke action

列定义：

```json
{
  "kind": "action",
  "field": "invoke:risk.notify",
  "valueType": "boolean",
  "metadata": {
    "args": {
      "orderId": "{{order.id}}"
    }
  }
}
```

规则：

- 单元格为空或 `false` 时不生成 invoke。
- 单元格为 `true` 时生成 invoke。
- `invoke` 名称不能为空；生成的调用命令由宿主或 Flow Runtime 解释。

## 10. 多 Fact 映射

Decision Table 必须支持多事实匹配。

例如：

| 规则名 | user.level | order.amount | product.category | order.riskLevel |
|---|---|---|---|---|
| 新用户高风险商品大额订单 | new | > 10000 | high-risk | high |

列定义中分别声明：

```json
[
  {
    "id": "c_user_level",
    "kind": "condition",
    "fact": "user",
    "factType": "User",
    "field": "level"
  },
  {
    "id": "c_order_amount",
    "kind": "condition",
    "fact": "order",
    "factType": "Order",
    "field": "amount"
  },
  {
    "id": "c_product_category",
    "kind": "condition",
    "fact": "product",
    "factType": "Product",
    "field": "category"
  }
]
```

如果多个 facts 之间需要 join 条件，例如 `order.userId == user.id`，建议通过隐藏条件列或表级 join 条件配置表达：

```json
{
  "joins": [
    "order.userId == user.id",
    "order.productId == product.id"
  ]
}
```

编译时，这些 join 条件加入对应 Pattern 的 `where`。

## 11. 编译规则

每一行编译为一条 Rule。

编译步骤：

```text
1. 读取表元信息，生成 RuleSet。
2. 读取列定义，按 kind 分组。
3. 遍历每一行。
4. metadata 列生成 Rule 基础字段。
5. condition 列按 fact 分组，生成 Pattern。
6. action 列生成 Action。
7. 表级 joins 合并到 Pattern.where。
8. 生成 Rule IR。
9. 执行 schema 校验和冲突检测。
```

## 12. 编译示例

表格：

| 规则名 | 优先级 | user.level | order.amount | order.discount | 事件 |
|---|---:|---|---|---:|---|
| VIP 大额订单折扣 | 100 | vip | >= 5000 | 0.8 | true |

列定义摘要：

```json
[
  { "id": "name", "kind": "metadata", "field": "rule.name" },
  { "id": "rank", "kind": "metadata", "field": "rule.rank", "valueType": "number" },
  { "id": "user_level", "kind": "condition", "fact": "user", "factType": "User", "field": "level", "valueType": "string" },
  { "id": "order_amount", "kind": "condition", "fact": "order", "factType": "Order", "field": "amount", "valueType": "number" },
  { "id": "discount", "kind": "action", "field": "assign:order.discount", "valueType": "number" },
  { "id": "event", "kind": "action", "field": "event:DiscountApplied", "valueType": "boolean" }
]
```

编译后的 Rule IR：

```json
{
  "id": "row_001",
  "name": "VIP 大额订单折扣",
  "enabled": true,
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
```

## 13. 命中策略

Decision Table 的 `policy` 映射到 RuleSet 的 `policy`。

第一阶段支持：

| policy | 说明 |
|---|---|
| `all` | 所有命中行都执行 |
| `first` | 按表格行顺序和 rank 选择第一条命中规则 |
| `priority` | 按 rank 选择最高优先级命中规则 |
| `unique` | 期望最多一行命中，多行命中视为冲突 |

建议：

- 风控标签、事件触发适合 `all`。
- 折扣、定价、税率适合 `first` 或 `priority`。
- 唯一决策适合 `unique`。

## 14. 冲突检测

Decision Table 需要在编译阶段做基础冲突检测。

### 14.1 重复规则 ID

同一个表中 Rule ID 重复，应报错。

诊断标识：`DECISION_TABLE_DUPLICATE_RULE_ID`

### 14.2 unique 命中冲突

`policy = unique` 时，如果两行条件范围可能重叠，应报错或警告。

示例：

| user.level | order.amount | discount |
|---|---|---:|
| vip | >= 1000 | 0.9 |
| vip | >= 5000 | 0.8 |

当订单金额 6000 时两行都命中，违反 unique。

诊断标识：`DECISION_TABLE_HIT_POLICY_CONFLICT`

### 14.3 不可达行

在 `policy = first` 下，如果前面的行完全覆盖后面的行，后面的行不可达。

示例：

| user.level | order.amount | discount |
|---|---|---:|
| vip | >= 1000 | 0.9 |
| vip | >= 5000 | 0.8 |

如果按行优先 first，第二行永远不会命中。

诊断标识：`DECISION_TABLE_UNREACHABLE_ROW`

第一阶段可以先做警告，后续再做更严格区间分析。

### 14.4 类型错误

示例：number 列中填写 `abc`。

诊断标识：`DECISION_TABLE_CELL_TYPE_ERROR`

### 14.5 必填缺失

required 列为空。

诊断标识：`DECISION_TABLE_REQUIRED_CELL_EMPTY`

## 15. 排序和 rank

默认规则：

- 如果行中有 `rule.rank`，使用该值。
- 否则使用表的 `defaultSalience`。
- 如果 rank 相同，保持表格行顺序。

编译后的 Rule `sequence` 应保留原始行号，供 hit policy 稳定排序。

## 16. Excel/CSV 映射建议

第一阶段建议先不要直接绑定 Excel 格式，而是定义解析后的规范结构。

Excel/CSV 解析器职责：

```text
Excel / CSV
  ↓ parse
DecisionTable JSON
  ↓ compile
Rule IR
```

这样可以支持：

- Excel 上传。
- CSV 导入。
- 在线表格编辑。
- API 写入。

同一套编译逻辑不依赖文件格式。

## 17. 诊断标识建议

以下标识属于未来 Decision Table 编译器，不是当前规则运行时的 Rust `error::Code`。

| 诊断标识 | 说明 |
|---|---|
| `DECISION_TABLE_SCHEMA_INVALID` | 表结构不合法 |
| `DECISION_TABLE_DUPLICATE_COLUMN_ID` | 列 ID 重复 |
| `DECISION_TABLE_DUPLICATE_ROW_ID` | 行 ID 重复 |
| `DECISION_TABLE_DUPLICATE_RULE_ID` | 编译出的 Rule ID 重复 |
| `DECISION_TABLE_UNKNOWN_COLUMN_KIND` | 未知列类型 |
| `DECISION_TABLE_INVALID_OPERATOR` | 不支持的操作符 |
| `DECISION_TABLE_CELL_TYPE_ERROR` | 单元格类型错误 |
| `DECISION_TABLE_REQUIRED_CELL_EMPTY` | 必填单元格为空 |
| `DECISION_TABLE_CELL_PARSE_ERROR` | 单元格解析失败 |
| `DECISION_TABLE_HIT_POLICY_CONFLICT` | 命中策略冲突 |
| `DECISION_TABLE_UNREACHABLE_ROW` | 不可达行 |
| `DECISION_TABLE_UNKNOWN_ACTION` | 未知 action |
| `DECISION_TABLE_UNKNOWN_FACT` | 未知 fact 绑定 |

## 18. 后续实现范围

后续实现 Decision Table 编译器时，建议先实现：

- DecisionTable JSON 规范。
- 每行一条规则。
- metadata / condition / action 三类列。
- auto operator。
- assign / event / invoke action 列。
- 空值、`*`、区间、枚举列表。
- policy：`all`、`first`、`priority`、`unique`。
- 基础类型校验。
- 基础冲突检测。
- 编译到 Rule IR。

暂不实现：

- 复杂 Excel 模板解析。
- 合并单元格语义。
- 多 sheet 规则联动。
- 表格中直接写复杂脚本。
- 完整区间覆盖证明。
- Decision Table 可视化编辑器。

## 19. 设计原则

- 表格只是规则表示，不是独立执行引擎。
- 表格必须先编译为 Rule IR。
- 空值语义必须显式。
- 每一行默认是一条规则。
- 条件列只生成 `when`，动作列只生成 `then`。
- 冲突检测尽量前置到编译阶段。
- Excel/CSV/在线表格共享同一个 DecisionTable JSON 中间结构。
