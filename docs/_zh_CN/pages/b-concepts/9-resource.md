<h1 align="center">Resource - 资源</h1>
<p align="center">
    按类型存放的进程级全局状态
</p>

Hook 管“时机”，Resource 管“状态”。它俩经常一起出现。

Mingling 希望把副作用隔离在框架可控的地方。对于“全局状态”这类东西，
它提供了一个统一的容器：**Resource（资源）**。

## 什么是资源？

资源可以理解为“按类型存储的进程级全局单例”：

- 同一个类型在同一时刻只有一个实例；
- 通过 `program.with_resource(...)` 注册；
- 在 Chain / Renderer / Help 等函数中通过 `&T` 或 `&mut T` 自动注入。

资源类型只需要满足 `Default + Clone`（以及 `Send + Sync + 'static`）。

## 定义与注册

```rust
use mingling::prelude::*;

#[derive(Default, Clone)]
pub struct ResGreeting {
    pub prefix: String,
}

dispatcher!("hello", EntryHello);

#[derive(Grouped, Wrap)]
pub struct ResultHello(String);

fn main() {
    let mut program = ThisProgram::new();

    // 注册全局资源
    program.with_resource(ResGreeting {
        prefix: "Hello".to_string(),
    });

    program.exec_and_exit();
}

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    let name = args
        .0
        .first()
        .cloned()
        .unwrap_or_else(|| "World".to_string());
    ResultHello(name).to_render()
}

#[renderer]
fn render_hello(result: ResultHello, greeting: &ResGreeting) -> String {
    format!("{}, {}!\n", greeting.prefix, result.0)
}

gen_program!();
```

## 在 Chain 中注入

Chain 的第一个参数是“上一个类型”，从第二个参数开始就可以注入资源。

只读用 `&T`，需要修改用 `&mut T`：

```rust
use mingling::prelude::*;

#[derive(Default, Clone)]
pub struct ResCount {
    pub count: u32,
}

dispatcher!("count", EntryCount);

#[derive(Grouped, Wrap)]
pub struct ResultCount(u32);

fn main() {
    let mut program = ThisProgram::new();
    program.with_resource(ResCount { count: 0 });
    program.exec_and_exit();
}

#[chain]
fn count_up(_args: EntryCount, counter: &mut ResCount) -> Next {
    counter.count += 1;
    ResultCount(counter.count).to_render()
}

#[renderer]
fn render_count(result: ResultCount) -> String {
    format!("Count: {}\n", result.0)
}

gen_program!();
```

## 在 Renderer 中注入

Renderer 同样可以读取资源，用来决定如何呈现：

```rust
use mingling::prelude::*;
use std::io::Write;

#[derive(Default, Clone)]
pub struct ResStyle {
    pub emoji: String,
}

#[derive(Grouped, Wrap)]
pub struct ResultDone(String);

dispatcher!("done", EntryDone);

fn main() {
    let mut program = ThisProgram::new();
    program.with_resource(ResStyle {
        emoji: "🎉".to_string(),
    });
    program.exec_and_exit();
}

#[chain]
fn handle_done(args: EntryDone) -> Next {
    ResultDone(args.0.first().cloned().unwrap_or_default()).to_render()
}

#[renderer]
fn render_done(result: ResultDone, style: &ResStyle) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "{} {}", style.emoji, result.0).ok();
    render_result
}

gen_program!();
```

## 内置资源：`ResExitCode`

Mingling 自己也用资源实现了一些能力。最典型的是 `ResExitCode`，
配合 `ExitCodeSetup` 可以控制程序退出码：

```rust
use mingling::prelude::*;
use mingling::res::ResExitCode;
use mingling::setup::ExitCodeSetup;

dispatcher!("hello", EntryHello);

#[derive(Grouped, Wrap)]
pub struct ResultHello(String);

fn main() {
    let mut program = ThisProgram::new();
    program.with_setup(ExitCodeSetup);
    program.exec_and_exit();
}

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    ResultHello(args.0.first().cloned().unwrap_or_default()).to_render()
}

#[renderer]
fn render_hello(result: ResultHello, ec: &mut ResExitCode) -> String {
    if result.0.is_empty() {
        ec.exit_code = 1;
        "No name provided\n".to_string()
    } else {
        format!("Hello, {}!\n", result.0)
    }
}

gen_program!();
```

## 懒加载资源：`LazyRes`

如果某个资源初始化很重，可以用 `LazyRes<T>` 延迟到第一次真正访问时才初始化：

```rust
use mingling::{LazyInit, LazyRes, prelude::*};

#[derive(Default, Clone)]
pub struct ResLargeData {
    pub initialized: bool,
}

fn init_large_data() -> ResLargeData {
    // 这里假装做了很重的初始化
    ResLargeData {
        initialized: true,
    }
}

dispatcher!("show", EntryShow);

#[derive(Grouped, Wrap)]
pub struct ResultState(bool);

fn main() {
    let mut program = ThisProgram::new();

    // 注册一个 LazyRes，初始化函数不会立刻执行
    program.with_resource(ResLargeData::lazy_init(init_large_data));

    program.exec_and_exit();
}

#[renderer]
fn render_show(_args: EntryShow, data: &mut LazyRes<ResLargeData>) -> String {
    let data = data.get_ref();
    format!("initialized: {}\n", data.initialized)
}

gen_program!();
```

## 生命周期与作用范围

需要注意：

- 普通 CLI 的每次运行都是一个新进程，资源不会跨进程保留；
- 资源管理的是 **单次进程内** 的全局状态；
- 在 REPL / 长驻进程中，资源才能真正在多次命令之间持续共享。

所以 Resource 的定位更偏向“框架托管的全局状态”，而不是“让两次独立运行互相记住”。

---

## 小结

- Resource 是按类型存储的进程级全局状态；
- 用 `with_resource` 注册，通过 `&T` / `&mut T` 注入；
- Chain、Renderer、Help 都能注入资源；
- `LazyRes` 支持懒初始化；
- `ResExitCode` 是内置资源的一个典型例子。

一句话：Resource 就是按类型存取的进程级全局变量。
