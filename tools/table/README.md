# CSV 决策表

`halo-table` 是仓库内独立的 Rust 导入工具。一行数据生成一条[现有规则](../../docs/rule-ir-schema.md)，通过 `Compiler::validate` 后输出紧凑 JSON。位置映射单独保存。导入期间不匹配事实、不调用宿主函数、不发送事件或命令。

## 试跑订单样表

在仓库根目录执行。使用同一份 CSV、规则集 ID 和策略生成一对文件。

```sh
cargo run --quiet --manifest-path tools/table/Cargo.toml -- \
  orders priority tools/table/orders/rules.csv > orders.json
cargo run --quiet --manifest-path tools/table/Cargo.toml -- \
  map orders priority tools/table/orders/rules.csv > orders.map.json
cargo run --quiet --manifest-path tools/cases/Cargo.toml -- compare \
  tools/table/orders/rules.json orders.json tools/table/orders/samples.json
```

[订单表](orders/rules.csv)包含金额提醒、禁用的旧规则、大额复核和 VIP 审核。用[手写规则](orders/rules.json)对照[六组输入](orders/samples.json)，预期 `changed = 0`。一笔金额为 1000 的 VIP 订单命中 `notice`、`review`、`audit`。`priority` 选中并列最高的 `review`、`audit`。复核动作先更新状态，后面的事件可以读到新值。

## 格式

```text
halo-table [map] <id> <policy> <table.csv>
```

`id` 是规则集标识。`policy` 必填，取 `all`、`first`、`priority` 或 `unique`。导入器保留行序及 `rank`，实际选择、并列次序和 `unique` 冲突由[引擎](../../docs/rule-ir-schema.md#命中策略)在收到事实后判断。

首行为表头。每个数据行需要相同列数，末尾留空的列也要保留分隔逗号。至少提供一条数据行。支持 UTF-8 和开头的 BOM、逗号分隔、双引号包裹字段、双写引号转义和引号内换行。工作簿请先导出单张 CSV。

```csv
id,rank,when:order:o,assign:o.status,event:flagged
large,20,o.amount >= 1000,'review',"{""status"":""{{o.status}}""}"
vip,20,o.vip == true,,true
```

| 表头 | 单元格 | 生成位置 |
|---|---|---|
| `id` | 必填，规则 ID 唯一 | `id` |
| `rank` | 可选，32 位有符号整数，留空默认 0 | `rank` |
| `enabled` | 可选，`true` 或 `false`，留空默认启用 | `enabled` |
| `var:large` | 惰性变量表达式，如 `o.amount >= 1000` | `vars[i]` |
| `when:order:o` | 条件表达式，`*` 匹配该类型任意事实 | `when[i]` |
| `exists:approval:a` | 如 `a.orderId == o.id`，要求存在关联事实 | `when[i]`，模式 `exists` |
| `not:hold:h` | 如 `h.orderId == o.id`，要求不存在关联事实 | `when[i]`，模式 `not` |
| `assign:o.status` | 赋值表达式，字符串常量写成 `'review'` | `then[i]`，类型 `assign` |
| `event:flagged` | JSON 对象模板或布尔开关 | `then[i]`，类型 `event` |
| `invoke:queue.review` | JSON 对象模板或布尔开关 | `then[i]`，类型 `invoke` |

- `id`、`rank`、`enabled` 各最多一列。至少一个事实列，每列对应一个独立绑定。同一事实上的多个条件用[表达式](../../docs/expression-language.md)组合，例如 `o.vip && o.amount >= 1000`。条件留空会报错，`*` 保留事实模式并省略 `where`。
- 变量、模式、动作各自按列从左到右生成。禁用行也保留并通过编译校验。动作列可以重名。留空跳过该动作，整行没有动作时生成 `then: []`。事件和命令填 `true` 生成无参数动作，填 `false` 跳过。赋值列的 `false`、`null` 和 `''` 分别写入布尔值、空值和空字符串。
- 模板中的 JSON 数字按高精度模式读取，重复键报错。[用例工具](../cases/README.md#数字精度)也按高精度读取生成的规则。生产宿主如需保留超大整数的原始精度，应开启 `serde_json/arbitrary_precision`。自定义宿主函数没有在此工具中注册，引用它们会收到编译错误。
- 输入和展开后的规则 JSON 分别受默认 `max_rule_bytes` 限制，当前各 4 MiB。每行最多 256 列。规则数、表达式、动作等继续受[编译限制](../../docs/api.md#限制配置)约束。

## 赋值表头

导入器先检查表头格式和必需列，再从左到右检查全部 `assign:` 目标，最后读取数据行。整列留空也检查目标。只有 `when` 提供可写绑定，条件列可以排在赋值列后面。`exists`、`not` 和变量都不能作为赋值根。可写路径与[规则赋值](../../docs/rule-ir-schema.md#动作)共用语法和表达式限制。

例如，以下表头的第 2 列允许留空，第 3 列有多余的点。

```csv
id,assign:o.items[0].price,assign:o..status,when:order:o
review,,,*
```

生成规则和 `map` 都会在第 1 行第 3 列返回 `action_target_not_found`。此时还没有生成规则 ID 或动作路径。把第 3 列改成 `assign:o.status` 后，这行生成 `then: []`。合法空列保留在 `columns` 中，不占用动作名额。重复动作各自按列顺序生成。值表达式错误仍指向数据行及对应的 `then[i].value`。

## 定位单元格

`map` 模式输出 `id`、`policy`、有序表头 `columns` 和 `rules`。每个规则记录保留 `row`、`id`、`cells`。行列均从 1 开始，表头是第 1 行，带换行的字段仍占一行。JSON 数组下标从 0 开始。省略的字段或动作不占生成下标。

例如，样表第 5 行的赋值和事件列留空，命令位于第 7 列。映射中 `rules[3]` 对应 `audit`，该单元格记录如下。

```json
{"column":7,"path":"rules[3].then[0]"}
```

从规则错误反查时，先按 `rules[i]` 找行，再按完整路径前缀匹配 `cells[].path`。例如 `rules[3].then[0].args.reason` 归属上面的命令单元格。业务侧应将映射与生成的定义一起版本化。

成功时退出码为 0，标准输出只有所选的 JSON。失败时退出码为 2，输入或编译错误不会产生部分规则。标准错误输出一个 JSON 诊断，包含可用的 `row`、`column`、`path` 和原始 `source` 错误信封。模板本身的 JSON 无法解析时，`path` 指向模板字段，`source.path` 保留单元格内部路径。表级错误如非法策略没有行列。部署时先写临时文件，两个命令成功并通过回放后再替换生效版本。

## 宿主边界

宿主负责电子表格编辑、公式处理、单元格格式、字段清单、真实依赖、审核和发布。工具只读取导出的文本，表格软件已经改写的长数字或前导零无法恢复。当前不解析 XLSX、合并单元格、多工作表或简写区间，也不做覆盖证明。用[用例工具](../cases/README.md)验证实际命中和行为差异。
