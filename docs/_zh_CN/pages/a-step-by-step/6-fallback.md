<h1 align="center">增加回退行为</h1>
<p align="center">
    使用 <code>EntryFallback</code> 处理回退逻辑
</p>

目前，我们的 CLI 执行是这样的：

```bash,simulation
~# my-cli greet
Hello, Mingling!
~# my-cli hello
~# # 无任何反应
~# 
```
 
但是我们希望是这样的：（输出报错信息，返回非零退出码）

```bash,simulation
~# my-cli greet
Hello, Mingling!
~# my-cli hello
command "hello" not found <<1
```
 
那么我们就需要引入一个 Mingling 的约定：回退入口 `crate::EntryFallback`

## 回退入口 - `EntryFallback`

`EntryFallback` 是 `gen_program!()` 生成的一个入口类型，它是一个约定：无法找到命令时，将会把原始命令输入调度到该类型。

```rust,diff
- gen_program!();
 
// 展开时生成
#[derive(Grouped, Wrap, Default)]
pub struct EntryFallback(pub Vec<String>); // `Vec<String>` 表示剔除二进制名后的所有参数
```
 
这意味着，如果你要实现 “未找到命令” 时执行，只需要为 `EntryFallback` 绑定一个 `#[chain]` 或 `#[renderer]` 来承接它们的行为即可：

```rust
#[renderer]
pub fn render_fallback (
    args: EntryFallback
) -> String 
{
    format!(
        "command \"{}\" not found\n", 
        args.join(" ")
    )
}
```
 
添加到原来代码后，是这样的：

```rust,diff
// Features: ["picker"]
use mingling::prelude::*;
 
fn main() {
    let mut program = ThisProgram::new();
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
 
+ #[renderer]
+ pub fn render_fallback(args: EntryFallback) -> String {
+     format!(
+         "command \"{}\" not found\n", 
+         args.join(" ")
+     )
+ }
 
gen_program!();
```
 
执行后，是这样的：

```bash,simulation
~# my-cli greet
Hello, Mingling!
~# my-cli hello
command "hello" not found
```
 
它成功响应了回退！

---

🎉 至此，你的程序便已经支持处理回退行为了。

---

## 但是...

让我们再次观察最开始的预期效果：

```bash,simulation
~# my-cli greet
Hello, Mingling!
~# my-cli hello
command "hello" not found <<1
```
 
不难发现，**我们的程序没有返回非零的退出码！**

> 这是因为，如果我们没显式地处理退出码，Mingling 会默认使用 `0` 退出码。

下一节，我们将为程序增加退出码处理，让“命令未找到”时能够返回非零退出码。
