<h1 align="center">调用器资源</h1>
<p align="center">
    在 Chain / Renderer 里，手动复用别的 Chain / Renderer
</p>

正常情况下，一个 Chain 处理完一个类型，就用 `.to_render()` 或 `.to_chain()` 把接力棒交给调度器，
让框架决定下一步去哪。但有时候你想**手动**复用一段已经写好的逻辑：

- 一个 Renderer 想复用另一个 Renderer 的渲染结果；
- 一个命令想复用另一个命令的整条链；
- 你想"旁路"掉正常的调度，直接跑某一段流程。

Mingling 为这类需求提供了两个"调用器（Invoker）"：`ChainInvoker<T>` 和 `RendererInvoker<T>`。
它们是**通过资源注入系统创建**的特殊资源，可以像普通资源一样，在 Chain / Renderer 里以
`&ChainInvoker<StateXxx>` / `&RendererInvoker<T>` 的形式注入。

## 先看两个调用器

| 调用器               | 注入位置           | 能力                     |
| -------------------- | ------------------ | ------------------------ |
| `ChainInvoker<T>`    | `#[chain]` 函数    | 手动执行某个类型的 Chain |
| `RendererInvoker<T>` | `#[renderer]` 函数 | 手动渲染某个类型的值     |

它们都只负责"复用"，不负责"流程控制"——这点我们最后会反复强调。

## 复用 Renderer：`RendererInvoker`

假设你已经有一个很简单的问候渲染器：

```rust
use mingling::prelude::*;
use std::io::Write;

// 基础结果 + 它的渲染器
#[derive(Grouped, Wrap)]
pub struct ResultGreet(String);

#[renderer]
fn render_greet(result: ResultGreet) -> RenderResult {
    let mut r = RenderResult::new();
    writeln!(r, "Hello, {}!", result.0).ok();
    r
}
```

现在你想写一个 `greet-all` 命令，一次给多个人打招呼。与其重写渲染逻辑，
不如直接复用 `render_greet`：

```rust
use mingling::{macros::buffer, prelude::*, RendererInvoker};

#[derive(Grouped)]
pub struct ResultGreetAll {
    pub names: Vec<String>,
}

dispatcher!("greet-all", EntryGreetAll);

// 注入 RendererInvoker<ResultGreet>，复用 render_greet
#[renderer(buffer)]
fn render_greet_all(result: ResultGreetAll, greet: &RendererInvoker<ResultGreet>) {
    for name in result.names {
        // 直接渲染一个 ResultGreet，拿到它的 RenderResult
        let out = greet.invoke(ResultGreet(name));
        r_append!(out); // 追加到当前输出缓冲
    }
}

#[chain]
fn handle_greet_all(prev: EntryGreetAll) -> Next {
    ResultGreetAll { names: prev.0.clone() }.to_render()
}

fn main() {
    let mut program = ThisProgram::new();
    program.exec_and_exit();
}

gen_program!();
```

关键点：`greet.invoke(value)` 会调用 `ResultGreet` 对应的渲染器，返回一个 `RenderResult`，
你再用 `r_append!` 把它并进当前渲染器的输出。

## 复用 Chain：`ChainInvoker`

`ChainInvoker<T>` 更灵活，它有三个方法：

| 方法                      | 行为                                                              | 返回类型                     |
| ------------------------- | ----------------------------------------------------------------- | ---------------------------- |
| `invoke_once(value)`      | **只执行一步**：处理 `value` 这一类型对应的那一个 Chain           | `ChainProcess`（下一步指令） |
| `invoke_to_last(value)`   | **连续走链**：一路执行，直到路由到 Renderer 或没有更多 Chain 可走 | `ChainProcess`               |
| `invoke_to_result(value)` | **走到渲染**：连续走链，并最终渲染成结果                          | `RenderResult`               |

先看 `invoke_once` 的完整例子——从另一个命令手动"接上"一条链：

```rust
use mingling::{prelude::*, ChainInvoker};
use std::io::Write;

// 一个中间状态
#[derive(Grouped, Wrap)]
pub struct StateNumber(i32);

// 最终结果
#[derive(Grouped, Wrap)]
pub struct ResultDoubled(i32);

// 正常的一步链：StateNumber -> ResultDoubled
#[chain]
fn double(state: StateNumber) -> Next {
    ResultDoubled(state.0 * 2).to_render()
}

#[renderer]
fn render_doubled(result: ResultDoubled) -> RenderResult {
    let mut r = RenderResult::new();
    writeln!(r, "{}", result.0).ok();
    r
}

dispatcher!("compute", EntryCompute);

// 注入 ChainInvoker<StateNumber>，手动复用 double 这一步
#[chain]
fn handle_compute(prev: EntryCompute, chain: &ChainInvoker<StateNumber>) -> Next {
    let value = prev.0.first().cloned().and_then(|s| s.parse().ok()).unwrap_or(0);
    // 只执行一步：把 StateNumber 交给 double，得到"下一步指令"
    chain.invoke_once(StateNumber(value))
}

fn main() {
    let mut program = ThisProgram::new();
    program.exec_and_exit();
}

gen_program!();
```

注意 `invoke_once` 的返回值就是 `Next`（`ChainProcess<ThisProgram>`），
所以你可以直接把它 `return` 出去，把执行权继续交还给框架。

而 `invoke_to_last` / `invoke_to_result` 适合"一口气跑完整段链"：

```rust
// 一路走链，直到路由到 Renderer 或走不动为止
let next = chain.invoke_to_last(StateNumber(value));

// 一路走链，并最终渲染成 RenderResult
let rendered = chain.invoke_to_result(StateNumber(value));
```

> [!TIP]
> 想"复用另一个命令的完整处理流程"时，用 `invoke_to_last`；
> 想要"直接拿到渲染后的文本"时，用 `invoke_to_result`。

## 复用关系一览

```mermaid
flowchart LR
    A["#[chain] handle_compute"] -->|"chain.invoke_once"| B["#[chain] double"]
    B --> C["#[renderer] render_doubled"]
    D["#[renderer] render_greet_all"] -->|"greet.invoke"| E["#[renderer] render_greet"]
```

调用器让你把某一段 Chain / Renderer 当作"可复用的子程序"，手动插进另一条流程里。

## 两个必须记住的约束

### 1. 不会执行任何 Hook

调用器的定位是**旁路 / 复用**，而不是**流程控制**。因此它**不会触发任何 Hook**。

正常走 Pipeline 时，`pre_chain` / `post_chain` / `pre_render` / `post_render` 等 Hook 都会依次触发；
但通过 `ChainInvoker` / `RendererInvoker` 执行的逻辑，会**跳过这些 Hook**。

> [!IMPORTANT]
> 如果你希望复用逻辑的同时也走 Hook，那你不该用调用器，而是应该走正常的
> `.to_chain()` / `.to_render()` 路由。

### 2. 只能由资源注入系统创建

`ChainInvoker<T>` 和 `RendererInvoker<T>` 都是 `#[non_exhaustive]`，内部字段全是私有的——
你**无法手动构造**它们。它们唯一的合法来源，就是"资源注入系统"在你注入时自动生成。

> [!WARNING]
> 如果你拿到一个"手动构造 / 在注入上下文之外 clone"出来的调用器，调用它的方法会
> **直接 panic**。这是框架刻意设计的防线：调用器必须来自注入系统，否则没有意义。

---

## 小结

- `ChainInvoker<T>` / `RendererInvoker<T>` 是通过资源注入系统创建的调用器；
- 在 Chain / Renderer 里以 `&ChainInvoker<StateXxx>` / `&RendererInvoker<T>` 注入；
- `ChainInvoker` 提供 `invoke_once`（单步）、`invoke_to_last`（走链到底）、`invoke_to_result`（走到渲染）；
- `RendererInvoker::invoke` 直接渲染一个值；
- 它们**不执行任何 Hook**，用于旁路 / 复用，不是流程控制；
- 它们**只能由注入系统创建**，手动构造或越界 clone 后调用会 panic。

一句话：调用器是"绕过调度、手动复用一段 Chain / Renderer"的专用资源。

## 你可能还疑惑的点

### 调用器和 `.to_render()` 有什么区别？

`.to_render()` 是"把接力棒交给框架"，框架会正常调度并触发 Hook；
调用器是"我自己来跑这段"，跳过调度和 Hook。前者是常规流程，后者是刻意旁路。

### `invoke_once` 和 `invoke_to_last` 返回值看起来一样，怎么选？

`invoke_once` 只执行**当前类型对应的一步**，后续还要你自己根据返回值继续；
`invoke_to_last` 会自动把整条链走到"路由到 Renderer / 走不动"为止。
想精细控制每一步就用前者，想省事走完整段就用后者。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
