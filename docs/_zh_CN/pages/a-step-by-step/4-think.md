<h1 align="center">回顾和思考？</h1>
<p align="center">
    回顾之前的代码，思考还有哪里可以做的更好。
</p>

完整看看上一页的代码：

```rust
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
pub fn greet(args: Vec<String>) -> ResultGreet {
    let name = args
        .first()
        .map(|s| s.as_str())
        .unwrap_or("Mingling")
        .to_string();
    ResultGreet { name }
}
 
#[renderer]
pub fn render_greet(r: ResultGreet) -> String {
    format!("Hello, {}\n", r.name).into()
}
 
gen_program!();
```
 
**相信你一定发现了几个开发或者交互上的问题：**

### 1. 解析方式是否过于原始了？

当下的解析逻辑如下：

```rust
@@@ #[derive(Grouped)]
@@@ pub struct ResultGreet {
@@@     name: String
@@@ }
#[command]
pub fn greet(args: Vec<String>) -> ResultGreet {
    // 直接操作 Vec<String>
    let name = args
        .first() 
        .map(|s| s.as_str())
        .unwrap_or("Mingling")
        .to_string();
    ResultGreet { name }
}
```
 
它直接在传入的 `args` 上做出字符串操作，这不健壮也不够智能，我们应该使用 **参数解析器 (Argument Parser)** 来解析它们。

### 2. 对于错误的命令输入，无任何反应？

Mingling 框架写出的程序是 **近乎静默** 的，只要你不接入相关的处理，它会什么都不做，就像这样：(假设你的程序叫 `my-cli`)

```bash,simulation
~# my-cli greet
Hello, Mingling!
~# my-cli hello
~#
```
 
### 3. 如何支持 `--help`？

对于命令行开发中最为常见的 `--help` 标识符，Mingling 提供了很方便的接入方案，但是这需要你显式接入，不然它就会这样：

```bash,simulation
~# my-cli --help
~# my-cli greet --help
~# 
```
 
## 下一步

从下一页开始，我们将逐一解决上述问题：
