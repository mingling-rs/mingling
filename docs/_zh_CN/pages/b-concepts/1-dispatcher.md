<h1 align="center">Dispatcher - 分发器</h1>
<p align="center">
    决定一段输入交给哪个入口类型
</p>

当用户输入一段命令行参数时，Mingling 需要知道一件事情：

> 这段用户输入需要哪个子命令处理？

**Dispatcher（分发器）** 就是用来声明 **命令节点** 和 **入口类型** 的关系的。

## 这组文章怎么读

如果你是第一次接触 Mingling，可以把这个系列想成“一条命令的一生”：

```mermaid
flowchart LR
    A[Dispatcher<br/>从哪进来] --> B[Chain<br/>怎么处理]
    B --> C[Renderer / Help<br/>怎么输出]
    C --> D[Pipeline &amp; ProgramCollect<br/>谁在调度]
    D --> E[Setup / Hook / Resource<br/>怎么扩展]
```

- **主流程**：Dispatcher → Types → Chain → Error Handling → Renderer & Help → Pipeline；
- **幕后机制**：ProgramCollect 把前面这些东西组装成程序；
- **扩展能力**：Setup、Hook、Resource 三步曲；
- **收尾**：Testing 教你怎么给这些函数写测试，Program 把视角拉回程序本身。

Mingling 把这些可以被程序注册的东西统称为**资产（asset）**：Dispatcher、Chain、
Renderer、Help、Metadata 都是资产。

不需要一口气读完。记住这张图，遇到不确定的概念再回来查即可。

## 命令节点

命令路径中的 `.` 表示层级。例如：

```rust
dispatcher!("remote.add",    EntryRemoteAdd);
dispatcher!("remote.remove", EntryRemoteRemove);
```

在命令行中，它们会分别对应：

```text
my-cli remote add ...
my-cli remote remove ...
```

## 入口类型

Mingling 的所有行为都通过类型来声明、绑定和执行，**入口类型** 则是 Mingling 中较为
特殊的类型：它记录 **裁切掉二进制名称、子命令名称后** 的剩余参数。

生成的入口类型结构体格式如下：

```rust
#[derive(Grouped, Wrap, Default)]
pub struct EntryGreet(pub Vec<String>); // `.0` 位置记录剩余参数
```

回到之前的 `greet` 命令，如下部分都会被裁切：

```text
~# my-cli greet --name Alice --age=21 --verbose
   ~~~~~~ ~~~~~                       ~~~~~~~~~
   |      |                           |
   |      |                           全局标识
   |      子命令名
   命令名
```

而剩下的部分，将会进入 `EntryGreet` 的 `Vec<String>`

```rust
@@@ fn main() {
let args = /* EntryGreet.0 */
@@@    vec!["--name", "Alice", "--age=21"];
let assert = vec!["--name", "Alice", "--age=21"];
assert_eq!(args, assert);
@@@ }
```

## 示例：用 `dispatcher!` 声明子命令

最常用的方式是 `dispatcher!` 宏：

```rust
@@@ use mingling::prelude::*;
@@@ use std::io::Write;
// 声明一个名为 `greet` 的子命令
// 它对应的入口类型是 `EntryGreet`
dispatcher!("greet", EntryGreet);

@@@ fn main() {
@@@     let program = ThisProgram::new();
@@@     program.exec_and_exit();
@@@ }
#[derive(Grouped, Wrap)]
pub struct ResultName(String);

#[chain]
fn handle_greet(args: EntryGreet) -> Next {
    let name: ResultName = args
        .0
        .first()
        .cloned()
        .unwrap_or_else(|| "World".to_string())
        .into();
    name.into()
}

#[renderer]
fn render_name(name: ResultName) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Hello, {}!", *name).ok();
    render_result
}
```

## 隐式语法

`dispatcher!` 的完整语法允许你显式指定入口类型：

```rust
// 显式指定入口类型
dispatcher!("remote.add", EntryRemoteAdd);
```

而简写形式会根据命令路径自动推导入口类型名：

```rust
// remote.add -> EntryRemoteAdd
dispatcher!("remote.add");
```

> [!Note]
> Dispatcher 结构体由框架在编译期自动生成与收集，你只需要关心入口类型。
> 如果你需要稳定地引用某个入口类型，使用 `dispatcher!("cmd", EntryXxx)` 显式指定即可。

## `#[command]`：命令级语法糖

`dispatcher!` 是最底层的声明方式；如果你写的是一段普通的命令逻辑，
更常用的是 **`#[command]`**：它会根据函数自动生成 Entry、Dispatcher 和 Chain。

### 基本用法：它生成了什么

对下面这个函数：

```rust
// Features: ["picker"]
use mingling::prelude::*;

#[derive(Grouped, Wrap)]
pub struct ResultGreeting(String);

#[command]
fn hello_world() -> ResultGreeting {
    ResultGreeting("World".to_string())
}

#[renderer]
fn render_greeting(result: ResultGreeting) -> String {
    format!("Hello, {}\n", *result)
}
```

宏会根据函数名推导并生成三类东西：

| 生成物 | 默认规则 |
| ---- | ---- |
| 命令节点 | 函数名转成点分路径：`hello_world` → `hello.world` |
| 入口类型 | `Entry` + 节点名的 PascalCase：`EntryHelloWorld` |
| Chain | 一个包装函数，把 Entry 转回函数参数，再把返回值转成 `Next` |

所以 `#[command]` 相当于自动写好了 `dispatcher!` + `#[chain]` 的样板代码。

### `node = "..."`：显式指定命令路径

默认路径由函数名推导；如果函数名和想要的命令名不一致，用 `node` 覆盖：

```rust
// Features: ["picker"]
use mingling::prelude::*;

#[derive(Grouped, Wrap)]
pub struct ResultGreeting(String);

// 命令路径变为 greet-someone，入口类型变为 EntryGreetSomeone
#[command(node = "greet-someone")]
fn greet_someone(args: Vec<String>) -> ResultGreeting {
    let name = args.first().cloned().unwrap_or_else(|| "World".to_string());
    ResultGreeting(name)
}

#[renderer]
fn render_greeting(result: ResultGreeting) -> String {
    format!("Hello, {}\n", *result)
}
```

### `entry = EntryXxx`：显式指定入口类型名

自动推导的入口类型名通常够用；需要稳定引用时，可以显式指定：

```rust
// Features: ["picker"]
use mingling::prelude::*;

#[derive(Grouped)]
pub struct ResultGoodbye;

#[command(entry = EntryGoodBye)]
fn goodbye() -> ResultGoodbye {
    ResultGoodbye
}

#[renderer]
fn render_goodbye(_: ResultGoodbye) -> String {
    "Goodbye!\n".to_string()
}
```

### 函数签名规则

`#[command]` 最终要生成一个 `#[chain]` 可用的函数，因此它遵循两条规则：

1. **第一个“非引用”参数是入口参数**：宏会把它的类型替换成 Entry 类型，
   调用时再通过 `Into` 转回你写的类型（常见写法是 `Vec<String>`）。
   如果没有这样的参数，宏会自动插入一个被忽略的 Entry 参数。
2. **其余参数是资源**：可以写 `&T` / `&mut T`，由框架从 Resource 容器注入。

```rust
// Features: ["picker"]
use mingling::prelude::*;

#[derive(Default, Clone)]
pub struct ResPrefix(pub String);

#[derive(Grouped, Wrap)]
pub struct ResultGreeting(String);

// args 是入口参数；prefix 是资源
#[command]
fn greet(args: Vec<String>, prefix: &ResPrefix) -> ResultGreeting {
    let name = args.first().cloned().unwrap_or_else(|| "World".to_string());
    ResultGreeting(format!("{}, {}!", prefix.0, name))
}

#[renderer]
fn render_greeting(result: ResultGreeting) -> String {
    format!("{}\n", *result)
}
```

> [!Tip]
> `#[command]` 适合“一个函数就是一条命令”的常见场景；
> 需要手动控制 Dispatcher / Entry 名称，或想把多个类型绑定到同一条命令时，
> 仍然使用底层的 `dispatcher!`。

## 它和 Pipeline 的关系

Dispatcher 只是整个 Pipeline 的 **入口**。一旦它把参数包装成入口类型，
后续就会进入 Chain（执行链）和 Renderer（渲染器）的调度流程。

如果把 Mingling 程序比作一条流水线：

```mermaid
flowchart LR
    A[用户输入] --> B{Dispatcher 分发}
    B -->|需要帮助| H[Help]
    B -->|匹配到子命令| C[Chain]
    C --> D[Chain]
    D --> E[...]
    E --> F[Renderer]
    H --> G[帮助渲染输出]
```

---

## 小结

- Dispatcher 负责「匹配子命令 → 包装入口类型」；
- `dispatcher!` 是最直接的声明方式；
- `#[command]` 是面向普通函数的高层语法糖；
- 它位于整个 Pipeline 的最前面，是程序调度逻辑的起点。

一句话：Dispatcher 只做一件事——看着输入，把你送进正确的 Entry。
