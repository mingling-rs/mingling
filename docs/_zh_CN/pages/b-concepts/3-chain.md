<h1 align="center">Chain - 执行链</h1>
<p align="center">
    真正干活的最小单元
</p>

上一页说，类型是程序里流动的“东西”。那谁来处理这些“东西”？

答案就是 **Chain（执行链）**——Mingling 里真正“干活”的最小单元。

一个 Chain 接收一个具体类型，处理完之后把结果继续交给调度器：
要么进入下一个 Chain，要么直接进入 Renderer。

## 一个 Chain 的本质

Chain 的底层 trait 长这样：

```rust
use mingling::ChainProcess;

pub trait Chain<G> {
    type Previous;

    fn proc(p: Self::Previous) -> ChainProcess<G>;
}
```

简单说就是：

```mermaid
flowchart TD
    A[输入一个 Previous 类型] --> B[执行你的逻辑]
    B --> C[输出 ChainProcess<br/>路由到下一个 Chain 或 Renderer]
```

## 用 `#[chain]` 声明

日常开发中，你几乎不需要手动实现 trait，而是用 `#[chain]` 把一个普通函数变成 Chain：

```rust
use mingling::prelude::*;
use std::io::Write;

dispatcher!("greet", EntryGreet);

#[derive(Grouped, Wrap)]
pub struct StateName(String);

#[derive(Grouped, Wrap)]
pub struct ResultGreet(String);

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

// 第一个 Chain：把 Entry 变成 State
#[chain]
fn parse_name(args: EntryGreet) -> Next {
    let name = args
        .0
        .first()
        .cloned()
        .unwrap_or_else(|| "World".to_string());
    StateName(name).to_chain()
}

// 第二个 Chain：把 State 变成最终结果
#[chain]
fn build_greeting(state: StateName) -> Next {
    ResultGreet(format!("Hello, {}!", state.0)).to_render()
}

#[renderer]
fn render_greet(result: ResultGreet) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "{}", result.0).ok();
    render_result
}

gen_program!();
```

上面有两个 Chain：

1. `parse_name` 接收 `EntryGreet`，产出 `StateName`，并通过 `to_chain()` 表示“请继续走 Chain”；
2. `build_greeting` 接收 `StateName`，产出 `ResultGreet`，并通过 `to_render()` 表示“请进入 Renderer”。

## 如何决定下一步：`to_chain` / `to_render`

| 方法 | 含义 |
| ---- | ---- |
| `.to_chain()` | 把当前类型交给下一个 Chain 继续处理 |
| `.to_render()` | 把当前类型交给 Renderer，结束 Chain 阶段 |

这两个方法来自 `Routable` trait，凡是 `#[derive(Grouped)]` 的类型都会自动拥有。

## Chain 的返回类型

`#[chain]` 函数通常返回 `Next`，也就是 `ChainProcess<ThisProgram>`。

但你也可以直接返回一个 `Grouped` 类型，宏会自动帮你转换成 `ChainProcess`：

```rust
use mingling::prelude::*;

#[derive(Grouped, Wrap)]
pub struct ResultNumber(i32);

#[chain]
fn compute(prev: EntryCompute) -> ResultNumber {
    // 直接返回 ResultNumber，等价于 ResultNumber(...).to_render()
    ResultNumber(42)
}

dispatcher!("compute", EntryCompute);

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[renderer]
fn render_number(result: ResultNumber) -> String {
    format!("Result: {}\n", *result)
}

gen_program!();
```

## 提前结束：`empty_result!()`

如果某个分支不需要继续处理，也不想输出任何内容，可以用 `empty_result!()` 优雅结束：

```rust
use mingling::prelude::*;

dispatcher!("check", EntryCheck);

#[derive(Grouped)]
pub struct ErrorTooBig;

#[derive(Grouped, Wrap)]
pub struct ResultOk(String);

fn main() {
    let program = ThisProgram::new();
    program.exec_and_exit();
}

#[chain]
fn check(args: EntryCheck) -> Next {
    let Some(value) = args.0.first() else {
        return empty_result!(); // 没有参数，什么都不做
    };

    if value.len() > 10 {
        return ErrorTooBig.to_render();
    }

    ResultOk(value.clone()).to_render()
}

#[renderer]
fn render_ok(result: ResultOk) -> String {
    format!("OK: {}\n", *result)
}

#[renderer]
fn render_too_big(_: ErrorTooBig) -> String {
    "Too big!\n".to_string()
}

gen_program!();
```

## 资源注入

Chain 也支持资源注入。第一个参数是“上一个类型”，从第二个参数开始，
`&T` 表示只读资源，`&mut T` 表示可变资源：

```rust
use mingling::prelude::*;
use std::io::Write;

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
fn render_count(result: ResultCount) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Count: {}", result.0).ok();
    render_result
}

gen_program!();
```

## 错误也是一种分支

在 Mingling 中，错误并不是“向上抛”，而是被建模成一种普通类型，继续走 Pipeline。
先看一个例子：

```rust
@@@ use mingling::prelude::*;
@@@
@@@ dispatcher!("check", EntryCheck);
@@@
@@@ #[derive(Grouped)]
@@@ pub struct ErrorTooBig;
@@@
@@@ #[derive(Grouped, Wrap)]
@@@ pub struct ResultOk(String);
@@@
@@@ #[renderer]
@@@ fn render_ok(result: ResultOk) -> String {
@@@     format!("OK: {}\n", result.0)
@@@ }
@@@
@@@ #[renderer]
@@@ fn render_too_big(_: ErrorTooBig) -> String {
@@@     "Too big!\n".to_string()
@@@ }
@@@
@@@ fn main() {
@@@     let program = ThisProgram::new();
@@@     program.exec_and_exit();
@@@ }
@@@
#[chain]
fn validate(args: EntryCheck) -> Next {
    let Some(value) = args.0.first() else {
        return empty_result!();
    };

    if value.len() > 10 {
        return ErrorTooBig.to_render(); // 错误也是一种分支
    }

    ResultOk(value.clone()).to_render() // 成功时继续
}

gen_program!();
```

这样，Chain 和 Renderer 都保持为普通函数，方便单独测试。

完整的错误处理模型（兜底类型、退出码、测试）见 [Error Handling - 错误处理](pages/b-concepts/3-5-error-handling)。

---

## 小结

- Chain 是 Mingling 的最小执行单元；
- 用 `#[chain]` 声明，用 `Next` 作为返回类型；
- `.to_chain()` 继续执行，`.to_render()` 进入渲染；
- 支持多步串联、提前结束、资源注入；
- 错误也被建模成类型分支，而不是异常传播。

一句话：Chain 就是“吃进一个类型，吐出下一步”的普通函数。
