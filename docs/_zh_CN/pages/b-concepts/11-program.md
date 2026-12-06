<h1 align="center">Program, Flags & Config - 程序与配置</h1>
<p align="center">
    程序运行时的容器、参数与全局配置
</p>

最后一页，我们把镜头从单个概念拉回到程序本身。

前面的概念都在描述“资产”和“管线”，这一页补上最后一层：
**这些资产最终被装进什么对象里运行，以及如何配置这个对象。**

## `ThisProgram` 和 `Program<C>`

这两个名字很容易混淆，但职责完全不同：

| 名字 | 是什么 | 职责 |
| ---- | ---- | ---- |
| `ThisProgram` | `gen_program!()` 生成的一个**枚举** | 收集所有注册类型，是编译期的“类型总表” |
| `Program<C>` | 框架提供的**运行时容器** | 持有参数、资源、Hook、配置，负责调度和输出 |

`ThisProgram` 实现了 `ProgramCollect`；`Program<ThisProgram>` 则是“针对这套类型总表”的运行实例。

日常代码中：

```rust
use mingling::prelude::*;

dispatcher!("hello", EntryHello);

#[derive(Grouped, Wrap)]
pub struct ResultHello(String);

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    let name = args.0.first().cloned().unwrap_or_else(|| "World".to_string());
    ResultHello(name).to_render()
}

#[renderer]
fn render_hello(result: ResultHello) -> String {
    format!("Hello, {}\n", *result)
}

fn main() {
    // `ThisProgram::new()` 实际返回 `Program<ThisProgram>`
    let program = ThisProgram::new();
    program.exec_and_exit();
}
```

## 创建 Program

常用的构造方式：

```rust
@@@ use mingling::prelude::*;
@@@ use mingling::Program;
@@@ dispatcher!("hello", EntryHello);
@@@ fn create_program() {
// 从真实进程参数构造（std::env::args）
let program = ThisProgram::new();

// 从自定义参数构造：第一项是二进制名，会被裁切
let program = Program::<ThisProgram>::new_with_args(["my-cli", "hello", "Alice"]);
@@@ }
```

`new_with_args` 接收 `impl Into<StringVec>`，因此数组、`Vec<String>`、`&[&str]` 都可以。

## 运行 Program

三个常用的执行入口：

| 方法 | 返回值 | 行为 |
| ---- | ---- | ---- |
| `exec()` | `i32` | 执行并返回退出码，由调用方决定是否 `exit` |
| `exec_without_render()` | `Result<RenderResult, ProgramExecuteError>` | 执行但不输出，方便嵌入其他宿主 |
| `exec_and_exit()` | `!` | 执行、输出，然后 `std::process::exit` |

```rust
fn main() {
    // 最常见写法
    ThisProgram::new().exec_and_exit();

    // 如果你需要自己控制退出：
    // let program = ThisProgram::new();
    // let exit_code = program.exec();
    // std::process::exit(exit_code);
}
```

## 读取与替换参数

`Program` 直接持有当前参数，方便在 Setup / Hook 中做全局处理：

```rust
@@@ use mingling::prelude::*;
@@@ use mingling::Program;
@@@ dispatcher!("hello", EntryHello);
fn inspect_args() {
    let mut program = Program::<ThisProgram>::new_with_args(["my-cli", "hello", "Alice"]);

    let args = program.get_args();
    assert_eq!(args.len(), 3);
    assert_eq!(args[1], "hello");

    // 替换整段参数
    let old = program.replace_args(vec!["my-cli".to_string(), "hello".to_string()]);
    assert_eq!(old.len(), 3);
}
```

在任意位置想拿到当前 Program 实例，可以用：

```rust
@@@ use mingling::prelude::*;
@@@ dispatcher!("hello", EntryHello);
fn use_current_program() {
    let program = ThisProgram::this();
    let _ = program.get_args();
}
```

## Flags：从参数中提取全局标志

Mingling 本身不做参数解析，但它提供了全局 flag / argument 的提取能力。
这些 flag 会从参数列表中**被消费掉**，不会进入 Entry。

| 方法 | 用途 |
| ---- | ---- |
| `global_flag(flag, do_fn)` | 注册布尔 flag，存在时执行回调 |
| `global_argument(flag, do_fn)` | 注册带值参数，存在时执行回调 |
| `pick_global_flag(flag)` | 读取布尔 flag，返回 `bool` |
| `pick_global_argument(flag)` | 读取带值参数，返回 `Option<String>` |

`flag` 参数实现了 `Into<Flag>`，因此单个字符串、数组、切片都可以：

```rust
use mingling::prelude::*;

#[derive(Default, Clone)]
pub struct ResVerbose(pub bool);

dispatcher!("hello", EntryHello);

#[derive(Grouped, Wrap)]
pub struct ResultHello(String);

fn main() {
    let mut program = ThisProgram::new();

    // 读取 `-v` / `--verbose`，并从参数列表中移除
    let verbose = program.pick_global_flag(["-v", "--verbose"]);
    program.with_resource(ResVerbose(verbose));

    program.exec_and_exit();
}

#[chain]
fn handle_hello(args: EntryHello, verbose: &ResVerbose) -> Next {
    let mut name = args.0.first().cloned().unwrap_or_else(|| "World".to_string());
    if verbose.0 {
        name.push('!');
    }
    ResultHello(name).to_render()
}

#[renderer]
fn render_hello(result: ResultHello) -> String {
    format!("Hello, {}\n", *result)
}
```

内置 Setup 已经在做同样的事情：

| Setup | 注册的 flag | 效果 |
| ---- | ---- | ---- |
| `HelpFlagSetup` | `-h` / `--help` | `user_context.help = true` |
| `QuietFlagSetup` | `-q` / `--quiet` | 隐藏 render / error 输出 |
| `ConfirmFlagSetup` | `-C` / `--confirm` | 跳过确认、进入非交互模式 |
| `BasicProgramSetup` | 以上全部 | 基础 CLI 行为 |

## 自定义 Setup 中的 flag / argument

如果你希望把 flag 和一组配置封装起来，可以写进 `#[program_setup]`：

```rust
use mingling::{Program, macros::program_setup, prelude::*};
use mingling::config::{RenderOutput, Verbosity};

#[program_setup]
fn app_setup(program: &mut Program<ThisProgram>) {
    // 布尔 flag
    program.global_flag(["-q", "--quiet"], |p| {
        p.stdout_setting.render_output = RenderOutput::Hide;
    });

    // 带值 argument：--style debug
    program.global_argument(["--style"], |p, value| {
        p.stdout_setting.verbosity = match value.as_str() {
            "debug" => Verbosity::Debug,
            "quiet" => Verbosity::Quiet,
            _ => Verbosity::Normal,
        };
    });
}

dispatcher!("hello", EntryHello);

#[derive(Grouped, Wrap)]
pub struct ResultHello(String);

fn main() {
    let mut program = ThisProgram::new();
    program.with_setup(AppSetup);
    program.exec_and_exit();
}

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    ResultHello(args.0.first().cloned().unwrap_or_default()).to_render()
}

#[renderer]
fn render_hello(result: ResultHello) -> String {
    format!("Hello, {}\n", *result)
}
```

## Config：输出与用户上下文

`Program` 上有两个公开的配置结构：

```rust
@@@ use mingling::prelude::*;
@@@ use mingling::config::{ErrorOutput, RenderOutput, Verbosity};
@@@ dispatcher!("hello", EntryHello);
fn configure() {
    let mut program = ThisProgram::new();

    // 控制输出行为
    program.stdout_setting.render_output = RenderOutput::Show;
    program.stdout_setting.error_output = ErrorOutput::Show;
    program.stdout_setting.verbosity = Verbosity::Normal;

    // 控制用户上下文
    program.user_context.help = false;       // 是否处于帮助模式
    program.user_context.run_hook = true;    // 是否运行 Hook
}
```

`ProgramStdoutSetting` 中：

- `error_output` / `render_output`：是否输出错误 / 渲染结果；
- `silence_panic`：是否静默 panic；
- `verbosity` / `color` / `progress`：**约定字段**，框架不强制，供应用统一使用。

`ProgramUserContext` 中：

- `help`：帮助模式，`--help` 打开；
- `run_hook`：是否执行 Hook；
- `confirmation` / `execution` / `interaction` / `yes_assumption`：同样是**约定字段**。

> [!Note]
> 标记为“约定”的字段不会被框架自动读取。它们是为了让不同 Mingling 程序有一致的语义，
> 你可以在 Chain / Renderer / Setup 中自行读取并实现对应行为。

## 小结

- `ThisProgram` 是类型总表，`Program<C>` 是运行时容器；
- 用 `new` / `new_with_args` 构造，用 `exec` / `exec_without_render` / `exec_and_exit` 运行；
- `Program` 持有参数、资源、Hook 和配置；
- 全局 flag / argument 用 `global_*` / `pick_global_*` 提取；
- `ProgramStdoutSetting` 和 `ProgramUserContext` 是集中配置点，注意区分强制字段与约定字段。

一句话：`ThisProgram` 管“有哪些东西”，`Program` 管“怎么跑起来”。
