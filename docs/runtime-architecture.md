# 运行时架构

本文说明当前源码的模块分工、共享数据和执行顺序。支持范围见[能力矩阵](capabilities.md)，调用方式见[公开 API](api.md)，外部 JSON 见[规则定义](rule-ir-schema.md)和 [Flow 图](../flows/README.md#structured-definitions)。

## 包与生命周期

`halo-rules` 独立完成同步决策。`halo-flows` 依赖规则库，通过可选的 `decision` 组件执行规则。规则内核不依赖图调度器。

| 生命周期 | 规则 | Flow |
|---|---|---|
| 构建配置 | `Compiler` 持有函数与两组限制，`Cache` 由宿主显式传入 | `Registry` 持有工厂，构建时按节点创建组件 |
| 跨请求复用 | [Engine](../src/engine.rs) 共享内部计划，各自持有运行上限 | [Runner](../flows/src/run/runner.rs) 共享内部计划、路由与组件 |
| 单次输入 | `Context` 持有事实和求值预算，`Output` 暂存决策 | `Session` 使用本次输入、变量、控制项和缓冲 |
| 跨版本 | 宿主替换活动句柄并排空旧请求 | 同一[切换契约](plan-lifecycle.md)，组件内部状态由宿主管理 |

两套计划类型均为内部实现。`rules::inspect::Plan` 是借用引擎的只读视图。Flow 组件可以被多个请求同时调用，业务状态的同步与外部副作用由组件实现负责。

### 依赖边界

[工作区](../Cargo.toml)统一声明两个库共用的 `serde`、`serde_json`、`serde_path_to_error` 和 `criterion`。各包按用途引入，基准框架只在开发时使用。

| 范围 | 用途 |
|---|---|
| [规则库](../Cargo.toml) | `blake3` 计算缓存键，`hashlink` 维护访问顺序，`hashbrown` 为复合索引提供可自定义相等检查的桶表，`chrono` 解析带偏移的时间。可选 `tracing` 只启用事件所需的 `std` |
| [Flow](../flows/Cargo.toml) | `event-listener` 负责取消唤醒，`futures-timer` 负责截止时间唤醒。`futures-util` 启用 `alloc` 支持并发分支和有序批次。执行器由宿主提供 |
| 测试、示例和[基准](benchmarks.md) | `pollster` 驱动简单任务。调度基准与宿主超时示例使用 Tokio 的 `rt` 和 `time` |
| [外部消费者](../ci/consumer/Cargo.toml)与[资源测量](../ci/resource-bench/Cargo.toml) | 两个独立、禁止发布的宿主工程分别验证接入契约和资源用量。各自声明依赖，避免继承待验证的工作区配置 |

[依赖测试](../ci/deps_test.py)用 Cargo 检查默认库、追踪、基准和宿主边界。复查运行依赖时使用 `cargo tree -p halo-flows -e normal,build` 或 `cargo tree -p halo-rules -e normal,build`，后者加 `--features tracing` 可对照可选追踪路径。

## 运行数据解码

[事实解码](../src/fact/record.rs)统一检查 `type`、`id`、`data`。Serde 只接受映射，按原始输入位置读取字符串，沿用业务 JSON 读取器处理 `data`，拒绝重复字段。接管已有 JSON 对象时直接移动字段，按必填字段顺序检查后再报告字典序最小的额外键。两条路径都保留显式 `null`，由引擎执行事实校验。

[`json::field`](../src/json/reader.rs) 负责在 Serde 读取一个字段时区分字面键和数字令牌。它与定义解码复用同一个读取器，保留业务对象的成员和数字类型。定义入口另外负责字节上限、深度和排序。执行入口负责运行预算。

读取定义原文时，[读取器](../src/json/reader.rs)在调用栈中借用对象键、记录数组下标，遇到同一对象内的第二个同名键才用[路径格式化器](../src/error/path.rs)生成字符串。原始解析错误保留类别和行列。规则编译器和 Flow 构建入口分别决定错误码，共用[重复键路径](error-contract.md#重复键定位)。

规则在 `Fact`、`Event`、`Update` 和 `Command` 的业务字段上使用该回调，`Decision` 直接组合这些类型。

Flow 的[记录读取器](../flows/src/record.rs)只接收对象，消息、错误信封、输出和统计共享这个入口。[错误信封](error-contract.md#错误信封)直接读取规则来源。[汇聚详情](../flows/src/error/join/wire.rs)按字段到达顺序校验标签和数据，保留嵌套错误位置。

[Output](../flows/src/output.rs) 和 [Stats](../flows/src/stats.rs) 通过私有的 `record::named!` 各自声明一次字段。声明顺序决定输出顺序，解码时将原始映射交给 Serde 检查必填字段、重名、未知键和字段类型。统计与完成记录继续直接从原始输入解码，保留错误路径和行列。计数仍由执行器产生，[输出预算](api.md#flow-输出字节)仍按原有编码计费。

消息将原始映射交给 [`Parts`](../flows/src/message.rs) 检查两个必填字段并拒绝额外字段。`payload` 交给 `json::field`，[字段表](../flows/src/fields.rs)逐项读取元数据和变量并判重。业务对象的键名保持自由。[完成记录](../flows/src/output/completion.rs)直接从原始解码器读取 `Message`，即使 `type` 排在消息之后也能识别真实的高精度数字。若先把整条记录缓存为无类型的 Serde 数据，字面键和数字令牌会变得无法区分。

[绑定解码](../src/model/bindings.rs)只负责 `Matched` 和 `Command` 的事实引用表。读取每个键时在目标 `BTreeMap` 定位条目，重名立即报错，空位在 `FactRef` 解码成功后写入。判重在 Serde 的键回调内完成，路径追踪器能保留解转义后的名字。序列化仍由原记录和有序表负责。

## 规则编译

```text
JSON → Raw → Typed → Compiled → Plan → Engine
```

| 模块 | 产生的数据与约束 |
|---|---|
| [json/source](../src/json/source.rs) | 输入转换。引用直接借用，拥有所有权的字符串或值直接移交，原文生命周期只覆盖本次调用 |
| [json](../src/json.rs)、[document](../src/json/document.rs) | 在原缓冲区上检查 UTF-8 字节数，文本解码后与已有值共用深度检查、紧凑字节计量和键序规范化 |
| [compiler/source](../src/compiler/source.rs)、[Flow 编译](../flows/src/compile.rs) | 应用各自的上限和错误定位。规则在查询缓存前完成准入，Flow 在校验图与调用工厂前完成准入 |
| [reader](../src/json/reader.rs)、[key](../src/json/key.rs) | 读取对象时按解码后的键判重并构造值。普通键走字段名解码，只有数字令牌提供的标记才走高精度数字解析。规则中的动态数据复用相同的读取逻辑 |
| [records](../src/compiler/schema/records.rs) | 在求值静态声明前检查根与各声明项的对象结构，跳过业务值 |
| [schema](../src/compiler/schema.rs) | 按 Serde 字段与数组下标定位定义错误。缺少必填项时检查出错对象，保留规则、模式与动作声明位置 |
| [input](../src/compiler/input.rs) | 检查 [Raw](../src/model/raw.rs) 的格式版本、标识、保留选项与定义总量 |
| [normalize](../src/compiler/normalize.rs)、[payloads](../src/compiler/payloads.rs) | 补齐默认值，按声明顺序计算静态值，构建 [Typed](../src/model/typed.rs) |
| [compile](../src/compiler/compile.rs) | 编译变量、模式、动作路径与模板。禁用规则也要通过校验，随后只保留诊断所需的索引、ID 和排序值 |
| [字段检查](../src/inspect/check.rs) | 对使用已登记事实类型的规则检查已解析的表达式和动作，保留变量、条件和模板的原始路径 |
| [Plan](../src/model/plan.rs) | 持有静态值、编译后的规则与检查信息。保留关联条件描述，候选索引留到执行时构建 |

[名字校验](../src/compiler/names.rs)和[变量依赖检查](../src/compiler/vars.rs)沿声明和使用位置确定作用域。[解析器](../src/expression/parser.rs)用显式栈保存分组、调用、数组和待处理运算，按[运算符优先级](../src/expression/parser/operator.rs)组合子表达式。[路径解析](../src/expression/parser/path.rs)读取字段、下标并绑定函数。[树构建](../src/expression/parser/tree.rs)检查参数个数、节点总数与树深度。

[解析嵌套和树深度](expression-language.md#解析深度)分别计数。长二元运算链即使没有嵌套括号，也要限制树深度，保护后续的依赖分析、克隆和释放。静态准备和运行期共用[预算实现](../src/expression/budget.rs)，各阶段独立计数。具体范围见[求值预算](expression-language.md#求值预算)。

### 字段检查

宿主把[字段清单](api.md#规则字段检查)交给编译器。[规则编译](../src/compiler/compile.rs)先检查名称与作用域，再在丢弃禁用规则体之前检查字段。[路径解析](../src/inspect/check/path.rs)区分事实标识、业务对象、开放键和数组元素。[类型推断](../src/inspect/check/shape.rs)借用字段声明和已准备的静态值。变量引用数组字面量时按下标保留每个元素的类型信息，别名复用同一份描述。

[表达式检查](../src/inspect/check/expr.rs)遍历操作数和函数参数，[动作检查](../src/inspect/check/action.rs)先检查赋值目标再检查值，并沿事件和命令模板保留字段名与下标。整个检查复用编译好的表达式树，不执行动态表达式。依赖视图只记录路径和调用，无法单凭路径还原运算符、目标类型和模板位置。字段清单留在编译器，计划和单次执行均不持有它。

### 计划缓存

查询前，[定义准入](../src/json/document.rs)检查嵌套深度和对象键序。各层键已有序时，[字节预算](../src/size.rs)把每次通过限额检查的紧凑 JSON 片段直接交给[摘要计算](../src/cache/digest.rs)。栈上 4 KiB 缓冲合并短片段，超过缓冲容量的大块直接写入 BLAKE3。若保序对象需要重排，先按原顺序检查字节，再排序并单独编码摘要，保留首次超限时的 `attempted`。两条路径都只在完整准入成功后查询缓存。

[缓存键](../src/cache/key.rs)包含规则集 ID、schema 版本、规范化内容的摘要与紧凑字节数，以及编译限制。查询时借用定义中的字符串，未命中时才复制。运行限制绑定到每个 `Engine`，可以在同一份计划上各自生效。见[编码回归](../src/cache/tests/encoding.rs)、[宿主契约](../ci/consumer/tests/json/cache.rs)和[命中测量](benchmarks.md#热缓存命中)。

[Cache](../src/cache.rs) 在锁内查找，未命中时在锁外编译，再在锁内检查同一键是否已被其他调用填入。并发未命中可能重复编译。失败不写入缓存。注册宿主函数或提供字段清单的编译器跳过缓存读写。缓存键不含这些宿主配置，已缓存计划也没有禁用规则体可供重新检查。

[缓存状态](../src/cache/state.rs)按访问顺序维护条目。命中时移到队尾，插入时从队首淘汰，直至条目数和字节数都满足限制。单条计划超限时跳过写入并保留原有条目。字节估算包含紧凑定义与已准备的静态值，不含 AST 和分配器开销。缓存键和失效行为见[计划生命周期](plan-lifecycle.md#cache-失效)。

锁内只更新缓存状态。清空时换入空状态，淘汰时摘下必要的队首条目。一次插入若移除多份计划，第一个引用直接保存，其余引用暂存到向量。锁释放后由当前调用线程同步释放这些引用，包括并发编译中未被采用的重复计划。没有后台回收任务。见[释放顺序测试](../src/cache/tests/release.rs)和[并发测量](benchmarks.md#缓存并发等待)。

## 单次规则执行

每次执行都借用只读的 Plan。批量执行时，各项独立创建下列状态。

| 模块 | 职责 |
| --- | --- |
| [Engine](../src/engine/execute.rs) | 选择预检、普通执行、观察或解释 |
| [fact/check](../src/fact/check.rs) | 区分预检输入的所有权。单条引用视为长度为 1 的切片，借用组直接传切片，拥有所有权的输入沿用执行准入 |
| [input](../src/runtime/input.rs) | 接管输入时先转换。按切片校验数量、形状、身份、深度和字节，保留第一个错误 |
| [run](../src/runtime/run.rs) | 串联校验、匹配、策略选择、动作和最终校验 |
| [Context](../src/runtime/context.rs) | 持有可写的 Memory 和本次求值预算，借用 Plan 的 `payloads` |
| [executor](../src/runtime/executor.rs) | 按选中顺序执行动作，给失败的动作补充规则和路径 |
| [Output](../src/runtime/output.rs) | 收集命中、事件、更新和命令，根据成功写入的结果生成统计，组装并校验完整 Decision |
| [output/slot](../src/runtime/output/slot.rs) | 检查下一条记录的数量及溢出，借用对应集合和字节预算，提交时计量并追加一次 |
| [Hooks](../src/runtime/hooks.rs) | 分发观察回调或记录解释。普通执行不创建解释记录 |

[发送编码](../src/json/encode.rs)仅由宿主显式调用。Serde 格式器跟踪当前路径的数组和对象层数，[字节预算](../src/size.rs)逐次放行写入。两者在一次序列化中检查[完整信封](api.md#json-信封深度)，不构造中间 JSON 树。引擎与 Flow 仍按各自的数据根校验，普通序列化和资源释放路径保持独立。

[JSON 深度](../src/json/depth.rs)负责容器计数和超深值的迭代释放。定义解码、事实准入、表达式值和宿主函数结果复用同一结构上限。[赋值](../src/runtime/action/assign.rs)先解析目标，再检查组合深度，最后复制和写入。

[输入校验](../src/runtime/input.rs)用完整的 `(type, id)` 引用判重。仅在构造非法数据或重复身份的错误时，`label` 在格式化前按字段限制[身份回显](error-contract.md#规则事实预检)。规则快照、Flow 包装和嵌套来源沿用同一份诊断内容，传输层无需再次处理身份。

[事实](../src/model/fact.rs)在析构时检查数据深度。普通值由 Rust 直接释放，超深值改用显式栈，每层仅保留一个迭代器。借用预检不改变事实，批次也无需拉取剩余输入来清理数据。因此身份校验失败、借用结束和[批次提前停止](../tests/input/release.rs)共用同一释放路径。

[模板渲染](../src/runtime/template.rs)从根对象开始记录父容器层数。静态结构已经在解码时受限，只有完整表达式能引入新的子树。剩余层数能容纳表达式的最大深度时跳过复查，否则在计量该值的输出字节前检查实际子树。失败后停止渲染，保留[插入位置](error-contract.md#规则数据深度)。

渲染使用剩余字节预算的副本预留外层字段。写入完成的记录时才从累计预算扣费。
`assign` 可能让事实变小。[决策收集](../src/runtime/output.rs)先按写入记录的紧凑 JSON 字节计费。完成时复用不可变记录的字节数，按四个数组的长度补齐元素间的逗号，再计入含空数组、最终事实与统计的完整外层对象。没有记录时直接检查整个决策。可能超限时按实际输出字段顺序重新编码，保留[首次超限写入](../src/runtime/output/tests.rs)的字节数与位置，动作和回调只运行一次。

[Memory](../src/runtime/memory.rs) 接管事实数组，按类型建立有序的[句柄索引](../src/runtime/memory/types.rs)。绑定和命中只记录执行内稳定的句柄。动作按句柄读写业务数据，最终复用原数组返回事实。

[绑定行](../src/runtime/bindings/row.rs)把最新的名字和事实句柄放在行内，名字借用编译计划。一个非空前缀首次扩展成功时创建共享节点，后续兄弟行只增加对该节点的引用。空前缀、未匹配的前缀以及 `exists` 和 `not` 不创建共享节点。行中不保存事实数据，赋值按名字沿前缀查找句柄。最后一个引用释放时，逐个取出独占的前驱，遇到共享节点就停止，释放栈深度不随模式数增长。

[作用域](../src/runtime/bindings.rs)逐个解析前缀的事实句柄，按已知宽度准备[事实表](../src/expression/scope/facts.rs)。单条前缀与当前候选可以内联存放。若条件只有一个可提取的等值比较，[关联求值](../src/runtime/match/join.rs)仅绑定被比较的上游事实和当前候选。回退扫描仍逐个执行原条件，动作和输出读取完整绑定行。关联索引先直接读取绑定行，确认需要检查候选后才建立条件作用域。换入候选只替换当前名字下的事实并清空已计算的变量。动作重新创建作用域，能读取前一个动作的赋值。公开结果只在选中后生成有序映射。

同一个宽度为 `w` 的前缀扩展出 `n` 行时，绑定存储量为 `O(w + n)`。不同分支各自保留仍在使用的节点。`max_bindings` 限制单个模式的逻辑行数，[`max_total_bindings`](api.md#累计绑定) 限制跨模式和跨规则累计产生的行数。`max_hits` 在策略选择前限制最终命中数。`all` 返回的每条记录都包含完整身份。见[回归测试](../tests/bindings.rs)和[成本对照](benchmarks.md#宽关联绑定)。

[变量表](../src/model/compiled/vars.rs)在可见性检查后按声明顺序为源表达式编号。`b = a` 这类只引用前序变量名的声明直接复用源编号，多级引用在编译时一次解析。计划只保存声明、名字索引和源位置，`inspect` 仍列出每个声明和直接依赖。

[求值槽](../src/expression/slots.rs)负责按源编号查找变量、检查留存额度并交给[结果存储](../src/expression/slots/values.rs)写入。建立作用域、查询名字、等待依赖和短路跳过都无需分配结果表。第一个成功写入的结果直接留在作用域内，可以对应任意编号的源。重复读取和别名共用已有结果。独立声明的函数调用分别求值，即使函数名和实参相同也不会合并。

源数不超过 8 时，第二次写入不同源才建立按编号查找的表。源数超过 8 时，第 2 至第 8 个结果共用一张按写入顺序查找的小表，第 9 个结果才触发按全部源编号分配的索引表。先前的值仍留在原处，等待求值的操作数可以继续借用。阈值仅用于内部存储。

切换候选时清除已写入的值和留存计费，同一前缀内复用已经申请的空间。重置成本随写入的不同源数增长，另计 JSON 自身的释放成本。只有实际建立大表后，表的初始化和最终释放才与全部源数有关。每个新前缀和每条动作都有独立作用域。见[存储测试](../src/expression/slots/values/tests.rs)、[调用与首错](../tests/functions/aliases/storage.rs)、[分配测量](benchmarks.md#变量槽分配)和[候选切换](benchmarks.md#候选切换)。

[路径读取](../src/expression/path.rs)保留字段和下标所指向的值的来源。[操作数](../src/expression/operand.rs)区分不可变输入、局部引用、借用文本、自有 JSON 和已求出各元素的数组。变量槽可以借用事实数据或静态 `payloads` 中已有的 JSON 值，包括经其他借用变量访问的子字段。相同路径的独立声明各自按需检查，槽中只保存对输入的引用。见[字段借用测量](benchmarks.md#变量字段借用)。

[求值器](../src/expression/eval.rs)将计算结果移入源槽。若结果指向作用域内的临时值，例如另一个槽所拥有的数组元素，写入时复制该值，槽之间不互相借用。事实根对象、`id` 和 `type` 仍按需构造为 JSON 值。返回结果时取得值的所有权。

[变量槽](../src/expression/slots.rs)独立维护[自有结果总额度](expression-language.md#变量留存)。单值求值成功后，借用输入直接入槽，自有值和需复制的局部引用先检查额度。失败不发布结果，也不改变已用额度。切换候选时随已写入的槽一起重置。函数调用和返回值的累计仍属于整次执行。

[参数收集](../src/expression/items.rs)按源码顺序检查深度和完整紧凑编码，记录已求出的操作数。表达式数组中的字段可继续借用。[列表函数](../src/expression/builtins/list.rs)能直接访问已收集的元素，`string.trim` 可借用原字符串的切片。执行宿主函数时先检查调用次数，再将操作数转换成连续的 `Value`，签名保持 `&[Value]`。[阶段预算](../src/expression/budget.rs)在宿主调用前检查次数，调用成功后检查返回值。各类函数共用[参数字节和结果限制](expression-language.md#求值预算)。见[列表测量](benchmarks.md#内置列表函数)。

[操作数比较](../src/expression/equality/list.rs)只接收已完成求值和计费的操作数。`==`、`!=` 与 `in`、`not in`、`list.contains` 共用逐项比较逻辑。两侧都是已有 JSON 时直接走[迭代比较](../src/expression/equality.rs)。遇到字面量数组时，`Pairs` 借用两侧的元素并保存待比较的下标位置，按嵌套深度扩展遍历栈。数组长度不同就结束该次比较，无需把重复引用复制成第二份 JSON。成员搜索在当前调用内复用遍历栈，上一项失配后丢弃未访问的同级元素。见[数组比较对照](benchmarks.md#数组等值比较)和[列表对照](benchmarks.md#字面量列表成员判断)。

[对象字段](../src/expression/equality/object.rs)负责核对键集合，并按键名升序提供成对的值。两侧的键序一致时可线性确认键集合。任一侧已有序就沿该侧迭代，始终保持左右操作数的诊断顺序。仅当两侧均无序时，才对一侧的键引用排序。嵌套对象使用缓冲区末尾的独立区段，退出后继续处理父对象。遍历栈按活动深度增长，额外键缓冲按当前路径上无序对象的待处理键数增长。下一候选复用容量并清空未处理的键。输入、返回事实和业务字段的顺序保持不变。见[比较规则](expression-language.md#对象比较)和[四种 JSON 配置的回归](../ci/consumer/tests/json/equality.rs)。

[作用域](../src/expression/scope.rs)最多记录一份已通过[单值检查](../src/expression/bounds.rs)的不可变数组引用。路径直接或经变量指向同一输入数组时才复用检查。准备阶段可修改的值和变量槽持有的自有数组均不进入记录。该引用随作用域释放，计划和缓存不保存检查状态。比较结果、函数调用和容器计费仍逐次处理。

[求值栈](../src/expression/eval/stack.rs)独立检查[等待中的操作数](expression-language.md#等待中的操作数)。只有栈顶可以暂缓计算精确字节数。当已通过单值检查的左操作数即使达到单值上限也能放入剩余额度时，直接求出右值便可省去一次编码。右侧需要压入新帧时，先精确计量栈顶，再检查新帧。额度不足以证明可放入时，仍按原始紧凑编码逐次写入检查。弹出后恢复外层总额，重新压入一个参数组时只使用当前累计值。求值栈就地保存首个待处理操作，嵌套操作按需扩展。求值器迭代处理长变量链，失败时从栈顶回溯到最近的变量声明。见[归因测试](../tests/diagnostics.rs)和[长链测试](../tests/vars.rs)。

### 匹配模块

[match.rs](../src/runtime/match.rs) 按规则与模式的声明顺序展开绑定，生成命中。每次执行只使用本次输入，跨执行复用的是编译计划。

| 模块 | 职责 |
|---|---|
| [alpha](../src/runtime/match/alpha.rs) | 处理不依赖前序绑定的条件 |
| [join](../src/runtime/match/join.rs) | 关联前序绑定和候选，按输入顺序求值并短路 |
| [lookup](../src/runtime/match/lookup.rs) | 按输入顺序建桶和查询，无法保证求值语义时回退扫描 |
| [key](../src/runtime/match/lookup/key.rs) | 沿字段路径借用标量，按[单值限制](../src/expression/bounds.rs)检查原值后再生成关联键 |
| [condition](../src/runtime/match/condition.rs) | 检查条件结果类型，定位表达式错误 |
| [budget](../src/runtime/match/budget.rs) | 限制候选访问、绑定展开和命中分配 |

[订单回放](../tests/replay.rs)通过公开入口验证输入变化后的结果。早期实验保存在[历史记录](history/incremental.md)。

每条规则从空绑定开始，模式输出为空时跳过后续模式。下列优化保留候选顺序、短路和首个错误。

1. [条件编译](../src/compiler/condition.rs)只拆顶层 `&&`。涉及前序绑定或规则变量的谓词走 Join，其余走 Alpha。混合条件按原顺序执行，只有到达某个 Alpha 谓词时才按候选复用求值结果。
2. `one` 模式可从开头连续的直接路径等式提取关联键。单键或组合键支持字符串、布尔值和与表达式相等语义一致的数字。键缺失、类型不受支持或无法保证比较语义时回退扫描。索引桶按输入顺序保存，命中后仍执行完整条件。
3. 建桶前确认未命中的 `false` 能放进单值预算。候选键无法安全读取时，当前模式回退到有序扫描。某个已绑定键无法安全读取时，只对该绑定回退。组合键探测失败不会直接抛出求值错误，仍由原表达式按顺序和短路规则决定。见[关联键与求值预算](expression-language.md#关联键与求值预算)。
4. 候选检查和建桶使用同一次执行的 `max_visits`。回退前已检查的候选仍占用访问次数。全部规则共用本次执行的匹配预算。见[组合键测试](../tests/composite_lookup.rs)和[访问预算测试](../tests/alpha_matcher.rs)。
5. [匹配预算](../src/runtime/match/budget.rs)在预留输出容量、扩展前缀或复制保留行之前，依次检查单模式和累计上限。Alpha 在独立条件求值后按整批乘积或保留行数检查。Join 按输入顺序逐行检查，索引与回退共用这条路径。临时候选句柄只受单模式上限约束。预留成功后更新累计数，成功返回时直接用于 `Stats.bindings`。见[边界回归](../tests/bindings/total.rs)。

### 关联缓存

[编译器](../src/compiler/condition/lookup.rs)把等式统一成当前路径、前序绑定名和前序路径。只合并这三项都相同的索引描述，保留首次出现的顺序。遇到首个无法索引的条件就停止提取。所有谓词仍按声明顺序保留，交换等号两侧不改变索引身份。

单列沿用标量键。[复合键](../src/runtime/match/lookup/shape.rs)按候选路径逐列计算哈希，每个不同的当前路径只贡献一次。即使多个等式共用同一当前路径，也逐个核对前序操作数的类型和字节预算。[索引探测](../src/runtime/match/lookup/probe.rs)首次遇到宽前缀时记录绑定名的位置，之后逐行核对名字并重新填入事实引用。

[桶表](../src/runtime/match/lookup/table.rs)仅保存哈希、代表事实的引用和按输入顺序排列的句柄。追加候选或查询前缀时，哈希相同还要从不可变事实逐列复核精确相等。建桶和查询过程中只临时生成当前比较所需的数字键。桶的留存空间随候选和桶的数量增长，列信息与探测缓冲按本阶段的宽度分配。见[冲突测试](../src/runtime/match/lookup/table/tests.rs)、[回退与首错](../tests/lookup/keys.rs)和[空间测量](benchmarks.md#复合索引键)。

[候选选择](../src/runtime/match/lookup.rs)返回空切片时，该前缀没有可检查的候选，因此跳过作用域和变量槽分配。返回 `None` 时按原候选顺序回退。索引只用于 `one`，`exists` 和 `not` 仍从头扫描到首个见证。候选列表为空时，只有 `not` 保留前缀。见[边界测试](../tests/lookup/miss.rs)和[成本对照](benchmarks.md#关联未命中)。

[关联匹配](../src/runtime/match/join.rs)按前缀遍历有序候选，负责访问计费、绑定和见证短路。[谓词求值](../src/runtime/match/join/memo.rs)只在本模式内复用单侧条件的结果。扫描列表或索引桶中每个句柄只出现一次，单前缀无需分配缓存。多前缀只在实际到达第一个 Alpha 时查表，每个候选最多保留一条进度记录。

一个候选能到达后面的 Alpha，说明它之前的 Alpha 都已通过。记录最后一次求值的位置及结果即可。每个前缀仍按声明顺序执行中间的 Join，只有走到被拒绝的位置才复用失败结果，之前的错误优先返回。见[调用顺序与预算](../tests/functions/join.rs)、[记录数量](../src/runtime/match/join/memo/tests.rs)和[测量口径](benchmarks.md#关联缓存)。

### 数值比较

[数值键](../src/expression/number.rs)统一表示比较和索引使用的数值。`i128` 范围内的整数直接保存，更长的整数保留带符号的十进制数字，按符号、位数和数字顺序比较。有限浮点数若恰好表示整数，就使用该整数的键。带小数部分的浮点数保留其位表示。比较整数与非整数时，通过浮点值的向下取整结果确定顺序。

[等值与成员判断](../src/expression/equality.rs)、[大小比较](../src/expression/compare.rs)和[关联键](../src/runtime/match/lookup/key.rs)共用该表示。索引在生成键之前按原始 JSON 检查额度，无法生成键时回退扫描。

[算术分派](../src/expression/arithmetic.rs)检查类型并处理除法和浮点运算。[整数运算](../src/expression/arithmetic/integer.rs)在 `i128` 内检查溢出，按当前操作数区分常规结果范围和扩展范围。转成浮点前，先计算整数从最高到最低有效位所占的位数，超过 53 位就报错。比较和关联保留的更长数字仍可直接比较。见[算术边界](expression-language.md#字面量与算术)。

### 匹配错误定位

[条件求值](../src/runtime/match/condition.rs)负责计算布尔结果并标记求值失败。[匹配错误](../src/runtime/match/failure.rs)区分条件与模式，只有阶段失败时才用原始规则和模式下标生成路径。扫描、关联和索引回退共用此逻辑，已有的变量路径优先。来源和限额名分别记录，见[条件限额定位](error-contract.md#条件限额定位)。

### 选择与写入

[匹配器](../src/runtime/match.rs)按规则声明顺序追加命中，同一规则内保持绑定生成顺序。[策略](../src/runtime/policy.rs)复用这个并列顺序。[计划](../src/model/plan.rs)预先判断全部启用规则是否同级。同级时 `all` 和 `priority` 直接沿用原命中向量。其余情况下，`all` 按 `rank` 降序稳定排序，`first` 线性查找第一个最高等级命中，`priority` 找到最高等级后原地保留全部并列项，`unique` 按总数判断冲突。

四种[命中策略](rule-ir-schema.md#命中策略)都在匹配成功后执行。匹配错误和命中上限优先于策略冲突。完整匹配后，观察器可以读取策略筛选前的全部命中。选择成功后才发送选中批次和逐条命中通知，再执行动作。见[顺序与错误回归](../tests/policy.rs)。

每个选中命中在执行自己的动作前单独计费。[绑定引用](../src/runtime/bindings/refs.rs)只解析一次句柄，多个绑定按名称排序。[输出收集器](../src/runtime/output.rs)按公开字段顺序计量这条记录，通过后才复制事实类型和 ID，生成 `Matched`。后续命中按执行顺序检查，保留当前动作的错误优先级。

[动作执行](../src/runtime/action.rs)通过当前命中的 [Actions](../src/runtime/output/actions.rs) 申请对应的 [Slot](../src/runtime/output/slot.rs)。名额可用时才创建作用域、求值或渲染。每个 `Slot` 独占借用对应的结果集合，最多提交一条记录。若提交前失败，集合长度和累计字节数保持不变。详见[动作名额](rule-ir-schema.md#动作名额)。

[赋值](../src/runtime/action/assign.rs)只求值一次。`Place` 校验目标父路径、字段或下标，随后检查组合深度。`Change` 借用事实身份、目标路径和已求值的操作数，按 `factType`、`id`、`path`、`value` 顺序计量。通过后才生成独立的 `Update`。右值可能引用同一事实，写回时先结束读借用，再沿已经检查的父路径做一次可变查找。期间没有宿主回调。后续动作读取新值，较早的记录保留原快照。

[模板编译](../src/compiler/template.rs)把事件的 `payload` 和命令的 `args` 编译为有序字段。省略和 `{}` 都生成零个字段，显式 `null` 和非对象仍报错。零字段动作直接提交空对象，省去作用域和预算副本。非空模板在渲染字段前用预算副本检查包含空对象的完整记录。每次渲染都从当前事实创建独立作用域。

[模板渲染](../src/runtime/template.rs)按字段逐个求值。整字段表达式在组合深度和字节检查通过后才转成持有的 JSON 值。[文本插值](../src/runtime/template/text.rs)直接读取字符串或流式编码其他值，`null` 仍插入空串。此前完成的字段和求值本身需要的存储仍会分配。见[动作值测量](benchmarks.md#动作值复制)。

[事件与命令记录](../src/runtime/output/record.rs)借用当前 `Matched` 的规则 ID 和计划中的名称。`event` 按 `ruleId`、`name`、`payload` 编码。`invoke` 还借用有序绑定，按 `name`、`args`、`ruleId`、`bindings` 编码。`assign` 只更新事实的 `data`，身份保持不变。见[更新与顺序回归](../tests/commands.rs)。

每条记录提交时独立计费，成功后才复制名称和身份并通知观察器。全部动作完成后，仍独立校验包含事实、统计和外层结构的完整决策。见[逐字节回归](../tests/quota/identity.rs)和[事件顺序](../tests/events.rs)。

静态值借自计划，变量按需求值，后续动作能看到先前的写入。失败时不交付部分决策。

### 观察与解释

| 职责 | 数据来源与生命周期 |
|---|---|
| `Stats` | 计划保存启用规则的模式总数，匹配预算累计访问和绑定数。策略筛选前记录命中总数，筛选后按已写入的结果计算选中数。每个成功动作产生一条更新、事件或命令，三者的数量经溢出检查后相加得到动作总数。 |
| `Observer` | 输入校验通过后发送开始通知。匹配和选择各自成功时借出整批命中，全部选中命中的逐条通知先于首个动作。每个成功动作通知一次。最终只发送一次完成或错误通知，完成回调借用决策中的统计。 |
| [解释](../src/explain/trace.rs) | 进入规则时按声明顺序合并此前的禁用行，执行选中命中时累计选择数，成功后补齐末尾禁用行。输入被拒时不会创建规则行。 |

[编译计划](../src/model/compiled.rs)为每条启用规则持有一个 `Arc<str>` 标识。[运行时](../src/runtime/hooks.rs)只在观察模式下借出 `observer::Rule`，[默认分发](../src/observer/hooks.rs)把它转给已有字符串回调。[内置收集器](../src/observer/collector.rs)直接保留共享标识，单条事件无需复制或比较完整 ID。持有事件不会延长编译计划、表达式或宿主闭包的生命周期。事件数组仍按通知条数增长，宿主负责管理跨次留存。见[事件归属与错误回归](../tests/collector.rs)。

引擎通过[命中视图](../src/runtime/hit.rs)借出规则 ID、绑定名和原始输入下标。只有宿主遍历时才读取绑定，批次回调不复制事实或保存历史。[回放工具](../tools/cases/README.md#版本对比)负责保存比较所需的身份、按执行顺序关联动作以及生成差异。它直接使用两版各自的策略，每份输入在每个可执行版本上只运行一次。

[覆盖分析](../tools/cases/src/coverage.rs)在宿主侧按 `engine.inspect()` 的原始下标建立规则和模式计数。每个样例调用一次 `engine.explain()`。成功时汇总规则行，失败时只统计诊断步骤并记录有限的错误摘要。工具逐份释放解释和决策，跨样例保留聚合结果。引擎和观察器不保存覆盖状态。见[统计口径](../tools/cases/README.md#规则覆盖)。

[生命周期回归](../tests/lifecycle.rs)对照三个入口的结果和错误。[解释回归](../tests/explain.rs)检查模式短路、禁用规则和原始错误下标。

[模板路径](../src/error/path.rs)在递归遍历时借用父路径，仅出错时拼接完整字符串。诊断字段见[错误契约](error-contract.md)，报告字段见[规则解释](api.md#解释规则结果)。

## Flow 构建与调度

[静态检查](../flows/src/inspect.rs)和[构建入口](../flows/src/run/build.rs)共用[定义准入和图校验](../flows/src/compile.rs)。检查时可以省略注册表，完成第 2 步后直接返回拓扑。提供注册表时，两条路径都执行到第 3 步。

1. [记录检查](../flows/src/definition/schema/records.rs)只约束图、节点和边，`config` 由组件工厂解释。[定义解码](../flows/src/definition/schema.rs)保留原始字段路径。检查编译限制、[图结构](../flows/src/compile/graph.rs)和[汇聚来源](../flows/src/compile/joins.rs)。
2. [出口预检](../flows/src/compile/exits.rs)按节点和列表顺序检查 `unhandled`，拒绝空字符串、首尾空白、同一节点内重名和与本节点出边冲突的标签。只检查有声明的节点，临时集合借用标签，每个节点检查完即释放。入边和其他节点可以使用相同标签。
3. [节点编译](../flows/src/compile/nodes.rs)按 `nodes` 声明顺序解析[注册项](../flows/src/registry/registration.rs)。遇到首个未注册类型就返回 `UnknownComponent`，标明节点，不分配运行步号。前三步失败均不会调用工厂。

[预览](../flows/src/compile/preview.rs)只对固定处理器复用[配置检查](../flows/src/registry/handler.rs)和[路由索引](../flows/src/compile/routes.rs)。按处理器的路由声明顺序筛选无目标的出口，边与汇聚来源沿用输入顺序。工厂的配置和路由留到构建确认，决策节点也不提前编译规则。结果省略配置，不持有组件或运行计划。见[三种检查状态](api.md#flow-静态检查与预览)。

正式构建按声明顺序逐个处理节点。固定处理器复用已注册的实例。工厂为每个节点调用一次，直接借用归一化后的原始 `config`。[决策配置](../flows/src/decision/config.rs)只校验外层字段，把 `rules` 原样交给规则编译器。每次构造后立即校验组件声明的出口并建立[路由索引](../flows/src/compile/routes.rs)。配置或出口错误会阻止后续构造，已发生的宿主调用不会回滚。

一次构建或预览内，多个节点可以复用同一个 `Registry::bind` 处理器。首次遇到这个类型时，先校验节点配置，再按声明顺序检查重名并建立一份只读路由集合。后续节点共享集合，各自校验出边和 `unhandled`。单节点图和空声明跳过共享索引。`Registry::register` 的工厂按节点返回组件，即使类型相同也逐个读取并保存路由。运行时无需再次调用 `Component::routes`。

[计划路由](../flows/src/plan/routes.rs)对共享声明只保存本节点的连线。单条出边直接保存标签和目标，多条出边按标签分组并保留扇出顺序。运行时先查连线，未连线时用共享集合区分合法出口和未声明路由。预览仍按声明顺序返回每个节点的出口引用，编译结束后释放临时索引。见[顺序和诊断测试](../flows/tests/routes.rs)与[共享验证](../flows/src/compile/routes/tests.rs)。

边按起点分组时保留原始下标。组件未声明边所用的路由时，定位到 `edges[i].route`。显式出口错误定位到 `nodes[i].unhandled[j]`，严格模式遗漏出口时定位到整个 `nodes[i].unhandled`。见[工厂调用与首错测试](../flows/tests/factories/exits.rs)。[错误信封](error-contract.md#定义路径)同时保留 Flow 定义路径与内嵌规则自己的位置。临时注册项列表受 `max_nodes` 限制。计划只保留建好的组件与路由等执行数据，运行时无需查注册表。

| 模块 | 职责 |
|---|---|
| [input](../flows/src/run/input.rs) | 把消息或变量与消息的组合转为一次运行持有的 `Input` |
| [view](../flows/src/run/view.rs) | 借用消息和变量，先预留消息，再检查[变量](../flows/src/vars.rs)，为错误补上入口节点和步号 |
| [options](../flows/src/run/options.rs) | 持有并发宽度、截止时间、取消信号与观察器 |
| [message](../flows/src/message.rs) | 校验 payload 与各 metadata 值的深度，按完整消息计量 |
| [vars](../flows/src/vars.rs) | 校验各变量值的深度，按非空变量表计量 |
| [size](../flows/src/size.rs) | 通过流式写入器计量紧凑 JSON 字节，越界或计数溢出即停 |
| [session](../flows/src/run/session.rs) | 为一次执行分配逻辑步号，控制调度顺序和终态 |
| [invoke](../flows/src/run/invoke.rs) | 检查调用条件，构造节点上下文，按调用结束顺序通知观察器 |
| [wait](../flows/src/run/options/wait.rs) | 等待组件、截止时间和取消信号，释放挂起的调用 |
| [signal](../flows/src/flow/node/signal.rs) | `ctx.cancelled()` 与同一任务共用取消监听，独立子任务各自注册唤醒 |
| [group](../flows/src/run/group.rs) | 并发轮询已接纳的任务，等待同组任务收尾，补充组首节点和步号 |
| [stage](../flows/src/run/group/stage.rs) | 逐份回复累计暂存字节，组超限时释放已有回复，成功时按逻辑步号恢复顺序 |
| [count](../flows/src/message/count.rs) | 为并发暂存合并消息深度检查与紧凑 JSON 字节计数 |
| [dispatch](../flows/src/run/dispatch.rs) | 按路由查找目标，顺序分发消息或产生完成记录 |
| [buffer](../flows/src/run/buffer.rs)、[joins](../flows/src/run/joins.rs) | 跟踪等待、在途、汇聚和完成消息的资源占用，收集本次运行的汇聚输入 |
| [output::Budget](../flows/src/output/budget.rs) | 累计完成记录的紧凑编码长度，最后计入流程 ID、统计和外层结构 |
| [batch](../flows/src/run/batch.rs) | 在输入间使用有序窗口，每个输入内部串行，避免并发宽度相乘 |
| [trace](../flows/src/explain/trace.rs) | 仅在解释模式保留已启动步骤，复用计划中的节点名 |

[Message](../flows/src/message.rs) 只在 payload 与每个 metadata 值均通过[深度检查](api.md#flow-消息深度)并成功计量完整紧凑 JSON 后记录字节数。不可变消息及其克隆可复用该长度。当前上限小于已知长度时，[计量器](../flows/src/size.rs)仍按原顺序编码到首次超限，保留原有错误中的实际字节数。测量结果不参与相等判断、调试输出或传输。反序列化整体替换消息，失败时保留原值。

[并发暂存](../flows/src/run/group/stage.rs)复用已检查长度。新消息在一次结构遍历中检查深度和字节，需转义的字符串以及不能直接计算十进制位数的数字交给 `serde_json` 计量。单条检查失败且仍可能对外报告时，只对该条走原有检查，保留深度优先级和第一次超限写入的位置。

同一份 `Emit` 中的消息全部通过后才累计整份回复。组超限后不再保留和排序回复。为保留[完整限额诊断](error-contract.md#flow-并发暂存)，余下任务仍要收尾，并统计后续有效回复。总数发生算术溢出时才可跳过余下计量。未计量的数据仍由消息自身安全释放。

[缓冲](../flows/src/run/buffer.rs)在复制前按扇出份数预留，继续统计排队、在途、等待汇聚及已完成消息。[汇聚](../flows/src/run/joins.rs)拆开已检查的输入，组合出新数组后重新检查深度与字节。任何组件通过 `Message::with_metadata` 重建的消息也从未检查状态开始。

完成记录通过数量及缓冲检查后，[输出预算](api.md#flow-输出字节)复用已测量的消息长度，按借用的节点名和路由计算转义后的字节数。通过后才复制节点名并收集记录。等待汇聚的输入全部到齐后，用最终统计补齐外层长度，无需重新遍历消息内容。

完成测量的消息可直接释放。取消、提前报错或丢弃流可能跳过检查，未完成测量的消息与 `Vars` 仍用[深度模块](../flows/src/depth.rs)逐个检查待释放的值。普通值沿用默认释放，超深值用迭代器栈逐层释放，额外空间随嵌套层数增长。

单条预检由 `Runner::check` 接收[借用视图](../flows/src/run/view.rs)，预留成功后立即释放临时缓冲。[批量预检](../flows/src/run/batch.rs)按需拉取一项，由 [`run::Check`](../flows/src/run/check.rs) 区分借用与自有输入。借用项直接交给单条预检，自有项只转换一次。每项独立预留并释放缓冲，失败会返回该项的入口错误，不启动组件，也不会终止后续项的检查。执行时按实际输入重新准入，成功后才将缓冲交给调度器。

批量执行窗口每拉取一项，同步完成消息预留、[变量深度](api.md#flow-变量深度)和[变量字节](api.md#flow-变量字节)检查。失败时先释放输入，再拉取下一项。错误通知仍在轮询该项时触发，结果按输入顺序返回。成功时各节点借用同一张变量表，扇出与汇聚无需重复计量。

入口消息直接交给调度器，路由产生后续工作时才为 FIFO 队列分配空间。所有在途输入在提交前都占用预算。首次完成且没有其他在途或等待消息时，只预留一条结果，后续输出仍逐条校验并按顺序追加。

调度器在准入后、调用前和分发前检查控制项。没有控制项时直接等待组件。带截止时间的调用首次挂起后才注册计时器，原生平台使用共享的计时线程。组件和观察回调仍在宿主执行器上运行。显式取消和时钟到期分别触发唤醒，恢复轮询时检查原始绝对时刻，保证后续节点和批次项共享同一截止时间。取消不要求传入截止时间。

单次运行在同组调用结束后按逻辑顺序提交，失败后不启动下一组。批量窗口的并发单位是独立输入。设计依据见[调度对照](history/benchmarks.md#174-分支调度)，外部约定见[并发与批次](../flows/README.md#concurrency-and-batches)、[汇聚](../flows/README.md#joins)和[取消](error-contract.md#取消截止时间和批量)。

### 规则节点

[配置](../flows/src/decision/config.rs)只处理节点参数。[工厂](../flows/src/decision/factory.rs)按节点编译一次规则。[输入](../flows/src/decision/input.rs)检查数组，逐项调用 `Fact::try_from`，为结构错误附加元素下标和转义后的字段名。[调用](../flows/src/decision/run.rs)在解码成功后创建可选的规则观察器，执行引擎并选择出口。[投影](../flows/src/decision/output.rs)在完整决策通过限制后选择输出。

[错误适配](../flows/src/decision/error.rs)只把事实校验和输入限额的 `facts` 路径映射到 `payload`，保留底层规则错误。输入与图定义共用[字段转义](../flows/src/error/path.rs)。[错误契约](error-contract.md#决策节点输入)说明了两层路径与节点步号的含义。

消息格式和出口见[节点契约](../flows/README.md#decision-nodes)，多节点串联见[订单示例](../flows/examples/orders/flow.json)。
