<h1 align="center">Hook - 钩子</h1>
<p align="center">
    在生命周期节点上顺带做点事
</p>

Setup 解决“程序启动时做什么”，Hook 解决“程序跑到一半时做什么”。

有时候你需要在 Pipeline 的某些节点“顺便做点事”：打日志、改参数、覆盖退出码、拦截流程……
Mingling 用 **Hook（钩子）** 来支持这类需求。

## Hook 是什么？

Hook 是挂在 `Program` 上的生命周期回调。你可以在这些时机插入自己的逻辑：

```mermaid
flowchart TD
    A[begin] --> B[pre_dispatch<br/>分发前，可以改写参数]
    B --> C[post_dispatch<br/>分发后]
    C --> D[pre_chain<br/>进入 Chain 前]
    D --> E[post_chain<br/>Chain 结束后]
    E --> F[pre_render<br/>进入 Renderer 前]
    F --> G[post_render<br/>渲染后]
    G --> H[finish<br/>程序结束前]
```

## 注册 Hook

通过 `ProgramHook` 的 builder 方法构建，再用 `program.with_hook(...)` 挂到程序上：

```rust
use mingling::{
    hook::{ProgramControlUnit, ProgramHook},
    prelude::*,
};
use std::io::Write;

dispatcher!("greet", EntryGreet);

#[derive(Grouped, Wrap)]
pub struct ResultGreet(String);

fn main() {
    let mut program = ThisProgram::new();

    program.with_hook(
        ProgramHook::<ThisProgram>::empty()
            .on_begin::<_, ()>(|_| println!("[begin]"))
            .on_pre_dispatch(|info| {
                println!("[pre_dispatch] {}", info.arguments.join(" "));
            })
            .on_post_dispatch(|info| {
                println!("[post_dispatch] {}", info.entry);
            })
            .on_pre_chain(|info| {
                println!("[pre_chain] {}", info.input);
            })
            .on_post_chain(|info| {
                println!("[post_chain] {}", info.output.member_id());
            })
            .on_pre_render(|info| {
                println!("[pre_render] {}", info.input);
            })
            .on_post_render(|_| println!("[post_render]"))
            .on_finish(|_| {
                println!("[finish]");
                ProgramControlUnit::OverrideExitCode(0)
            }),
    );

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

运行后，你会看到每个阶段的日志：

```bash,simulation
~# my-cli greet Alice
[begin]
[pre_dispatch] greet Alice
[post_dispatch] EntryGreet
[pre_chain] EntryGreet
[post_chain] ResultGreet
[pre_render] ResultGreet
[post_render]
[finish]
Hello, Alice!
```

## 用 Hook 影响流程

Hook 不只是“看看”，还可以返回控制指令来改变流程。

`ProgramControlUnit` 支持：

| 指令 | 作用 |
| ---- | ---- |
| `OverrideExitCode(i32)` | 覆盖退出码 |
| `RouteToChain(AnyOutput)` | 强制进入 Chain |
| `RouteToRender(AnyOutput)` | 强制进入 Renderer |
| `RouteToHelp(AnyOutput)` | 强制进入 Help |

例如在 `finish` 里覆盖退出码：

```rust
use mingling::{
    hook::{ProgramControlUnit, ProgramHook},
    prelude::*,
};

dispatcher!("ok", EntryOk);

#[derive(Grouped)]
pub struct ResultOk;

fn main() {
    let mut program = ThisProgram::new();

    // 无论执行结果如何，最终都让退出码变成 7
    program.with_hook(
        ProgramHook::<ThisProgram>::empty().on_finish(|_| {
            ProgramControlUnit::OverrideExitCode(7)
        }),
    );

    program.exec_and_exit();
}

#[chain]
fn handle_ok(_: EntryOk) -> Next {
    ResultOk.to_render()
}

#[renderer]
fn render_ok(_: ResultOk) -> String {
    "ok\n".to_string()
}

gen_program!();
```

## Hook 的注意点

- Hook 回调里拿到的 `info` 类型各不相同，分别对应不同阶段的上下文；
- `pre_dispatch` 的 `arguments` 是 `&mut Vec<String>`，可以改写参数；
- `ProgramControls` 支持 `Empty`、单个 `ProgramControlUnit` 或多个组合；
- Hook 适合做横切关注点（日志、统计、调试、统一退出码），不适合放核心业务逻辑。

---

## 小结

- Hook 让你在 Pipeline 的各个生命周期节点插入逻辑；
- 用 `ProgramHook::empty().on_xxx(...)` 构建；
- 通过 `program.with_hook(...)` 注册；
- 返回 `ProgramControlUnit` 可以覆盖退出码或重路由流程。

一句话：Hook 让你在 Pipeline 的每个路口“顺便看一眼”。
