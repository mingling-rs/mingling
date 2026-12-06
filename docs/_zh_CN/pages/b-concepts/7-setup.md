<h1 align="center">Setup - 插件、构建</h1>
<p align="center">
    把初始化逻辑打包成可插拔组件
</p>

主流程和幕后机制都讲完了，从这一页开始看三类扩展点：
Setup 管初始化，Hook 管运行时机，Resource 管全局状态。

Mingling 把“如何初始化程序”也做成了可组合的单元，这就是 **Setup**。

你可以把一组相关的初始化逻辑（注册资源、设置输出、添加 Hook……）打包进一个 Setup，
然后在 `main` 里通过 `program.with_setup(...)` 按需启用。

## `ProgramSetup` trait

一个 Setup 本质上是实现了 `ProgramSetup<C>` 的类型：

```rust
use mingling::Program;
use mingling::ProgramCollect;

pub trait ProgramSetup<C>
where
    C: ProgramCollect<Enum = C>,
{
    fn setup(self, program: &mut Program<C>);
}
```

它会在 `with_setup` 被调用时执行一次，拿到 `&mut Program` 去做各种初始化。

## 使用内置 Setup

Mingling 自带了不少 Setup，例如：

| Setup | 作用 |
| ---- | ---- |
| `BasicProgramSetup` | 启用 `--help` / `-h`、`--quiet` 等基础 Flag |
| `ExitCodeSetup` | 启用 `ResExitCode` 退出码控制 |
| `DefaultSetup` | 一组常用的默认装配 |
| `StructuralRendererSetup` | 启用结构化输出（`structural_renderer` 特性） |
| `StandardInputArgsSetup` | 从标准输入读取参数 |
| `picker::BasicProgramSetup` | `picker` 特性下的基础 Setup |

```rust
use mingling::prelude::*;
use mingling::setup::ExitCodeSetup;
use mingling::res::ResExitCode;

dispatcher!("hello", EntryHello);

#[derive(Grouped, Wrap)]
pub struct ResultHello(String);

fn main() {
    let mut program = ThisProgram::new();

    // 启用退出码控制
    program.with_setup(ExitCodeSetup);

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
fn render_hello(result: ResultHello, ec: &mut ResExitCode) -> String {
    if result.0.is_empty() {
        ec.exit_code = 1;
        "No name\n".to_string()
    } else {
        format!("Hello, {}!\n", result.0)
    }
}

gen_program!();
```

## 自定义 Setup

当你有一组“总是一起出现”的初始化逻辑时，可以封装成自定义 Setup。

最方便的方式是 `#[program_setup]`，它把一个函数变成 Setup 结构体：

```rust
use mingling::{Program, macros::program_setup, prelude::*};

#[derive(Default, Clone)]
pub struct ResAppName {
    pub name: String,
}

#[derive(Default, Clone)]
pub struct ResAppVersion {
    pub version: String,
}

// 这个函数会被转换成名为 CustomSetup 的 Setup 类型
#[program_setup]
fn custom_setup(program: &mut Program<ThisProgram>) {
    program.with_resource(ResAppName {
        name: "mingling".to_string(),
    });
    program.with_resource(ResAppVersion {
        version: "0.5.0".to_string(),
    });
}

dispatcher!("app", EntryApp);

#[derive(Grouped, Wrap)]
pub struct ResultApp(String);

fn main() {
    let mut program = ThisProgram::new();

    // 使用自定义 Setup
    program.with_setup(CustomSetup);

    program.exec_and_exit();
}

#[chain]
fn handle_app(_args: EntryApp, app: &ResAppName, version: &ResAppVersion) -> Next {
    ResultApp(format!("{} v{}", app.name, version.version)).to_render()
}

#[renderer]
fn render_app(result: ResultApp) -> String {
    format!("{}\n", result.0)
}

gen_program!();
```

> [!Tip]
> `#[program_setup]` 的函数名会决定生成的 Setup 类型名。
> 例如 `fn custom_setup(...)` 会生成 `CustomSetup`。

## 手动实现 `ProgramSetup`

如果你不想用宏，也可以手动实现 trait：

```rust
use mingling::{
    Program, ProgramCollect,
    setup::ProgramSetup,
};

#[derive(Default, Clone)]
pub struct ResGreeting {
    pub text: String,
}

pub struct GreetingSetup;

impl ProgramSetup<ThisProgram> for GreetingSetup {
    fn setup(self, program: &mut Program<ThisProgram>) {
        program.with_resource(ResGreeting {
            text: "Hello".to_string(),
        });
    }
}

// 为了让这个独立例子能编译，这里补一个最小的程序骨架
use mingling::prelude::*;

dispatcher!("hi", EntryHi);

#[derive(Grouped, Wrap)]
pub struct ResultHi(String);

fn main() {
    let mut program = ThisProgram::new();
    program.with_setup(GreetingSetup);
    program.exec_and_exit();
}

#[chain]
fn handle_hi(_args: EntryHi, greeting: &ResGreeting) -> Next {
    ResultHi(greeting.text.clone()).to_render()
}

#[renderer]
fn render_hi(result: ResultHi) -> String {
    format!("{}!\n", result.0)
}

gen_program!();
```

## Setup 的定位

可以把 Setup 理解成“可插拔的构建步骤”：

- 它封装的是 **副作用初始化**（注册资源、设置 Flag、挂 Hook 等）；
- 它让功能可以按特性组合；
- 它让 `main` 保持干净，只负责“装配”。

---

## 小结

- Setup 是程序初始化阶段的插件单元；
- 使用 `program.with_setup(...)` 启用；
- `#[program_setup]` 可以把普通函数快速变成 Setup；
- 内置 Setup 覆盖了帮助、退出码、结构化渲染等常见能力。

一句话：Setup 不改业务，只改程序“出生”时的状态。
