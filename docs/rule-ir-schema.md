# 规则 JSON

本文约定当前工作区接受的规则定义、输入事实和决策输出。构建方式见[公开 API](api.md#构建与校验)，表达式语法见[表达式](expression-language.md)。Flow 图使用[另一套定义](../flows/README.md#routing)。

## 完整示例

下列三段 JSON 依次是规则定义、一次执行的事实数组和对应的完整结果。规则根据订单金额决定是否人工复核。动作先写入标记，后续事件读取这个新值。

```json
{
  "schemaVersion": "1.0",
  "id": "review",
  "version": "2026-01",
  "payloads": [{"name": "threshold", "type": "number", "value": 10000}],
  "rules": [{
    "id": "large",
    "vars": [{"name": "large", "expression": "order.amount >= threshold"}],
    "when": [{"type": "Order", "as": "order", "where": "large"}],
    "then": [
      {"type": "assign", "target": "order.review", "value": "true"},
      {"type": "event", "event": "reviewed", "payload": {"flag": "{{order.review}}"}},
      {"type": "invoke", "name": "notify", "args": {"id": "{{order.id}}"}}
    ]
  }]
}
```

```json
[{"type": "Order", "id": "o1", "data": {"amount": 12000}}]
```

```json
{
  "id": "review",
  "version": "2026-01",
  "matched": [{"ruleId": "large", "bindings": {"order": {"type": "Order", "id": "o1"}}}],
  "events": [{"ruleId": "large", "name": "reviewed", "payload": {"flag": true}}],
  "updates": [{"factType": "Order", "id": "o1", "path": "order.review", "value": true}],
  "commands": [{
    "name": "notify",
    "args": {"id": "o1"},
    "ruleId": "large",
    "bindings": {"order": {"type": "Order", "id": "o1"}}
  }],
  "facts": [{"type": "Order", "id": "o1", "data": {"amount": 12000, "review": true}}],
  "stats": {
    "rules": 1, "patterns": 1, "visits": 1, "bindings": 1, "hits": 1,
    "selected": 1, "actions": 3, "events": 1, "commands": 1, "updates": 1
  }
}
```

## 规则集

根定义必须是对象。`payloads`、`rules` 以及每条规则的 `vars`、`when`、`then` 都是列表，列表中的每一项必须是具名对象。例如，模式写成 `{"type":"Order","as":"order"}`，位置数组 `["Order","order"]` 会在[对应下标](error-contract.md#定义路径)报错。禁用规则同样检查。静态声明的 `value`、元数据中的值和模板内部仍可包含数组。

文本输入按解码后的键判重，例如 `"a"` 与 `"\u0061"` 重名。已构造的 JSON 值无法恢复被覆盖的键。对象按键排序，数组保留顺序。[定义结构](../src/model/raw.rs)、[模式和动作](../src/compiler/input.rs)拒绝未知字段。`metadata`、业务对象和模板对象的自定义键不受此限制。

| 字段 | 约束 |
|---|---|
| `schemaVersion` | 必填字符串，只接受 `"1.0"`。这是格式版本 |
| `id` | 必填非空白字符串 |
| `rules` | 必填规则数组，可以为空 |
| `version` | 可选业务版本字符串，原样进入决策 |
| `mode` | 仅支持 `"stateless"`，省略时采用该值。每次传入完整事实集合 |
| `policy` | 默认 `"all"`，详见[命中策略](#命中策略) |
| `payloads` | 静态值声明数组，默认 `[]` |
| `imports` | 可省略或为 `[]` |
| `name`、`description`、`metadata` | 可选。前两项是字符串，最后一项是对象。均不参与匹配 |

可选配置通过省略字段使用默认值。显式 `null` 会使 `version`、`mode`、`policy`、`enabled`、`where`、`payload`、`args` 等字段校验失败。下面单独标注允许 `null` 的情况。[结构校验测试](../tests/schema_validation.rs)覆盖这些边界。

## 规则与作用域

| 字段 | 约束 |
|---|---|
| `id` | 必填非空白字符串，规则集内唯一 |
| `when` | 必填非空模式数组，按声明顺序匹配 |
| `then` | 必填动作数组。只检测命中时可写 `[]` |
| `enabled` | 布尔值，默认 `true`。禁用规则仍需通过编译校验 |
| `rank` | 有符号 32 位整数，默认 0。数值越大，命中排序越靠前 |
| `vars` | 当前规则的惰性变量数组，默认 `[]` |
| `name`、`description`、`metadata` | 可选，类型同规则集 |
| `agendaGroup`、`activationGroup`、`noLoop` | 前两项仅允许省略或为 `null`，最后一项仅允许省略或为 `false` |

`payloads`、绑定名和当前规则的 `vars` 使用[标识符](expression-language.md#标识符)，三者不能重名。

- 每个 `payloads` 元素有 `name`，并且必须在 `value` 和 `expression` 中选一项。`value` 可为任意 JSON 值，包括显式 `null`。`expression` 只能引用此前的静态值。按声明顺序在校验或编译时求值。可选的 `type` 必须与结果一致，可取 `string`、`number`、`boolean`、`object`、`array` 或 `null`。
- 每个 `vars` 元素有 `name` 和 `expression`。允许引用静态值、此前声明的变量和使用位置可见的事实。编译期沿依赖链检查可见性。运行时按需计算，同一候选或动作内复用，切换候选或动作后重新求值。见[变量测试](../tests/vars.rs)和[作用域测试](../tests/visibility.rs)。

## 事实与匹配

每条事实必须是具名对象，且只能包含 `type`、`id`、`data` 三个字段。解码时前两项必须是字符串，`data` 必须存在。位置数组不合法。`data` 内的业务字段可包含数组。预检和执行时，`type`、`id` 必须非空白，`data` 必须是对象，同一次执行内 `(type, id)` 唯一。事实标识与业务数据字段的读取规则见[路径](expression-language.md#路径)。

每个模式要求非空白的事实 `type` 和规则内唯一的 `as`。可选的 `where` 是布尔表达式，省略时不筛选。可读取当前候选和此前 `one` 模式的绑定。模式的 `mode` 控制如何处理每组前序绑定。

| `mode` | 保留条件 | 后续可见性 |
|---|---|---|
| `one`（默认） | 每个符合条件的事实展开一组绑定 | 暴露当前事实 |
| `exists` | 找到首个符合条件的事实，保留原绑定一次 | 当前候选只在本条件内可见 |
| `not` | 没有符合条件的事实时保留原绑定，找到首个即淘汰 | 当前候选只在本条件内可见 |

例如以下 `when` 片段逐个选择用户，只保留有订单且没有冻结记录的用户。动作只可读取 `user`。

```json
[
  {"type": "User", "as": "user"},
  {"type": "Order", "as": "order", "mode": "exists", "where": "order.userId == user.id"},
  {"type": "Hold", "as": "hold", "mode": "not", "where": "hold.userId == user.id"}
]
```

## 命中策略

每组最终绑定产生一次命中。选择结果等同于先按 `rank` 降序排列，等级相同时按规则声明顺序和同一规则内的绑定生成顺序排列。只有 `all` 需要对全部命中排序。每种策略都先完成匹配并检查命中上限，`first` 和 `unique` 也会报告后续规则的匹配错误。

| `policy` | 选中的命中 |
|---|---|
| `all` | 全部 |
| `first` | 最高 `rank` 的第一组，零命中时为空 |
| `priority` | 最高 `rank` 的全部命中，保留并列项 |
| `unique` | 最多一组。超过一组返回 `PolicyConflict`，报告全部命中数，不执行动作 |

例如，一条规则匹配两笔订单时，`all` 会执行两次动作，`first` 只执行一次，`unique` 会报冲突。参见[策略实现](../src/runtime/policy.rs)和[订单回放](../tests/replay.rs)。

## 动作

所有命中基于执行开始时的输入。按选中顺序依次执行每组绑定的 `then`。后续动作看到前序写入，`assign` 不触发重新匹配。需要新一轮时，由宿主显式传入新的事实集合。

| `type` | 必填字段 | 行为 |
|---|---|---|
| `assign` | `target` 路径、`value` 表达式字符串 | 更新已绑定事实的业务数据，并记录原始路径和写入值 |
| `event` | 非空白的 `event` 名称 | 渲染可选对象 `payload`，默认 `{}`，追加事件 |
| `invoke` | 非空白的 `name` | 渲染可选对象 `args`，默认 `{}`，追加命令，交给宿主执行 |

写入目标须指向 `one` 绑定的业务字段。`order.risk` 等价于 `order.data.risk`。`order.id`、`order.type`、整个 `order.data` 和可选路径不可写。业务同名字段可用 `order.data.id`。允许 `order.items[0]['unit-price']` 和连续数组下标。父容器必须存在，允许新增对象末级字段，数组下标必须在界内。见[目标解析](../src/compiler/target.rs)、[写入测试](../tests/actions.rs)和[模板规则](expression-language.md#模板)。

### 动作名额

| 动作 | 每次执行的上限 | 名额用完后跳过的工作 |
|---|---|---|
| `assign` | `run.max_updates` | `value` 求值、目标查找和写入 |
| `event` | `run.max_events` | 事件外层字段计量和 `payload` 渲染 |
| `invoke` | `run.max_commands` | 绑定复制、命令外层字段计量和 `args` 渲染 |

三个上限分别计数，同一次执行中的所有命中共享额度。轮到某个动作时才检查它的名额，只有成功追加的结果才占用名额。批量执行的每个输入都从零开始。名额用完时，该动作中的变量和宿主函数不会求值，执行在此处[返回错误](error-contract.md#动作名额)。`invoke` 的参数表达式可以调用已注册的纯函数，生成的命令由宿主负责投递。

例如 `max_events = 1` 时，两笔订单各触发一次 `event`，第一条事件会完成渲染并触发动作成功回调。第二条在渲染前失败，本次执行不会返回部分决策。见[计数与回调测试](../tests/quota/counts.rs)。

## 决策

[Decision](../src/model/decision.rs)只在完整执行成功后返回。`id` 和 `version` 来自规则集，省略的业务版本在输出中为 `null`。`matched` 只含选中的 `ruleId` 和 `bindings`，绑定值是 `{type, id}` 引用。`events`、`updates`、`commands` 保留各自的执行顺序。`facts` 按原输入顺序给出最终数据。

接收方按[完整示例](#完整示例)中的字段名解码 `Decision`、`Matched`、`FactRef`、`Event`、`Update`、`Command` 和规则 `Stats`。每条记录都必须是对象，字段顺序不限，未知字段会报错。除 `Decision.version` 可以缺省或为 `null` 外，各字段均须提供。命令 `args` 和事件 `payload` 即使没有内容也要写成 `{}`。这两个对象的成员和 `Update.value` 可取任意 JSON 值。参见[外部消费测试](../ci/consumer/tests/json/records.rs)。

每条命中或命令的 `bindings` 独立按名称排序输出。绑定名区分大小写，JSON 解转义后同一对象内禁止重名。引用字段依次为 `type`、`id`。见[运行数据往返](api.md#运行数据往返)。

[Stats](../src/stats.rs) 的 `rules` 和 `patterns` 统计启用规则及其声明的模式数。`visits` 统计候选访问，`bindings` 累加已执行模式的输出，包含中间绑定。`hits` 和 `selected` 分别计入筛选前后的命中数。`actions` 为 `events`、`commands`、`updates` 三个计数之和。详细步骤见[诊断入口](api.md#诊断入口)。

失败通过 `Result` 返回错误，不返回部分决策。完整枚举见[规则错误码](../src/error/code.rs)，诊断和跨进程传输见[错误与控制](error-contract.md)。
