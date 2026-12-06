<h1 align="center">Types - 类型</h1>
<p align="center">
    理解类型，就理解了 Mingling 的骨架
</p>

在 Mingling 里，程序运行时真正流动的不是“数据”，而是 **类型**。

入口参数是类型，中间状态是类型，最终结果和错误也是类型。调度的本质，就是根据类型
把控制权交给正确的函数。

所以，理解 Mingling 的类型约定，基本就理解了它的骨架。

## 类型在程序里扮演什么角色？

在一条 Pipeline 中，每一步都会消费一个类型、产出一个新类型：

```mermaid
flowchart LR
    A[EntryGreet] --> B[StateXxx] --> C[ResultGreet]
```

这些类型会通过 `Grouped` 注册进程序，让框架在运行时能够识别它们、并把它们路由到正确的 Chain / Renderer。

## 常见的类型分类

Mingling 社区通常用名字后缀来区分用途，但这只是约定，并非强制：

| 分类 | 常见后缀 | 作用 |
| ---- | ---- | ---- |
| 入口类型 | `Entry*` | 保存某个子命令收到的原始参数 |
| 中间状态 | `State*` | 在多个 Chain 之间传递的临时状态 |
| 成功结果 | `Result*` | 最终要交给 Renderer 渲染的结果 |
| 错误类型 | `Error*` | 表示某种失败分支，交给对应的错误 Renderer |

例如：

```rust
use mingling::prelude::*;
use std::io::Write;

dispatcher!("greet", EntryGreet);

#[derive(Grouped, Wrap)]
pub struct StateGreet(String);   // 中间状态

#[derive(Grouped, Wrap)]
pub struct ResultGreet(String);  // 最终结果

#[derive(Grouped)]
pub struct ErrorNoName;          // 错误分支

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[chain]
fn parse_name(args: EntryGreet) -> Next {
    let Some(name) = args.0.first().cloned() else {
        return ErrorNoName.to_render();
    };
    StateGreet(name).to_chain()
}

#[chain]
fn build_greeting(state: StateGreet) -> Next {
    ResultGreet(format!("Hello, {}!", state.0)).to_render()
}

#[renderer]
fn render_greet(result: ResultGreet) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "{}", result.0).ok();
    render_result
}

#[renderer]
fn render_no_name(_: ErrorNoName) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "No name provided").ok();
    render_result
}

gen_program!();
```

## 让类型被框架识别：`Grouped`

`#[derive(Grouped)]` 是最核心的一步。它会：

1. 为类型实现 `Grouped<ThisProgram>`，提供一个“成员 ID”；
2. 通过 `register_type!` 把类型注册进程序枚举；
3. 自动生成 `Into<AnyOutput>`、`Into<ChainProcess>`、`to_chain()` / `to_render()` 等能力。

所以，凡是需要在 Chain / Renderer 之间流动的类型，几乎都要 `#[derive(Grouped)]`。

```rust
use mingling::prelude::*;

#[derive(Grouped)]
pub struct MyResult {
    pub message: String,
}

fn main() {}
```

## 包装已有类型：`Wrap`

`#[derive(Wrap)]` 负责让你方便地包装一个内部值：

- 生成 `From<Inner> for Self` 和 `From<Self> for Inner`；
- 生成 `Deref` / `DerefMut`，让包装类型可以直接使用内部值的方法。

它经常和 `Grouped` 一起出现：

```rust
use mingling::prelude::*;

#[derive(Grouped, Wrap)]
pub struct ResultName(String);

fn main() {
    let name = ResultName::from("Mingling".to_string());
    // 因为有了 Wrap，可以直接调用 String 的方法
    assert_eq!(name.len(), 8);
}
```

## 外部类型也能用：`import_type!`

如果某个类型来自标准库或第三方 crate，你不想（也无法）给它加 derive，
可以用 `import_type!` 为它生成一个 Mingling 可识别的包装：

```rust
use mingling::macros::import_type;
use mingling::prelude::*;

// 为外部类型生成一个可被 Mingling 识别的类型
import_type!(std::num::ParseIntError);

fn main() {}
```

如果类型名容易冲突，还可以顺便起别名：

```rust
use mingling::macros::import_type;
use mingling::prelude::*;

import_type!(ErrorIo = std::io::Error);

fn main() {}
```

> [!Tip]
> `import_type!` 生成的是新类型包装，不是修改原始类型。
> 在 Chain / Renderer 中，你会直接使用这个包装后的名字（例如 `ParseIntError`、`ErrorIo`）。

## 命名建议

虽然框架不强制，但保持清晰的后缀约定会让项目更容易维护：

- 入口：`EntryGreet`、`EntryRemoteAdd`
- 状态：`StateLoggedIn`、`StateParsed`
- 结果：`ResultName`、`ResultTodoList`
- 错误：`ErrorNoName`、`ErrorNotFound`

---

## 小结

- Mingling 程序本质上是“类型在流动”；
- `Grouped` 让类型进入程序的类型系统；
- `Wrap` 提供方便的包装与解包；
- `import_type!` 让外部类型也能参与其中；
- 清晰的后缀命名能让 Pipeline 一目了然。

一句话：先给“流动的东西”起好名字，后面的 Chain / Renderer 才有迹可循。
