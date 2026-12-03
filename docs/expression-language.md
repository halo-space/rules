# 表达式语言设计

## 1. 目标

表达式语言是规则系统的公共基础，供以下场景复用：

- Rule Pattern 的 `where` 条件。
- Rule Action 的 `value` 表达式。
- `event` / `invoke` 参数模板求值。
- Flow Edge 的分支条件。
- Decision Table 单元格条件编译。

设计目标：

- 足够表达业务判断。
- 可解析、可校验、可解释。
- 默认安全，不允许任意代码执行。
- 可以映射到 DSL、JSON、Decision Table。
- 便于后续做类型检查和执行优化。

## 2. 非目标

第一阶段不做完整脚本语言。

不支持：

- 任意 `for` / `while` 循环。
- 动态 import。
- 反射。
- 文件读写。
- 网络访问。
- 系统命令。
- 任意宿主函数调用。
- 对象构造和类定义。
- 异步表达式。
- 表达式内部修改 fact。

状态修改必须通过受控 action，例如 `assign`。

### 2.1 当前实现范围

当前 M2-M7 已实现：

- string、number、boolean、null 字面量。
- `binding.field`、`binding.items[0]` 和 `binding["key"]` 路径访问。
- `==`、`!=`、`>`、`>=`、`<`、`<=`。
- `&&`、`||`、`!` 和括号。
- 数值 `+`、`-`、`*`、`/`、`%` 和一元负号。
- 数组字面量与 `in`、`not in`。
- 内置 `string.*`、`list.contains/length`、`date.before/after/between` 纯函数。
- event payload / invoke args 模板，并在构建 Plan 时预编译为 AST。

对象字面量、动态函数和高阶集合函数属于后续目标语法；payloads 与 vars 已支持。

## 3. 基本语法

### 3.1 字面量

| 类型 | 示例 |
|---|---|
| string | `'vip'`, `"vip"` |
| number | `1`, `1.5`, `-10` |
| boolean | `true`, `false` |
| null | `null` |
| array | `[1, 2, 3]` |
| object（后续） | `{ level: 'high' }` |

建议内部规范化时统一使用单引号或 AST，不依赖原始引号样式。

### 3.2 标识符

标识符用于引用变量、fact 绑定、payloads、vars。

```text
user
order
highRiskAmount
```

命名规则：

```text
[A-Za-z_][A-Za-z0-9_]*
```

`true`、`false`、`null`、`in`、`not` 是保留关键字，不能作为 binding 或字段名。
Pattern binding 在规则加载阶段按同一语法校验，不允许加载后无法被表达式引用的名称。

### 3.3 字段访问

```text
order.amount
user.level
product.category
```

Fact envelope 访问规则：

- `order.id` 访问 fact id。
- `order.type` 访问 fact type。
- `order.amount` 优先访问 `fact.data.amount`。
- `order.data.amount` 显式访问 data 字段。

### 3.4 空值安全访问

```text
user.address?.city == 'Shanghai'
```

语义：

- 如果 `user.address` 为 `null`、不存在或是无法访问目标字段的标量，则
  `user.address?.city` 返回 `null`。
- 普通 `.` 访问遇到标量仍返回表达式错误；安全访问需要显式写 `?.`。
- `?.[0]` 和 `?[0]` 都支持安全数组访问，`?["key"]` 支持安全对象 key 访问。

### 3.5 下标访问

```text
user.tags[0]
order.items[1].price
payload['risk-level']
```

约束：

- 数组下标必须是非负整数，下标越界返回 `null`。
- map/object key 使用字符串下标，key 不存在返回 `null`。
- 对数组使用字符串 key，或对对象使用数字下标，返回表达式错误。
- `exists`、`is_missing` 和 `is_null` 会区分越界/缺失和显式 `null`。

## 4. 运算符

### 4.1 算术运算符

| 运算符 | 说明 |
|---|---|
| `+` | 数值加法，不支持字符串拼接 |
| `-` | 减法 |
| `*` | 乘法 |
| `/` | 除法 |
| `%` | 取模 |

整数加、减、乘和取模保留整数类型并检查溢出。除法返回有限 JSON 浮点数。
除零、取模零、非数值操作数和非有限结果返回表达式执行错误。

### 4.2 比较运算符

| 运算符 | 说明 |
|---|---|
| `==` | 等于 |
| `!=` | 不等于 |
| `>` | 大于 |
| `>=` | 大于等于 |
| `<` | 小于 |
| `<=` | 小于等于 |

类型规则：

- 数字只能和数字比较。
- 字符串只能和字符串比较。
- boolean 只支持 `==`、`!=`。
- null 只支持 `==`、`!=`。
- 数组和对象只支持 `==`、`!=`，并递归比较对应元素或同名字段。
- 任意嵌套层级的数字都沿用顶层精确数值语义，因此 `1` 与 `1.0` 相等。
- 组合值使用显式工作栈比较，不让 Fact 嵌套深度转化为进程调用栈深度。
- 不同类型比较默认返回错误，不做隐式转换。

### 4.3 逻辑运算符

| 运算符 | 说明 |
|---|---|
| `&&` | 逻辑与，短路 |
| `||` | 逻辑或，短路 |
| `!` | 逻辑非 |

约束：

- 逻辑运算符操作数必须是 boolean。
- 不做 JavaScript 风格 truthy/falsy 转换。

### 4.4 包含运算符

| 运算符 | 说明 |
|---|---|
| `in` | 元素在集合中 |
| `not in` | 元素不在集合中 |

示例：

```text
user.level in ['vip', 'svip']
product.category not in ['forbidden']
```

右侧必须是数组，元素比较沿用 `==` 的严格类型和数值语义。

## 5. 优先级

从高到低：

```text
1. ()
2. 字段访问 . 和函数调用
3. ! 和一元 -
4. * / %
5. + -
6. > >= < <=
7. == != in not in
8. &&
9. ||
```

建议解析后统一生成 AST，执行器只处理 AST，不直接解释字符串。

## 6. 函数调用

当前只允许规则引擎内置的纯函数，不提供动态注册或宿主函数入口。

示例：

```text
string.contains(user.name, 'test')
list.contains(user.tags, 'vip')
date.after(order.createdAt, '2026-01-01T00:00:00Z')
```

约束：

- 只允许本文列出的纯函数。
- 函数不得修改输入对象。
- 函数不得访问网络、文件、系统命令。
- 未知函数和参数数量错误在表达式编译阶段返回 `ExpressionParse`。
- 参数类型或值格式错误在执行阶段返回 `ExpressionEvaluation`。

## 7. 内置函数

### 7.1 string

| 函数 | 返回 | 说明 |
|---|---|---|
| `string.contains(value, sub)` | boolean | 是否包含 |
| `string.startsWith(value, prefix)` | boolean | 是否以 prefix 开头 |
| `string.endsWith(value, suffix)` | boolean | 是否以 suffix 结尾 |
| `string.length(value)` | number | 字符串长度 |
| `string.lower(value)` | string | 转小写 |
| `string.upper(value)` | string | 转大写 |
| `string.trim(value)` | string | 去首尾空格 |

### 7.2 list

| 函数 | 返回 | 说明 |
|---|---|---|
| `list.contains(list, value)` | boolean | 列表是否包含值 |
| `list.length(list)` | number | 列表长度 |

### 7.3 date

日期函数只接受带显式 offset 的 RFC 3339 时间戳。

| 函数 | 返回 | 说明 |
|---|---|---|
| `date.before(a, b)` | boolean | a 是否早于 b |
| `date.after(a, b)` | boolean | a 是否晚于 b |
| `date.between(value, start, end)` | boolean | 是否在闭区间内 |

示例：

```text
date.after(order.createdAt, '2026-01-01T00:00:00Z')
```

## 8. 变量作用域

表达式可访问以下变量，优先级从高到低：

```text
1. payloads。
2. Pattern bindings。
3. 当前 Rule vars。
```

冲突规则：

- 同作用域变量不允许重名。
- Pattern binding 名称不允许和 payloads 重名，避免阅读歧义。

## 9. 类型系统

当前使用动态类型 + 运行时校验。

基础类型：

```text
null
boolean
number
string
array
object
fact
```

后续可以扩展静态类型检查：

- fact schema。
- 函数参数静态类型检查。
- 表达式返回值检查。
- Decision Table 列类型检查。

## 10. 空值和缺失字段

运行时区分：

```text
null：字段存在，但值为 null。
missing：字段不存在。
```

普通路径访问规则：

- 字段不存在时，普通访问仍返回 `null`，所以 `field == null` 对 missing 和 null 都返回 true。

需要区分时使用存在性函数：

```text
exists(order.status)
is_missing(order.status)
is_null(order.status)
```

- `exists(path)`：字段存在时返回 true，即使值是 `null`。
- `is_missing(path)`：字段或父路径不存在时返回 true。
- `is_null(path)`：字段存在且值为 JSON `null` 时返回 true。

这三个函数只接受路径参数；嵌套父路径缺失会继续判定为 missing。`id`、`type` 和 `data`
等 Fact envelope 路径也遵循相同规则。

## 11. 模板求值

Action payload 支持模板：

```json
{
  "orderId": "{{order.id}}",
  "riskLevel": "{{order.riskLevel}}"
}
```

模板规则：

- `{{...}}` 内是表达式。
- 如果整个字符串只有一个模板表达式，则结果保留原始类型。
- 如果字符串中包含普通文本和模板，则结果为 string。

示例：

```json
{
  "amount": "{{order.amount}}",
  "message": "order {{order.id}} risk {{order.riskLevel}}"
}
```

结果：

```json
{
  "amount": 12000,
  "message": "order order_001 risk high"
}
```

## 12. Decision Table 单元格表达式

Decision Table 的单元格需要编译为表达式。

建议支持以下形式：

| 单元格 | 编译结果 |
|---|---|
| 空 | 不生成条件 |
| `vip` | `field == 'vip'` |
| `>= 5000` | `field >= 5000` |
| `< 18` | `field < 18` |
| `1000..5000` | `field >= 1000 && field <= 5000` |
| `vip,svip` | `field in ['vip', 'svip']` |
| `!forbidden` | `field != 'forbidden'` |
| `*` | 不生成条件 |

需要在 Decision Table 规范中明确列类型，否则字符串和数字容易混淆。

## 13. 表达式结果要求

不同位置对表达式返回值要求不同。

| 使用位置 | 返回值要求 |
|---|---|
| Pattern.where | boolean |
| Flow edge condition | boolean |
| Action.assign.value | any |
| Var.expression | any |
| Payload.expression | any |
| Template `{{...}}` | any |

如果 `Pattern.where` 返回非 boolean，视为表达式错误。

## 14. 错误处理

表达式错误分为解析错误和执行错误。

### 14.1 解析错误

示例：

```text
order.amount >
```

错误码：`ExpressionParse`

当前返回 `code`、`message`，在规则内编译时同时返回 `ruleId`。原始 expression 和精确
position 属于后续结构化诊断能力，不是当前 `Error` 契约。

### 14.2 执行错误

示例：

```text
order.amount / 0
```

错误码：`ExpressionEvaluation`

当前返回 `code`、`message`、`ruleId`，Action 执行错误还包含 `path`。expression、AST
node 和 bindings 摘要后续通过结构化诊断或 Observer/tracing 采集，不放入当前业务错误对象。

### 14.3 缺失字段

缺失字段默认不是错误，返回 null；执行方可以通过 observer 记录表达式阶段和结果。

## 15. 安全模型

表达式执行必须沙箱化。

第一阶段安全约束：

- 只能访问当前已绑定 facts 和内置纯函数。
- 不允许访问宿主运行时环境。
- 不允许任意函数调用。
- 不允许 IO。
- 不允许网络。
- 不允许系统命令。
- 不允许反射。
- 当前没有循环、高阶遍历或动态函数，执行范围由有限 AST 决定。

当前编译阶段已经实现：

| 限制项 | 默认值 |
|---|---:|
| 最大表达式 UTF-8 字节数 | 16384 |
| 最大 Token 数（不含 EOF） | 4096 |
| 最大 Parser nesting / AST depth | 64 |
| 最大 AST 节点数 | 4096 |

这些默认值来自 `Limits::default()`，宿主可以通过
`Engine::from_json_with_limits` 显式调整。限制逐表达式应用，包括 Pattern.where、
assign.value、event payload 和 invoke args 中的模板表达式；超限返回
`ResourceLimitExceeded`。

后续引入高阶集合函数或动态执行选项前，还需要补充执行步数、集合遍历元素数或可中断
deadline。当前表达式没有循环、高阶遍历和动态函数，不使用不可靠的单表达式 wall-clock
超时作为第一层资源边界。

## 16. 可观测性

表达式执行不自研完整 Trace 结构，统一通过 `Observer`、可选的 `tracing`
适配器和必要的诊断信息观测。

建议在表达式编译和执行失败时记录：

- 原始表达式。
- AST 或规范化表达式。
- 使用的变量。
- 变量实际值摘要。
- 返回值。
- 缺失字段。
- 错误信息。

示例：

```json
{
  "expression": "order.amount > 10000 && user.level == 'new'",
  "result": true,
  "variables": {
    "order.amount": 12000,
    "user.level": "new"
  },
  "missingFields": []
}
```

## 17. 示例

### 17.1 单事实条件

```text
order.amount >= 5000
```

### 17.2 多事实 join

```text
order.userId == user.id && user.level == 'vip'
```

### 17.3 集合判断

```text
user.level in ['vip', 'svip'] && list.contains(user.tags, 'risk')
```

### 17.4 算术

```text
order.amount + order.fee * 2 >= 5000
```

### 17.5 日期判断

```text
date.between(order.createdAt, '2026-01-01T00:00:00Z', '2026-12-31T23:59:59Z')
```

## 18. 演进方向

后续可以考虑：

- 静态类型检查。
- 表达式编译缓存。
- 常量折叠。
- 字段索引提取。
- 表达式成本估算。
- 更丰富的集合投影和聚合。
- 受控扩展函数包及对应执行预算。
- 表达式到 SQL / 查询条件的部分下推。
