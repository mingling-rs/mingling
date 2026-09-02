<h1 align="center">增加退出码处理</h1>
<p align="center">
    使用 <code>ResExitCode</code> 精确控制程序退出码
</p>

在上一页中，我们实现了回退行为。不过目前的程序在 “命令未找到” 时仍然以退出码 `0` 结束。

本页我们将直接使用 Mingling 提供的 `ResExitCode` 资源来控制程序结束时的退出码。

## 回顾问题

在 「回退处理」 一页中，我们期望未找到命令时输出错误并返回非零退出码：

```bash,simulation
~# my-cli hello
command "hello" not found <<1
```
 
但当时我们只写了渲染函数，并没有设置退出码，因此程序实际上仍然以 `0` 退出：

```bash,simulation
~# my-cli hello
command "hello" not found
```
 
## 1. 启用退出码支持

Mingling 通过 `ExitCodeSetup` 来启用退出码功能。它会在内部：

1. 注册一个 `ResExitCode` 资源；
2. 在程序结束时读取该资源，如果它不是默认的 `0`，就覆盖程序的退出码。

在 `main` 中加入：

```rust,diff
+ use mingling::setup::ExitCodeSetup; // 导入相关 Setup
 
fn main() {
     let mut program = ThisProgram::new();
+      program.with_setup(ExitCodeSetup); // 启用退出码控制
     program.exec_and_exit(); // `ExitCodeSetup` 会在退出时覆盖退出码
 }
```
 
## 2. 在渲染器中设置退出码

接下来，修改「回退处理」一页中实现的 `render_fallback`，通过注入 `&mut ResExitCode` 来设置退出码：

```rust,diff
+ use mingling::res::ResExitCode; // 导入退出码资源
 
#[renderer]
pub fn render_fallback(
    args: EntryFallback,
+     ec: &mut ResExitCode, // 注入退出码资源到回退函数
) -> String {
+     ec.exit_code = 1; // 通过修改退出码资源的 `exit_code` 值来改变退出码
    format!(
        "command \"{}\" not found\n", 
        args.join(" ")
    )
}
```
 
执行效果：

```bash,simulation
~# my-cli greet
Hello, Mingling!
~# my-cli hello
command "hello" not found <<1
```
 
现在，当命令不存在时，程序会以退出码 `1` 结束，Shell 可以据此判断命令执行失败。

## 完整代码

```rust
// Features: ["picker"]
use mingling::prelude::*;
use mingling::setup::ExitCodeSetup;
use mingling::res::ResExitCode;
 
fn main() {
    let mut program = ThisProgram::new();
    program.with_setup(ExitCodeSetup); 
    program.exec_and_exit();
}
 
#[derive(Grouped)]
pub struct ResultGreet {
    name: String
}
 
#[command]
pub fn greet(args: Entry) -> ResultGreet {
    let name = args
        .pick(&arg![String])
        .or(|| "Mingling".into())
        .unwrap();
    ResultGreet { name }
}
 
#[renderer]
pub fn render_greet(r: ResultGreet) -> String {
    format!("Hello, {}\n", r.name).into()
}
 
#[renderer]
pub fn render_fallback(
    args: EntryFallback,
    ec: &mut ResExitCode,
) -> String {
    ec.exit_code = 1;
    format!(
        "command \"{}\" not found\n", 
        args.join(" ")
    )
}
 
gen_program!();
```
 
---

🎉 至此，你的程序已经能够精确控制退出码了！

下一节，我们将为程序添加 `--help` 支持，让用户可以通过帮助渲染器了解每个子命令的用法。

---

## 你可能还疑惑的点：

### 为什么需要 `ExitCodeSetup`？

因为 Mingling 默认是“静默”的：它不会擅自决定某个结果应该以什么退出码结束。
`ExitCodeSetup` 把“退出码”作为一种显式的资源来管理，只有当你显式设置它时，程序才会改变退出码。

### 可以在 `#[command]` 或 `#[help]` 中设置退出码吗？

可以。`ResExitCode` 是一个普通资源，任何支持资源注入的函数都可以使用它。
你也可以在 `#[help]` 中设置退出码为 `2`，让 “查看帮助” 与 “正常执行” 区分开。
