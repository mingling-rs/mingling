<h1 align="center">Pipeline - 管线</h1>
<p align="center">
    把前面几个概念串成一条流水线
</p>

前面几页我们分别认识了 Dispatcher、Types、Chain、Error Handling、Renderer & Help。
这一页把它们串起来，看看 **Pipeline（管线）** 是如何调度整个程序的。

## 整体流程

一个典型的 Mingling 执行流程是这样的：

```mermaid
flowchart TD
    A[用户输入] --> B[Dispatcher<br/>匹配子命令，包装成 Entry]
    B --> C[Chain<br/>处理 Entry，产出中间状态 / 结果]
    C --> D[Renderer<br/>把结果渲染成输出]
```

其中 Chain 可以有多步：

```mermaid
flowchart LR
    A[Entry] --> B[State1] --> C[State2] --> D[Result] --> E[Renderer]
```

## 调度的核心：`ChainProcess`

Chain 和 Renderer 之间传递的“下一步指令”是 `ChainProcess`。

它有两种结果：

- `Ok((AnyOutput, NextProcess))`：成功，且告诉调度器下一步做什么；
- `Err(...)`：失败，终止程序。

而 `NextProcess` 只有两个方向：

| 值 | 含义 |
| ---- | ---- |
| `Chain` | 继续交给下一个 Chain |
| `Renderer` | 进入 Renderer，准备输出 |

## 类型擦除：`AnyOutput`

因为 Chain 可以产出“任意类型”，框架需要一个统一的外壳来传递这些类型，这就是 `AnyOutput`。

每个 `AnyOutput` 内部保存着：

- 真正的值（类型已擦除）；
- 这个值的 `TypeId`；
- 这个值对应的程序成员 ID（`Grouped::member_id`）。

调度器根据成员 ID 决定下一步该路由给哪个 Chain 或 Renderer。

## 一个完整的 Pipeline 示例

下面这个程序虽然简单，但包含了完整的 Dispatcher → Chain → Renderer 流程：

```rust
use mingling::prelude::*;
use std::io::Write;

// 1. Dispatcher：匹配 `greet`
dispatcher!("greet", EntryGreet);

// 2. 类型
#[derive(Grouped, Wrap)]
pub struct StateName(String);

#[derive(Grouped, Wrap)]
pub struct ResultGreet(String);

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

// 3. Chain 第一步：Entry → State
#[chain]
fn parse_name(args: EntryGreet) -> Next {
    let name = args
        .0
        .first()
        .cloned()
        .unwrap_or_else(|| "World".to_string());
    StateName(name).to_chain()
}

// 4. Chain 第二步：State → Result
#[chain]
fn build_greeting(state: StateName) -> Next {
    ResultGreet(format!("Hello, {}!", state.0)).to_render()
}

// 5. Renderer：Result → 输出
#[renderer]
fn render_greet(result: ResultGreet) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "{}", result.0).ok();
    render_result
}

// 6. 收集所有内容，生成程序
gen_program!();
```

运行：

```bash,simulation
~# my-cli greet Alice
Hello, Alice!
```

## 调度器如何知道下一步？

`gen_program!()` 会生成 `ProgramCollect` 的实现，其中包含了：

- 所有 Dispatcher 节点；
- 每个类型对应的 Chain；
- 每个类型对应的 Renderer；
- 帮助、补全等额外调度。

当某个值被路由时，框架会拿着它的成员 ID 去查表：

```mermaid
flowchart TD
    A[AnyOutput] --> B{has_chain?}
    B -- 是 --> C[进入对应 Chain]
    B -- 否 --> D{has_renderer?}
    D -- 是 --> E[进入对应 Renderer]
    D -- 否 --> F[ErrorRendererNotFound 等兜底流程]
```

如果既没有 Chain 也没有 Renderer，就会进入 `ErrorRendererNotFound` 等兜底流程。

## 旁路：Help / Completion

Pipeline 并不是只有“一条主路”。`--help` 和补全请求会走独立的调度：

- 当用户传入 `--help`，程序会路由到 `HelpRequest` 对应的 `#[help]` 函数；
- 当补全系统发起请求，程序会走 Completion 专用流程。

这些在 `ProgramCollect` 中都有对应的调度入口（`render_help`、`do_comp` 等）。

到这里，主流程就闭环了。接下来几页会往外扩一层：
ProgramCollect 负责“把资产装起来”，Setup / Hook / Resource 负责“把程序扩展开”。

---

## 小结

- Pipeline 是 Dispatcher → Chain → Renderer 的整体调度逻辑；
- `ChainProcess` 是步骤之间的“下一步指令”；
- `AnyOutput` 是类型擦除后的统一传递外壳；
- `ProgramCollect` 是整条管线的“总调度表”。

一句话：Pipeline 是调度规则，ProgramCollect 是那张调度表。
