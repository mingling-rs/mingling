<h1 align="center">REPL 模式</h1>
<p align="center">
    让程序常驻，读一行、执行一行
</p>

前面所有的例子，程序都是"启动 → 执行一条命令 → 退出"的一次性模式。
但很多命令行工具（比如 Python、Node.js 的交互式 Shell，或者数据库客户端）需要**长驻进程**：
你敲一行命令，它执行一行，再等你敲下一行。这种模式就是 **REPL**
（Read-Eval-Print Loop，读取-求值-输出 循环）。

Mingling 用 `repl` 特性原生支持它。更重要的是：在 REPL 里，**Resource 才能真正跨命令共享状态**——
这正是一般一次性模式做不到的事。

## 为什么要它？

一次性模式下，每次运行都是一个新进程，资源无法保留（上一页讲过）。REPL 模式把进程"按着不退出"，
于是：

- `cd` 之后，再 `ls` 能看到切换后的目录；
- 一个计数器可以跨命令累加；
- 你不需要为"进入某状态"反复重新启动程序。

## 启用特性

```toml
[dependencies.mingling]
path = "../../mingling"
features = ["repl", "picker"]
```

## 三个内置 Setup 各管一摊

REPL 循环里有三件琐事：读行、打印提示符、输出结果。Mingling 分别用三个 Setup 打包：

| Setup                    | 作用                                    |
| ------------------------ | --------------------------------------- |
| `BasicREPLReadlineSetup` | 从 `stdin` 读一行输入                   |
| `BasicREPLPromptSetup`   | 每次读行前打印提示符                    |
| `BasicREPLOutputSetup`   | Renderer 结束后，把结果 `println!` 出来 |

它们本质上是帮你把 `on_repl_*` 系列 Hook 配好了，你不必手写。

### 读行与输出

```rust
use mingling::setup::{BasicREPLOutputSetup, BasicREPLReadlineSetup};

fn main() {
    let mut program = ThisProgram::new();
    program.with_setup(BasicREPLReadlineSetup); // 读一行
    program.with_setup(BasicREPLOutputSetup);   // 输出结果
    program.exec_repl();
}
```

### 自定义提示符

`BasicREPLPromptSetup` 支持两种用法：

- `::simple("> ")`：静态字符串提示符；
- `::func(|| -> String { ... })`：每次读行前动态计算提示符。

动态提示符很常见——比如像真实 Shell 一样，把当前目录显示在 `>` 前面：

```rust
use mingling::{
    prelude::*,
    setup::BasicREPLPromptSetup,
    this,
};

// 存放当前目录的资源
#[derive(Clone)]
struct ResCurrentDir {
    dir: std::path::PathBuf,
}

fn main() {
    let mut program = ThisProgram::new();

    program.with_setup(BasicREPLPromptSetup::func(|| {
        // 在提示符闭包里拿到资源
        let res = this::<ThisProgram>().res::<ResCurrentDir>().unwrap();
        format!("{}> ", res.dir.display())
    }));

    program.exec_repl();
}
```

> [!NOTE]
> `this::<ThisProgram>()` 用来在非注入上下文中访问全局的 `Program`，
> 从而读取已注册的资源。它来自 `mingling::this`。

## 启动循环：`exec_repl()`

和一次性模式的 `exec_and_exit()` 不同，REPL 用 `exec_repl()`：

```rust
fn main() {
    let mut program = ThisProgram::new();
    // 长驻循环，而不是执行一次就退出
    program.exec_repl();
}
```

`exec_repl()` 内部会：

1. 自动注册一个 `ResREPL` 资源；
2. 触发 `on_repl_begin`；
3. 进入无限循环，直到你设置退出标志。

## 欢迎语：`on_repl_begin` Hook

REPL 开始前想打印一句欢迎语？用 `on_repl_begin`：

```rust
use mingling::{hook::ProgramHook, prelude::*};

fn main() {
    let mut program = ThisProgram::new();
    program.with_hook(ProgramHook::empty().on_repl_begin(|_| {
        println!("Welcome!");
    }));
    program.exec_repl();
}
```

## 退出循环：`ResREPL`

REPL 什么时候结束？由内置资源 `ResREPL` 控制。它只有一个字段：

```rust
// mingling::res::ResREPL
pub struct ResREPL {
    pub exit: bool, // 置为 true 后，当前循环结束即退出
}
```

`exec_repl()` 已经帮你注册好了它，所以在任何 Chain 里都可以直接注入 `&mut ResREPL`
来"喊停"循环：

```rust
use mingling::res::ResREPL;

#[chain]
fn handle_exit(_prev: EntryExit, repl: &mut ResREPL) {
    repl.exit = true; // 本轮结束后退出 REPL
}
```

## 完整示例：一个迷你 Shell

把 `cd` / `ls` / `exit` 串起来，就能做一个带状态的小 Shell。
下面这个例子基本就是官方 `example-repl-basic` 的完整版：

```rust
use mingling::{
    hook::ProgramHook,
    prelude::*,
    res::ResREPL,
    setup::{BasicREPLOutputSetup, BasicREPLPromptSetup, BasicREPLReadlineSetup},
    this,
};
use std::io::Write;
use std::{env::current_dir, path::PathBuf};

// 资源：存放当前目录，跨命令共享
#[derive(Clone)]
struct ResCurrentDir {
    dir: PathBuf,
}

impl Default for ResCurrentDir {
    fn default() -> Self {
        Self { dir: current_dir().unwrap() }
    }
}

fn main() {
    let mut program = ThisProgram::new();

    // 注册资源
    program.with_resource(ResCurrentDir::default());

    // 三个内置 Setup
    program.with_setup(BasicREPLReadlineSetup);  // 读行
    program.with_setup(BasicREPLOutputSetup);    // 输出
    program.with_setup(BasicREPLPromptSetup::func(|| {
        // 动态提示符：显示当前目录
        let res = this::<ThisProgram>().res::<ResCurrentDir>().unwrap();
        let dir_str: String = res.dir.to_string_lossy().into();
        format!("{}> ", dir_str
            .replace(&['/', '\\'][..], ">")
            .trim_start_matches('>')
            .trim_end_matches('>'))
    }));

    // 欢迎语
    program.with_hook(ProgramHook::empty().on_repl_begin(|_| {
        println!("Welcome!");
    }));

    // 启动 REPL 循环
    program.exec_repl();
}

// 错误路由类型
#[derive(Grouped, Wrap)]
pub struct ErrorDirectoryNotExist(PathBuf);

// 命令：cd / ls / exit
dispatcher!("cd", EntryCd);
dispatcher!("ls", EntryLs);
dispatcher!("exit", EntryExit);

// cd 的执行阶段数据
#[derive(Grouped, Wrap)]
pub struct StateChangeDirectory(String);

// ls 的渲染阶段数据
#[derive(Grouped, Wrap)]
pub struct ResultList(Vec<String>);

// 解析 cd 的参数
#[chain]
fn parse_cd_args(prev: EntryCd) -> Next {
    let join = prev.pick_or_default(arg![String]).unwrap();
    StateChangeDirectory(join).into()
}

// 真正切换目录
#[chain]
fn handle_cd(prev: StateChangeDirectory, current_dir: &mut ResCurrentDir) -> Next {
    use just_fmt::fmt_path::fmt_path;

    let join = prev.0;
    let new_dir = fmt_path(current_dir.dir.join(join)).unwrap_or_default();

    // 路径不存在时走错误分支
    if !new_dir.exists() {
        return ErrorDirectoryNotExist(new_dir).to_render();
    }

    current_dir.dir = new_dir;
    empty_result!()
}

// 列出目录内容
#[chain]
fn handle_ls(_prev: EntryLs, current_dir: &ResCurrentDir) -> Next {
    let dir = &current_dir.dir;
    let entries: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flat_map(|rd| rd.filter_map(std::result::Result::ok))
        .map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                format!("{name}/")
            } else {
                name
            }
        })
        .collect();

    ResultList(entries).to_render()
}

#[renderer]
fn render_list(list: ResultList) -> RenderResult {
    let mut render_result = RenderResult::new();
    for item in list.0 {
        writeln!(render_result, "{}", item).ok();
    }
    render_result
}

// 退出命令：设置 ResREPL.exit
#[chain]
fn handle_exit(_prev: EntryExit, repl: &mut ResREPL) {
    repl.exit = true;
}

// 目录不存在时的渲染
#[renderer]
fn render_error_directory_not_exist(err: ErrorDirectoryNotExist) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Directory not found: {}", err.0.display()).ok();
    render_result
}

// 命令不存在时的兜底渲染
#[renderer]
fn dispatcher_not_found(prev: EntryFallback) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Command not found: \"{}\"", prev.join(", ")).ok();
    render_result
}

gen_program!();
```

> [!NOTE]
> 示例里的 `just_fmt` 是外部路径格式化 crate（`just_fmt = "0.1.2"`）。
> 你也可以换成 `std::path` 的原生方法，这里只是官方示例用它来处理 `..` / `.` 等路径片段。

运行起来大致是这样：

```bash,simulation
~# my-cli
Welcome!
home> cd /
/> ls
home/
usr/
etc/
/> exit
```

注意关键点：`cd /` 之后，`ResCurrentDir` 被更新了，于是下一次提示符变成了 `/`，
`ls` 列出的也是根目录的内容。**这就是 Resource 在 REPL 下跨命令共享状态的意义。**

## REPL 循环是怎么转起来的？

```mermaid
flowchart TD
    A["exec_repl()"] --> B["自动注册 ResREPL"]
    B --> C["on_repl_begin<br/>打印欢迎语"]
    C --> D["pre_readline<br/>打印提示符"]
    D --> E["readline<br/>读一行输入"]
    E --> F["拆分为参数"]
    F --> G["执行一次 Pipeline"]
    G --> H["on_repl_receive_result<br/>输出结果"]
    H --> I{"ResREPL.exit == true?"}
    I -- 否 --> D
    I -- 是 --> J["repl_exit，退出循环"]
```

`BasicREPLReadlineSetup` / `BasicREPLPromptSetup` / `BasicREPLOutputSetup` 分别对应图里的
"读行"、"打印提示符"、"输出结果"三环；而 `exec_repl()` 负责外面这个循环的骨架。

---

## 小结

- `repl` 特性开启 REPL 模式；
- `program.exec_repl()` 启动长驻循环，而不是 `exec_and_exit()` 那样跑一次就退；
- `BasicREPLReadlineSetup` 读行、`BasicREPLOutputSetup` 输出、`BasicREPLPromptSetup` 控制提示符；
- `ResREPL.exit = true` 结束循环；
- `on_repl_begin` 用来打印欢迎语等开场动作；
- **在 REPL 下，Resource 才能在多次命令之间持续共享状态**。

一句话：REPL 让程序"住下来"，Resource 才有机会记住"刚才发生了什么"。

## 你可能还疑惑的点

### 为什么普通 CLI 下 Resource 不能跨命令共享？

因为普通模式每次运行都是新进程，进程退出后内存里的资源就没了。REPL 把所有命令都放在
同一个进程里反复执行，资源自然就留下来了。

### 我能自定义"怎么读行"吗？

可以。`on_repl_readline` Hook 允许你替换默认的 `stdin::read_line`（`BasicREPLReadlineSetup`
就是用它实现的），你可以换成带历史记录、自动补全的 `rustyline` 等库。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
