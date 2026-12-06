<h1 align="center">Testing - 测试</h1>
<p align="center">
    把 Chain / Renderer 当作普通函数来断言
</p>

前面的概念都在讲“怎么组织程序”，这一页讲“怎么验证它”。

“可测试性”是 Mingling 的设计目标之一：所有步骤都是普通函数，可以脱离完整程序单独调用。

这一页参考仓库里的 [`example-unit-test`](https://github.com/mingling-rs/mingling/tree/main/examples/example-unit-test)，
介绍三种最常见的测试：

1. 直接测试 Chain 函数，断言它路由到了哪个类型；
2. 直接测试 Renderer 函数，断言渲染出来的字符串；
3. 用 `entry!` 构造入口参数，避免手动拼接 `Vec<String>`。

## 为什么可以这样测？

`#[chain]` 和 `#[renderer]` 在展开时，会**保留原始函数**：

```rust
@@@ use mingling::prelude::*;
@@@ use std::io::Write;
@@@ dispatcher!("hello", EntryHello);
@@@ #[derive(Grouped, Wrap)]
@@@ pub struct ResultName(String);
// 你写的函数仍然存在，可以直接调用
#[chain]
fn handle_hello(args: EntryHello) -> Next {
    ResultName("World".to_string()).to_render()
}

#[renderer]
fn render_name(name: ResultName) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Hello, {}!", *name).ok();
    render_result
}
```

因此测试代码不需要启动 `Program`，也不需要跑完整 Pipeline，直接调用函数即可。

## 用 `entry!` 构造入口参数

`Entry*` 结构体本质上是 `pub struct EntryXxx(pub Vec<String>)`。
`entry!` 宏可以根据目标类型自动推导出对应的 Entry，并构造它的值：

```rust
@@@ use mingling::prelude::*;
@@@ use mingling::macros::entry;
@@@ dispatcher!("hello", EntryHello);
@@@ fn __build_entries() {
// 空参数
let _: EntryHello = entry!();
// 一个参数
let _: EntryHello = entry!("Alice");
// 多个参数
let _: EntryHello = entry!("Alice", "--verbose");
@@@ }
```

`entry!` 的目标类型通常由上下文（函数参数）推导，所以通常会写成
`handle_hello(entry!("Alice"))`。

## 断言辅助：`assert_*` 宏

Mingling 在 `mingling::test` 下提供了一组测试工具：

| 工具 | 作用 |
| ---- | ---- |
| `assert_next!` | 断言结果为 `Ok`，可选断言输出类型和下一步状态 |
| `assert_chain_result!` | 只断言结果是 `Ok` |
| `assert_render_result!` | `assert_chain_result!` 的别名，语义化用于渲染结果 |
| `assert_member_id!` | 断言输出类型的成员 ID（即 `ThisProgram::Xxx` 变体） |
| `unpack_chain_process!` | 从结果中向下转型，取出具体类型的引用 |

这些宏来自：

```rust
use mingling::{assert_member_id, assert_render_result, unpack_chain_process};
```

## 一个完整的测试示例

下面这个程序和 `example-unit-test` 的结构一致：Chain 里有成功分支和错误分支，
测试分别断言它们路由到的类型。

```rust
use mingling::prelude::*;
use std::io::Write;

dispatcher!("hello", EntryHello);

#[derive(Grouped)]
pub struct ErrorNoName;

#[derive(Grouped, Wrap)]
pub struct ResultName(String);

#[chain]
fn handle_hello(args: EntryHello) -> Next {
    let Some(name) = args.0.first().cloned() else {
        return ErrorNoName.to_render();
    };
    ResultName(name).to_render()
}

#[renderer]
fn render_name(name: ResultName) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Hello, {}!", *name).ok();
    render_result
}

#[cfg(test)]
mod tests {
    use super::*;
    use mingling::macros::entry;
    use mingling::{assert_member_id, assert_render_result, unpack_chain_process};

    #[test]
    fn test_handle_hello_without_name() {
        // entry!() 的类型由 handle_hello 的参数类型推导
        let result = handle_hello(entry!()).into();
        assert_render_result!(result);
        assert_member_id!(result, ThisProgram::ErrorNoName);
    }

    #[test]
    fn test_handle_hello_with_name() {
        let result = handle_hello(entry!("Peter")).into();
        assert_render_result!(result);

        // 向下转型，取出 ResultName
        let name = unpack_chain_process!(result, ResultName);
        assert_eq!(name.0, "Peter");
    }

    #[test]
    fn test_render_name() {
        let rendered = render_name(ResultName("Peter".into()));
        assert_eq!(rendered.to_string(), "Hello, Peter!");
    }
}
```

运行测试：

```bash,simulation
~# cargo test
```

## 直接断言函数返回值

不涉及路由时，直接断言函数返回值往往更简单：

```rust
use mingling::prelude::*;
use std::io::Write;

#[derive(Grouped, Wrap)]
pub struct ResultName(String);

#[renderer]
fn render_name(name: ResultName) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "Hello, {}!", *name).ok();
    render_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_name() {
        let rendered = render_name(ResultName("World".to_string()));
        assert_eq!(rendered.to_string(), "Hello, World!");
    }
}
```

> [!Tip]
> `RenderResult` 实现了 `Display`，可以直接用 `to_string()` 得到去掉首尾空白后的输出，
> 非常适合做快照式断言。

## 更底层的工具

`mingling::test` 里还有：

- `assert_next_eq`：`assert_next!` 的底层函数，适合需要动态拼接断言的场景；
- `unpack_chain_process_result`：`unpack_chain_process!` 的底层函数；
- `ChainProcessTester`：测试 `ChainProcess` 的工具集合。

日常开发中，`entry!` + 上面几个宏已经够用了。

---

## 小结

- Chain / Renderer 展开后仍保留原函数，可以像普通函数一样测试；
- 用 `entry!` 构造入口参数；
- 用 `assert_render_result!` / `assert_member_id!` / `unpack_chain_process!` 断言路由结果；
- 纯输出逻辑可以直接断言 `RenderResult::to_string()`；
- 完整示例可参考 `examples/example-unit-test`。

一句话：函数能单独调用，测试就只是普通 Rust 测试。
