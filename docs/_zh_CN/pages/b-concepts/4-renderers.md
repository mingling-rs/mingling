<h1 align="center">Renderer &amp; Help - 渲染器与帮助</h1>
<p align="center">
    把结果和帮助，变成用户能看到的输出
</p>

在 Mingling 的哲学里，**副作用要尽量隔离**。命令和 Chain 负责“算出结果”，
而“把结果展示给用户”这件事，交给 **Renderer（渲染器）**。

## 一个 Renderer 的本质

Renderer 的底层 trait 很简单：

```rust
use mingling::RenderResult;

pub trait Renderer {
    type Previous;

    fn render(p: Self::Previous) -> RenderResult;
}
```

它接收一个具体类型，返回一个 `RenderResult`。

## 用 `#[renderer]` 声明

日常开发用 `#[renderer]` 即可。它会把一个普通函数变成 Renderer 并注册进程序：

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

// 接收 ResultGreet，渲染成输出
#[renderer]
fn render_greet(result: ResultGreet) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Hello, {}!", result.0).ok();
    render_result
}

gen_program!();
```

## 返回 `RenderResult` 还是 `String`？

`#[renderer]` 支持多种返回类型：

- 返回 `RenderResult`：最灵活，可以同时控制 stdout / stderr、退出码等；
- 返回任何能 `Into<RenderResult>` 的类型（`String`、`&str`、`()`、整数退出码等）：框架会自动转换。

简单场景可以直接返回 `String`：

```rust
use mingling::prelude::*;

#[derive(Grouped, Wrap)]
pub struct ResultGreet(String);

#[renderer]
pub fn render_greet(result: ResultGreet) -> String {
    format!("Hello, {}!\n", result.0)
}

dispatcher!("greet", EntryGreet);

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

gen_program!();
```

## 使用 `RenderResult` 缓冲输出

`RenderResult` 默认是 **缓冲** 的：内容先写进缓冲区，最后统一输出。
这让框架可以在输出前做统一控制（例如 `--quiet`）。

配合 `std::io::Write` 的 `writeln!` 很方便：

```rust
use mingling::prelude::*;
use std::io::Write;

#[derive(Grouped)]
pub struct ResultInfo {
    pub name: String,
    pub age: i32,
}

#[renderer]
pub fn render_info(result: ResultInfo) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Name: {}", result.name).ok();
    writeln!(render_result, "Age: {}", result.age).ok();
    render_result
}

dispatcher!("info", EntryInfo);

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[chain]
fn handle_info(args: EntryInfo) -> Next {
    let name = args.0.first().cloned().unwrap_or_default();
    ResultInfo { name, age: 20 }.to_render()
}

gen_program!();
```

## `#[renderer(buffer)]` 与 `r_println!`

如果你更喜欢“像写普通打印一样”写渲染函数，可以使用 `buffer` 扩展 + `r_println!`：

```rust
use mingling::{macros::buffer, prelude::*};

#[derive(Grouped, Wrap)]
pub struct ResultHello(String);

#[renderer(buffer)]
pub fn render_hello(result: ResultHello) {
    r_println!("Hello, {}!", *result);
}

dispatcher!("hello", EntryHello);

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    ResultHello(args.0.first().cloned().unwrap_or_else(|| "World".to_string())).to_render()
}

gen_program!();
```

## 资源注入

Renderer 也支持资源注入。第一个参数是待渲染类型，后续参数可以是 `&T` / `&mut T`：

```rust
use mingling::prelude::*;
use std::io::Write;

#[derive(Default, Clone)]
pub struct ResPrefix {
    pub prefix: String,
}

#[derive(Grouped, Wrap)]
pub struct ResultName(String);

dispatcher!("name", EntryName);

fn main() {
    let mut program = ThisProgram::new();
    program.with_resource(ResPrefix {
        prefix: "Hello".to_string(),
    });
    program.exec_and_exit();
}

#[chain]
fn handle_name(args: EntryName) -> Next {
    ResultName(args.0.first().cloned().unwrap_or_default()).to_render()
}

#[renderer]
fn render_name(result: ResultName, prefix: &ResPrefix) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "{}, {}!", prefix.prefix, result.0).ok();
    render_result
}

gen_program!();
```

## 内置的回退 Renderer

`gen_program!()` 会生成几个内置的“兜底”类型，你也可以为它们提供 Renderer：

- `EntryFallback`：没有匹配到任何 Dispatcher 时触发；
- `ErrorRendererNotFound`：没有找到能处理某个类型的 Renderer 时触发；
- `ResultEmpty`：Chain 主动表示“没有输出”时触发（由 `empty_result!()` 产生）。

```rust
use mingling::prelude::*;
use std::io::Write;

dispatcher!("ok", EntryOk);

#[derive(Grouped)]
pub struct ResultOk;

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[renderer]
fn render_ok(_: ResultOk) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "ok").ok();
    render_result
}

#[renderer]
fn render_fallback(args: EntryFallback) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "unknown command: {}", args.join(" ")).ok();
    render_result
}

#[chain]
fn handle_ok(_: EntryOk) -> Next {
    ResultOk.to_render()
}

gen_program!();
```

Renderer 讲完了，那 `my-cli greet --help` 这种输出，算不算 Renderer？

算，只不过它渲染的是**入口类型**。Mingling 把这类特殊渲染单独命名为 **Help**。

## Help - 帮助

**Help 和 Renderer 是同一层的概念**：两者都消费一个类型、产出 `RenderResult`，
区别只在于：

- Renderer 处理的是任意 `Grouped` 类型，由 Chain 通过 `to_render()` 路由过来；
- Help 处理的是**入口类型**，由 `Dispatcher` 在“帮助模式”下直接路由过来。

因此，把 Help 理解成“入口类型的专用 Renderer”会很容易记住。

### Help 的触发时机

Help 不会进入普通的 Chain / Renderer 流程。它的路由由 `Program` 的
`user_context.help` 控制；当它被置为 `true` 时，Dispatcher 匹配到的 Entry
会被直接送给对应的 Help 函数：

```mermaid
flowchart TD
    A["用户输入: greet --help"] --> B["Dispatcher<br/>匹配到 EntryGreet"]
    B --> C{"user_context.help?"}
    C -- 是 --> D["#[help]<br/>fn help_greet(EntryGreet)"]
    C -- 否 --> E["正常 Chain / Renderer 流程"]
    D --> F[RenderResult]
```

`user_context.help` 通常由内置 Setup 打开：`BasicProgramSetup` 就会帮你注册好
`-h` / `--help`。

### 用 `#[help]` 声明

`#[help]` 把一个普通函数注册为该 Entry 的帮助渲染器。函数参数是 Entry，
返回值可以是 `RenderResult` 或 `String`：

```rust
use mingling::{macros::help, prelude::*, setup::BasicProgramSetup};
use std::io::Write;

dispatcher!("greet", EntryGreet);

// EntryGreet 的 Help
#[help]
fn help_greet(_prev: EntryGreet) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Usage: greet <NAME>").ok();
    render_result
}

fn main() {
    let mut program = ThisProgram::new();

    // 启用 --help / -h
    program.with_setup(BasicProgramSetup);

    program.exec_and_exit();
}
```

有了它之后：

```bash,simulation
~# my-cli greet --help
Usage: greet <NAME>
```

### Help 也支持资源注入

和 Chain / Renderer 一样，`#[help]` 函数的第一个参数是 Entry，
从第二个参数开始可以注入 `&T` / `&mut T`：

```rust
use mingling::{macros::help, prelude::*};

#[derive(Default, Clone)]
pub struct ResAppName(pub String);

dispatcher!("greet", EntryGreet);

#[help]
fn help_greet(_prev: EntryGreet, app: &ResAppName) -> String {
    format!("{}: greet <NAME>\n", app.0)
}
```

> [!Note]
> `#[help]` 的输出同样会被缓冲进 `RenderResult`，所以 `--quiet` 等输出控制
> 对帮助信息一样生效（前提是 `render_output` 没有被隐藏）。

### 为回退入口提供 Help

除了普通子命令，也可以为 `EntryFallback` 提供帮助，让未知命令有统一的提示：

```rust
use mingling::{macros::help, prelude::*};
use std::io::Write;

dispatcher!("greet", EntryGreet);

#[help]
fn help_fallback(_prev: EntryFallback) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Usage: my-cli <COMMAND>").ok();
    render_result
}
```

---

## 小结

- Renderer 负责“呈现”，把副作用隔离在输出层；
- 用 `#[renderer]` 声明，返回 `RenderResult` 或任何能 `Into<RenderResult>` 的类型；
- 支持缓冲输出、`buffer` + `r_println!`、资源注入；
- 可以为内置的 `EntryFallback` / `ErrorRendererNotFound` 提供兜底渲染；
- **Help 是入口类型的专用 Renderer**：用 `#[help]` 声明，由 `--help` / `user_context.help` 触发，
  同样可以注入资源、同样产出 `RenderResult`。

一句话：Renderer 决定“怎么显示”，Help 决定“`--help` 时显示什么”。
