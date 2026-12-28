# 公开 API

当前工作区的每个公开类型只有一条导入路径。两个库都从根部导入 `Error`、`Limits`、`Observer` 和 `Stats`。按功能进入 `error`、`limits` 和 `observer` 读取具体类型。已发布版本的差异见[导入路径迁移](release.md#公开路径迁移)。

## halo-rules

| 用途 | 入口 |
|---|---|
| 编译和执行 | `Engine`, `Compiler` |
| 执行前预检 | `Engine::check`, `Engine::check_batch`, `Engine::limits`, `fact::Check` |
| 输入事实 | `Fact`, `Fact::try_from`, `fact::Shape`, `fact::Input` |
| 决策结果 | `Decision`, `Matched`, `Event`, `Update`, `Command`, `FactRef`, `Stats` |
| 策略和模式 | `Policy`, `Mode` |
| 错误 | `Error`, `error::Info`, `error::Code`, `error::Phase`, `error::Location` |
| 观察 | `Observer`, `observer::Hits`, `observer::Collector`, `observer::Rule`, `observer::Event`, `observer::Tracing`（需要 `tracing` 特性） |
| 静态检查 | `Compiler::validate`, `Compiler::validate_target`, `Compiler::with_fields`, `inspect::Fields`, `inspect::Type`, `inspect::Plan`, `inspect::Rule`, `inspect::Pattern`, `inspect::Action`, `inspect::Binding`, `inspect::Deps`, `inspect::Disabled` |
| 解释 | `Engine::explain`, `explain::Report`, `explain::Failure`, `explain::Step`, `explain::Rule`, `explain::Pattern`, `explain::Reason` |
| 缓存 | `Compiler::compile_cached`, `Cache`, `Cache::clear` |
| JSON 文档 | `json::decode`, `json::Source` |
| 发送完整 JSON | [`json::encode`](#json-信封深度) |
| Serde 业务字段 | [`json::field`](#运行数据往返) |

`Compiler` 持有 `Limits`、宿主函数和可选字段清单，`Engine` 持有只读计划与生效限制，`Cache` 只管理可复用的计划。`Fact` 和 `fact::Input` 负责输入。`Decision`、`Update` 和 `Command` 负责输出。`error`、`observer`、`inspect` 和 `explain` 提供边界信息。

### JSON 文本准入

`json::decode`、`Engine::build`、`Compiler` 的整份定义校验与编译入口以及 `Runner::build`、`Runner::build_with` 共用 `json::Source<'a>`。传 `&str` 或 `&String` 时只在调用期间借用原文，传 `String` 时移交原缓冲区。解码后的值、编译结果、缓存计划和错误均可在原文释放后使用。显式构造 `Source` 的改动见[迁移说明](release.md#halo-rules-0110-与-halo-flows-090)。

`json::decode(input, max_bytes)` 接受文本或 `serde_json::Value`，按键递归排序。规则与 Flow 定义最多嵌套 127 层对象或数组。规则字段和输出格式见[规则 JSON](rule-ir-schema.md)。

- 文本先按 UTF-8 字节数检查完整原文，含空白和转义写法。超过上限时直接拒绝，不复制整份文档，也不查询计划缓存或调用工厂。恰好等于上限时继续解析，在同一对象内按解码后的键判重。`Error::path()` 和快照保留[第二个键的完整路径](error-contract.md#重复键定位)。
- 已有 `Value` 直接进入结构与紧凑编码检查，无法恢复被覆盖的键。
- 两种输入都检查紧凑 JSON 字节数。数字展开后可能比原文更长。规则的 `max_rule_bytes` 和 Flow 的 `max_definition_bytes` 分别约束对应定义的原文与紧凑编码。

即使启用了 `serde_json/arbitrary_precision`，`json::decode` 也会把 `{"$serde_json::private::Number":"21"}` 保留为只有一个字段的对象。真正的数字 `21` 仍是数字。规则和 Flow 构建入口遵守相同约定。若业务数据可能包含此类键，请直接传原始文本，或先用 `rules::json::decode` 构造 `Value`。其他解码器提前转换过的值无法还原。

错误分类、`source()`、取消、截止时间和宿主重试责任见[错误与控制契约](error-contract.md)。跨进程传输使用 `Error::info()` 生成独立的 [`error::Info` 快照](error-contract.md#错误信封)。读取时严格检查嵌套字段，宿主版本和扩展放在外层。规则和 Flow 均可通过 `Error::path()` 和 `error::Info::path()` 读取[定义路径](error-contract.md#定义路径)。Flow 的执行错误还可指向[决策节点输入](error-contract.md#决策节点输入)，例如 `payload[1].id`。

### 运行数据往返

单个 `Fact`、`Vec<Fact>`、`Decision.facts` 和 Flow 决策节点的每条记录都使用[具名事实对象](rule-ir-schema.md#事实与匹配)。已有完整的 `Value` 时，`Fact::try_from(value)` 直接接管三个字段，避免复制或重新解码 `data`。结构错误返回 [`fact::Shape`](../src/fact/shape.rs)。`field()` 返回原始字段名，整条记录不是对象时返回 `None`。类型和 ID 的空白检查、身份唯一性、数据对象要求和资源预算由引擎负责。

直接把原文解码成 `Fact`、`Decision`、`Message`、`Vars`、`Completion` 或 `Output`。解码器在事实数据、事件载荷、赋值结果、命令参数、消息载荷、元数据和变量中都保留字面键。启用 `serde_json/arbitrary_precision` 后，`{"$serde_json::private::Number":"21"}` 仍是对象，旁边的数字仍按数字读回。重复的业务键会报错，包括转义后重名的键。

规则结果单独解码和嵌入 `Decision` 时遵循[同一结构](rule-ir-schema.md#决策)。记录必须是具名对象，拒绝位置数组和未知字段。命令参数 `args`、事件载荷 `payload` 的根必须是对象，内部键由业务定义。例如命令可以带 `"args":{"amount":42,"lines":[1,2]}`，把 `amount` 放到命令外层会触发[结果解码错误](error-contract.md#规则结果解码)。更新记录的 `value` 可以直接是数组或 `null`。

Flow 的 `Message` 必须是对象，且只含 `payload` 和 `metadata`，两者必填、顺序不限。单条消息和 `Completion`、`Output` 中的消息遵循同一规则。`payload` 可以是任意 JSON 值，包括 `null` 和数组。`metadata` 必须是对象，其成员可以取任意 JSON 值。下面的消息合法，数组和 `bytes` 都是业务数据。

```json
{"payload":[1,{}],"metadata":{"bytes":2,"meta":{"x":true}}}
```

直接把 `[1,{}]` 作为整条消息或在外层增加 `bytes` 会触发[消息解码错误](error-contract.md#消息解码)。运行时的[深度和字节限制](#flow-消息深度)仍由 Flow 预检与执行负责。

解码 `Matched`、`Command` 或完整 `Decision` 时，每个 `bindings` 对象内的名字在 JSON 解转义后必须唯一。例如 `"o"` 和 `"\u006f"` 是同一个名字，即使两次指向同一个事实也会被拒绝。不同记录可以复用名字，不同名字也可以引用同一事实。需要检查重复键时，请将原文直接传给类型化解码器。若上游已经将重复项合并成一个 `Value`，后续无法检测此前的覆盖。见[绑定错误定位](error-contract.md#绑定名解码)。

```rust
let text = r#"{"type":"order","id":"a","data":{"$serde_json::private::Number":"21"}}"#;
let fact: rules::Fact = serde_json::from_str(text)?;
assert_eq!(fact.data["$serde_json::private::Number"], "21");
```

宿主自定义结构体的 `serde_json::Value` 字段可以标注 `#[serde(deserialize_with = "rules::json::field")]`。该回调只读取当前字段，不对整份文档排序或计费。对象顺序遵循 `serde_json` 的 `preserve_order` 配置。需要限制文档字节和深度时用 `json::decode`。宿主应在反序列化前限制传输大小，执行时仍会检查各项资源预算。

往返保证针对 JSON 数据类型与值。空白、转义写法和对象成员顺序可能变化。已有完整 `Value` 可以用 `serde_json::from_value` 转换。若中间步骤已将业务对象转成数字或丢失数位，后续无法还原。见[外部往返测试](../ci/consumer/tests/json/runtime.rs)。

### Flow 输出结构

工作区的 `flows::Output` 和 `flows::Stats` 只接受具名对象。下表列出的字段均必填、只能出现一次。接受任意输入字段顺序，拒绝位置数组和额外字段。单独读取 `Stats` 与读取 `Output.stats` 时使用相同的校验。

| 类型 | 序列化字段顺序 | 字段类型 |
|---|---|---|
| `Output` | `id`、`stats`、`completions` | 流程 ID 字符串、统计对象、按原顺序排列的[完成记录](#flow-完成记录)数组 |
| `Stats` | `steps`、`emits`、`completions` | 三个 `usize` 计数，依次表示组件执行次数、出口消息数和完成记录数 |

```json
{
  "id": "job",
  "stats": {"steps": 1, "emits": 0, "completions": 1},
  "completions": [
    {"type": "complete", "node": "end", "message": {"payload": {"stats": [1, 2]}, "metadata": {}}}
  ]
}
```

`stats.completions` 是数字，外层的 `completions` 是数组。解码只检查结构和字段类型，不重算运行计数。示例中的 `message.payload.stats` 属于业务数据，仍可用数组。传输扩展字段可放在宿主包装对象里。见[输出解码错误](error-contract.md#flow-输出解码)和[外部契约](../ci/consumer/tests/json/output.rs)。

### Flow 完成记录

单独解码 `Completion` 或读取 `Output.completions[i]` 时，每条记录必须是具名对象。输入字段可以乱序，`type` 也可以最后出现。按下表顺序输出，拒绝位置数组、未知字段和解转义后重名的字段。

| `type` | 必填字段与输出顺序 | 路由约束 |
|---|---|---|
| `complete` | `type`、`node`、`message` | 不能提供 `route`，包括 `null` |
| `unhandled` | `type`、`node`、`route`、`message` | 复用 `Route::new`，字符串非空且首尾无空白 |

`message` 按[消息结构](#运行数据往返)读取，`payload` 和 `metadata` 内仍可使用 `type`、`route` 等业务键。见[完成记录解码错误](error-contract.md#完成记录解码)和[外部契约](../ci/consumer/tests/json/completion.rs)。

### Flow 变量输入

`Vars` 只接受一个名为 `variables` 的字段，其值必须是对象。空变量表写成 `{"variables":{}}`。表内可使用任意业务键，包括 `variables` 本身，值可以是任意 JSON 类型。

```json
{"variables":{"tenant":"a","tags":[1,2],"variables":null}}
```

位置数组、缺失字段和外层多余字段会触发[变量解码错误](error-contract.md#变量解码)。跨进程发送时，两层外部对象占用[信封深度](#json-信封深度)。本地预检和执行仍单独检查[每个值的深度](#flow-变量深度)和[整张表的字节数](#flow-变量字节)。见[外部契约](../ci/consumer/tests/json/vars.rs)。

### JSON 信封深度

跨进程发送时，把**最终发送的整个对象或数组**传给 `rules::json::encode`，成功后直接发送返回的字节。接收端在读取时独立限制报文大小，再用 `serde_json::from_slice` 解码成约定类型。若编码后又添加 JSON 包装，深度和字节数都会变化，需要按最终结构重新检查。

```rust
let bytes = rules::json::encode(&output, max_bytes)?;
let received: flows::Output = serde_json::from_slice(&bytes)?;
```

默认 `serde_json` 文本解码器允许沿任一路径最多 127 层容器，包含最外层对象或数组。空容器计一层，标量和键名计零层，兄弟字段取最大深度。表中业务值的根容器也计一层。下列上限只描述传输深度，仍须满足字段结构、执行预算和字节限制。

| 发送的记录与业务字段 | 外层容器数 | 业务值最多层数 |
| --- | ---: | ---: |
| `Fact.data`、`Message.payload` | 1 | 126 |
| `[Fact]` 中的 `data`、`Message.metadata[key]`、`Vars.variables[key]` | 2 | 125 |
| `Decision` 中的 `facts[i].data`、`events[i].payload`、`commands[i].args`、`updates[i].value` | 3 | 124 |
| `Completion.message.payload` | 2 | 125 |
| `Completion.message.metadata[key]` | 3 | 124 |
| `Output.completions[i].message.payload` | 4 | 123 |
| `Output.completions[i].message.metadata[key]` | 5 | 122 |

例如，127 层的 payload 可以本地执行。单独发 `Message` 时它已达到 128 层，发送检查会拒绝。若宿主用 `{"output": ...}` 包装 `Output`，payload 最多 122 层。检查按实际编码结构进行，所有数组元素和宿主字段都计入。见[发送示例](../flows/examples/wire.rs)和[临界值对照](../ci/consumer/tests/json/wire.rs)。

`encode` 借用记录，按原顺序生成紧凑 UTF-8，不排序、不截断。它只在宿主调用时检查完整信封，失败时保留原记录，见[编码错误](error-contract.md#json-发送检查)。`json::decode` 用于读取和规范化文档。业务记录仍按[运行数据往返](#运行数据往返)解码。宿主负责协议、收发、类型匹配和自定义序列化逻辑。

### 构建与校验

普通执行用 `Engine::build(source)?.execute(facts)?`。需要配置时先创建 `Compiler::new()` 或 `Compiler::with_limits(limits)`，同一编译器可以处理多份定义。

| 用途 | 调用 |
|---|---|
| 只校验定义 | `compiler.validate(source)?` |
| 构建可复用引擎 | `compiler.compile(source)?` |
| 借用宿主缓存 | `compiler.compile_cached(source, &cache)?` |
| 绑定宿主函数 | 先调用 `compiler.register(name, arity, callback)?`，再编译 |

以上入口均接受文本和已有的 `serde_json::Value`。只有文本能检测原始重复键。校验会计算静态值，随后需要执行时直接编译一次即可。只要注册了宿主函数或配置了字段清单，`compile_cached` 就跳过缓存读写。共享计划的键不包含回调或字段声明。

`compile_cached` 命中时复用已编译计划。每次调用仍需检查输入、规范化对象键并计算缓存键，传入文本还要重新解析。重复执行同一定义时可直接复用 `Engine`。详见[计划缓存](runtime-architecture.md#计划缓存)。

单条执行用 `engine.execute(facts)`，批量用 `engine.batch(inputs)`。只需判断本次输入能否开始处理时，使用[输入预检](#输入预检)。

### 赋值目标预检

宿主编辑器或[决策表](../tools/table/README.md#赋值表头)可在获得值表达式前单独检查写入路径。传入目标字符串和一组绑定名与模式，只有 `Mode::One` 提供可写事实。

```rust
use rules::{Compiler, Mode};

let compiler = Compiler::new();
let bindings = [("o", Mode::One), ("a", Mode::Exists)];
compiler.validate_target("o.items[0].price", bindings)?;
```

预检复用规则编译器的目标语法和表达式限制。目标无效时返回 `ActionTargetNotFound`，超限时返回 `ResourceLimitExceeded`。调用方提供原始位置。完整定义仍需通过 `validate` 或 `compile` 检查声明冲突、字段清单、赋值表达式和动作总数。父容器是否存在及下标是否越界由执行阶段确认。见[外部契约测试](../ci/consumer/tests/api/target.rs)。

## 规则字段检查

宿主按事实类型声明 `Fact.data` 的字段。下面的订单允许缺少 `hold`，每个明细的 `price` 都是数字，`extra` 接受扩展键。

```rust
use rules::{Compiler, inspect::{Fields, Type}};

let line = Fields::from([("price", Type::Number)]);
let compiler = Compiler::new().with_fields("order", [
    ("hold", Type::Bool.optional()),
    ("lines", Type::Object(line).array()),
    ("extra", Type::Object(Fields::default().open())),
]);
```

| 规则中的表达式 | 提供上述清单后 |
|---|---|
| `is_missing(o.hold)` | 允许检查缺失。缺失与显式 `null` 仍由[运行时](expression-language.md#null-与-missing)区分 |
| `is_missing(o.hlod)` | 拒绝未知字段。安全访问和短路分支也会检查 |
| `o.lines[0].price > '20'` | 拒绝数字与字符串的有序比较 |
| `o.extra.channel == 'web'` | 允许扩展字段，实际类型留到执行时判断 |

`Fields` 默认封闭，`.open()` 只放开当前对象的额外键，已列出的字段继续检查。单个字段可用 `Type::Any` 保持内容动态。`Type::Null` 表示值为空，`.optional()` 允许键缺失。给可选布尔字段显式赋 `null` 仍是类型冲突。`o.id` 和 `o.type` 是字符串，`o.data` 是业务对象，同名业务字段用 `o.data.id` 等路径读取。对数组检查元素类型，不假设数组非空。

可用 `let fields: Fields = pairs.into_iter().collect();` 从宿主配置生成清单。`Compiler::with_limits(limits)` 也能接 `.with_fields(...)`。多次调用可登记多个事实类型，同名类型以最后一次为准。未登记的类型保留动态字段。整条规则未用到已登记的类型时跳过检查。`Engine::build` 和未提供清单的编译器沿用动态语义。

`validate`、`compile` 和 `compile_cached` 共用检查。每条规则先完成原有语法、作用域和动作编译，再依次检查变量、条件、赋值和事件或命令模板。禁用规则、未读取变量与未执行分支也会检查。检查器跟踪别名、数组下标和内置函数的已知类型，保留[原始错误路径](error-contract.md#规则字段检查)。检查以 JSON 类型为准。对数组成员和赋值会核对可确定的元素类型，整对象赋值不逐字段验证结构。集合相等比较的长度、键集合和逐项比较顺序留给运行时。混合列表的公共元素类型、开放对象的额外字段和宿主函数返回值无法确定时继续动态求值。编译仍照常准备静态值，字段检查不额外调用宿主函数。

嵌套数组赋值按声明的维度逐层检查。字面量、多级变量别名和按下标取出的行共用同一套类型信息。以 `Type::Number.array().array()` 为例，`[[],[1]]` 通过，`[[],['x']]` 和 `[[1],['x']]` 都在第二行发现字符串冲突。空行、`Type::Any` 和无法推断公共元素类型的混合行保留动态语义，后续可确定的行仍会检查。见[数组赋值测试](../tests/fields/arrays.rs)。

清单仅用于编译，不进入规则 JSON 或执行计划。`Engine::check` 保持原有输入预检范围。宿主负责保证实际数据、必填字段、业务约束和外部函数符合约定。运行时仍负责路径缺失、越界、日期解析和实际运算。切换清单后重新编译并替换引擎。Flow 决策节点用 `flows::decision::Factory::new(compiler)` 接入。见[订单示例](../examples/fields.rs)与[外部接入测试](../ci/consumer/tests/api/fields.rs)。

## halo-flows

| 用途 | 入口 |
|---|---|
| 注册组件 | `Registry::bind`, `Registry::register`, `Component`, `Factory` |
| [检查和预览图](#flow-静态检查与预览) | `inspect::graph`, `inspect::graph_with`, `inspect::Graph`, `inspect::Node`, `inspect::Edge`, `inspect::Check` |
| 构建图 | `Runner::build`, `Runner::build_with`, `Runner::id` |
| 消息和路由 | `Message`, `Route`, `Emit`, `Outcome` |
| 运行 | `Runner::run`, `Runner::run_with`, `Runner::batch`, `run::Input`, `run::Options`, `run::Cancellation` |
| 执行前预检 | `Runner::check`, `Runner::check_batch`, `Runner::limits`, `run::View`, `run::Check` |
| 运行变量和组件调用 | `Vars`, `flow::Node`, `flow::BoxFuture` |
| 结果 | `Output`, `Completion`, `Stats` |
| 错误 | `Error`, `error::Code`, `error::Info`, `error::Join` |
| 决策节点 | `decision::register`, `decision::Factory`, `decision::KIND`, `decision::MATCHED`, `decision::UNMATCHED` |
| 观察和解释 | `Observer`, `observer::Call`, `explain::Report`, `explain::Failure`, `explain::Step` |

实现 `Component` 时从 `flows::flow` 一起导入 `Node` 和 `BoxFuture`。[节点](../flows/src/flow/node.rs)提供 `id()`、`step()`、`vars()`、`check()` 和 `cancelled()`。通过 `node.vars().get("tenant")` 读取变量，`node.vars().values()` 读取完整映射。执行完成后通过 `output.stats().steps` 读取步数。

### Flow 静态检查与预览

编辑器或 CI 可在创建组件前检查定义。传入借用文本、字符串或拥有所有权的 JSON 值。只需校验时直接用 `?` 传播错误，丢弃返回的图。

```rust
use flows::inspect;

inspect::graph(&source, None)?;
let graph = inspect::graph(&source, &registry)?;
let json = serde_json::to_string_pretty(&graph)?;
```

默认额度与 `Runner::build` 相同。自定义时使用 `inspect::graph_with(&source, &registry, limits.compile)?`。检查复用[构建顺序](runtime-architecture.md#flow-构建与调度)中的定义准入、拓扑、可达性、环路、汇聚和显式出口校验。提供注册表后，检查器先确认所有类型均已注册，再按节点声明顺序检查固定处理器。

| `node.check` | JSON `status` | 已确认的范围 |
|---|---|---|
| `Check::Unchecked` | `unchecked` | 传入 `None`，只检查图结构。组件类型是否存在尚未确认 |
| `Check::Deferred` | `deferred` | `register` 的工厂存在。配置、内嵌规则和实际路由在构建时确认 |
| `Check::Checked { routes, exits }` | `checked` | `bind` 的配置为空、`null` 或 `{}`，固定路由、出边、显式出口和严格模式覆盖均通过 |

`Graph` 包含 `id`、`entry`、`strict`、`nodes` 和 `edges`。节点和边保持定义顺序，扇出目标按原始边序读取。`join` 保留聚合顺序，未声明时为空数组。`unhandled` 只列显式声明。已检查的节点另按处理器声明顺序列出全部 `routes` 和无出边的 `exits`，后者包括默认模式下的隐式出口。终点处理器的两项均为 `[]`，其余两种状态省略这两项。

预览不保存 `config`，也不借用输入。固定路由借用注册表，需要长期保留时可先序列化。检查器不调用工厂、处理器或宿主规则函数。若前面的工厂配置有误、后面的固定节点也有误，预览可先报告后者，正式构建仍先报告前者。`Runner::check` 负责已构建流程的消息预检。实际路径、汇聚是否凑齐和执行结果由运行时决定。见[订单预览示例](../flows/examples/inspect.rs)。

### Flow 接入

1. 共享异步处理器用 `registry.bind(kind, routes, handler)`。节点需要独立配置时，用 `registry.register(kind, Stage::new)` 注册返回具体组件的[构造函数](../flows/examples/pipeline.rs)。需要控制组件共享方式时，传入实现 `Factory` 的对象。
2. `let runner = Runner::build(graph, &registry)?;` 接收文本或 JSON 值。显式限制使用 `Runner::build_with(graph, &registry, limits)?`。两个入口都先检查图、汇聚来源和 `unhandled` 列表，再确认所有节点均已注册。任一步失败都不会调用工厂。通过后按 `nodes` 声明顺序构造组件，逐个检查[组件实际声明的路由](runtime-architecture.md#flow-构建与调度)。构建成功后可以释放注册表。
3. 每条输入可以是 `Message` 或 `(Vars, Message)`。业务变量不会写入消息。`Options` 只承载控制项和观察器。

| 场景 | 调用 |
|---|---|
| 默认执行 | `runner.run(message).await?` |
| 携带变量 | `runner.run((vars, message)).await?` |
| 并发、截止时间、取消或观察 | `runner.run_with(input, options).await?` |
| 解释 | `runner.explain(input, options).await?` |
| 有序批量 | `runner.batch(inputs, options)?` |
| 单条预检 | `runner.check(&input)?` 或 `runner.check((&vars, &message))?` |
| 批量预检 | `runner.check_batch(&inputs)` 或 `runner.check_batch(inputs)` |

同一批次需要混用两种输入时，显式转换成 `run::Input`。空批次请指定元素类型，例如 `std::iter::empty::<Message>()`。详见[批次回归](../flows/tests/scheduling/batch.rs)和[迁移表](release.md#flow-接入迁移)。

`run::Options::with_deadline(at)` 接受绝对时刻 `std::time::Instant`，`with_cancellation(token)` 接受共享的 `run::Cancellation`。两者都能唤醒挂起的组件。到期后框架释放仍在等待的调用，显式取消允许组件在唤醒时协作返回。见[取消与截止时间](error-contract.md#取消截止时间和批量)和[单次 I/O 超时示例](../flows/examples/timeout.rs)。

## 输入预检

| 接口 | 检查内容 | 执行时才知道的结果 |
|---|---|---|
| `Engine::check(&fact)` 或 `Engine::check(&facts)` | 数量、数据形状、身份、深度和字节预算 | 条件、变量、动作、命中数量和完整决策大小 |
| `Engine::check_batch(inputs)` | 按需对每个事实或每组事实调用 `check` | 与单条预检相同 |
| `Runner::check(&message)` | 借用消息，检查待处理名额、结构深度、消息字节和缓冲字节 | 组件结果、路由、汇聚、后续缓冲和完成数 |
| `Runner::check(&input)` | 借用完整输入，消息检查通过后再检查各变量的深度和整表字节 | 与单条消息相同 |
| `Runner::check_batch(&inputs)` | 按需借用每一项，对该项调用 `check` | 与单条预检相同 |

### 规则输入

`fact::Check` 是预检的泛型约束。可以直接传 `&Fact`、`&[Fact]`、`&Vec<Fact>` 或 `&[Fact; N]`。预检只借用这些事实，不复制 JSON。检查成功与失败都保留原值。执行仍接管输入并重新校验，预检后改动的字段也会生效。

```rust
engine.check(&facts)?;                // 整个 Vec<Fact> 作为一组，组内检查重复身份
let decision = engine.execute(facts)?; // 直接移交原来的向量
```

`engine.check_batch(&facts)` 逐条预检，`engine.check_batch(facts.chunks(32))` 每个切片作为一组。不同组可以重复使用相同身份，每组从 `facts[0]` 开始定位，独立计算额度。空切片作为一组仍需计量 `[]` 的两字节，空迭代器则不做检查。

```rust
engine.check_batch(&groups).collect::<Result<(), _>>()?; // groups 为 Vec<Vec<Fact>>
let decisions = engine.batch(groups).collect::<Result<Vec<_>, _>>()?;
```

直接传 `Fact`、`Vec<Fact>` 或实现 `fact::Input` 的宿主类型会消费输入。宿主只需实现 `Input`，转换失败时保留[自定义字段路径](error-contract.md#规则事实预检)。无论采用哪种形式，预检都不执行规则。执行本身会校验输入，只在宿主需要提前判断时单独预检。

### Flow 输入

当 `vars` 和 `message` 分开持有时，直接传两个引用。已有 `run::Input` 或 `(Vars, Message)` 元组时，传 `&input` 即可。单条预检同步返回，成功和失败都保留原值，无需复制或创建流。

```rust
runner.check((&vars, &message))?;
let output = runner.run((vars, message)).await?;
```

批量预检可以借用消息、`run::Input` 或 `(Vars, Message)` 的集合。每项都复用单条预检，成功和失败都不复制 JSON。下面的写法遇到第一个错误就停止，全部通过后直接移交原集合。

```rust
use flows::run::Options;
use futures_util::{StreamExt, TryStreamExt};

runner.check_batch(&inputs).try_collect::<()>().await?;
let results = runner.batch(inputs, Options::new())?.collect::<Vec<_>>().await;
```

需要逐项查看错误时，使用 `runner.check_batch(&inputs).collect::<Vec<_>>().await`。变量和消息分开存放时可传 `vars.iter().zip(&messages)`，注意 `zip` 只产生两边都有值的项。混合借用形式时将各项转为 `run::View`。流结束或释放后即可移交原集合。

泛型封装可使用 `impl IntoIterator<Item = impl run::Check>`。已有 `Into<run::Input>` 实现自动满足这个约束。传入自有集合时，流持有其迭代器，只在请求元素时转换和检查，提前释放会一起释放尚未读取的自有项。见[批量预检回归](../flows/tests/scheduling/preflight.rs)。

两种预检按相同顺序返回首个错误。先检查待处理名额，再检查 payload 深度、metadata 深度、消息字节、缓冲字节、各变量深度和整表字节。预检不处理并发、取消或截止时间。入口错误保留节点和第 1 步。

### 执行边界

预检成功仅表示可以开始处理。决策节点在收到消息时才校验事实数组，入口预检不会提前执行节点。实际执行仍会检查输入。`check_batch` 延迟到请求元素时逐项检查，规则返回迭代器，Flow 返回流。两者均不预取下一项。`Engine::batch` 逐项执行，`Runner::batch` 可在有界窗口内预取，详见[批量执行](../flows/README.md#concurrency-and-batches)。

### 规则数据深度

当前源码对每个 `Fact.data` 单独检查 127 层结构上限。根对象计一层，嵌套的数组与对象各加一层，标量不增加层数。外部事实数组和 `Fact` 包装不计入。`assign` 把目标所在的容器层数与新值的深度相加，超过上限时拒绝写入。`i.x` 与 `i.data.x` 都只包含一层父对象。

每个 `event.payload` 和 `invoke.args` 也各自最多 127 层，根对象计一层。嵌入[完整表达式](expression-language.md#模板)时，包含该字段的对象和数组都要计入。外层事件、命令、集合和 `Decision` 不计入这个上限。[跨进程发送](#json-信封深度)时还要为外层结构预留深度。决策节点把完整决策作为消息传递时，仍对整个消息的 payload 执行 [Flow 消息深度](#flow-消息深度)检查。

结构上限独立于 `run.max_value_depth`。例如把求值深度设为 2 后，一份包含 3 层业务数据的事实仍可通过预检。读取其中的标量可以成功，读取超过求值深度的完整对象才会失败。超限时的来源路径见[错误与控制](error-contract.md#规则数据深度)。

`Fact` 自身负责安全释放数据。借用预检保留原值，调用方可让它自然离开作用域。把 `Vec<Fact>` 移交给 `batch` 或 `check_batch` 后，首错返回或提前停止都能释放未读取的事实，不会继续拉取输入。此保证也覆盖未经预检的结构体字面量。

要取回全部字段，使用 `let (kind, id, data) = fact.into_parts();`。取出的裸 `Value`、直接替换 `fact.data` 时的旧值和宿主迭代器尚未封装成事实的数据由宿主管理。对不可信数据，先确认深度再克隆、打印或序列化。

### Flow 消息深度

`payload` 和 `metadata` 的每个值各自最多 127 层。数组和对象各计一层，空容器也计入，标量为零层。`Message` 外壳和 `metadata` 键表不占层数。入口、组件输出、并发暂存和汇聚结果共用此上限。汇聚会多包一层数组，因此 126 层的输入可以汇聚，127 层的输入会在汇聚时[报错](error-contract.md#flow-消息深度)。原样传递的 metadata 不会多计一层。完整消息仍按紧凑编码计费，跨进程传输时还要检查[完整信封深度](#json-信封深度)。

同一条不可变消息及其克隆可以复用已核准的编码长度。每次准入仍按当前上限检查，暂存和缓冲独立计费，扇出到多个目标按份数预留。重新构造、反序列化和汇聚产生的新消息都要重新检查。见[计费回归](../flows/tests/scheduling/bytes.rs)。

### Flow 变量深度

`Vars` 的每个值单独使用同一套 127 层上限，变量表和外层 `variables` 字段不计层数。单条预检、批量预检和执行都在入口消息通过检查后验证变量。所有变量都通过深度检查后，才会计量[变量字节](#flow-变量字节)。

`runner.check(&message)` 按空变量处理。带变量时使用[完整输入预检](#输入预检)。见[深度与所有权测试](../flows/tests/depth/vars.rs)。

`Message` 和 `Vars` 保留构造时的原值，未检查也能安全释放。宿主应在克隆、打印或编码不可信值前确认深度。`Message::into_parts()` 会把两个原始部分的所有权和释放责任交给调用方。自定义转换和迭代器中尚未封装成这两种类型的原始数据仍由宿主负责。

### Flow 变量字节

`limits.run.max_vars_bytes` 默认每项 1 MiB。空表计 0，设为 0 仍可执行纯消息或空变量输入。非空表按 `vars.values()` 的紧凑 JSON UTF-8 字节计量，包括键名、转义、标点和嵌套值。`{"k":1}` 计 7 字节，外层 `{"variables":...}` 不计。等于上限时允许通过。

框架在每次准入时检查一次，预检与实际执行各自检查。所有节点和分支借用同一份变量，不占消息、缓冲或并发暂存额度。批量执行每拉取一项就检查，拒绝时立即释放输入，在窗口中只保留错误。宽度为 `w` 时，同一窗口内通过准入的变量编码总量最多为 `w × max_vars_bytes`。见[边界回归](../flows/tests/vars.rs)和[分支汇聚](../flows/tests/join.rs)。

宿主在解码前限制原始请求大小，构造变量时限制键数量，并控制上游预取、同时运行的窗口数、组件复制和结果保留。框架接收的是已分配的值。相同编码长度下，键越多，实际内存可能越大，详见[窗口测量](benchmarks.md#flow-变量窗口)。

### Flow 输出字节

`limits.run.max_output_bytes` 限制每次执行返回的完整 `Output`，默认 32 MiB。按 `serde_json::to_vec(&output)` 的紧凑 UTF-8 长度计算，包含流程 ID、最终统计、数组和对象标点、每条完成记录的标签、节点名、可选路由和消息。字符串按转义后长度计算。刚好达限时通过。

```rust
let mut limits = flows::Limits::default();
limits.run.max_output_bytes = 2 * 1024 * 1024;
let runner = flows::Runner::build_with(graph, &registry, limits)?;
```

`check` 和 `check_batch` 只检查输入。执行按[完成记录和最终外层字段](error-contract.md#flow-输出字节)分两步计费，批量每项单独计算。并发暂存和缓冲仍使用 `max_buffer_bytes`，完成消息在缓冲和输出两个维度各计一次。解释步骤、组件分配、错误信封、宿主持有的结果和额外传输包装由宿主管理。见[外部接入测试](../ci/consumer/tests/surface.rs)。

## 限制配置

两个库各有一个 `Limits`，类型互相独立。宿主从 `Limits::default()` 开始，只修改关心的字段。

| 构建入口 | `limits.compile` | `limits.run` |
|---|---|---|
| `rules::Compiler::with_limits(limits)` | [定义、表达式与静态值](../src/limits/compile.rs) | [输入、求值、匹配与决策](../src/limits/run.rs) |
| `flows::Runner::build_with(graph, &registry, limits)` | [定义字节、节点与边](../flows/src/limits/compile.rs) | [消息、变量、缓冲、输出、步数、并发与完成数](../flows/src/limits/run.rs) |

下例假设单次请求至多 100 条事实、合计 2 MiB，并限制关联产生的累计绑定行数。等待额度显式写出，便于使用 0.16.0 的宿主提前回放。接入前应按实际定义大小、最宽关联和并发量调整。

```rust
const MIB: usize = 1024 * 1024;
let mut limits = rules::Limits::default();
limits.compile.max_rule_bytes = MIB;
limits.compile.max_rules = 500;
limits.compile.max_pending_bytes = 16 * MIB;
limits.run.max_facts = 100;
limits.run.max_input_bytes = 2 * MIB;
limits.run.max_total_bindings = 65_536;
limits.run.max_vars_bytes = 4 * MIB;
limits.run.max_pending_bytes = 32 * MIB;
let engine = rules::Compiler::with_limits(limits).compile(source)?;
assert_eq!(engine.limits(), limits.run);
```

规则库的 [`max_pending_bytes`](expression-language.md#等待中的操作数) 限制单次表达式求值中等待后续操作的自有数据。`compile` 默认 16 MiB，`run` 默认 32 MiB。等于上限时可继续，每阶段可独立调整或用 `usize::MAX` 关闭。Flow 决策节点继承规则编译器的设置，Flow 的待处理分支数 `max_pending` 单独计数。

两个库的 `run.max_vars_bytes` 各自生效。规则限制[每个候选或动作留存的计算结果](expression-language.md#变量留存)，只在实际执行时检查。Flow 限制[单项输入的变量表](#flow-变量字节)，预检时即可检查。配置决策节点的规则限制时，将 `rules::Compiler::with_limits(limits)` 传给 `flows::decision::Factory::new`。

两个分组的类型分别是各自 crate 下的 `limits::Compile` 和 `limits::Run`。`Engine::limits()` 与 `Runner::limits()` 只返回各自的运行配置。预检和执行使用同一份上限。`compile.max_expression_depth` 对[解析嵌套与表达式树](expression-language.md#解析深度)分别生效，两者各自最多 127 层。规则函数的参数、调用次数和返回字节可以按阶段分别配置，见[求值预算](expression-language.md#求值预算)。

Flow 的 `run::Options` 控制单次请求，并发宽度不能超过 `limits.run.max_concurrency`。规则节点的限制由 `decision::Factory::new(compiler)` 接收的规则编译器提供。

### 累计绑定

工作区的 `rules::limits::Run` 对匹配行数设两层限制。`max_bindings` 默认允许一个模式输出 100,000 行。`max_total_bindings` 默认允许一次执行的全部启用规则累计输出 1,000,000 行，相当于十个模式各自达到默认上限。可按业务样本的 `decision.stats.bindings` 选取上限并留出余量。行数与进程内存的关系取决于绑定宽度和共享程度，见[测量方法](benchmarks.md#累计绑定)。

例如两个订单各自关联三条明细，前一模式输出 2 行，后一模式输出 6 行，累计为 8。若再用 `exists` 保留其中 4 行，累计为 12。`not` 也按保留的行数计费。初始空绑定、未通过的候选和空输出不计费。上限允许设为 0，恰好达到上限时仍可继续处理无输出的模式。

预检不执行匹配，无法预判累计行数。`first` 等策略在匹配结束后才生效。每次执行及每个批次项重新计数，复用同一个缓存计划的引擎可使用各自的运行限制。超限时返回[具体模式和资源名](error-contract.md#条件限额定位)，不执行动作。

## 诊断入口

| 需求 | 规则 | Flow |
|---|---|---|
| 只读成功结果的总数 | `decision.stats` | `output.stats()` |
| 运行时接收通知 | `engine.execute_with_observer` | `run::Options::with_observer` |
| 查明执行经过 | `engine.explain` 返回决策和各规则的匹配情况 | `runner.explain` 返回结果和已启动的步骤 |

`explain` 已执行一次。成功时直接用 `report.decision` 或 `report.output`，从中读取统计。再次执行会重复调用宿主函数或组件。失败时从 `failure.error` 和 `failure.steps` 定位问题，没有部分结果。

规则的观察与解释分别使用独立入口。只需要总数时读取 `Decision.stats`。需要保留每条通知时可用 [`rules::observer::Collector`](../src/observer/collector.rs)。`events()` 借出历史切片，跨次复用会追加记录。命中与动作的 `rule_id` 类型是 `Arc<str>`，可用 `rule_id.as_ref()` 比较。事件能在引擎释放后独立保留。见[示例](../examples/observer.rs)。

自定义 `Observer` 的 `on_hit(&str)` 和 `on_action(&str, usize)` 用法保持不变。要保留共享 ID 时可实现 `on_rule`，匹配 `observer::Rule::Hit(id)` 或 `observer::Rule::Action(id, index)`，通过 `Arc::clone(id)` 留存。覆盖 `on_rule` 会接管这两类通知的分发，原回调不会再自动调用。开始、完成与错误通知独立。见[外部契约](../ci/consumer/tests/surface.rs)。

Flow 可以把带观察器的 `Options` 传给 `explain`，回调反映组件实际返回顺序，报告按逻辑步号排列。

### 匹配与选择批次

调用 `engine.execute_with_observer(input, &mut observer)` 时，可以在同一次执行中读取策略前后的命中身份。以下两个 [Observer 回调](../src/observer/hooks.rs)默认不做任何处理。

| 回调 | 触发时机 | 顺序 |
|---|---|---|
| `on_matches(hits: observer::Hits<'_>)` | 所有规则匹配成功后，策略筛选前 | 规则声明和绑定的产生顺序 |
| `on_selection(hits: observer::Hits<'_>)` | 策略选择成功后，逐条命中通知前 | 选中的执行顺序 |

`hits.rows().len()` 给出行数。遍历 `hits.rows()` 得到 `(rule_id, bindings)`，每个绑定是 `(名称, 输入下标)`，下标从 0 开始。绑定名之间没有顺序约定。`exists` 和 `not` 的局部候选不会进入结果。视图只在回调期间有效，宿主自行保留需要的标识。见[外部观察器示例](../ci/consumer/tests/api/hits.rs)。

成功但没有命中时仍发送空批次。匹配失败没有批次。策略冲突只发送匹配批次。动作失败时保留前两个批次，逐动作通知只包含已经成功的动作。内置 `Collector` 延续原来的事件序列。两版规则如何对齐绑定和处理不完整的阶段，见[版本对比](../tools/cases/README.md#版本对比)。

### 查看规则依赖

`engine.inspect()` 返回借用引擎的 `inspect::Plan`。静态值、启用规则、变量、模式和动作按声明顺序列出，禁用规则单列原始下标、ID 和排序值。`deps` 按字典序列出直接读取的路径和调用的函数，包含短路分支和未使用的变量。依赖查看不执行匹配或动作。见[检查测试](../tests/inspect.rs)。

### 解释规则结果

`Engine::explain(facts)` 在正常执行路径上收集 `explain::Report`。每条规则按原始下标占一行，`patterns` 仅记录实际到达的模式。`candidates` 是该类型的事实总数，`bindings` 是当前模式处理后剩余的绑定数。具体选中的事实 ID 可从 `report.decision.matched` 查看。

| `reason` 的 JSON 值 | 含义 |
|---|---|
| `disabled` | 规则禁用，没有进行匹配 |
| `noFacts` | 当前模式需要的事实类型不存在 |
| `noMatch` | 有该类型的事实，条件或关联没有保留绑定 |
| `excluded` | `not` 模式找到了排除项 |
| `policy` | 策略淘汰了部分或全部命中，可比较 `hits` 和 `selected` |
| `null` | 所有命中均被选中 |

`not` 在没有对应类型事实时会保留已有绑定。最后到达的模式若产出零个绑定，后续模式不会执行。`first` 可能保留同一条规则的第一个命中并淘汰其余命中。普通执行的 `stats.patterns` 统计启用规则声明的模式总数。两段模式中首段无匹配时，该值为 2，`report.reached()` 为 1。实际到达数由解释行计算，无需在每次执行时增加计数或扩大 Decision。

匹配、策略、动作或输出校验失败时，[规则解释](../src/explain/failure.rs)返回 `explain::Failure`。其中 `error` 保留原始规则错误，`steps` 按执行顺序列出规则和模式的原始下标、候选数及绑定数。模式执行中断时绑定数为 `None`，正常完成且无匹配时为 `Some(0)`。输入校验失败时列表为空。禁用规则与尚未到达的模式不计入步骤，失败类型没有 Decision 字段。

跨样例的[规则覆盖](../tools/cases/README.md#规则覆盖)由宿主工具汇总。解释中的模式到达次数包含候选为空的阶段。覆盖分析另外检查首个模式是否有可用样例，`not` 可用事实缺席进行验证。

普通执行与 Observer 路径均不分配解释记录。解释和依赖视图可序列化。`max_decision_bytes` 约束 `report.decision`，解释行数由 `max_rules` 和 `max_patterns` 限制。示例见 [explain.rs](../examples/explain.rs)。

Flow 的回调顺序、并发及解释结构见[Flow 观察指南](../flows/README.md#observation-and-explanations)。包版本规则见[发布与接入](release.md#版本规则)，规则格式版本见[规则集](rule-ir-schema.md#规则集)。
