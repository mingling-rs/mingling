<h1 align="center">ProgramCollect - 程序收集</h1>
<p align="center">
    把所有资产组装成一个程序
</p>

上一页把 Pipeline 称作“总调度表”，这一页看看这张表是怎么被组装出来的。

`gen_program!()` 是 Mingling 的“总装车间”。它会把你在代码里注册的所有东西——
Dispatcher、类型、Chain、Renderer、Help、Metadata——收集起来，生成一个完整的程序类型。

这个“总装”出来的类型通常叫 `ThisProgram`，它实现了 `ProgramCollect`。

## `ProgramCollect` 是什么？

`ProgramCollect` 是一个 trait，可以理解成“整条管线的总调度表”。

它负责回答这些问题：

- 原始参数应该分发给哪个 Dispatcher？
- 某个类型有没有对应的 Chain / Renderer？
- 如何执行 Chain、如何渲染？
- 如何查询某个入口的元数据？

```mermaid
flowchart TD
    A["ProgramCollect<ThisProgram>"] --> B["所有 Dispatcher 节点"]
    A --> C["所有 Chain"]
    A --> D["所有 Renderer"]
    A --> E["Help 调度"]
    A --> F["元数据查询"]
    A --> G["兜底类型<br/>EntryFallback / ErrorRendererNotFound / ResultEmpty"]
```

## `gen_program!()` 生成了什么

简单来说，它会生成：

1. `pub type Next = ChainProcess<ThisProgram>`
2. 程序枚举 `ThisProgram`（每个注册类型对应一个变体）
3. 兜底类型：`EntryFallback`、`ErrorRendererNotFound`、`ResultEmpty`
4. `ProgramCollect` 的实现

所以在你的 crate 里，`ThisProgram` 既是一个枚举，也是一个“程序集合”的入口。

## 一个小例子

下面的程序里，`ResultGreet` 通过 `#[derive(Grouped)]` 被注册进 `ThisProgram`。
`gen_program!()` 会把这个类型变成枚举中的一个变体：

```rust
use mingling::prelude::*;
use std::io::Write;

dispatcher!("greet", EntryGreet);

#[derive(Grouped, Wrap)]
pub struct ResultGreet(String);

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[chain]
fn handle_greet(args: EntryGreet) -> Next {
    let name = args
        .0
        .first()
        .cloned()
        .unwrap_or_else(|| "World".to_string());
    ResultGreet(name).to_render()
}

#[renderer]
fn render_greet(result: ResultGreet) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Hello, {}!", result.0).ok();
    render_result
}

gen_program!();
```

## 查询元数据：`get_metadata`

`ProgramCollect` 还支持编译期注册的元数据查询。用 `#[metadata]` 给某个入口挂上数据，
之后就能通过 `ThisProgram::get_metadata::<T>(variant)` 取回来。

```rust
use mingling::{macros::metadata, prelude::*};
use std::io::Write;

dispatcher!("desc", EntryDesc);

#[derive(Debug, PartialEq, Eq)]
pub struct Description {
    pub text: String,
}

// 给 EntryDesc 挂一份 Description
#[metadata(EntryDesc)]
pub fn desc_meta() -> Description {
    Description {
        text: "show description".to_string(),
    }
}

#[derive(Grouped, Wrap)]
pub struct ResultDesc(String);

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[chain]
fn handle_desc(_args: EntryDesc) -> Next {
    use mingling::ProgramCollect;
    let msg = match ThisProgram::get_metadata::<Description>(ThisProgram::EntryDesc) {
        Some(d) => d.text.clone(),
        None => "no description".to_string(),
    };
    ResultDesc(msg).to_render()
}

#[renderer]
fn render_desc(result: ResultDesc) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "{}", result.0).ok();
    render_result
}

gen_program!();
```

运行：

```bash,simulation
~# my-cli desc
show description
```

## 直接调度：`dispatch_args`

`ProgramCollect` 也暴露了更底层的调度方法。例如 `dispatch_args` 可以直接把一段参数分发给对应 Dispatcher：

```rust
use mingling::prelude::*;
use std::io::Write;

dispatcher!("ping", EntryPing);

#[derive(Grouped)]
pub struct ResultPong;

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[renderer]
fn render_pong(_: ResultPong) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "pong").ok();
    render_result
}

#[chain]
fn handle_ping(_: EntryPing) -> Next {
    ResultPong.to_render()
}

gen_program!();
```

> [!Note]
> 日常开发中你通常不需要直接调用这些底层方法。
> `ThisProgram::new().exec_and_exit()` 已经帮你把整条 Pipeline 跑起来了。
> 理解 `ProgramCollect`，更多是为了知道“框架背后到底在调度什么”。

## 内置的兜底类型

`gen_program!()` 还会生成几个约定俗成的类型：

| 类型 | 触发时机 |
| ---- | ---- |
| `EntryFallback` | 没有匹配到 Dispatcher |
| `ErrorRendererNotFound` | 找不到能处理某类型的 Renderer |
| `ResultEmpty` | Chain 主动表示“没有输出” |

你可以在自己的代码里为它们编写 Renderer 或 Chain，让程序对边界情况更友好。

---

## 小结

- `ProgramCollect` 是整个程序的“总调度表”；
- `gen_program!()` 负责收集并生成它；
- `ThisProgram` 枚举包含所有注册类型；
- 可通过 `get_metadata`、`dispatch_args` 等访问底层能力；
- 日常使用中，`ThisProgram::new().exec_and_exit()` 就足够跑起整个程序。

一句话：`gen_program!()` 把散落的资产焊成一个 `ThisProgram`。
