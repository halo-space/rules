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

当前 M2-M6 已实现：

- string、number、boolean、null 字面量。
- `binding.field` 路径访问。
- `==`、`!=`、`>`、`>=`、`<`、`<=`。
- `&&`、`||`、`!` 和括号。
- event payload / invoke args 模板，并在构建 Plan 时预编译为 AST。

数组/对象字面量、`?.`、下标、算术、`in`、函数调用、globals 和 localParams 属于后续目标语法。本文件后续章节会描述这些目标，但不能据此认为当前运行时已经支持。

## 3. 基本语法

### 3.1 字面量

| 类型 | 示例 |
|---|---|
| string | `'vip'`, `"vip"` |
| number | `1`, `1.5`, `-10` |
| boolean | `true`, `false` |
| null | `null` |
| array（后续） | `[1, 2, 3]` |
| object（后续） | `{ level: 'high' }` |

建议内部规范化时统一使用单引号或 AST，不依赖原始引号样式。

### 3.2 标识符

标识符用于引用变量、fact 绑定、globals、localParams。

```text
user
order
highRiskAmount
```

命名规则：

```text
[A-Za-z_][A-Za-z0-9_]*
```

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

### 3.4 空值安全访问（后续）

```text
user.address?.city == 'Shanghai'
```

语义：

- 如果 `user.address` 为 `null` 或不存在，则 `user.address?.city` 返回 `null`。
- 当前普通字段访问遇到 `null` 会继续返回 `null`；后续加入 `?.` 后再区分显式安全访问。

### 3.5 下标访问（后续）

```text
user.tags[0]
order.items[1].price
payload['risk-level']
```

约束：

- 数组下标越界返回 `null`。
- map/object key 不存在返回 `null`。
- 对非数组或非对象使用下标访问返回表达式错误。

## 4. 运算符

### 4.1 算术运算符（后续）

| 运算符 | 说明 |
|---|---|
| `+` | 加法；字符串拼接后续再决定是否支持 |
| `-` | 减法 |
| `*` | 乘法 |
| `/` | 除法 |
| `%` | 取模 |

后续实现时，`+` 只用于数字加法，不做隐式字符串拼接，避免类型歧义。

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

### 4.4 包含运算符（后续）

可选支持：

| 运算符 | 说明 |
|---|---|
| `in` | 元素在集合中 |
| `not in` | 元素不在集合中 |

示例：

```text
user.level in ['vip', 'svip']
product.category not in ['forbidden']
```

## 5. 优先级

从高到低：

```text
1. ()
2. 字段访问 . 和 ?. 以及 []
3. !
4. * / %
5. + -
6. > >= < <=
7. == != in not in
8. &&
9. ||
```

建议解析后统一生成 AST，执行器只处理 AST，不直接解释字符串。

## 6. 函数调用（后续）

后续表达式支持函数调用时，函数必须注册在白名单中。当前 parser 尚未接受函数调用语法。

示例：

```text
string.contains(user.name, 'test')
list.any(order.items, item, item.price > 100)
date.after(order.createdAt, '2026-01-01')
```

函数注册信息建议包含：

```json
{
  "name": "string.contains",
  "args": ["string", "string"],
  "returns": "boolean",
  "pure": true,
  "description": "判断字符串是否包含子串"
}
```

约束：

- 第一阶段只允许纯函数。
- 函数不得修改输入对象。
- 函数不得访问网络、文件、系统命令。
- 函数超时需要被运行时控制。

## 7. 内置函数建议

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
| `list.any(list, item, expr)` | boolean | 任一元素满足表达式 |
| `list.all(list, item, expr)` | boolean | 所有元素满足表达式 |
| `list.none(list, item, expr)` | boolean | 无元素满足表达式 |
| `list.count(list, item, expr)` | number | 满足表达式的元素数量 |

示例：

```text
list.any(order.items, item, item.price > 100)
list.count(order.items, item, item.category == 'book') >= 2
```

### 7.3 math

| 函数 | 返回 | 说明 |
|---|---|---|
| `math.abs(value)` | number | 绝对值 |
| `math.round(value)` | number | 四舍五入 |
| `math.floor(value)` | number | 向下取整 |
| `math.ceil(value)` | number | 向上取整 |
| `math.min(a, b)` | number | 最小值 |
| `math.max(a, b)` | number | 最大值 |

### 7.4 date

日期第一阶段建议统一使用 ISO 8601 字符串。

| 函数 | 返回 | 说明 |
|---|---|---|
| `date.before(a, b)` | boolean | a 是否早于 b |
| `date.after(a, b)` | boolean | a 是否晚于 b |
| `date.between(value, start, end)` | boolean | 是否在区间内 |
| `date.diffDays(a, b)` | number | 相差天数 |

示例：

```text
date.after(order.createdAt, '2026-01-01T00:00:00Z')
date.diffDays(user.createdAt, order.createdAt) < 7
```

### 7.5 type

| 函数 | 返回 | 说明 |
|---|---|---|
| `isNull(value)` | boolean | 是否为 null |
| `isNotNull(value)` | boolean | 是否不为 null |
| `exists(value)` | boolean | 字段是否存在且非 null |

## 8. 变量作用域

表达式可访问以下变量，优先级从高到低：

```text
1. list.any/list.all 等函数引入的局部变量。
2. Rule localParams。
3. Pattern bindings。
4. RuleSet globals。
5. Runtime builtins。
```

冲突规则：

- 同作用域变量不允许重名。
- 内层作用域可以遮蔽外层作用域；observer 接入后通过 fastrace span attributes 或诊断日志记录。
- Pattern binding 名称不允许和 globals 重名，避免阅读歧义。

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
- 函数签名检查。
- 表达式返回值检查。
- Decision Table 列类型检查。

## 10. 空值和缺失字段

建议明确区分：

```text
null：字段存在，但值为 null。
missing：字段不存在。
```

第一阶段执行规则：

- 字段不存在时，普通访问返回 `null`；observer 接入后通过 fastrace 或表达式诊断信息标记 `missing`。
- `exists(field)` 对 missing 和 null 都返回 false。
- `field == null` 对 missing 和 null 都返回 true。
- 如果需要区分，可后续增加 `isMissing(field)`。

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
| LocalParam.expression | any |
| GlobalParam.expression | any |
| Template `{{...}}` | any |

如果 `Pattern.where` 返回非 boolean，视为表达式错误。

## 14. 错误处理

表达式错误分为解析错误和执行错误。

### 14.1 解析错误

示例：

```text
order.amount >
```

错误码：`EXPRESSION_PARSE_ERROR`

需要返回：

- expression。
- position。
- message。

### 14.2 执行错误

示例：

```text
order.amount / 0
```

错误码：`EXPRESSION_EVAL_ERROR`

需要返回：

- expression。
- node。
- bindings。
- message。

### 14.3 缺失字段

缺失字段默认不是错误，返回 null；observer 接入后通过 fastrace 或表达式诊断信息记录。

## 15. 安全模型

表达式执行必须沙箱化。

第一阶段安全约束：

- 只能访问传入的 facts、globals、localParams、内置纯函数。
- 不允许访问宿主运行时环境。
- 不允许任意函数调用。
- 不允许 IO。
- 不允许网络。
- 不允许系统命令。
- 不允许反射。
- 表达式执行必须有超时和复杂度限制。

建议限制：

| 限制项 | 默认值 |
|---|---:|
| 最大 AST 节点数 | 512 |
| 最大函数嵌套深度 | 16 |
| 最大表达式长度 | 4096 |
| 单表达式执行超时 | 10ms |
| list 遍历最大元素数 | 10000 |

## 16. 可观测性

表达式执行不自研完整 Trace 结构，统一通过 `fast/fastrace` 和必要的诊断信息观测。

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
list.any(order.items, item, item.price > 100 && item.category == 'book')
```

### 17.4 空值安全

```text
user.address?.city == 'Shanghai'
```

### 17.5 日期判断

```text
date.diffDays(user.createdAt, order.createdAt) < 7
```

## 18. 演进方向

后续可以考虑：

- 静态类型检查。
- 表达式编译缓存。
- 常量折叠。
- 字段索引提取。
- 表达式成本估算。
- 更丰富的集合投影和聚合。
- 自定义函数包。
- 表达式到 SQL / 查询条件的部分下推。
