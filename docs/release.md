# 发布与接入

## 版本迁移

### halo-rules 0.18.0 与 halo-flows 0.16.0

从 `halo-rules 0.17.0` 和 `halo-flows 0.15.0` 升级时，重点检查字段清单、决策表表头和用例脚本。两个库的最低 Rust 版本仍为 1.97.0。

[发布前复测](history/benchmarks.md#58-发布前性能复测)覆盖宽关联、全部变量读取和同级选择。关联只在可证明读取范围的简单等值条件下缩小作用域，决策计费复用已确认的记录大小。输出次序和超限诊断保持不变。

[规则覆盖](../tools/cases/README.md#规则遮蔽)新增 `policy`、每条规则的 `rank` 和可选 `shadow`。严格解析命令输出的脚本需接受这些字段。诊断只使用成功样例，不改变原有状态或退出码。

Flow 固定处理器的节点现在[共享路由声明](history/benchmarks.md#56-p31-flow-共享路由)。工厂仍按节点构建，路由校验、执行顺序和预览结构保持不变。`halo-cases compare` 在[宽绑定回放](history/benchmarks.md#57-p32-回放绑定)中复用相同前缀，原始命中与选中批次仍各自执行[逻辑绑定上限](../tools/cases/README.md#绑定预算)。两项优化均无需调整宿主配置。

[决策表](../tools/table/README.md#赋值表头)现在用 [`Compiler::validate_target`](api.md#赋值目标预检) 预检所有赋值列。请一并修正历史表格中整列留空的非法目标。接入脚本应按第 1 行和原始列号定位目标错误，此时不会生成 `rules[i].then[j].target` 路径。值表达式的诊断仍使用数据行和生成路径。

使用 `Compiler::with_fields` 的宿主升级前请重新校验[嵌套数组赋值](api.md#规则字段检查)。此前可能通过编译的 `[['x']]` 及其变量别名，赋给数字二维数组时现在会返回 `InvalidSchema`，位置为 `rules[i].then[j].value`。未提供相关字段清单时仍按原有动态语义执行。

[`halo-cases` 报告](../tools/cases/README.md#报告上限)逐项编码。断言和版本对比的用例内容超过 1 MiB 后使用自动清理的系统临时文件。请为运行工具的宿主配置合适的临时目录。`cases` 数组超过 32 MiB 时返回退出码 2，标准输出为空，标准错误包含首个超限位置和最终计数。接入脚本应先检查退出码，再读取 JSON。

源码工具 [`halo-cases`](../tools/cases/README.md#数字精度) 与决策表导入器使用相同的高精度 JSON 模式。请重新构建工具，重跑含超大整数的断言、版本对比和覆盖分析。此前被舍入的相邻整数现在可以区分，输出中的 `1.00` 和 `1.0` 也可能产生差异。两个库的默认特性和表达式运算规则保持不变。

### halo-rules 0.17.0 与 halo-flows 0.15.0

从 `halo-rules 0.16.0` 和 `halo-flows 0.14.0` 升级时，重点检查表达式等待额度、Flow 截止时间与取消后的资源释放。两个包的最低 Rust 版本仍为 1.97.0。

[halo-table](../tools/table/README.md) 将 UTF-8 CSV 决策表转换为规则 JSON，`map` 输出独立的位置映射。工具仅随源码提供，导入功能复用现有规则格式和执行路径，两个库均无需引入表格解析依赖。上线前可用 [halo-cases compare](../tools/cases/README.md#版本对比) 对照手写规则。

`halo-flows` 新增[静态检查与预览](api.md#flow-静态检查与预览)。`inspect::graph` 和 `inspect::graph_with` 可独立检查定义，提供注册表后还能验证固定路由。工厂节点标为 `deferred`，仍需正式构建。定义 JSON、工厂接口和构建顺序保持不变。

源码中的 [halo-cases coverage](../tools/cases/README.md#规则覆盖) 复用 `inspect` 和 `explain`，可直接读取现有用例文件。报告单列禁用声明与执行失败，覆盖缺口交给宿主判断。该命令不改变两个库的公开接口和决策 JSON。

`halo-rules` 的 `Observer` 增加默认空实现的 `on_matches` 和 `on_selection`，分别借出[策略前后的命中](api.md#匹配与选择批次)。现有观察器可继续使用，决策 JSON 保持不变。源码中的 [halo-cases compare](../tools/cases/README.md#版本对比) 用一组输入回放两版规则，工具独立构建，不随库发布。

`halo-rules` 新增可选的[字段与类型检查](api.md#规则字段检查)。宿主用 `Compiler::with_fields` 为指定事实类型启用。规则 JSON 和未配置时的动态行为保持不变。配置后 `compile_cached` 跳过共享缓存，建议复用编译好的引擎。上线前可用 `validate` 检查现有定义，包含禁用规则和短路分支。

从 `halo-rules 0.16.0` 升级时，检查[等待中的操作数](expression-language.md#等待中的操作数)。`limits.compile.max_pending_bytes` 从默认关闭改为 16 MiB，`limits.run.max_pending_bytes` 从默认关闭改为 32 MiB。两个字段与 JSON 结构不变。使用默认规则编译器的 Flow 决策节点一同生效。

如果多层表达式同时保留大量转换结果，旧版能通过的定义或请求可能提前返回 `ResourceLimitExceeded`，资源名为 `pending bytes`。原本出现在后续操作数中的错误和宿主调用也可能因此不再发生。升级前用业务样本分别回放编译和执行。确有需要时仅提高对应阶段的额度，或显式设置 `usize::MAX` 关闭该项。已发布版本也能通过显式设置两个字段提前采用新上限。见[对照数据](history/benchmarks.md#53-p01-默认等待额度)。

从 `halo-flows 0.14.0` 升级时，检查[挂起调用的释放约定](error-contract.md#取消截止时间和批量)。原有 `with_deadline` 与 `with_cancellation` 现在会唤醒挂起组件。到期后不再继续轮询该组件，取消唤醒后仍挂起的调用也会被释放。组件应能安全丢弃，必要的本地清理放入资源析构路径。外部操作超时和是否已提交仍需宿主确认。普通依赖增加 `futures-timer`，无需在宿主安装 Tokio。原有控制接口、错误码和 JSON 保持不变。

### halo-rules 0.16.0 与 halo-flows 0.14.0

从 `halo-rules 0.15.0` 和 `halo-flows 0.13.0` 升级时，请检查累计绑定上限、对象比较顺序和 Flow 输出结构。两个包的最低 Rust 版本仍为 1.97.0。

`rules::limits::Run` 新增 `max_total_bindings`。完整列举字段的结构体字面量需要补充该字段。使用 `rules::Limits::default()` 再按需修改的代码可直接编译。

默认每次执行最多累计输出 1,000,000 行绑定。原先每个模式均在限额内的长链仍可能超过总量，即使只选首条命中。升级前可从现有 `decision.stats.bindings` 查看实际规模。确需处理更大输入时，按宿主容量调整 [`limits.run.max_total_bindings`](api.md#累计绑定)。单模式限制、成功结果和统计字段保持不变。Flow 决策节点沿用传入的规则编译器配置。

启用 `serde_json/preserve_order` 的宿主应检查同时包含值差异和类型冲突的[对象比较](expression-language.md#对象比较)。引擎按键名升序确定首个差异或类型错误，与默认配置一致。依赖插入顺序的规则可能从不匹配变为求值错误，也可能因较早的不等值而跳过后续错误。`==`、`!=`、`in`、`not in` 和 `list.contains` 均适用。业务数据的序列化顺序保持不变。

从 `halo-flows 0.13.0` 升级时，宿主读取 [`Output` 和 `Stats`](api.md#flow-输出结构) 需要使用具名对象。将统计数组 `[1,0,1]` 改为 `{"steps":1,"emits":0,"completions":1}`。移除额外字段，或把传输扩展放在宿主包装对象中。原有合法输出的字段顺序、完成记录、消息业务数据和字节计费保持不变。

规则输入的非对象数据和重复身份错误将超过 64 个 UTF-8 字节的身份字段显示为 `<omitted>`，Flow 决策节点的外层错误和 `source` 也沿用此文本。依赖完整错误消息做匹配的宿主应改用错误码和[事实路径](error-contract.md#规则事实预检)。有效输入的长度上限不变。

解析规则或 Flow 定义原文时，[重复键错误](error-contract.md#重复键定位)的 `path` 从 `$` 细化到第二个键，例如 `nodes[0].config.qty`。原错误码和消息中的原始行列保持不变。宿主若按根路径筛选重复键错误，需要更新判断。

规则引擎在比较数组时借用已经求值的元素。赋值和模板字段通过相应的字节检查后才复制借用值。动作顺序、更新可见性和观察回调保持不变。见[数组比较测量](history/benchmarks.md#51-p31-数组等值比较)和[动作测量](history/benchmarks.md#52-p32-动作值复制)。

### halo-rules 0.15.0 与 halo-flows 0.13.0

从 `halo-rules 0.14.0` 和 `halo-flows 0.12.0` 升级时，请检查观察事件的规则 ID 类型、跨进程 JSON 结构和 Flow 出口声明。两个包的最低 Rust 版本仍为 1.97.0。

规则引擎复用字面量列表中已求值的元素。空事件跳过作用域创建和重复预检，事件名称在字节检查通过后才复制。求值顺序、动作名额和观察回调保持不变。见[列表测量](history/benchmarks.md#46-p31-字面量列表成员判断)和[空事件测量](history/benchmarks.md#47-p32-空事件构造)。

`halo-rules` 的 `observer::Event::Hit` 和 `observer::Event::Action` 将 `rule_id` 从 `String` 改为 `Arc<str>`。按引用匹配事件时用 `rule_id.as_ref() == "price"` 比较，确实需要自有 `String` 时调用 `rule_id.to_string()`。原 `Observer` 的 `on_hit`、`on_action` 保持 `&str`，新增 `on_rule` 可直接借用共享身份，详见[观察入口](api.md#诊断入口)。决策中的规则 ID、业务事件和 JSON 格式不变。见[性能记录](history/benchmarks.md#45-p01-观察事件规则-id)。

宿主读取 `halo-rules` 的[决策与单条结果](rule-ir-schema.md#决策)时，需要使用具名对象并移除未知字段。例如，命令应写成 `{"name":"pay","args":{"amount":42},"ruleId":"price","bindings":{}}`。用对象包装原先直接放在 `args` 或事件 `payload` 中的数组，例如 `{"lines":[1,2]}`。引擎生成的合法结果和输出字段顺序保持不变。

读取 `halo-flows` 的[完成记录](api.md#flow-完成记录)时，将位置数组改为具名对象。删除外层多余字段，`complete` 应省略 `route`，`unhandled` 必须提供合法路由。消息内的业务键保持开放，合法输出字节不变。

读取 `halo-flows` 的 [`Vars`](api.md#flow-变量输入) 时，将 `[{"tenant":"a"}]` 或 `{"variables":{},"tenant":"a"}` 改为 `{"variables":{"tenant":"a"}}`。空表使用 `{"variables":{}}`。表内的业务数据、重复键诊断和运行限额保持不变。

构建 `halo-flows` 图时，空白、重名或与出边冲突的 `unhandled` 标签会在查询注册表前失败。若图中同时缺少组件或配置有误，宿主可能先收到出口错误。依赖组件声明的检查仍在工厂返回后进行。见[构建顺序](runtime-architecture.md#flow-构建与调度)。

读取两个库的[错误信封](error-contract.md#错误信封)时，修正 `ruleID`、`sourcee` 等误拼，并将版本号、追踪 ID 等宿主扩展移到信封外层。未知字段和位置数组会导致解码失败，检查范围包括 `source.location` 和 `join`。合法信封的输出格式不变，缺少可选字段的旧信封仍可读。后续新增框架字段时，[先升级读取端](error-contract.md#版本与扩展)。

### halo-rules 0.14.0 与 halo-flows 0.12.0

从 `halo-rules 0.13.0` 和 `halo-flows 0.11.0` 升级时，请检查完整的限制配置、超大整数运算、绑定名和 Flow 消息结构。两个包的最低 Rust 版本仍为 1.97.0。

规则引擎按需分配变量槽，同一命中的多条命令复用有序绑定身份。每条命令仍单独计费，参数能读到前序动作的写入。见[变量槽测量](history/benchmarks.md#43-p31-变量槽分配)和[命令绑定测量](history/benchmarks.md#44-p32-命令绑定复用)。

`halo-rules` 修复超大整数参与算术时的隐式舍入。宿主需在解码前启用 `serde_json/arbitrary_precision` 保留原始整数。常规整数溢出规则不变，涉及更大整数的取负、加、减、乘、取余支持到有符号 128 位。更大的整数仍可比较，参与算术会报错。请检查除法和含浮点数的表达式，即使是 64 位整数，只要转成 `f64` 会丢失精度，也会返回 `ExpressionEvaluation`。见[算术边界与示例](expression-language.md#字面量与算术)。

`halo-flows` 收紧 `Message` 的输入格式。将位置数组 `[1,{}]` 改为 `{"payload":1,"metadata":{}}`，把外层扩展字段移入 `payload` 或 `metadata`。原有合法消息无需修改，输出字段顺序保持不变。`Completion` 和 `Output` 内嵌的消息也遵循[同一规则](api.md#运行数据往返)。

`halo-rules` 读取命中和命令记录时会拒绝同一个 `bindings` 对象中重复的名字，包括 `"o"` 与 `"\u006f"` 这样的写法。依赖后值覆盖的生产方需先消除重名。有效记录的字段顺序和类型保持不变。见[绑定名解码](error-contract.md#绑定名解码)。

`halo-rules` 合并重复的关联索引描述，复合桶通过代表事实复核完整键，减少超大整数留存。该优化不涉及公开接口、配置或 JSON 变更。见[实测记录](history/benchmarks.md#42-p11-复合索引键)。

`halo-rules` 在 `limits::Compile` 和 `limits::Run` 各增加 [`max_pending_bytes`](expression-language.md#等待中的操作数)。使用完整结构体字面量时需补上该字段。默认 `usize::MAX` 关闭额外限制，等待后续参数时的字段借用优化始终生效。接收外部规则时可按宿主容量显式限制两阶段的在用字节。新限额可能在下一项求值前返回 `pending bytes`，请按业务样本选择阈值。

`halo-rules` 在 `limits::Run` 增加 [`max_vars_bytes`](expression-language.md#变量留存)，默认每个候选或动作 32 MiB。使用完整结构体字面量时补上此字段，或使用 `..Default::default()`。过去能同时保留大量自有结果的规则可能触发 `ResourceLimitExceeded`。优先直接引用事实字段，或将重复读取的计算结果声明为别名，再按宿主可用资源调整额度。规则 JSON、决策格式和 Flow 的输入变量额度保持不变。

### halo-rules 0.13.0 与 halo-flows 0.11.0

从 `halo-rules 0.12.0` 和 `halo-flows 0.10.0` 升级时，请检查事实输入的 JSON 结构、完整响应的大小和跨进程发送的嵌套深度。两个包的最低 Rust 版本仍为 1.97.0。

规则引擎借用变量读取的不可变字段和内置列表函数的参数，关联匹配共享绑定前缀，索引未命中时跳过作用域分配。各场景的分配次数、峰值内存和延迟对比见[性能记录](history/benchmarks.md)。

新增可选的 [`rules::json::encode(&record, max_bytes)`](api.md#json-信封深度)。跨进程发送规则或 Flow 数据时，传入包含宿主外壳的完整记录，成功后使用返回的紧凑字节。超过默认解码器 127 层容器或宿主字节限额时停止发送。本地预检、执行、释放和原有 JSON 格式不变。见[发送示例](../flows/examples/wire.rs)。

`halo-rules` 收紧了 [`Fact` 解码](api.md#运行数据往返)。将 `["order","a",{}]` 改成 `{"type":"order","id":"a","data":{}}`。请同步检查独立事实、事实列表、`Decision.facts` 和包含 `Fact` 的宿主结构体。原有具名对象的序列化格式保持不变，列表外层和业务字段仍可使用数组。Flow 决策节点沿用原来的[字段路径与错误来源](error-contract.md#决策节点输入)。

`halo-flows` 增加 [`limits::Run::max_output_bytes`](api.md#flow-输出字节)，默认每项 32 MiB。使用完整结构体字面量时需补全该字段或使用 `..Default::default()`。输出含大量长节点名或路由的流程可能触发新限制，可按宿主可接受的完整响应大小配置。原消息和缓冲限额、`Completion` 与 `Output` 的 JSON 结构保持不变。

### halo-rules 0.12.0 与 halo-flows 0.10.0

从 `halo-rules 0.11.0` 和 `halo-flows 0.9.0` 升级时，请检查移出 `Fact` 字段的代码、业务 JSON 中的重复键和条件错误路径。两个包的最低 Rust 版本仍为 1.97.0。

规则引擎复用变量别名的求值结果，在复制命中身份前检查预算，减少热缓存命中的编码开销，并在候选切换时只清理已写入的变量槽。各场景的测量方法和数据见[性能记录](history/benchmarks.md)。

规则的 [`where` 求值超限](error-contract.md#条件限额定位)现在指向 `rules[i].when[j].where`。按路径标注字段或归类错误的宿主请同步更新规则 `path` 和 Flow 决策节点的 `source.path` 匹配逻辑。候选访问和部分绑定超限仍指向 `rules[i].when[j]`，变量内部超限保留变量声明路径。错误码、限额名和信封结构不变。

`halo-flows` 的[批量预检](api.md#flow-输入)支持 `runner.check_batch(&inputs)`。如需保留消息或带变量的输入，可去掉 `inputs.clone()` 或 `inputs.iter().cloned()`。批量预检的元素约束为 `run::Check`，原有 `Into<run::Input>` 转换继续按需执行。`Runner::batch` 仍接管原值并重新校验。见[外部消费测试](../ci/consumer/tests/surface.rs)。

规则与 Flow 的[运行数据解码](api.md#运行数据往返)保留与数字标记同名的业务键，以及高精度模式下的真实数字。字段名和输出结构保持不变。**重复业务键现在会导致解码失败**，包括元数据、变量和嵌套对象里转义后相同的键。升级前请清理依赖后值覆盖前值的输入。

请直接将原始 JSON 反序列化为相应的规则或 Flow 类型。宿主自定义的 `Value` 字段可以使用 `rules::json::field`。已经被中间解码器误转或舍入的值需要从原始数据重新读取。

`halo-rules` 的 [`Fact`](api.md#规则数据深度) 新增 `Drop`，借用预检结束或批次提前停止时，超深事实可以安全释放。`type`、`id` 和 `data` 三个 JSON 字段、构造方式及字段借用保持不变。

**Rust 源码变更**　原来通过解构、`let data = fact.data;` 或结构体更新语法 `..fact` 移出字段的代码需要修改。可用 `let (kind, id, data) = fact.into_parts();` 一次取回原始缓冲区。只需读取时借用 `&fact.data`，只需取走数据时对可变事实调用 `fact.data.take()`。取出的裸 JSON 值由调用方安全释放。见[外部消费者测试](../ci/consumer/tests/surface.rs)。

### halo-rules 0.11.0 与 halo-flows 0.9.0

从 `halo-rules 0.10.0` 和 `halo-flows 0.8.0` 升级时，请检查显式使用的 `json::Source` 类型、定义中的位置数组和深层模板。两个包的最低 Rust 版本仍为 1.97.0。

规则与 Flow 在解析前[直接检查借用原文](api.md#json-文本准入)。直接传 `&str`、`&String`、`String` 或 `serde_json::Value` 的调用方式不变。显式使用 `rules::json::Source` 时，类型新增生命周期参数，`Text` 的内容改为 `Cow<'a, str>`。构造时可用 `Source::from(text)`。在结构体字段中保存借用文本时使用 `Source<'a>`，只保存移交的字符串或值时可用 `Source<'static>`。外层封装的输入约束可写为 `impl Into<Source<'a>>`。

`halo-rules` 的[规则预检](api.md#规则输入)新增借用支持。已有 `Fact` 或 `Vec<Fact>` 时可将 `engine.check(facts.clone())` 改为 `engine.check(&facts)`，批量预检可直接传 `&groups` 或 `facts.chunks(n)`。预检泛型约束为 `fact::Check`，已有 `fact::Input` 实现自动满足。执行入口仍接管输入，借用预检后的原值由宿主管理。

启用 `serde_json/arbitrary_precision` 时，[JSON 解码](api.md#halo-rules)保留与数字标记同名的业务键。以前可能被读成数字的 `{"$serde_json::private::Number":"21"}` 现在保持对象类型，并与数值 `21` 分别缓存。若要提供数字，请直接传 JSON 数字。此修复覆盖规则与 Flow 的定义入口，不改变外部解码器的行为。

[规则声明](rule-ir-schema.md#规则集)与 [Flow 图](../flows/README.md#structured-definitions)要求具名对象。升级前将按 Rust 字段顺序拼出的记录改为对象，例如把 `"when":[["order","o"]]` 改为 `"when":[{"type":"order","as":"o"}]`。非对象动作现在返回 `InvalidSchema`，动作对象的未知标签仍返回 `UnknownActionType`。见[错误定位](error-contract.md#定义路径)。

`halo-rules` 将每个事件的 `payload` 和命令的 `args` 限制为[最多 127 层](api.md#规则数据深度)。升级前请检查把深层业务对象直接嵌入模板的动作。过去可能返回无法单独解码的对象，现在会在插入位置报告 `ResourceLimitExceeded`，限额名为 `template depth`。Flow 决策节点通过 `source` 保留该错误。默认限额和信封格式保持不变。

[关联缓存](history/benchmarks.md#26-p14-关联缓存)减少候选记录占用，[命中策略](history/benchmarks.md#29-p31-策略选择)只对 `all` 做完整排序。Flow [并发暂存](history/benchmarks.md#30-p32-flow-并发暂存)合并深度与字节检查，仍报告完整有效回复的总字节数。无需调整配置。

### halo-rules 0.10.0 与 halo-flows 0.8.0

从 `halo-rules 0.9.0` 和 `halo-flows 0.7.0` 升级时，请先检查表达式深度、变量大小和决策节点的输入格式。最低 Rust 版本仍为 1.97.0。

`halo-flows` 的 [`Runner::check`](api.md#输入预检) 通过 `run::View` 借用完整输入。原有 `runner.check(&message)` 仍可用。带变量时直接调用 `runner.check((&vars, &message))`，或传入已有 `run::Input` 或元组的引用。若持有智能指针，请显式传 `&Message`，例如 `runner.check(message.as_ref())`。该版本的批量预检按需消费输入。

`halo-flows` 的[决策节点输入](error-contract.md#决策节点输入)错误复用可选 `path`，例如 `payload[1].id`。消费端应结合 `step` 区分运行输入与图定义。节点只接收具名事实对象组成的数组。曾使用 `[["order","a",{}]]` 的调用方应改为 `[{"type":"order","id":"a","data":{}}]`。`halo-rules` 在事实数量超限时补充首个超额下标，原有 `facts` 限额名保持不变。

`halo-rules` 在[比较、成员判断和关联索引](expression-language.md#整数比较)中保留输入整数的全部数字。此前相邻大整数可能被误判为同一值，升级后请检查依赖这些字段的匹配结果。宿主需在数据解码时保留数字，可启用 `serde_json/arbitrary_precision`。默认依赖特性、整数字面量和算术范围保持不变。

`halo-rules` 改为迭代解析表达式。[解析嵌套与树深度](expression-language.md#解析深度)各自最多 127 层，`compile.max_expression_depth` 的默认值仍为 64。若此前调高到 127 以上，请用 `Compiler::validate` 检查已保存的定义。超过有效上限的表达式会返回带字段路径的 `ResourceLimitExceeded`。公开接口、运算优先级和运行期求值预算保持不变。

`halo-flows` 对[每个变量值](api.md#flow-变量深度)执行 127 层结构上限。此前 `0.7.0` 可接收更深的变量。升级前检查宿主直接构造的数据，尤其是没有经过文本解析的值。单条预检、批量预检与执行会在组件调用前拒绝超深变量。未消费的输入也可安全释放。JSON 字段和消息字节计费保持不变。

`halo-flows` 新增 `flows::limits::Run.max_vars_bytes`，默认每项 1 MiB。`0.7.0` 没有这项限制。使用全字段结构体字面量的宿主需要补上该字段，或用 `..Default::default()`。使用 `flows::Limits::default()` 的宿主会自动启用上限。升级前按[变量字节口径](api.md#flow-变量字节)核对输入。需要调整时，在 `Runner::build_with` 前设置 `limits.run.max_vars_bytes`。宿主仍应控制解码、键数量、预取和进程总内存。

`halo-rules` 在同一作用域内复用已检查的不可变数组，减少[长列表成员判断](history/benchmarks.md#24-p31-长列表首项命中)的重复遍历与复制。`halo-flows` 在转发原消息及其克隆时复用[消息编码长度](history/benchmarks.md#25-p32-flow-消息计费)。每次准入、暂存和分发仍按当前限额计费。两项优化均不改变 JSON 格式。

### halo-rules 0.9.0 与 halo-flows 0.7.0

从 `halo-rules 0.8.0` 和 `halo-flows 0.6.0` 升级时，重点检查输入嵌套深度、错误处理顺序以及 Flow 错误信封的可选字段。最低 Rust 版本仍为 1.97.0。

`halo-rules` 在预检、执行和赋值时将单个 `Fact.data` 限制为 127 层。表达式产生的 JSON 值和宿主函数返回值也受该上限约束，更小的求值限制继续生效。升级前应检查宿主直接构造的深层数据，详见[计数方式](api.md#规则数据深度)。公开签名和 JSON 字段没有变化。

`halo-rules` 修复了[关联索引跳过单值预算](expression-language.md#关联键与求值预算)的问题。以前可能返回零命中的超限比较现在会报告 `ResourceLimitExceeded`。组合条件仍按顺序短路。若执行需要回退扫描，已发生的建桶访问会计入 `max_visits`。

`halo-rules` 将[动作名额检查](rule-ir-schema.md#动作名额)提前到每个动作求值之前。名额用完时，宿主函数不会被调用，错误指向该动作。之前可能先看到动作内部的表达式或模板错误。限制名称、默认值和公开接口保持不变。

`halo-flows` 对[消息](api.md#flow-消息深度)的 payload 和每个 metadata 值分别执行 127 层上限。组件返回与入口使用同一检查。汇聚的数组会增加一层，升级前请确认待汇聚的 payload 最多 126 层。超限沿用 `ResourceLimitExceeded`，无需新增配置。

`halo-flows` 调整了[图构建顺序](runtime-architecture.md#flow-构建与调度)。图结构和编译限制检查通过后，若有未注册类型，两个构建入口都会在调用任何工厂前返回 `UnknownComponent`。同一份图还存在配置或出口错误时，请先补齐注册再重新构建。公开签名和图定义格式保持不变。

两库的[定义错误](error-contract.md#定义路径)保留字段和数组下标。`halo-flows` 新增 `Error::path()` 与 `error::Info::path()`。严格校验错误信封的消费端需接受可选字符串 `path`，没有定义路径时该字段省略。内嵌规则保留独立的 `source.path`。图定义、规则定义和错误码保持不变。

标量相等比较不再分配遍历栈，`in`、`not in` 和 `list.contains` 复用同一次搜索的遍历栈。缓存清空和淘汰会在解锁后释放旧计划。见[比较开销](history/benchmarks.md#21-p31-等值与成员比较)、[并发等待](history/benchmarks.md#22-p32-缓存并发等待)与[缓存失效](plan-lifecycle.md#cache-失效)。

## 上一版迁移

从 `halo-rules 0.7.0` 和 `halo-flows 0.5.0` 升级到 `halo-rules 0.8.0` 和 `halo-flows 0.6.0` 时，请同步更新构建调用、限制配置和类型导入。该版本提供批量预检与[跨进程错误信封](error-contract.md)，执行开销对照见[性能记录](history/benchmarks.md#20-p33-执行分配与延迟)。

移除实验特性 `internal-bench`、隐藏模块 `rules::benchmark` 和专用基准 `orders`、`lifecycle`。使用过这些入口的内部工程需删除相应特性和调用，没有兼容别名。此次移除不改变普通规则执行、Flow 接口或 JSON 格式。旧基准见[实验记录](history/benchmarks.md#16-p5-批量执行与增量匹配)。

### 规则接入迁移

`Engine::build` 同时接受 JSON 文本和拥有所有权的 `serde_json::Value`。单独校验、显式限制和缓存由 `Compiler` 负责。

| 0.7.0 调用 | 0.8.0 调用 |
|---|---|
| `Engine::from_json(source)` 或 `Engine::from_value(source)` | `Engine::build(source)` |
| `Engine::validate(source)` 或 `Engine::validate_value(source)` | `Compiler::new().validate(source)` |
| `Engine::from_json_with_limits(source, limits)` 或 `Engine::from_value_with_limits(source, limits)` | `Compiler::with_limits(limits).compile(source)` |
| `Engine::from_json_cached(source, &cache)` | `Compiler::new().compile_cached(source, &cache)` |
| `Engine::from_json_cached_with_limits(source, &cache, limits)` | `Compiler::with_limits(limits).compile_cached(source, &cache)` |
| `compiler.validate_value(value)` 或 `compiler.compile_value(value)` | `compiler.validate(value)` 或 `compiler.compile(value)` |

同一份配置可复用一个 `Compiler`。注册任意宿主函数后，缓存编译会跳过缓存读写。规则 JSON 格式不变。

输入检查收紧了三处边界。规则文本解析后的紧凑编码也计入 `max_rule_bytes`。开启高精度 JSON 时，超出有限浮点范围的十进制表达式字面量会在编译时失败。Flow 预检会拒绝首条消息已超过 `max_buffer_bytes` 的请求。详见[输入预检](api.md#输入预检)和[表达式](expression-language.md)。

### Flow 接入迁移

`Runner` 是持有已编译图的可复用句柄。`Plan` 已成为内部类型。示例见 [Flow 快速开始](../flows/README.md#quick-start)。

| 0.5.0 调用 | 0.6.0 调用 |
|---|---|
| `Runner::new(Plan::from_json(graph, &registry)?)` 或同样使用 `Plan::from_value` | `Runner::build(graph, &registry)?` |
| 先传入图与限制创建计划，再包装成 Runner | `Runner::build_with(graph, &registry, limits)?` |
| `plan.id()` | `runner.id()` |
| `runner.run_with(vars, message)` | `runner.run((vars, message))` |
| `runner.run_with_options(vars, message, options)` | `runner.run_with((vars, message), options)` |
| `runner.explain(vars, message, options)` | `runner.explain((vars, message), options)` |
| `runner.batch_with(pairs, options)` | `runner.batch(pairs, options)` |

没有业务变量时直接传入 `message`。旧版的业务变量 `Context` 改为 `Vars`。`Registry::bind` 保留异步处理器路径，`Registry::register` 可以直接传配置构造函数或已有的工厂对象。图定义与消息的 JSON 格式不变。以上 Rust 接口按新签名迁移，不提供旧入口别名。

### 公开路径迁移

以下 Rust 入口没有保留旧名别名。图定义、决策、消息和错误信封的 JSON 字段保持不变。

| 原路径或调用 | 当前入口 |
|---|---|
| 两个库的 `error::Error`、`limits::Limits`、`observer::Observer` | 分别从 crate 根导入 `Error`、`Limits`、`Observer` |
| `rules::fact::Fact`、`flows::run::Runner` | `rules::Fact`、`flows::Runner` |
| `rules::Collector`、`rules::TracingObserver` | `rules::observer::Collector`、`rules::observer::Tracing`（需要 `tracing` 特性） |
| `rules::json::parse(text)` | `rules::json::decode(text, max_bytes)`，错误类型改为 `rules::Error` |
| `flows::Context::from_variables(map)` | `flows::Vars::from(map)`，JSON 中保留 `variables` 字段 |
| `flows::flow::Context`、`flows::BoxFuture` | `flows::flow::Node`、`flows::flow::BoxFuture` |
| `node.context()` | `node.vars()` |
| `node.node_id()` | `node.id()` |
| `node.get(key)`、`node.variables()` | `node.vars().get(key)`、`node.vars().values()` |
| `output.steps()` | `output.stats().steps` |
| `*rule_error.code()` | `rule_error.code()`，两个库的错误和快照均按值返回各自的 `error::Code` |
| `Error::with_location`、`Error::with_rule_id` | 规则引擎负责标注阶段和规则 ID。自定义 `fact::Input` 可用 `Error::new(...).with_path(...)` 提供输入字段路径 |

[外部消费测试](../ci/consumer/tests/surface.rs)覆盖自定义组件和观察器，[错误契约测试](../ci/consumer/tests/api.rs)覆盖输入字段路径、阶段和嵌套错误码。

### 限制配置迁移

两个库都移除了 `Limits` 的平铺字段，默认数值不变。原配置按[字段归属](api.md#限制配置)移入 `compile` 和 `run`。例如 `limits.max_rules` 改为 `limits.compile.max_rules`，`limits.max_facts` 改为 `limits.run.max_facts`，`limits.max_steps` 改为 `limits.run.max_steps`。`Engine::limits()` 与 `Runner::limits()` 只返回各自的 `limits::Run`。

原来设置过 `max_calls`、`max_call_bytes` 或 `max_args_bytes` 的宿主，若要维持两阶段相同的上限，需在两组中分别赋值。运行时函数返回值的深度现在只受 `run.max_value_depth` 限制。原先依赖较小 `max_expression_depth` 的宿主需显式调整运行深度，调整后也会约束其他运行时值。函数返回值超深时，预算名为 `function result depth`。

## 包与依赖

| Cargo 包 | Rust 库 | 发布版本 | 使用范围 |
|---|---|---|---|
| `halo-rules` | `rules` | [0.18.0](https://crates.io/crates/halo-rules/0.18.0) | 单独执行规则、生成决策和命令 |
| `halo-flows` | `flows` | [0.16.0](https://crates.io/crates/halo-flows/0.16.0) | 调度宿主提供的异步组件，可注册 `decision` 执行规则 |

上表与两份 README 的注册表示例一致，接口见[公开 API](api.md)。Flow 在工作区依赖本地规则库，打包后使用 `halo-rules = "0.18.0"`。两个包分别包含源码、示例、测试、基准和 README。

- [能力矩阵](capabilities.md)说明可用功能与宿主职责。
- [计划生命周期](plan-lifecycle.md)说明切换、失效和旧请求排空。
- [已发布版本迁移记录](history/migrations.md)保留旧版 Rust 和 JSON 字段的变化。

## Rust 版本

两个包都声明 Rust 1.97.0，开发工具链为 stable。`python3 ci/check.py minimum` 只读取清单，按三段数字取较高的 `rust-version`，不执行测试。

[CI](../.github/workflows/rust.yml) 的最低版本任务先选定这个版本，再用 `--require-minimum` 验证外部消费工程。编译器必须与选定的正式版完全一致。随后单独运行工作区全部目标和特性。两个步骤都要通过。stable、候选包和注册表各自保留本次运行结果。

本机已有对应工具链时，可在仓库根目录运行以下命令。工具链选择只对当前命令生效。

```bash
minimum=$(python3 ci/check.py minimum)
RUSTUP_TOOLCHAIN="$minimum" python3 ci/check.py local --require-minimum --output target/contract-minimum.json
RUSTUP_TOOLCHAIN="$minimum" cargo test --workspace --all-targets --all-features
```

## 独立工程验证

[统一入口](../ci/check.py) 使用 Python 3.12 及以上版本和标准库。向 `main` 推送或发起拉取请求时，CI 在 stable 下执行以下检查，同时独立验证最低 Rust 版本。候选版本可在上传前完成全部检查。依赖均已缓存时，可给校验命令追加 `--offline`。

```bash
python3 -m unittest discover -s ci -p '*_test.py'
python3 ci/check.py local --matrix --output target/contract-local.json
python3 ci/check.py package --output target/contract-package.json
```

| 命令 | 依赖来源 | 覆盖范围 |
| --- | --- | --- |
| `local` | 当前源码 | 独立客户端和三组契约。`--matrix` 额外验证默认、`ordered`、`precision`，全特性组合只跑一次 |
| `package` | 本次生成的两个归档 | 归档内容、两份 README 的四个示例、独立客户端和三组契约 |
| `published` | 与两份清单一致的 README 精确版本 | [规则](../README.md#quick-start)和 [Flow](../flows/README.md#quick-start) 的已发布示例、来源与校验和 |
| `registry` | 两份清单声明的精确 crates.io 版本 | 发布后的独立客户端和三组契约，缺包、解析失败或接口不符均失败 |

`local`、`package` 和 `registry` 共用[消费工程](../ci/consumer/Cargo.toml)，均支持 `--require-minimum`。`--output` 会先清除旧报告，所有指定检查成功后再写入本次结果。

### 契约报告

`halo-space.contract.v2` 记录本次检查的来源、两个包的版本及实际编译器。[版本检测](../ci/rust.py)在消费工程内通过 Cargo 查询编译器，保留版本后缀。`rust.declared` 保存两份清单的声明，`rust.minimum` 保存较高者，`rust.running` 保存实际版本。

| 最低要求 | 实际版本 | `rust.comparison` | `rust.minimum_run` |
|---|---|---|---|
| `1.97.0` | `1.101.0` | `above` | `not_run` |
| `1.97.0` | `1.97.0` | `equal` | `passed` |

顶层 `status: passed` 仅表示当前来源和编译器通过了指定检查。确认最低版本实测时应同时检查报告版本和 `rust.minimum_run`。该结果只覆盖外部消费工程，工作区测试结果见最低版本任务的后续步骤。低于最低版本、同版本号的预发布版、无法识别的编译器或严格模式下的版本不符均会失败。

`checks` 只统计全特性下的公开 API、JSON 字段和错误信封，每组至少执行一项测试。额外的特性组合不重复计数。读取旧版报告的工具需要从 `checks` 中的 `minimum_rust` 迁移到 `rust.minimum_run`。旧报告的零测试通过项无法证明最低版本已实测。如需证据，应重新运行指定版本的检查。

### 构建隔离

[候选包检查](../ci/package.py)每次创建临时目录。打包与消费端分别设置 Cargo 的产物目录和中间构建目录，覆盖继承的 `CARGO_TARGET_DIR`、`CARGO_BUILD_TARGET_DIR` 和 `CARGO_BUILD_BUILD_DIR`。进程退出时清理临时目录，工作区原有 `target` 保留。直接执行 `cargo package` 可能把同版本归档构建的库写到工作区，日常验证请使用 `package` 入口。

解包后逐文件核对原清单、源码、示例、测试、基准和 README。[快速入门检查](../ci/quickstart.py)为每个包创建两个独立客户端。

- `From source` 和 `Run` 使用文档中的相对路径。Flow 的传递依赖指向本次解包的规则库。
- `From crates.io` 和 `Run from crates.io` 保留文档中的精确依赖和示例代码。包名及 `=版本` 必须与清单一致。只有临时客户端添加 `[patch.crates-io]`，把两个包解析到本次归档。

[来源检查](../ci/cargo.py)核对 Cargo 元数据的实际路径和锁文件中的版本，包含 Flow 依赖的规则库。示例或契约失败时不生成候选包成功报告。[发布时序测试](../ci/quickstart_test.py)使用空的离线 Cargo 目录验证候选示例可以运行，注册表示例仍须找到已上传的版本。[回归测试](../ci/package_test.py)在同一版本下更换源码并连续打包，检查已有归档、库和依赖文件，最后用 `rustc --extern` 直接链接原库。

发布预演可另用 `cargo publish --workspace --dry-run` 检查依赖顺序。手动预演同样应把 `CARGO_TARGET_DIR` 和 `CARGO_BUILD_BUILD_DIR` 设置到新建的临时目录。

## 版本规则

所有包使用 `major.minor.patch` 三段版本。当前项目保持 `0.x.y`，修复增加 patch 位，新能力增加 minor 位。发布前同步更新根包、Flow 包、README 和接入工程中的版本。

## 正式发布顺序

同步修改两份清单和 README 中的精确版本。通过 `local` 和 `package` 后，先上传 `halo-rules`，等 crates.io 可解析后再上传依赖它的 `halo-flows`。

两个版本都可解析后再发布 GitHub Release，或在对应提交上手动触发 Rust 工作流。只有这两种事件会启动 `registry` 任务。单独上传到 crates.io 时，可手动触发或在本地依次执行以下命令。

`published` 使用原始 README 依赖运行两个注册表示例，`registry` 运行精确版本的完整消费契约。两步均禁止本地替换，核对 crates.io 来源、版本和校验和。缺包、只上传一个包或接口不符都会使发布后检查失败。

```bash
python3 ci/check.py published
python3 ci/check.py registry --output target/contract-registry.json
```

[Flow 快速入门](../flows/README.md#quick-start)演示简单函数注册。按节点校验配置、初始化资源时使用[组件构造函数示例](../flows/examples/pipeline.rs)。
