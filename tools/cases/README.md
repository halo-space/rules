# 规则用例

`halo-cases` 支持[验证预期结果](#断言)、[对比两版规则](#版本对比)和[分析样例覆盖](#规则覆盖)。它是仓库里的独立 Rust 命令行工具，使用 `halo-rules` 的公开接口，不随两个库发布。宿主负责选择业务场景、校验实际数据、维护替身与生产函数的一致性。工具在本地运行规则，不投递事件或命令，不运行 Flow。

## 运行订单示例

在仓库根目录运行以下命令。

```sh
cargo run --quiet --manifest-path tools/cases/Cargo.toml -- \
  tools/cases/orders/rules.json tools/cases/orders/cases.json
```

[规则](orders/rules.json)在金额达到阈值时更新订单状态、产生事件并生成复核命令。[用例](orders/cases.json)覆盖等于阈值、低于阈值、金额类型错误和同一规则两次命中。运行成功时报告 `passed` 为 4、`failed` 为 0。

需要重复使用时，运行 `cargo build --release --manifest-path tools/cases/Cargo.toml`，直接调用 `tools/cases/target/release/halo-cases <规则文件> <用例文件>`。设置过 `CARGO_TARGET_DIR` 时，二进制在该目录的 `release` 下。

## 用例文件

```json
{
  "stubs": [{"name": "host.threshold", "arity": 0, "value": 1000}],
  "cases": [
    {
      "name": "small order",
      "facts": [{"type": "order", "id": "A", "data": {"amount": 999}}],
      "expect": {"matched": [], "commands": []}
    },
    {
      "name": "invalid amount",
      "facts": [{"type": "order", "id": "B", "data": {"amount": "999"}}],
      "expect": {"error": {
        "code": "expression_evaluation",
        "ruleId": "review",
        "phase": "match",
        "path": "rules[0].when[0].where"
      }}
    }
  ]
}
```

`cases` 至少有一项。断言模式下每项需要唯一的非空 `name`、完整的 `facts` 数组和非空的 `expect` 对象。工具先验证整份用例文件，拒绝重复键、未知字段、错误记录结构和相互冲突的断言。事实记录要符合 [Fact 结构](../../docs/api.md#规则输入)，重复身份、空 ID 或业务数据类型错误等仍交给引擎判断。

`stubs` 可省略。每个替身声明函数名 `name`、参数个数 `arity` 和固定的 `value` 或 `error`。`value` 可以是任意 JSON 值，`error` 是一条失败消息。二者只能选一项。替身按参数个数校验调用，忽略实参内容，不允许覆盖内置函数或重复注册。工具只注册这些替身。静态 `payloads` 和运行时表达式共用同一组替身。切换替身时另起一份用例文件。

每次调用用默认限制编译一次，按声明顺序执行各组事实。每组有独立的工作内存和执行预算。规则文件上限取自 `max_rule_bytes`，当前为 4 MiB。整份用例文件上限取自 `max_input_bytes`，当前为 32 MiB。运行时还会逐项应用引擎限制。文件均使用 UTF-8。

## 数字精度

`halo-cases` 和 [`halo-table`](../table/README.md) 均启用 `serde_json/arbitrary_precision`。断言、版本对比和覆盖分析从原始 JSON 读取规则、事实、固定替身与预期输出。相邻的 `18446744073709551616` 和 `18446744073709551617` 会产生不同的输出预览，规则可以精确判断后者大于前者。

- 断言与版本对比核对解码后的 JSON 记录。数字 `3` 和字符串 `"3"` 是不同的结果。高精度解码保留的小数位数也参与比较，例如 `1.00` 与 `1.0` 会报告输出差异。
- 条件和动作表达式沿用引擎的[数值语义](../../docs/expression-language.md#整数比较)。例如 `1.00 == 1.0` 为真。超出表达式整数字面量范围的值可通过事实或替身提供。
- 两个库的默认特性不变。生产宿主需要保留超大整数时，也要在解码原始输入前启用 `serde_json/arbitrary_precision`。若上游已转换为浮点数并舍入，工具无法恢复丢失的数位。

见[命令行回归](tests/cli/numbers.rs)。

## 断言

成功用例至少选择下表的一项。**省略表示跳过，空数组表示必须没有输出。** 每个已声明的数组都按顺序比较全部记录，保留重复项。对象按键和值比较，缺失键与显式 `null` 有区别。

| 字段 | 预期值 |
|---|---|
| `matched` | 策略选中后的规则 ID 数组，如 `["review","review"]`。也可以提供完整的 `Matched` 对象数组，逐项核对 `ruleId` 和 `bindings`。两种写法不能混用 |
| `updates` | 完整的 `Update` 数组，含 `factType`、`id`、`path`、`value`。同一字段多次写入会逐次比较 |
| `events` | 完整的 `Event` 数组，含 `ruleId`、`name`、`payload` |
| `commands` | 完整的 `Command` 数组，含 `ruleId`、`name`、`args`、`bindings` |

失败用例只写 `expect.error`。`code` 必填，使用[规则错误码](../../src/error/code.rs)的 snake_case 名称。`stage` 默认是 `run`。`ruleId`、`phase` 和 `path` 按需填写，分别对应 `Error::rule_id()`、`Error::location().phase()` 和 `Error::path()`。只比较指定的稳定字段，忽略错误消息。`stage` 区分编译与执行，`phase` 表示引擎报告的具体阶段。编译失败无法满足运行失败断言。

预期编译失败时显式指定 `stage` 为 `compile` 并传空事实。下面的用例适用于 `host.threshold()` 在静态准备阶段返回错误的订单规则。

```json
{
  "stubs": [{"name": "host.threshold", "arity": 0, "error": "offline"}],
  "cases": [{
    "name": "threshold unavailable",
    "facts": [],
    "expect": {"error": {
      "stage": "compile", "code": "expression_evaluation",
      "phase": "compile", "path": "payloads[0].expression"
    }}
  }]
}
```

## 报告上限

断言和版本对比共用[报告缓冲](src/report.rs)。每个用例只运行一次，版本对比对每个可执行版本各跑一次。报告按输入顺序编码，完整收集后才向标准输出写入。

| 边界 | 行为 |
|---|---|
| 1 MiB 暂存阈值 | 已编码的用例内容超过阈值时转入系统临时文件。文件随句柄关闭自动删除。小报告不需要可写的临时目录 |
| 32 MiB 明细上限 | 按紧凑 JSON 的 `cases` 数组计算 UTF-8 字节，包括方括号、逗号、转义、名称、规则 ID、路径、预览和每项错误摘要。外层汇总、字段名和末尾换行单独输出。恰好等于上限可正常输出 |
| 明细超限 | 停止保留内容，继续核对后续样例并统计全部字节。退出码为 2，标准输出为空。标准错误给出首次超限的下标、名称预览、上限、实际字节数、失败或变化的用例数及总数 |
| 暂存失败 | 退出码为 2，标准错误给出用例位置和系统原因。工具错误不能满足预期的规则错误断言 |

例如下列诊断表示从下标 510 开始超限，514 个用例都有差异。`changed` 统计有差异的用例数。即使它为 0，只要报告不完整就不能判定通过。

```text
report cases array exceeds 33554432 bytes at cases[510] ("c510") (actual 33797961 bytes, changed=514, total=514). Split the suite for complete details.
```

遇到上限时，保留原有 `stubs` 和用例顺序，按用例拆分文件再运行以查看详情。若单条样例已超限，优先缩短重复标识和字段名，或缩小该样例的输入。每个通道的详情条数和 `truncated` 仍遵循[版本对比约定](#阅读报告)。

临时文件可能包含业务数据。宿主需配置受控、可写且空间充足的系统临时目录。暂存阈值只约束累计报告内容。输入、当前决策、命中快照、编码缓冲及系统文件缓存仍会占用资源。`coverage` 独立汇总覆盖信息，沿用原有上限。

## 断言报告与退出码

工具向标准输出写一份 JSON 报告。每个失败用例只报告首处差异，继续检查后续用例。成功输出按 `matched`、`updates`、`events`、`commands` 顺序核对。数组从下标 0 开始，特殊键用 JSON 字符串下标表示。更新记录本身没有 `ruleId`，工具根据选中顺序和每条规则的赋值次数定位实际更新的来源。无法归属到规则时，`ruleId` 为 `null`。

将订单示例第一个用例的预期命令金额改成 999 后，该用例的 `diff` 如下。

```json
{
  "path": "commands[0].args.items[0].amount",
  "ruleId": "review",
  "expected": "999",
  "actual": "1000"
}
```

`expected` 和 `actual` 是最长 160 字节的 JSON 文本预览。`<missing>` 表示缺少条目或字段。比较使用完整值。报告可能包含业务数据，宿主负责脱敏和留存。

| 退出码 | 含义 |
|---|---|
| 0 | 所有断言通过 |
| 1 | 至少一项断言失败，包含未预期的编译错误或执行错误 |
| 2 | 参数、文件、用例结构、替身注册或工具自身出错。诊断写入标准错误，此类错误不能被预期错误断言吸收 |

## 版本对比

在仓库根目录执行 `halo-cases compare OLD.json NEW.json CASES.json`，或用 Cargo 运行[原规则](orders/rules.json)、[候选规则](orders/candidate.json)和同一份[订单用例](orders/cases.json)。

```sh
cargo run --quiet --manifest-path tools/cases/Cargo.toml -- compare \
  tools/cases/orders/rules.json tools/cases/orders/candidate.json \
  tools/cases/orders/cases.json
```

示例预期退出 1，`changed` 为 2，`unchanged` 为 2。金额恰好为 1000 的订单在新版不再进入复核，原有状态更新消失。两笔都超出阈值的订单最终状态相同，但事件和命令先后交换。低于阈值的用例仍无命中，金额类型错误的用例仍返回同一个错误。

### 回放边界

宿主选定两份规则和一份用例文件，把时间、外部查询等输入固定为事实或 `stubs`。不同用例需要不同的固定值时，可以把值作为事实字段，或拆成不同文件。工具不会读取线上流量、查询外部服务、投递命令、发布或回滚规则。宿主负责脱敏、样本覆盖、发布判断和回滚。

两版共用同一组固定替身，各编译一次。每个编译成功的版本按用例顺序执行，每份输入只跑一次。两侧使用独立的工作内存、相同的事实和相同的输入顺序。旧版赋值不会写进新版输入。比较模式只要求 `name` 和 `facts`，可以复用带 `expect` 的断言文件。提供的断言仍检查结构，预期值不参与版本差异判定。

### 比较规则

| 报告路径 | 比较内容 |
|---|---|
| `hits[i]` | 策略筛选前的规则 ID 和绑定名到原始事实下标的映射。按出现次数识别增删，单纯改变声明顺序不计入此项 |
| `selected[i]` | 策略选中的命中身份及相对顺序。即使命中总数相同，也能识别绑定被替换 |
| `actions[i]` | 同一次选中下成功执行的动作。按赋值目标、事件名或命令名识别动作，按实际执行顺序跨类型比较。两边都成功时，逐字段比较配对动作的更新值、事件内容、命令参数和绑定 |
| `facts[i].data` | 两边都成功时，按输入位置比较最终事实。中间写入由动作保留，后续覆盖不会抹去差异 |
| `error` | 编译或执行阶段和完整的 [错误信封](../../docs/error-contract.md)，包括错误码、消息、规则 ID、字段路径和位置。只在一侧失败时报告整个错误的新增或消失 |

相同身份按第几次出现配对。动作跟随对应选中的绑定，避免插入一笔订单后将后续订单的动作误判成修改。对象按键比较，数组按下标比较。缺失和 `null` 分开处理。仅修改版本标签、工作量统计或未执行的分支，不会单独产生差异。

### 绑定预算

每个用例的每个版本分别计算原始命中和选中批次。每批最多 1,000,000 个逻辑绑定项，恰好达到上限可继续。每行按实际保留的绑定名数量计费，同一事实绑定到多个名称时分别计数，`exists` 和 `not` 不留下绑定。

例如 `first` 下，250 个绑定、4,000 个命中会用满原始批次，选中的一行另计 250 项。即使相邻行共享前 249 个下标，原始批次仍计 1,000,000 项。再匹配一个单绑定规则时，工具报告用例名和超限侧，退出码为 2，标准输出为空。报告字节另外受[报告上限](#报告上限)约束。

工具按规则复用绑定名，按命中顺序记录原始事实下标。完整的名称与下标映射参与比较，预览按绑定名字典序输出。共享存储不会触发重新执行。

### 阅读报告

标准输出包含 `changed`、`unchanged` 和按输入顺序排列的 `cases`。每项有 `name`、`before`、`after`、`diffs` 和 `truncated`。

- 两侧摘要列出 `hits`、`selected` 和 `actions` 三个数量。`0` 表示阶段成功且为空，`null` 表示没有取得该批次。策略冲突仍能看到原始命中。动作中断时只统计已完成的动作，保留可比较的动作身份和顺序。失败的执行不提供部分决策。
- 失败一侧另有 `error` 摘要。`stage` 区分 `compile` 和 `run`。`phase`、`code`、`ruleId`、`path` 帮助定位，资源超限时另列 `resource`。一侧编译失败仍继续检查另一侧所有输入。
- 每条差异的 `kind` 为 `added`、`removed` 或 `changed`，另含 `path`、`ruleId`、`before` 和 `after`。路径下标从 0 开始，移除项采用旧侧下标，其余采用新侧下标。顺序变化在预览中给出新旧 `index`。无法归属到单条规则的差异，`ruleId` 为 `null`。
- 先比较完整值，再给出最长 160 字节的预览。每个用例的命中、选择、动作以及最终事实或错误各保留最多 32 条详情。省略详情时 `truncated` 为 `true`，后续类别仍会比较。[绑定预算](#绑定预算)超限时整次比较失败。

| 退出码 | 对比结果 |
|---|---|
| 0 | 所有样本行为一致。两边返回同一个错误也算一致，业务正确性请另跑[断言](#断言) |
| 1 | 至少一项出现差异，其余用例继续回放 |
| 2 | 参数、文件、用例、替身或采集失败，标准错误给出诊断，本次无法判定 |

## 规则覆盖

运行 `halo-cases coverage RULES.json CASES.json`，查看当前样例实际覆盖了哪些规则。下面的[订单规则](orders/coverage.json)和[三个样例](orders/samples.json)可以直接运行。

```sh
cargo run --quiet --manifest-path tools/cases/Cargo.toml -- coverage \
  tools/cases/orders/coverage.json tools/cases/orders/samples.json
```

每份用例提供 `name` 和 `facts`，可配置固定的 `stubs`。现有断言文件也可直接使用。`expect` 会校验结构，覆盖分析不判断断言是否通过。工具编译一次，对每份输入独立调用一次 [`Engine::explain`](../../docs/api.md#解释规则结果)。业务正确性用[断言](#断言)验证，升级影响用[版本对比](#版本对比)检查。宿主负责样例选择、脱敏和发版标准。

### 从结果找缺口

示例返回 3 次成功、0 次失败。`summary` 中有 4 条启用规则、1 条禁用规则。`rules` 按原始声明顺序排列，`index` 从 0 开始。每条启用规则只计入下表的一种状态，采用所有成功样例中达到的最远阶段。

| `status` | 判断依据 | 示例与检查建议 |
|---|---|---|
| `unreached` 未触达 | 没有成功样例能测试第一个模式 | `refund` 缺少退款事实。补一笔退款 |
| `unmatched` 未命中 | 有样例测试过首个模式，但从未产生完整命中 | `escalate` 的订单都低于 5000，第二个模式还没运行。补一笔达到阈值且有关联审批记录的订单 |
| `unselected` 命中但未选中 | 产生过命中，策略从未选中 | `notify` 的两次命中都被更高等级的 `review` 挡住。检查 `first` 策略、等级和条件重叠 |
| `executed` 已执行 | 至少一次成功决策选中了该规则，包含 `then: []` | `review` 在一个样例中命中两笔订单，策略只选中第一笔 |
| `disabled` 禁用 | 计划明确禁用，排除在 `summary.enabled` 之外 | `legacy` 没有启用，不计为样例缺口 |

四类启用规则的数量之和等于 `summary.enabled`。只有在启用数非零且有成功样例时，才建议按 `summary.executed / summary.enabled` 计算执行覆盖率。本例为 1/4。补齐退款和大额审批样例后，[回归测试](tests/cli/coverage.rs)验证执行覆盖升至 3/4，`notify` 仍会被过滤。工具不推断某条规则在所有业务输入下都无法触发。

### 规则遮蔽

`policy` 对应规则集策略，`rules[i].rank` 是声明等级。成功样例里，一条规则产生了命中却没有任何绑定入选，且 `first` 或 `priority` 选中了其他规则时，报告会为这条规则加上 `shadow`。在上面的订单示例中，`rules[3]` 对应 `notify`。它的两笔命中都被 `rules[4]` 的 `review` 挡住。

```json
{
  "kind": "full",
  "cases": 1,
  "hits": 2,
  "higher": 1,
  "earlier": 0,
  "example": {
    "case": "two large orders",
    "truncated": false,
    "by": [4],
    "omitted": 0,
    "rank": 10
  }
}
```

- `full` 表示在本批成功样例中从未入选。若在其他成功样例中也有入选，`kind` 为 `partial`，原有 `status` 仍是 `executed`。例如补充大额审批样例后，`review` 会被等级 20 的 `escalate` 部分遮蔽。
- `cases` 按受影响样例计，`hits` 按这些样例中的绑定计。`higher` 统计更高等级胜出的样例数，`earlier` 统计同级时由 `first` 选择更早声明的样例数。`priority` 选中全部最高等级规则。
- `example.by` 按声明顺序给出至多 8 个胜出规则的原始下标，用 `rules[i].id` 查询名称。`omitted` 是未列出的胜出规则数。样例名最多保留 120 字节，按 UTF-8 边界截断并标记 `truncated`。每条受影响规则只保留一份证据，按展示名称、截断标记、胜出下标、遗漏数、等级依次取最小值。样例顺序不影响证据。
- 同一规则有部分绑定入选时，剩余绑定不算遮蔽。`all`、`unique`、失败样例、禁用、未触达与未命中都不产生遮蔽证据。诊断复用本次解释，退出码保持不变。样例覆盖范围以外的可达性仍需宿主验证。

### 计数单位

- `cases.total`、`cases.succeeded`、`cases.failed` 按输入样例计数。只有成功返回决策的样例计入规则覆盖。
- `rules[i].tested`、`matched`、`executed` 分别统计能测试首个模式、产生完整命中、至少有一次选中的样例数。一份样例在每一项上至多加 1。首个 `one` 或 `exists` 模式需要至少一条同类型事实。首个 `not` 模式可以通过缺少该类事实来测试。
- `hits` 和 `selected` 累计策略前后实际的绑定条数。同一份样例可以贡献多条。示例中 `review` 的 `tested`、`matched`、`executed` 分别为 2、1、1，`hits` 和 `selected` 分别为 2、1。
- `patterns[j]` 对应 `when[j]`。`reached` 按成功样例统计引擎实际到达该模式的次数。`empty` 统计其中同类型候选为零的次数，`passed` 统计其中保留了绑定的次数。`not` 可以同时满足这两个条件。`refund` 的首个模式到达 3 次且每次候选为空，`tested` 为 0。`escalate` 的第二个模式因前序过滤而从未到达，`reached` 为 0。

### 失败与退出码

输入、匹配、策略、动作或最终输出校验失败时，工具继续执行后续用例。`patterns[j].failed` 统计失败样例中实际到达该模式的次数，`interrupted` 统计其中在该模式内中断的次数。例如动作失败时，已完成的模式增加 `failed`，不增加 `interrupted`。输入准入失败时没有模式记录。失败样例不会产生部分决策，也不会被算作规则未命中或策略淘汰。

`errors` 按样例顺序保留前 32 项的名称与错误摘要，`omitted` 是未展开的错误数。全部失败仍参与失败计数。若 `cases.succeeded` 为 0，所有启用规则均缺少成功证据，应先检查错误再判断样例是否充足。报告不包含事实内容或动作结果。

| 退出码 | 含义 |
|---|---|
| 0 | 全部输入成功执行。存在覆盖缺口也会生成报告并正常退出 |
| 1 | 报告含执行失败，包含断言预期的错误。可用 [原订单用例](orders/cases.json) 配合 [原规则](orders/rules.json) 查看金额类型错误和后续恢复 |
| 2 | 文件、用例、替身配置或编译失败。诊断写入标准错误，不输出覆盖结论 |
