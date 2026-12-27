# 表达式

本页定义规则中的表达式和模板。`where` 必须返回布尔值。`payloads[].expression`、`vars[].expression`、`assign.value` 和模板可返回 JSON 值。声明顺序和可见范围见[规则与作用域](rule-ir-schema.md#规则与作用域)。Flow 图按[路由名称](../flows/README.md#routing)分发消息。

## 标识符

标识符符合 `[A-Za-z_][A-Za-z0-9_]*`。`true`、`false`、`null`、`in`、`not` 是保留字。含特殊字符或保留字的对象键可用字符串下标访问，例如 `order['unit-price']` 和 `order['in']`。

字面量支持单引号或双引号字符串、数字、布尔值、`null` 和数组，如 `['vip', 'svip']`。对象可来自输入、静态值或函数结果。表达式没有对象字面量、赋值、循环或动态函数调用。写入仅通过[规则动作](rule-ir-schema.md#动作)执行。

## 路径

| 写法 | 读取内容 |
|---|---|
| `order.id`、`order.type`、`order.data` | 事实的标识、类型和完整业务数据 |
| `order.amount`、`order.data.amount` | 业务字段 `amount` |
| `order.data.id`、`order.data['type']` | 与事实标识或类型同名的业务字段 |
| `order.items[0]['unit-price']` | 数组元素的对象字段。下标为非负整数 |
| `order.address?.city` | 当前段不能读取时返回 `null` |
| `order.items?[0]`、`order.items?.[0]`、`order?['key']` | 安全下标访问 |

直接读取整个事实绑定时，结果包含业务字段，并用事实的 `id`、`type` 和完整 `data` 覆盖同名顶层字段。见[路径实现](../src/expression/path.rs)。

### null 与 missing

`null` 是 JSON 值，`missing` 表示查找的路径不存在。两者普通读取都得到 `null`。需要区分时，直接把路径传给以下函数。

| 路径 `p` | `exists(p)` | `is_missing(p)` | `is_null(p)` |
|---|---|---|---|
| 缺少字段、父级不存在或数组越界 | false | true | false |
| 字段存在且值为 `null` | true | false | true |
| 字段值为 `false`、`0`、空串或其他非空值 | true | false | false |

对标量继续取字段、用数字索引对象或用字符串索引数组，普通读取会报求值错误。安全访问在标记的那一段返回 `null`，三个存在性函数把无法遍历的路径视为缺失。`p == null` 对缺失和显式空值都成立，遇到其他类型的值可能报类型错误。见[存在性测试](../tests/presence.rs)。

## 运算符

按优先级从高到低排列。括号可改变求值顺序。

1. 路径、下标和函数调用。
2. 一元 `!`、`-`。
3. `*`、`/`、`%`。
4. `+`、`-`。加法仅支持数字。
5. `>`、`>=`、`<`、`<=`。两边须同为数字或同为字符串。
6. `==`、`!=`、`in`、`not in`。成员运算的右侧必须是数组，按顺序检查到首次匹配。
7. `&&`。
8. `||`。

逻辑运算只接受布尔值，`&&` 和 `||` 从左到右短路。例如 `order.qty != 0 && order.amount / order.qty > 10` 在数量为零时跳过除法。

### 数组比较

`==` 和 `!=` 先求左侧，再求右侧。构造字面量数组时按书写顺序求值，每个元素都要通过深度和字节检查。`[o.text,o.text]` 的两次引用都按完整 JSON 长度计费。比较阶段直接借用已求值的元素，已有的 JSON 数组和字面量数组可以混合比较。

两侧就绪后先检查长度，再按下标逐项比较。`!=` 只对成功的比较结果取反。比较短路和表达式短路的生效时机不同。

| 表达式 | 结果 | 原因 |
|---|---|---|
| `[1] == ['1',2]` | 假 | 长度不同，跳过类型比较 |
| `[0,1] != [1,'1']` | 真 | 首项不同，跳过第二项的类型冲突 |
| `[0,1] != [0,'1']` | 求值错误 | 比较到第二项，数值和字符串的类型不同 |
| `[1] == ['1',1/0]` | 求值错误 | 右侧构造时发生除零，尚未比较长度 |
| `true || [1] == [1/0]` | 真 | 布尔短路跳过整个比较表达式 |

见[求值与预算回归](../tests/functions/arrays.rs)和[混合数组与数字精度回归](../ci/consumer/tests/json/arrays.rs)。

### 对象比较

相等比较不做隐式类型转换。数组先检查长度，再按下标比较。每层对象先检查完整键集合，存在缺失或多余的键时直接判为不等。键集合相同才按解码后的键名升序逐项比较，当前字段的嵌套值比较结束后再看下一个字段。键名按字符串比较，`"10"` 排在 `"2"` 前。嵌套数字仍按数值比较，`1` 与 `1.0` 相等。

以 `{"z":1,"a":1}` 为左值。即便宿主启用 `serde_json/preserve_order`，交换任一侧的键序也不影响结果。

| 右值 | `==` | `!=` | 首个决定结果的检查 |
|---|---|---|---|
| `{"z":2,"a":"bad"}` | 求值错误 | 求值错误 | `a` 的类型冲突先于 `z` 的差异 |
| `{"z":"bad","a":2}` | 假 | 真 | `a` 不相等，跳过 `z` |
| `{"b":2,"a":"bad"}` | 假 | 真 | 键集合不同，跳过所有字段值 |

### 成员判断

`in`、`not in` 和 `list.contains` 使用同一套[相等判断](../src/expression/equality.rs)。逐项比较时，以候选为左值、查找值为右值，首次匹配就停止，在匹配前遇到类型冲突则报求值错误。`!=` 和 `not in` 只对正常的布尔结果取反。例如 `1 in [1.0, '1']` 为真，`1 in ['1', 1.0]` 会报错。短路仅作用于比较，构造数组和检查操作数预算仍按原顺序执行。

例如 `1 in [1, 1 / 0]` 会在构造数组时失败。若数组来自路径，即使首项命中，尾项导致整表超深或超出字节预算也会失败。同一作用域只复用最近一次通过完整检查的不可变数组引用。更换数组后重新检查，每次查找都按当前左值比较。构造新数组、向 `list.contains` 等函数传参和生成布尔结果仍各自受限。见[成员判断测试](../tests/membership.rs)。

`r.key in [r.key, r.other, r.other]` 仍按顺序读取三项，重复字段每次按完整编码长度计费。比较直接借用已求出的元素。即使第一项匹配，尾项的宿主调用、深度和字节检查仍会执行。`not in` 在搜索成功返回后才取反，布尔结果按实际值计费。见[字面量列表回归](../tests/membership/literal.rs)。

### 整数比较

事实、`payloads` 和函数返回的 JSON 值只要仍保留整数的完整数字，`==`、`!=`、有序比较、`in`、`not in`、`list.contains` 和关联索引就按整数精确比较。数组和对象内部也遵守同一规则。原始值仍受字节和深度限制。

若输入可能超出 `i64::MIN` 到 `u64::MAX`，请在宿主工程的 `[dependencies]` 中启用以下选项，并从原始 JSON 直接解码。

```toml
serde_json = { version = "1", features = ["arbitrary_precision"] }
```

如果上游已把整数转成 `f64`，或默认解码器已将两个整数舍入为同一个值，框架无法恢复原始数字。小数和科学计数法沿用有限 `f64` 语义。整数与浮点数比较时，以该浮点数实际表示的值为准。`0`、`0.0` 和 `-0.0` 相等。

例如，事实字段 `a` 为 `18446744073709551616`，`b` 为 `18446744073709551617`，两个值均按原始整数解码。

| 表达式 | 结果 |
|---|---|
| `r.a == r.b` | `false` |
| `r.a < r.b` | `true` |
| `r.a in [r.b]` | `false` |
| `list.contains([r.b], r.a)` | `false` |
| `r.a == 18446744073709551616.0` | `true` |
| `r.b == 18446744073709551616.0` | `false` |

比较超出有限浮点范围的小数或指数值时，只有实际执行到该次比较才返回 `ExpressionEvaluation`。见[数值回归](../ci/consumer/tests/precision/compare.rs)和[索引对照](../ci/consumer/tests/precision/join.rs)。

### 字面量与算术

表达式中的整数字面量范围为 `-9223372036854775808` 到 `18446744073709551615`，包含两端。带小数点的字面量必须能转换为有限的 `f64`。两类字面量越界时，编译器在对应路径返回 `ExpressionParse`。更大的整数应放入事实字段或 `payloads[].value`，在表达式中按名称引用。

先按[整数比较](#整数比较)中的方式保留 JSON 原始整数。取负、加、减、乘和取余按每一步的实际操作数确定范围。

| 操作数 | 运算边界 |
|---|---|
| 操作数均为 `i64::MIN` 到 `u64::MAX` 内的整数 | 整数结果仍须在该范围内。即使开启高精度，`18446744073709551615 + 1` 也会溢出 |
| 至少一个整数超出上述范围，且全部操作数都是整数 | 输入和结果都必须在 `i128` 范围内，即 −2¹²⁷ 到 2¹²⁷−1，含两端。超出范围的整数仍可精确比较 |
| 除法 `/`，或有小数、指数形式的操作数 | 使用有限的 `f64`。整数输入必须在 `i128` 范围内且可无损转换为 `f64`。浮点结果仍可能舍入，如 `1 / 3` |

整数 `%` 按向零截断的商求余。非零余数与被除数同号，例如 `-7 % 3` 等于 `-1`，`7 % -3` 等于 `1`。`i128::MIN % -1` 为整数零，直接对 `i128::MIN` 取负则溢出。

继续使用上例的 `r.a = 18446744073709551616` 和 `r.b = 18446744073709551617`。

| 表达式 | 结果 |
|---|---|
| `r.b + 0 == r.b` | `true` |
| `r.b % 2`、`-r.b % -2` | 整数 `1`、`-1` |
| `r.a / 2` | 浮点数，值为 2⁶³ |
| `r.b + 0.0`、`r.b / 1` | `ExpressionEvaluation`，转换 `r.b` 会丢失最低位 |

除数为零、对零取余、非数值输入、整数越界、有损整数转换和非有限浮点数都会在实际求值时返回 `ExpressionEvaluation`。短路跳过的分支不触发这些错误。输入和结果仍按原有字节预算检查，超限返回 `ResourceLimitExceeded`。见[常规算术](../tests/arithmetic.rs)和[高精度回归](../ci/consumer/tests/precision/arithmetic.rs)。

## 函数

### 字符串

| 函数 | 返回 | 说明 |
|---|---|---|
| `string.contains(value, sub)` | boolean | 是否包含 |
| `string.startsWith(value, prefix)` | boolean | 是否以 prefix 开头 |
| `string.endsWith(value, suffix)` | boolean | 是否以 suffix 结尾 |
| `string.length(value)` | number | Unicode 标量值个数 |
| `string.lower(value)` | string | 转小写 |
| `string.upper(value)` | string | 转大写 |
| `string.trim(value)` | string | 去首尾空格 |

### 数组

| 函数 | 返回 | 说明 |
|---|---|---|
| `list.contains(list, value)` | boolean | 列表是否包含值 |
| `list.length(list)` | number | 列表长度 |

### 时间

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

### 宿主函数

在 `Compiler` 上注册受信任的纯函数。函数名可由多个标识符以点连接，禁止覆盖内置函数或重复注册。函数名和参数个数在编译时确定，未知函数或数量错误返回 `ExpressionParse`。求值时内置函数的参数类型或格式不符返回 `ExpressionEvaluation`。

```rust
let mut compiler = rules::Compiler::new();
compiler.register("sku.normalize", 1, |args| {
    let code = args[0].as_str().ok_or("expected a string")?;
    Ok(serde_json::json!(code.trim().replace('-', "").to_ascii_uppercase()))
})?;
let engine = compiler.compile(source)?;
```

回调接收 `&[serde_json::Value]`，返回 `Result<Value, String>`，须满足 `Send + Sync + 'static`。引擎把回调返回的错误转换成 `ExpressionEvaluation`，保留函数名和调用位置。普通缺失路径和显式 null 都作为 JSON null 传入，需要区分时可把 `is_missing(path)` 作为另一个实参。

独立编译器可以为同名函数绑定不同实现。注册后缓存行为见[构建与校验](api.md#构建与校验)。Flow 通过 `decision::Factory::new(compiler)` 使用宿主编译器。

## 解析深度

`compile.max_expression_depth` 默认是 64。解析嵌套和表达式树深度分别取配置值与 127 中的较小值。设置为 0 时连单个字面量也无法编译。解析器先检查表达式字节数和词法单元数，再逐步检查嵌套、节点总数与树深度。

| 表达式 | 解析嵌套 | 表达式树深度 | 计数依据 |
|---|---:|---:|---|
| `true` | 0 | 1 | 字面量是一个叶节点 |
| `((true))` | 2 | 1 | 每对分组括号增加一层嵌套 |
| `!!true` | 2 | 3 | 一元运算同时增加嵌套和树深度 |
| `list.length([1, 2])` | 2 | 3 | 函数和数组各增加一层，同级元素取最大深度 |
| `1 + 2 + 3` | 0 | 3 | 左结合运算逐次增加树深度 |
| `i.items[0]` | 0 | 1 | 静态下标属于同一路径 |

空数组和零参数调用各占一层嵌套和一个节点。超限时通过[错误位置](error-contract.md#规则数据深度)区分 `expression parser nesting` 和 `expression AST depth`。条件、静态声明、变量、赋值和模板使用同一规则，见[解析边界测试](../tests/input/parser.rs)。

## 求值预算

`limits.compile` 和 `limits.run` 分别配置 `max_calls`、`max_call_bytes` 及 `max_args_bytes`，两组默认值相同。只改一组不会改变另一组。编译缓存只按 `compile` 区分。静态函数结果使用表达式深度，运行时函数结果使用运行值深度，超限时诊断为 `function result depth`。

| 限制 | 默认值 | 计费方式 |
|---|---|---|
| `max_calls` | 100,000 | 调用自定义函数前扣一次，超限时不进入回调 |
| `max_call_bytes` | 4 MiB | 累加每次返回值的紧凑 JSON 字节数，包括嵌套调用的中间结果 |
| `compile.max_expression_depth` | 64 | 解析嵌套、表达式树、静态值与静态函数结果的深度 |
| `max_args_bytes` | 8 MiB | 每次收集的参数列表，包含中括号和逗号，编译和运行时均检查 |
| `max_pending_bytes` | `usize::MAX`，关闭 | 每个求值栈同时等待后续操作的自有字节，编译和运行分别配置 |
| `run.max_value_bytes` | 8 MiB | 每个运行时表达式值的紧凑 JSON 大小，包括路径读取、数组、变量和函数结果 |
| `run.max_vars_bytes` | 32 MiB | 同一候选或动作中，变量槽持有的自有结果的紧凑 JSON 字节总数 |
| `run.max_value_depth` | 64 | 运行时值及函数结果中嵌套的数组和对象层数，标量为 0 |

表达式产生的 JSON 值及宿主函数返回值还受 127 层结构上限约束。配置更小的深度时使用较小值。值深度只统计 JSON 容器，与[解析深度](#解析深度)分别计算。事实字段只在被读取时应用求值深度，输入和写入另见[规则数据深度](api.md#规则数据深度)。

参数列表先预留方括号和逗号，再从左到右求值。每个参数都按完整的紧凑 JSON 字节数计费，超限后停止求值，跳过后续参数和目标函数。外层括号不增加单个参数的深度。即使两次传入同一个引用，也要分别计费。

`list.contains` 和 `list.length` 可以直接读取已有列表。收齐参数后才检查列表类型并执行函数。例如，`list.contains(null, 1 / 0)` 在预算足够时先报除零错误。首项命中只会跳过后续元素的比较，整个列表仍计入 `max_args_bytes`。布尔短路跳过整个调用时不检查参数，也不调用宿主。见[参数边界测试](../tests/functions/list.rs)。
`exists`、`is_missing`、`is_null` 直接检查路径状态，无需构造参数数组。
单值上限按每个结果独立检查，无法据此推算整个执行过程的堆内存峰值。

每个表达式作用域都借用当前阶段的[预算](../src/expression/budget.rs)。两个阶段复用参数检查、单值检查和自定义函数计费逻辑，各自累计调用次数和返回字节数。

- 校验或编译时，所有静态 `payloads` 共享一份调用额度。单值受 `max_payload_bytes` 和 `max_expression_depth` 限制，最终保留的所有值另按 `max_payload_bytes` 累计检查。
- 每次执行、解释或处理一个批次项时重新计数。全部规则、条件、惰性变量和动作模板共享本次调用额度。运行时单值受 `max_value_bytes` 和 `max_value_depth` 限制。

### 等待中的操作数

求值器按原顺序计算操作数。等待右侧表达式、下一个参数或数组元素时，已读取的事实字段、静态值、局部引用和可借用的文本片段继续引用原数据。嵌套数组保留已求出的元素。即使没有复制，完整的值大小、深度和参数字节仍按原位置检查。宿主函数收到的仍是连续的 `&[Value]`。短路跳过的表达式既不求值也不计费。

`limits.compile.max_pending_bytes` 约束静态 `payloads`，参与计划缓存键。`limits.run.max_pending_bytes` 约束条件、变量和动作，按引擎生效。两者均默认关闭。若宿主允许单次求值等待最多 64 MiB 的自有结果，可在需要的阶段配置。

```rust
let mut limits = rules::Limits::default();
limits.compile.max_pending_bytes = 64 * 1024 * 1024;
limits.run.max_pending_bytes = 64 * 1024 * 1024;
let compiler = rules::Compiler::with_limits(limits);
```

- 待处理的自有 JSON 值按紧凑编码计费，借用叶子计零。已经构造的表达式数组计方括号、分隔逗号与自有元素。还在收集的数组或参数组只计已接收的操作数。原有数组与参数限额仍提前预留全部标点。
- 例如 `list.contains([o.text], x)` 在等待 `x` 时需 2 字节。`list.contains([string.upper('a')], x)` 需 5 字节，包含 `"A"` 和方括号。等于上限允许继续。最后一项完成后直接消费，不再为整组额外预留。
- 当前项的求值、深度、值或参数字节错误优先。确实需要等待时才检查总额，超限后不求值下一项，错误保留当前来源路径。嵌套求值共用当前栈的额度，恢复外层时返还内层额度。每次求值都有独立栈，失败不会污染下一项。

这个数字不含栈帧布局、分配器开销、正在产生的单值、已经写入变量槽的值和宿主回调分配。未启用额外上限时，多个必须持有的转换结果仍可能累计占用大量内存。见[边界测试](../tests/functions/pending.rs)和[分配测量](benchmarks.md#等待中的操作数)。

### 变量留存

`run.max_vars_bytes` 在变量首次写入时检查。按实际保留的自有值计费，包含 JSON 转义、引号和内部标点，排除变量名和槽结构。借用事实数据或静态 `payloads` 的值计零。整个事实的投影、身份字符串、构造的数组、函数返回值和从自有结果复制的子值都要计费。额度为 0 时仍可借用输入。调用次数、参数、单值大小和深度检查照常进行，先发生的错误优先。

例如 `o.qty = 1` 时，`a = [o.qty]` 占 3 字节，`b = a` 共享来源，`c = b[0]` 需要复制数字，再占 1 字节。同时读取三者时，上限为 4 可以通过，上限为 3 则在写入 `c` 前报错。错误指向 `c` 的声明，即使它是被外层变量间接读取的。见[精确边界与隔离测试](../tests/vars/bytes.rs)。

同一候选的多个条件共用额度，同一动作的模板字段也共用额度。切换候选或绑定前缀、开始下一条动作或处理下一项输入时重新计费。预检不执行变量表达式。该限制只覆盖变量留存，不能推算整个进程的堆峰值。尚在构造的值、[等待中的操作数](#等待中的操作数)和宿主回调分配另计。见[测量方法](benchmarks.md#变量留存)。

仅引用已声明变量名的表达式与来源共享一份结果。例如 `a = read(o.id)`、`b = a`、`c = b`，同一候选内同时读取 `a` 和 `c` 只调用一次 `read`。若另行声明 `d = read(o.id)` 并读取 `d`，则会再次调用。`b.field`、`b[0]`、数组构造和计算表达式仍分别求值。`max_vars` 计算全部声明，`max_value_bytes` 限制单个结果。详见[变量链测量](benchmarks.md#规则变量链)。

若 `a = o.detail`、`b = o.detail`，两个声明在首次读取时分别求值。两者可借用同一份事实数据，`c = a.items[0]` 也可以借用其中的元素。静态 `payloads` 的字段遵循相同规则。独立的宿主函数表达式仍按实际读取顺序调用。赋值后的动作重新读取当前事实，已生成的输出保留原值。见[字段读取测试](../tests/functions/aliases/fields.rs)。

短路跳过的分支、未读取的变量和内置函数不消耗自定义函数额度。在同一作用域内重复读取已经求值的变量不会再次调用宿主。切换候选事实后重新求值，调用额度仍按本次执行累计。见[阶段与批次测试](../tests/functions/phases.rs)。

宿主负责保证相同输入得到相同结果，避免副作用、阻塞和过量分配。调用次数和输出大小限制无法中断正在运行的 Rust 回调。实际 I/O 由宿主消费 `invoke` 命令后执行。完整示例见 [functions.rs](../examples/functions.rs)。

编译器还限制每段表达式的 UTF-8 字节数、词法单元数量、解析深度和 AST 节点数。默认值由[编译配置](../src/limits/compile.rs)和[运行配置](../src/limits/run.rs)维护。

### 关联键与求值预算

`max_value_bytes` 分别约束等式的两个操作数及比较结果。按紧凑 JSON 编码计算，字符串包含引号和转义，数字按读到的值计量。`true` 占 4 字节，`false` 占 5 字节。两个小整数比较时，4 字节的额度允许相等的结果，不相等会触发 `value bytes` 超限。

例如 `a.id` 为 `"abc"`、`b.owner` 为 `"xxxxx"` 且上限为 5 字节时，`b.owner == a.id` 和 `b.data['owner'] == a.id` 都会报告 `ResourceLimitExceeded`。如果前面还有 `b.group == a.group &&` 且组号比较为假，后面的 `owner` 不参与求值。索引探测不会提前报告这个错误。见[值边界对照](../tests/lookup/values.rs)和[首错与短路](../tests/lookup/order.rs)。

`max_visits` 另行限制实际候选访问次数。建桶和回退扫描都会计数，所以不同匹配方式的 `stats.visits` 可能不同。读取前缀键不增加访问次数。确定空桶后跳过该前缀的求值，无法安全判定时仍扫描候选，先检查访问额度，再执行条件。重复等式可以共用索引列，哈希相同时复核实际值不单独增加候选访问次数。例如 `b.k == a.k && b.k == a.other` 仍检查两个前序字段。后者无法安全取键时，该前缀仍回退扫描，由原条件决定是否读到它。见[访问计数](../tests/lookup/visits.rs)、[复合键](../tests/lookup/keys.rs)和[空桶与见证测试](../tests/lookup/miss.rs)。

## 模板

`event.payload` 和 `invoke.args` 中的对象、数组可以嵌套。字符串去掉首尾空白后仅含一个 `{{...}}` 时保留表达式的 JSON 类型。包含文本或多个表达式时生成字符串。未配对的模板分隔符在编译时被拒绝。

```json
{
  "amount": "{{order.amount}}",
  "message": "order {{order.id}}"
}
```

输入 `order.amount` 为数字 12000，`order.id` 为字符串 `o1` 时，输出是 `{"amount":12000,"message":"order o1"}`。渲染按剩余决策预算逐段检查，超限后不会继续求值后面的表达式。

例如，`payload` 根对象中有 62 层数组，最里面的 `"{{order.lines}}"` 返回 64 层数组，合计 127 层，可以嵌入。再多包一层数组会触发 `template depth`。换成 `"lines={{order.lines}}"` 时结果为字符串，只有表达式求值时检查 `order.lines` 自身的深度。两种写法都要检查输出字节数，见[规则数据深度](api.md#规则数据深度)。

模板错误路径保留字段与下标，如 `rules[0].then[1].args.lines[2]["unit.price"]`。变量内部错误指向变量声明。预算名和来源定位见[错误与控制](error-contract.md)。可运行示例见 [expression](../examples/expression.rs) 和 [presence](../examples/presence.rs)。
