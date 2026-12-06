<h1 align="center">Error Handling - 错误处理</h1>
<p align="center">
    把失败建模成类型分支，而不是异常传播
</p>

在 Mingling 里，错误不是“被 `?` 向上抛出的异常”，而是 **一种普通的、可以被调度器路由的类型**。

理解这一点之后，Chain / Renderer / 兜底逻辑的分工就变得非常统一：

- Chain 负责判断失败发生在哪里；
- 失败被包装成一个 `Error*` 类型；
- Renderer 负责把这个错误渲染给用户。

## 两层“错误”要分开看

Mingling 中有两条不同的失败路径：

| 层次 | 形态 | 含义 |
| ---- | ---- | ---- |
| 框架层 | `ChainProcess::Err(...)` | 调度失败、找不到 Renderer、内部错误等，会终止 Pipeline |
| 业务层 | `Error*` 类型 | 命令执行中的“失败分支”，继续走 Chain / Renderer |

业务错误走的是**正常 Pipeline**，所以它和成功结果一样，需要 `#[derive(Grouped)]`。

## 定义错误类型

错误类型的命名约定是 `Error*`，通常放在和 `Result*` 相同的位置：

```rust
use mingling::prelude::*;
use std::io::Write;

dispatcher!("hello", EntryHello);

// 不带数据的错误
#[derive(Grouped)]
pub struct ErrorNoName;

// 带数据的错误
#[derive(Grouped, Wrap)]
pub struct ErrorNameTooLong(u16);

// 成功结果
#[derive(Grouped, Wrap)]
pub struct ResultName(String);

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    let Some(name) = args.0.first().cloned() else {
        // 没有参数：把 ErrorNoName 交给 Renderer
        return ErrorNoName.to_render();
    };

    if name.len() > 10 {
        return ErrorNameTooLong(name.len() as u16).to_render();
    }

    ResultName(name).to_render()
}

#[renderer]
fn render_name(name: ResultName) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Hello, {}!", *name).ok();
    render_result
}

#[renderer]
fn render_error_no_name(_: ErrorNoName) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "No name provided").ok();
    render_result
}

#[renderer]
fn render_error_name_too_long(len: ErrorNameTooLong) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Name too long: {} > 10", *len).ok();
    render_result
}
```

> [!Note]
> `to_render()` 的语义是“交给 Renderer”，不是“成功”。成功和错误只是不同的类型，
> 它们都通过 `to_render()` 进入输出阶段。

## 错误也可以继续走 Chain

如果错误需要被进一步加工（例如统一日志、错误码映射、恢复流程），
它也可以先 `to_chain()`，交给下一个 Chain：

```rust
use mingling::prelude::*;

dispatcher!("hello", EntryHello);

#[derive(Grouped)]
pub struct ErrorNoName;

#[derive(Grouped, Wrap)]
pub struct StateError(String);

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    let Some(name) = args.0.first().cloned() else {
        return ErrorNoName.to_chain();
    };
    StateError(name).to_render()
}

#[chain]
fn handle_error(_: ErrorNoName) -> Next {
    StateError("missing name".to_string()).to_render()
}
```

由于 `ErrorNoName` 仍然是 `Grouped` 类型，调度器会像查找普通类型的 Chain 一样找到 `handle_error`。

## 兜底：EntryFallback / ErrorRendererNotFound / ResultEmpty

`gen_program!()` 会生成三个内置兜底类型，用来处理常见边界：

| 类型 | 触发时机 | 建议用途 |
| ---- | ---- | ---- |
| `EntryFallback` | 没有匹配到任何 Dispatcher | 提示“未知命令” |
| `ErrorRendererNotFound` | 有类型但没有对应 Renderer | 提示“缺少渲染器”，便于调试 |
| `ResultEmpty` | 主动表示“没有输出” | 由 `empty_result!()` 产生 |

```rust
use mingling::prelude::*;
use std::io::Write;

dispatcher!("ok", EntryOk);

#[derive(Grouped)]
pub struct ResultOk;

#[chain]
fn handle_ok(_: EntryOk) -> Next {
    ResultOk.to_render()
}

#[renderer]
fn render_ok(_: ResultOk) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "ok").ok();
    render_result
}

// 没有匹配到任何子命令时触发
#[renderer]
fn render_fallback(args: EntryFallback) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "unknown command: {}", args.0.join(" ")).ok();
    render_result
}

// 有类型但没有 Renderer 时触发
#[renderer]
fn render_missing_renderer(err: ErrorRendererNotFound) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "missing renderer for: {}", err.0).ok();
    render_result
}
```

## 提前结束：`empty_result!()`

如果一个分支既不需要继续处理，也不需要输出，可以用 `empty_result!()` 返回 `ResultEmpty`：

```rust
use mingling::prelude::*;

dispatcher!("check", EntryCheck);

#[derive(Grouped)]
pub struct ResultOk;

#[chain]
fn check(args: EntryCheck) -> Next {
    if args.0.is_empty() {
        return empty_result!();
    }
    ResultOk.to_render()
}
```

## 错误与退出码

错误通常意味着非零退出码。可以配合 `ExitCodeSetup` + `ResExitCode` 实现：

```rust
use mingling::prelude::*;
use mingling::res::ResExitCode;
use mingling::setup::ExitCodeSetup;
use std::io::Write;

dispatcher!("hello", EntryHello);

#[derive(Grouped)]
pub struct ErrorNoName;

fn main() {
    let mut program = ThisProgram::new();
    program.with_setup(ExitCodeSetup);
    program.exec_and_exit();
}

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    if args.0.is_empty() {
        return ErrorNoName.to_render();
    }
    ResultOk(args.0[0].clone()).to_render()
}

#[derive(Grouped, Wrap)]
pub struct ResultOk(String);

#[renderer]
fn render_ok(result: ResultOk) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Hello, {}!", result.0).ok();
    render_result
}

#[renderer]
fn render_error(_: ErrorNoName, exit_code: &mut ResExitCode) -> RenderResult {
    exit_code.exit_code = 1;
    let mut render_result = RenderResult::new();
    writeln!(render_result, "No name provided").ok();
    render_result
}
```

## 测试错误分支

因为错误是普通类型、Chain 是普通函数，错误分支很容易单测。
`entry!` 和断言宏的用法见 [Testing - 测试](pages/b-concepts/10-testing)。

---

## 小结

- 业务错误是普通 `Grouped` 类型，不是 `Result::Err`；
- 失败分支同样通过 `to_render()` / `to_chain()` 调度；
- `EntryFallback`、`ErrorRendererNotFound`、`ResultEmpty` 是内置兜底；
- `empty_result!()` 用于“无输出地结束”；
- 退出码由 `ResExitCode` 这类资源配合 Setup 控制。
