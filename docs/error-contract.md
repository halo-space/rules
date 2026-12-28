# 错误与控制契约

这份契约面向直接调用 `halo-rules`、`halo-flows` 的宿主。框架负责报告
错误、限制和协作控制，宿主负责跨进程传递、持久化、重试和幂等。

完整枚举见[规则错误码](../src/error/code.rs)和 [Flow 错误码](../flows/src/error/code.rs)。下表按宿主处理方式归类。

## 分类

| 类别 | 典型 Code | 宿主处理 |
|---|---|---|
| 定义和配置 | `InvalidJson`、`InvalidSchema`、`InvalidDefinition`、`InvalidConfiguration`、`UnknownComponent`、`Cycle` | 修正规则、流程图或组件配置后再提交 |
| 输入 | `InvalidFact`、`DuplicateFactId`、`InvalidMessage`、`Join` | 修正输入，或补齐缺失的上游消息。不要盲目重试相同输入 |
| 资源 | `ResourceLimitExceeded` | 缩小输入或调整构建时限制。当前结果没有部分成功语义 |
| 规则执行 | `ExpressionEvaluation`、`ActionTargetNotFound`、`PolicyConflict` | 检查规则和事实。只有宿主确认没有外部副作用时才考虑重试 |
| 组件执行 | `ComponentExecution` | 由宿主判断依赖故障和幂等性，再决定是否重试 |
| 控制 | `Cancelled`、`DeadlineExceeded` | 取消表示调用方停止当前尝试。截止时间需要新尝试和新 deadline，二者都不由框架自动重试 |

规则错误使用 `rules::error::Code`、`location()` 和 `rule_id()` 提供阶段与来源。
Flow 错误使用 `flows::error::Code`、`path()`、`node()` 和 `step()` 提供图位置或节点输入位置。跨进程时
调用 `Error::info()` 获取 `error::Info`，再由宿主选择 JSON、消息队列或 RPC 的
传输格式。

两个库的 `Error::code()` 和 `error::Info::code()` 均按值返回各自的 `error::Code`。宿主实现 `rules::fact::Input` 时可用 `rules::Error::new(code, message).with_path("orders[2].id")` 指明字段。引擎保留该路径，填入 `Phase::Fact`。规则归属与执行阶段由引擎标注，预算错误仍可同时保留来源字段与限额名称。

## 错误信封

框架信封没有版本号。读取端无法判断 `ruleID` 是 `ruleId` 的误拼，还是发送端新增的键，因此只接受下表中的精确字段名。未知字段即使值为 `null` 也会报错。所有记录都要求具名对象并拒绝重复键。可选字段可以省略或传 `null`。

| 记录 | 必填 | 可选 |
|---|---|---|
| [规则 Info](../src/error/info.rs)，包括 Flow 的 `source` | `code`、`message` | `path`、`ruleId`、`location` |
| [规则 Location](../src/error.rs) | `phase`、`path` | 无 |
| [Flow Info](../flows/src/error/info.rs) | `code`、`message` | `path`、`node`、`step`、`source`、`join` |
| [汇聚详情](../flows/src/error/join.rs) | `type`、`data` | 无 |
| `type = "input"` 的 `data` | `node`、`step` | 无 |

`type = "missing"` 的 `data` 保留按声明顺序排列的节点名数组。两个字段可以乱序。若标签和数据形状冲突，错误定位到后读到的字段。已知标签为 `input` 时，位置数组在 `join.data` 失败。先读到数组时按缺失节点名读取，第二个元素类型错误会指向 `join.data[1]`。

用 `serde_path_to_error` 从原文读取可保留错误位置和行列。误拼的 `sourcee`、`source.ruleID`、`source.location.phaze` 会指向对应键。缺失或重复字段定位到所属对象，诊断中给出键名。先转成 `serde_json::Value` 可能覆盖重名键或调整字段顺序。信封解码失败由 Serde 报告，宿主不能把无效来源当作空来源继续处理。

合法信封保留各层独立的位置。例如 `path` 可为 `payload[1]`，`source.path` 为 `facts[1]`，`source.location.path` 为限额名 `facts`。序列化时只有缺省的 Flow `path` 被省略，其他缺省字段仍输出 `null`。

### 版本与扩展

宿主可将协议版本和扩展数据放在外层，直接把 `error` 解码为对应的 `Info`。外层键由宿主定义，不展平到框架信封中。

```json
{
  "version": 1,
  "error": {"code": "cancelled", "message": "cancelled", "node": "check"},
  "metadata": {"request": "r-42", "retryable": false}
}
```

框架新增字段时先升级读取端，再允许发送端写入。旧信封可以省略可选字段。例如，Flow 0.6 的信封没有 `path`，新读取端仍能还原。不支持该字段的旧端可能直接忽略它，严格读取端会拒绝未知键。见[旧版样本与外部契约](../ci/consumer/tests/api/envelope.rs)、[规则定位](../tests/error_info.rs)和 [Flow 嵌套定位](../flows/tests/error_info/wire.rs)。

## 定义路径

规则和 Flow 都通过 `Error::path()` 和 `error::Info::path()` 返回定义位置。解析成同一份 JSON 值后，文本与结构化输入的路径一致。使用原始字段名和从零开始的下标。禁用规则、执行顺序和路由分组不会改变下标。带点号等特殊字符的键用 JSON 字符串下标表示，例如 `rules[1]["bad.key"]`。

[原文超限](api.md#json-文本准入)先于语法、重复键与字段错误。`json::decode` 和规则编译返回 `ResourceLimitExceeded`，`location.phase` 为 `limit`，`location.path` 分别为 `JSON bytes` 和 `rule bytes`，此时没有字段 `path`。Flow 原文超限时返回同类错误，限额名为 `definition bytes`，`path` 为 `$`，没有节点或执行步号。借用和移交文本得到相同的错误信封。

先检查记录是否为对象，再解码字段。规则先检查 `payloads`，再按声明顺序检查各条规则及其 `vars`、`when`、`then`。Flow 先检查节点，再检查边。记录本身无效时路径止于记录下标，不从位置数组推断 ID。动作对象缺少 `type` 或标签未知时仍指向 `.type`。

| 错误 | `path` | 其他定位信息 |
|---|---|---|
| 规则集或图的根是数组 | `$` | 规则返回 `InvalidSchema`，Flow 返回 `InvalidJson` |
| 第二条规则的模式用位置数组声明 | `rules[1].when[0]` | 保留具名规则的 ID 和 `compile` 阶段 |
| 第二个节点用位置数组声明 | `nodes[1]` | 没有具名节点 ID，也没有执行步号 |
| 内嵌规则集的根是数组 | `nodes[1].config.rules` | 外层为 `InvalidConfiguration`，`source.path` 为 `$` |
| 第二条规则中的变量表达式类型错误 | `rules[1].vars[0].expression` | `location.phase` 为 `compile`，`location.path` 与 `path` 相同 |
| 第二个动作缺少调用名 | `rules[0].then[1].name` | 指向缺失的字段 |
| 规则的动作总量超限 | 例如 `rules[2].then[1]` | 指向第一个超额元素，`location.path` 仍为 `actions` |
| 汇聚来源列表的第二项无效 | `nodes[2].join[1]` | 节点 ID 可用时保留 `node` |
| 第二个节点的第三个显式出口为空、首尾有空白、重名或已连边 | `nodes[1].unhandled[2]` | `InvalidDefinition`，保留节点 ID，工厂调用次数为零 |
| 组件未声明第二个显式出口 | `nodes[1].unhandled[1]` | 组件构造后按列表顺序检查 |
| 严格模式下缺少出口 | `nodes[1].unhandled` | 错误指出组件声明顺序中第一个遗漏的路由 |
| 组件未声明第三条边使用的出口 | `edges[2].route` | `node` 为起点 |
| 宿主工厂拒绝配置 | 例如 `nodes[1].config` | 任意组件内部配置由宿主解释 |
| 内嵌规则的 `rank` 类型错误 | `nodes[1].config.rules.rules[0].rank` | `source.path` 仍为 `rules[0].rank` |

Flow 按[构建顺序](runtime-architecture.md#flow-构建与调度)报告首错。图和汇聚校验通过后，先检查所有显式出口的标签和连边冲突，再检查组件注册。例如 `unhandled: ["other", "other"]` 即使包含未声明的名称，也先报告下标 1 的重复项。组件构造成功后，依次检查组件重复声明、边使用的路由、显式出口名称和严格模式完整性。见[外部契约](../ci/consumer/tests/api/exits.rs)。

内嵌规则路径中的 `config.rules` 指向整份规则集，后面的 `rules[0]` 指向其中的第一条规则。Flow 构建错误不填执行步号。执行期的 `path` 可指向[决策节点输入](#决策节点输入)。没有输入位置的执行错误会省略外层 `path`，内层规则错误仍可带自己的路径。

无法形成有效 JSON 文档的语法错误和定义深度错误定位到 `$`。定义层面的问题可指向整条记录或列表，例如图中存在环时指向 `edges`。不要从 `message` 中提取路径。

### 规则字段检查

配置[字段清单](api.md#规则字段检查)后，错误保留规则 ID、`Compile` 阶段和原始定义位置。`path` 标明需要修改的表达式或赋值目标，消息给出拼错的字段或冲突类型。

| 场景 | `error::Code` | 位置示例 |
|---|---|---|
| 读取封闭对象上的未知字段，包括 `is_missing(o.hlod)` | `UnknownExpressionReference` | `rules[0].when[0].where` |
| 赋值目标包含未知字段 | `ActionTargetNotFound` | `rules[0].then[0].target` |
| 路径要求对象却得到字符串，或已知操作数、参数、赋值类型冲突 | `InvalidSchema` | `rules[0].vars[1].expression`、`rules[0].then[0].value` |

检查赋值时先解析目标，再校验完整的值表达式，最后按源码顺序报告首个确定的类型冲突。数组字面量和变量别名的内层冲突都定位到赋值表达式，例如 `rules[0].then[1].value`。Flow 信封保留原错误，外层路径为 `nodes[0].config.rules.rules[0].then[1].value`。

嵌套模板定位到具体字段和数组下标。Flow 决策节点把编译失败映射为 `InvalidConfiguration`，在原路径前加上节点配置位置，例如 `nodes[0].config.rules.rules[0].then[1].args.lines[0].price`。原始规则错误保留在 `source()` 和信封中。见[动作定位](../tests/fields/actions.rs)和[外部契约](../ci/consumer/tests/api/fields.rs)。

### 重复键定位

传入原文时，同一对象内的 `"qty"` 和 `"\u0071ty"` 解码成同一个键。读取器在第二个键的结束引号处报错，此时还未读取它的值。此前的语法错误仍优先。不同对象可以复用同一个键。传入已有的 `Value` 无法恢复先前被覆盖的键和原始行列。

| 入口 | 错误码 | 示例路径 |
|---|---|---|
| `json::decode` | `InvalidJson` | `[1]["item.price"].qty` |
| 规则校验、编译和缓存编译 | `InvalidSchema` | `rules[0].then[0].payload.qty` |
| Flow 图构建 | `InvalidJson` | `nodes[0].config.qty` |

`path` 使用解码后的键名。规则和通用 JSON 的 `location.path` 与其一致，阶段为 `compile`。Flow 配置内的重复键在构建组件前被发现，路径从图的根开始，即使键位于内嵌规则中，也没有节点 ID、执行步号或规则来源。快照的 `message` 保留原始解析器的行号和列号，行号从 1 开始，列号按原文行内 UTF-8 字节计，包含转义写法。见[跨包回归](../ci/consumer/tests/json/duplicates.rs)。

回归检查覆盖[规则定义与缓存](../tests/definition.rs)、[Flow 定义与图校验](../flows/tests/definition.rs)和[外部消费端的信封往返](../ci/consumer/tests/api.rs)。

## 消息解码

`Message` 的结构错误由 Serde 在解码时报告。使用 `serde_path_to_error` 读取 `Output` 时，第二条完成记录的位置数组会定位到 `completions[1].message`，额外字段 `meta` 会定位到 `completions[1].message.meta`，类型错误的元数据会定位到 `completions[1].message.metadata`。原文解码还可从 `serde_json::Error` 读取行列。此时尚未进入 Runner，不生成 Flow 运行错误信封。见[嵌套回归](../flows/tests/message.rs)。

## Flow 输出解码

使用 `serde_path_to_error` 读取宿主批次 `Vec<flows::Output>` 时，第二项的[结构错误](api.md#flow-输出结构)按下表定位。单独读取 `Output` 时去掉 `[1]` 前缀，根记录显示为 `.`。

| 输入问题 | 路径 |
|---|---|
| 整项使用位置数组 | `[1]` |
| 输出外层多出 `trace` | `[1].trace` |
| 统计使用位置数组或缺少 `steps` | `[1].stats` |
| 统计额外传入 `emit` | `[1].stats.emit` |
| 统计的 `completions` 是数组 | `[1].stats.completions` |
| 第二条完成记录的元数据是数组 | `[1].completions[1].message.metadata` |

原文按读取顺序报告首错，未知键和解转义后重名的键在读取值之前被拒绝。缺失或重复字段保留所属记录的路径，诊断中给出字段名。直接读取原文还可获得行列。完整的结构化值保留嵌套路径，无法恢复上游已经覆盖的键。这些错误由 Serde 返回，解码阶段不生成运行错误信封。见[输出路径测试](../flows/tests/output.rs)。

## 完成记录解码

使用 `serde_path_to_error` 读取 `Output` 时，第二条完成记录的位置数组定位到 `completions[1]`，未知或重复字段定位到对应的键。路由按读取顺序校验。

- `unhandled` 的 `route` 为 `null`、非字符串、空白或首尾带空白时，错误定位到 `completions[1].route`，包括先读到路由、后读到 `type` 的情况。完全缺少路由时，错误定位到记录并注明缺少 `route`。
- `complete` 与有效路由同时出现时，在两者中后读到的字段报错。先读到 `complete` 时指向 `.route`，先读到有效路由时指向 `.type`。
- `message` 的结构错误保留[消息内部路径](#消息解码)。原文还可从 `serde_json::Error` 读取行列。见[路径与首错测试](../flows/tests/completion.rs)。

## 变量解码

用 `serde_path_to_error` 读取 `Vec<Vars>` 时，第二项为位置数组或缺少 `variables` 会定位到 `[1]`。如果把 `tenant` 放在 `variables` 旁边，错误指向 `[1].tenant`。表本身为 `null` 或数组时，错误指向 `[1].variables`。

原文中重复的 `variables` 字段、变量名或嵌套业务键会在读取第二个键时被拒绝，包括解转义后重名的情况。错误保留所属对象的路径、重复名称和原始行列。若上游已将重复键合并成 `Value`，接收方无法恢复被覆盖的数据。见[变量路径与首错测试](../flows/tests/vars/wire.rs)。

## 规则结果解码

宿主用 `serde_path_to_error` 读取 `Decision` 时，位置数组定位到所在记录，例如 `commands[1]` 或 `matched[1].bindings.o`。未知字段定位到解转义后的名字，例如 `commands[1].amount`，读取键时就会报错。参数或事件载荷的根类型错误定位到 `commands[1].args` 或 `events[1].payload`。原文和完整的 `Value` 具有相同的路径，原文还可以从 `serde_json::Error` 读取行列。这些错误发生在接收方解码时，由 Serde 返回。见[嵌套路径测试](../tests/decision/records.rs)。

## 绑定名解码

宿主从原文读取 `Matched`、`Command` 或 `Decision` 时，重复绑定名由 Serde 报告。`serde_json::Error` 提供行列及重复的名字。使用 `serde_path_to_error` 包装反序列化器时，路径还包含外层字段、从零开始的数组下标和解转义后的绑定名，例如 `matched[1].bindings.o` 或 `commands[1].bindings.o`。

第二次读到同名键时立即停止，不再读取该键的值。如果第一条引用的 `id` 类型错误，先返回 `commands[1].bindings.o.id` 对应的错误。此时正在解码结果记录，不会生成新的引擎执行错误信封。见[路径与顺序测试](../tests/decision/bindings.rs)。

## JSON 发送检查

[`rules::json::encode`](api.md#json-信封深度) 对规则、Flow 和宿主包装统一返回 `rules::Error`。深度和字节超限的错误码为 `ResourceLimitExceeded`，`location.phase` 为 `limit`，`location.path` 为 `JSON depth` 或 `JSON bytes`，没有业务字段 `path`、规则或节点位置。可用 `error.info()` 传递该诊断。

按实际编码顺序报告首错。进入容器时先检查深度，第 128 层在写入开头分隔符前失败。每次写入前检查累计紧凑字节数，等于上限时通过。若先前的写入已超限，返回字节错误。序列化失败或使用绕过容器检查的原始 JSON 片段时返回 `InvalidJson`。失败时不会返回部分字节。见[首错与安全释放测试](../tests/wire.rs)。

## 规则事实预检

规则单条预检、批量预检的每一项与执行共用[切片校验](../src/runtime/input.rs)。借用已有事实时直接从数量检查开始。宿主类型先执行 `into_facts`，转换失败保留宿主指定的路径，未指定时为 `facts`，阶段为 `fact`。

1. 数量超过 `max_facts` 时指向首个超额位置 `facts[max_facts]`。
2. 按输入顺序逐条检查 `type`、`id`、`data` 对象形状和 `(type, id)` 是否重复。重复指向后一条的 `.id`。所有事实都通过后才检查字节预算。
3. 先为数组括号和分隔符计费，超限指向 `facts`。再逐条检查数据深度、单条数据字节和完整事实的累计字节。前两项指向 `facts[i].data`，最后一项指向 `facts[i]`。

工作区在构造两类错误消息时限制身份回显。`InvalidFact` 的非对象数据错误显示 ID 和实际 JSON 类型，`DuplicateFactId` 显示类型和 ID。每个显示的字段按原始 UTF-8 字节数单独判断，最多 64 字节时保留原文，超过后整项显示为 `<omitted>`。例如重复的 `order` 事实有超长 ID 时，消息中的身份为 `order:<omitted>`。

这只限制内置诊断文本。合法身份仍参与完整判重、匹配、返回和计费。消息中的短值仍可能含业务数据，宿主应按自身策略处理日志。用错误码和 `path` 回查原输入，不要解析消息中的身份。自定义输入转换错误不受此规则影响。见[身份边界测试](../tests/input/identity.rs)和[规则与 Flow 信封对照](benchmarks.md#事实错误回显)。

限额错误的 `location.phase` 为 `limit`，`location.path` 仍是限额名，`path` 保留组内字段或下标。见[首错对照](../tests/preflight.rs)、[字节边界](../tests/input/budget.rs)和[宿主转换](../ci/consumer/tests/api.rs)。

## 决策节点输入

`payload` 指出错节点实际收到的消息内容。上游组件改写过内容时，以改写后的数组为准。`payload[1]` 表示该消息的第二条事实。`step` 从 1 开始，批次项下标由观察器单独提供。

| 失败位置 | Flow `path` | `source.path` |
|---|---|---|
| 输入不是数组 | `payload` | 无 |
| 第二项不是对象，包括位置数组 | `payload[1]` | 无 |
| 第二项缺少 `id` 或 `id` 不是字符串 | `payload[1].id` | 无 |
| 第二项多出 `bad.key` 字段 | `payload[1]["bad.key"]` | 无 |
| 第二项与前一项的类型和 ID 重复 | `payload[1].id` | `facts[1].id` |
| 第二项的 `data` 不是对象或超过事实字节限制 | `payload[1].data` | `facts[1].data` |
| `max_facts = 1` 时收到第二项 | `payload[1]` | `facts[1]` |

节点按数组顺序调用 [`Fact::try_from`](../src/fact/record.rs) 解码具名对象。若前一项的 `data` 为 `null`，后一项为位置数组，先报告后一项的结构错误。所有记录结构通过后，引擎才检查前一项的 `data`。每条依次检查 `type`、`id`、`data` 是否存在以及前两项的字符串类型，再按键名字典序报告首个额外字段。格式错误在创建规则观察器前返回 `InvalidMessage`。以下是第二条缺少 `id` 时的 `error.info()` 快照。

```json
{
  "code": "invalid_message",
  "message": "node 'check': missing Fact field",
  "path": "payload[1].id",
  "node": "check",
  "step": 1,
  "source": null,
  "join": null
}
```

解码成功后，引擎负责身份、重复项、`data` 对象形状及输入预算。此时 Flow 保留 `ComponentExecution` 和原始 `rules::Error`，`source.location` 仍标明事实阶段或限额名称。条件与动作失败只保留规则自身的位置。相关回归见[输入测试](../flows/tests/decision/input.rs)与[外部信封往返](../ci/consumer/tests/api/input.rs)。

## 条件限额定位

匹配期间发生 `ResourceLimitExceeded` 时，用 `path` 定位规则定义中的出错位置，用 `location.path` 查看耗尽的资源。`location.phase` 保持 `limit`，`ruleId` 保留当前规则 ID。下标从 0 开始，按原始声明计算，跳过禁用规则也不会重排。

| 出错环节 | `path` | `location.path` 示例 |
| --- | --- | --- |
| 扫描、建索引或回退时访问候选 | `rules[i].when[j]` | `matcher candidate visits` |
| 直接求值 `where`，包括值的字节与深度、函数参数、调用和返回值检查 | `rules[i].when[j].where` | `value bytes` |
| 求值 `where` 引用的惰性变量时，变量内部超限 | `rules[i].vars[k].expression` | `value bytes` |
| 条件或动作首次写入变量时，[自有结果合计超限](expression-language.md#变量留存) | `rules[i].vars[k].expression` | `variable bytes` |
| [等待后续操作数](expression-language.md#等待中的操作数)时，当前栈的在用字节超过该阶段的等待上限 | 当前 `where`、`vars[k].expression`、模板字段或 `payloads[k].expression` 的完整路径 | `pending bytes` |
| 单个模式的候选暂存或输出行数超限 | `rules[i].when[j]` | `partial bindings` |
| 本次执行的累计输出行数超限 | `rules[i].when[j]` | `bindings` |

对同一次输出申请，先检查单模式上限，再检查[累计绑定上限](api.md#累计绑定)。独立条件按整批输出检查，错误中的 `attempted` 会包含整批行数。关联条件按顺序逐行检查，首个超限行即停止。此前已经触发的访问或求值错误优先。

匹配器先检查[候选访问额度](../tests/lookup/visits.rs)，再求值该候选的条件。若两项额度都不足，先报告候选访问超限，跳过该候选的[宿主函数调用](../tests/error_info.rs)。增加访问额度后才可能看到 `.where` 上的错误。

规则 `Error` 和 `info()` 信封使用相同的路径。Flow 决策节点执行失败时，外层 `ComponentExecution` 保留 `node` 和 `step`，省略外层 `path`。读取 `source.path` 可定位规则，`source.location.path` 给出限额名。见[规则与 Flow 信封往返测试](../ci/consumer/tests/api/condition.rs)。

## 规则数据深度

深度超限返回 `ResourceLimitExceeded`，`location().phase()` 为 `Phase::Limit`。`location().path()` 给出限额名称，`error.path()` 给出来源。两者都保留在 `info()` 中。

| 场景 | 限额名称 | 来源示例 |
|---|---|---|
| 分组、数组、函数或一元运算嵌套超限 | `expression parser nesting` | `rules[0].when[0].where` |
| 表达式树深度超限 | `expression AST depth` | `rules[0].then[0].value` |
| 事实数据超过结构上限 | `fact depth` | `facts[1].data` |
| 赋值后的事实会超过结构上限 | `fact depth` | `rules[0].then[0]` |
| 事件或命令嵌入结果后超过结构上限 | `template depth` | `rules[0].then[1].args.lines[2]["unit.price"]` |
| 函数结果超过当前阶段的有效深度 | `function result depth` | `payloads[0].expression` 或 `rules[0].when[0].where` |

[解析深度](expression-language.md#解析深度)超限时，诊断中的 `maximum` 为生效的上限，`attempted` 为首次超过该上限的层数。Flow 内嵌规则同时保留图定义与规则内部的路径，见[错误信封测试](../flows/tests/decision/errors.rs)。

`template depth` 指向插入表达式的模板位置。内嵌规则在此处失败时，Flow 返回 `ComponentExecution`，节点和步骤在外层，`source` 保留规则 ID、动作路径和限额名称。若渲染成功，完整决策作为消息输出时还可能超过 [Flow 消息深度](#flow-消息深度)。

调整表达式额度无法放宽结构上限。计数方式见[规则数据深度](api.md#规则数据深度)。

## 动作名额

[动作名额](rule-ir-schema.md#动作名额)用完时返回 `ResourceLimitExceeded`。`location().phase()` 为 `Phase::Limit`，`location().path()` 分别为 `updates`、`events` 或 `commands`。`rule_id()` 和 `error.path()` 指向原始规则与动作，例如 `rules[0].then[1]`。此时还没有进入表达式或模板字段。

先前发生的匹配、策略、命中记录或动作错误仍优先返回。当前动作的数量限制优先于其内部的函数调用、目标查找和模板字节检查。观察器保留已选命中和已成功动作的通知，拒绝的动作不触发 `on_action`，执行以一次 `on_error` 结束。见[首错顺序测试](../tests/quota/order.rs)。

名额检查通过后，赋值依次检查右值表达式、目标路径、组合后的事实深度和更新记录字节。目标缺失仍返回 `ActionTargetNotFound`，即便记录也会超限。非空事件和命令先检查包含空对象的记录，再逐字段处理。整字段表达式依次检查求值、组合深度和字段字节，插值按片段检查转义后的字节。

记录或字段超限时，`location.path` 为 `decision bytes`。`error.path()` 指向动作或首个超限的模板位置，`attempted` 保留首次超限写入的累计字节数。若仅完整决策超限，已成功动作的通知仍在，错误不归属单条规则或动作。见[逐字节对照](../tests/quota/identity.rs)和[动作回归](../tests/quota/values.rs)。

## Flow 并发暂存

并发组的暂存额度与保留消息的缓冲额度分别检查，均使用 `max_buffer_bytes`。`Complete` 按一条消息计费，`Emit` 只在整批消息均通过深度和单条字节检查后计入组总数。若末尾消息非法，之前的有效前缀也不计入。即使前缀已超过组上限，仍按原来的单条错误顺序处理。

有效回复合计超过上限时，`ResourceLimitExceeded` 中的 `staged bytes` 优先于单个节点的错误。`node` 和 `step` 指向本组首个逻辑步骤，`actual` 是所有有效回复的总字节数，与完成顺序无关。算术溢出时显示 `usize::MAX`。已接纳任务继续收尾，本组不分发消息。刚好达限时按逻辑顺序处理各回复，分发仍受缓冲限额约束。见[并发回归](../flows/tests/scheduling/stage.rs)。

## Flow 输出字节

[完整输出预算](api.md#flow-输出字节)超限时返回 `ResourceLimitExceeded`，资源名为 `output bytes`。同一批次中的其他项可继续执行。错误有两个位置。

| 检查时机 | 位置 | `actual` |
|---|---|---|
| 按逻辑顺序提交完成记录 | 当前 `node` 和 `step` | 包含本条在内的全部记录与记录间逗号 |
| 汇聚完整性检查通过后生成结果 | `path` 为 `$`，无节点和步号 | 加上流程 ID、最终统计和外层标点后的完整大小 |

完成数、消息深度、消息字节和缓冲检查均先于该条记录的输出检查。溢出时显示 `usize::MAX`。被拒绝的出口不会触发 `on_route`。已送达的通知保留，执行以一次 `on_error` 结束，不返回部分结果。见[边界测试](../flows/tests/scheduling/output.rs)和[观察器测试](../flows/tests/scheduling/observation.rs)。

## Flow 消息深度

超过[结构上限](api.md#flow-消息深度)时，Flow 返回 `Code::ResourceLimitExceeded`。诊断中的 `message depth` 指 payload，`metadata depth` 指某个 metadata 值。检查在遇到第 128 个嵌套容器时停止，实际值显示首次超限的层数。

| 触发位置 | `node()` | `step()` | `join()` |
|---|---|---|---|
| 入口预检或执行 | 入口节点 | `Some(1)` | `None` |
| 组件返回的 `Complete` 或 `Emit` | 产出消息的节点 | 该次调用的逻辑步号 | `None` |
| 汇聚新增数组后超限 | 汇聚节点 | `None` | `Join::Input` 记录触发汇聚的上游节点和步号 |

组件返回后仍可能在暂存或分发时失败。已触发的取消、名额或路由错误不会被清理未检查消息的过程覆盖。

## Flow 变量

规则变量与 Flow 输入变量都可能报告 `variable bytes`。决策节点中，前者出现在 `ComponentExecution` 的 `source` 内，保留变量表达式路径。后者在入口准入时直接产生 Flow 限额错误。

变量超限时，`check`、`check_batch` 和执行均在入口节点第 1 步报告 `ResourceLimitExceeded`。执行时并发宽度与入口消息错误优先，其次是[变量深度](api.md#flow-变量深度)的 `variable depth`，再是[整表预算](api.md#flow-变量字节)的 `variable bytes`，最后才检查取消、截止时间和步数。字节检查在首次超限写入时停止，`actual` 表示当时累计的字节数，可能小于完整编码。

错误信封保留节点和步号，不写入变量名或值。执行不会启动组件，解释结果的步骤为空。观察器仅收到一次 `on_error`，批量执行保留该项下标。

## `source()`

在 `flows::Error` 上，decision 适配器把底层 `rules::Error` 保留在标准 `std::error::Error::source()` 中。规则编译失败映射为 `InvalidConfiguration`，执行失败映射为 `ComponentExecution`。宿主可以同时读取 Flow 节点、步骤和原始规则阶段。

普通组件直接返回的 Flow 错误没有隐含 cause，`source()` 返回空值。框架不把
字符串错误猜测成其他层的错误，也不制造重复的错误链。

```rust
use std::error::Error as _;

if let Some(rule_error) = error.source() {
    // decision 节点的底层 rules::Error
    let _ = rule_error.to_string();
}

let envelope = error.info();
let json = serde_json::to_string(&envelope)?;
```

跨进程传输时，宿主应保存 `Code`、消息、节点、步骤、规则阶段和路径等结构化
字段，在[宿主外层](#版本与扩展)补充 request、tenant 和幂等键。不要依赖 `Display` 文本
作为机器可读协议。

## 取消、截止时间和批量

`run_with`、`explain` 和 `batch` 共用以下约定。默认不设截止时间或取消信号。输入准入先于两项控制检查。两者在同一检查点都生效时，优先报告 `Cancelled`。

| 控制 | 框架行为 | 宿主责任 |
|---|---|---|
| `with_deadline(at)` | 整次运行使用同一绝对时刻。挂起时到期会唤醒执行器，恢复轮询后释放组件 future，返回 `DeadlineExceeded` | 持续驱动执行器，按请求确定时限，避免在轮询或回调中阻塞 |
| `with_cancellation(token)` | `cancel()` 唤醒该信号的等待者。调用可在唤醒的这次轮询中协作结束，仍然挂起时释放并返回 `Cancelled` | 明确信号共享范围。长计算分段调用 `ctx.check()?`，需要协作退出时可等待 `ctx.cancelled()` |
| 单次外部调用 | 保留组件返回的错误。到期不会改写共享取消信号 | 按具体客户端设置 I/O 超时、取消外部任务，核对已发生的写入，控制跨请求并发 |

- 截止时间独立于 `ctx.cancelled()`。定时唤醒不能抢占正在运行的同步代码。组件在一次轮询内已返回的错误保留，成功结果在分发前再检查控制项。挂起时被框架中止会收到一次带控制错误的 `on_finish`，最终错误通过 `on_error` 通知一次。
- 并发组仍先检查整体暂存上限。到期阻止分发时，按逻辑步号选择首个失败回复，保留实际出错的节点和步号。整次运行失败无部分输出，已经发生的外部副作用由宿主处理。
- `batch` 按输入顺序逐项返回，已完成项保留原结果，挂起项和新拉取项共用原截止时间。丢弃流后停止拉取并释放挂起的工作。主动丢弃整个 future 可能没有结束回调。
- 见[两级超时示例](../flows/examples/timeout.rs)、[分支和批量测试](../flows/tests/scheduling/deadline.rs)和[外部调用验证](../ci/consumer/tests/api/controls.rs)。

## 重试责任

重试前宿主应确认操作是否具有幂等键、外部副作用是否已提交、输入是否仍然有效，
并为新尝试创建新的 deadline。配置、输入和资源错误应先修正条件。组件错误可以
按宿主策略重试。取消通常表示调用方主动结束，不应自动重试。
