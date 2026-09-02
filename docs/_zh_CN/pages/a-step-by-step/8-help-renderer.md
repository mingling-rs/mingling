<h1 align="center">增加命令帮助</h1>
<p align="center">
    使用 <code>#[help]</code> 增加子命令帮助渲染器
</p>

在「回顾和思考？」一页中，我们提到：如果不显式接入 `--help`，Mingling 会保持静默：

```bash,simulation
~# my-cli --help
~# my-cli greet --help
~#
```
 
本页我们就来为程序接入帮助系统，让 `--help` / `-h` 能够显示对应的帮助信息。

## 1. 启用帮助标志

Mingling 通过 `BasicProgramSetup` 来启用 `--help` / `-h`（以及 `--quiet` 等内置标志）。

由于我们的教程使用了 `mini` 特性（其中包含 `picker`），这里应该使用 `picker` 版本的基础 `BasicProgramSetup`：

```rust,diff
// Features: ["picker"]
+ use mingling::setup::picker::BasicProgramSetup;
 
fn main() {
     let mut program = ThisProgram::new();
+      program.with_setup(BasicProgramSetup); // 启用 `--help / -h` 等 Flag 的解析
     program.exec_and_exit();
 }
```
 
若未启用 `picker`，用如下方法：

```rust,diff
+ use mingling::setup::BasicProgramSetup;
 
fn main() {
     let mut program = ThisProgram::new();
+      program.with_setup(BasicProgramSetup); // 启用 `--help / -h` 等 Flag 的解析
     program.exec_and_exit();
 }
```
 
总结成表格就是：

|版本|什么情况使用？|作用|
|--:|-----|-----|
|`::setup::BasicProgramSetup`|`picker` 关闭|用内置解析器处理 Flags|
|`::setup::picker::BasicProgramSetup`|`picker` 启用|用 `arg-picker` 处理 Flags|


## 2. 为子命令添加帮助

`#[help]` 属性宏可以把一个函数注册为某个入口类型的帮助渲染器。

当用户传入 `--help` 时，程序会 **跳过** 普通的 `#[command]` / `#[chain]` / `#[renderer]` 流程，
直接进入对应的 `#[help]` 函数。

我们为 `greet` 命令添加帮助：

```rust
@@@ #[derive(Grouped)]
@@@ pub struct EntryGreet;
use mingling::macros::help;
 
#[help]
pub fn help_greet(_prev: EntryGreet) -> String {
    r"Usage: greet <NAME>
 
Greet someone with a friendly message."
    .into()
}
```
 
> [!Note]
> `#[help]` 的函数签名与 `#[renderer]` 完全一致：第一个参数是入口类型（例如 `EntryGreet`），
> 返回类型可以是 `RenderResult`，也可以是任何能转换为 `RenderResult` 的类型（例如 `String`）。

## 3. 为全局回退添加帮助

`EntryFallback` 也可以绑定 `#[help]`，用来显示整个程序的全局帮助（例如命令列表）：

```rust,diff
@@@ use mingling::macros::help;
#[help]
pub fn help_global(_prev: EntryFallback) -> String {
    r"Usage: my-cli <COMMAND>
 
Commands:
  greet   Greet someone"
  .into()
}
```
 
## 完整代码

```rust
// Features: ["picker"]
use mingling::prelude::*;
use mingling::setup::ExitCodeSetup;
use mingling::res::ResExitCode;
use mingling::macros::help;
 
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
 
#[help]
pub fn help_greet(_prev: EntryGreet) -> String {
    r"Usage: greet <NAME>
 
Greet someone with a friendly message."
    .into()
}
 
#[help]
pub fn help_global(_prev: EntryFallback) -> String {
    r"Usage: my-cli <COMMAND>
 
Commands:
  greet   Greet someone"
    .into()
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
 
执行效果：

```bash,simulation
~# my-cli --help
Usage: my-cli <COMMAND>
 
Commands:
  greet   Greet someone
~# my-cli greet --help
Usage: greet <NAME>
 
Greet someone with a friendly message.
```
 
---

🎉 至此，你的程序已经支持 `--help` 了！

---

## 你可能还疑惑的点：

### 为什么需要显式写 `#[help]`？

Mingling 刻意不内置任何“自动生成帮助”的逻辑，而是把帮助也当作一种 **可编程的渲染行为**。
这样你可以完全控制帮助文本的内容、格式，甚至可以在帮助中注入资源或设置退出码。

### `#[help]` 中可以注入资源吗？

当然可以！和 `#[renderer]` 一样，`#[help]` 也支持资源注入，例如：

```rust
@@@ use mingling::macros::help;
@@@ use mingling::res::ResExitCode;
@@@
@@@ #[derive(Grouped)]
@@@ pub struct EntryGreet;
#[help]
pub fn help_greet(_prev: EntryGreet, ec: &mut ResExitCode) -> String {
    ec.exit_code = 2;
    "Usage: greet <NAME>\n".into()
}
```
 
这在与 `ExitCodeSetup` 配合时非常有用，可以让“查看帮助”与“正常执行”使用不同的退出码。
