<h1 align="center">使用 arg-picker 解析参数</h1>
<p align="center">
    使用 <code>picker</code> 特性提供的 <code>arg-picker</code> 解析命令行参数
</p>

[`arg-picker`](https://crates.io/crates/arg-picker) 是 Mingling 提供的轻量、简洁、类型安全的参数解析器，且现已独立到单独的 [仓库](https://github.com/catilgrass/arg-picker) 中

## 1. 启用 `arg-picker`

如果你在第一章使用的是：

```bash
cargo add mingling@0.5.0 --features mini
```
 
🎉 那么恭喜，**你不需要做任何修改**。

因为 `mini` 是 Mingling 提供的一个“快速起步特性组”，它内部已经包含了参数解析所需的 `picker` 特性。
也就是说，从第一章一路跟到这里，你的项目便已具备 `arg-picker` 能力了，可以直接进入下一节。

---

下面单独说明一下 `picker` 的来源，方便你以后手动控制特性时知道如何打开它：

```toml,diff
[dependencies.mingling]
version = "0.5.0"
- features = []
+ features = [ "picker" ]
```
 
- `mini`：适合快速起步，里面已经打包了 `picker` 等常用特性
- `picker`：单独开启参数解析能力，更精确、更省依赖

## 2. 导入

`picker` 特性为 `mingling::prelude` 添加了 `arg!` 宏和 `EntryPicker` 的预导入：

```rust,diff
// Features: ["picker"]
- use mingling::prelude::*;
 
// 自动导入了
use mingling::picker::EntryPicker; // 从 `Entry` 类型直接 `.pick()`
use mingling::macros::arg; // 描述参数类型的宏
```
 
## 3. `Entry` 类型

`gen_program!` 在展开时，会生成一个 `crate::Entry` 类型，它是一个内部值为 `Vec<String>` 的类型，大致如下：

```rust,diff
- gen_program!();
 
// 会生成
#[derive(Grouped, Wrap, Default)]
pub struct Entry(pub Vec<String>);
```
 
你可以直接把 `crate::Entry` 作为 `Vec<String>` 使用，它会附带当前程序的类型信息，这可以辅助 `EntryPicker` 进行类型推断。

---

我们可以修改当前 `#[command]` 函数的签名：

```rust,diff
// Features: ["picker"]
@@@ #[derive(Grouped)]
@@@ pub struct ResultGreet {
@@@     name: String
@@@ }
#[command]
- pub fn greet(args: Vec<String>) -> ResultGreet {
+ pub fn greet(args: Entry) -> ResultGreet { // 使用 `crate::Entry` 类型代替 `Vec<String>`
    let name = args
+         .0 // 实际的 `Vec<String>` 所在 `args.0`
        .first() 
        .map(|s| s.as_str())
        .unwrap_or("Mingling")
        .to_string();
    ResultGreet { name }
}
```
 
完成后，我们就可以将同样的代码 **迁移** 至 `arg-picker` 上了：

```rust,diff
// Features: ["picker"]
@@@ #[derive(Grouped)]
@@@ pub struct ResultGreet {
@@@     name: String
@@@ }
#[command]
pub fn greet(args: Entry) -> ResultGreet {
    let name = args
-         .0
-         .first() 
-         .map(|s| s.as_str())
-         .unwrap_or("Mingling")
-         .to_string();
+         .pick(&arg![String]) // "拾取" 在 `args` 中位置 `0` 的 `String` 参数
+         .or(|| "Mingling".into()) // 若不存在，执行闭包函数得到回退值
+         .unwrap(); // 解析并展开参数，碰到无回退的失败解析会 Panic
    ResultGreet { name }
}
```
 
成品代码如下（将光标停留在行上查看含义）：

```rust
// Features: ["picker"]
@@@ #[derive(Grouped)]
@@@ pub struct ResultGreet {
@@@     name: String
@@@ }
#[command]
pub fn greet(args: Entry) -> ResultGreet {
    let name = args
        .pick(&arg![String]) // "拾取" 在 `args` 中位置 `0` 的 `String` 参数
        .or(|| "Mingling".into()) // 若不存在，执行闭包函数得到回退值
        .unwrap(); // 解析并展开参数，碰到无回退的失败解析会 Panic
    ResultGreet { name }
}
```
 
完整代码：

```rust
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
 
gen_program!();
```
 
---

🎉 至此，你已经初步了解如何使用 `arg-picker` 了。

---

## 你可能还疑惑的点：

### 为什么不直接依赖 `arg-picker`？

**你可能会想：**

> `arg-picker` 既然已经独立成库了，为什么不直接在 `Cargo.toml` 里添加它？

**这是因为：**

1. **支持 `EntryPicker`，直接从 Mingling 类型路由**

   `picker` 特性提供了 `EntryPicker`，它能把 Mingling 的入口类型接入 `arg-picker` 的路由系统，而不需要手动接入。

2. **未来组合特性可以自动推断**

   `picker` 是 Mingling 特性体系的一部分，直接使用 `picker` 特性将让 `picker + comp` 这类组合特性的实现成为可能。
   如果绕过 `picker` 直接依赖 `arg-picker`，就会跳过这层推断，无法享受框架层面的集成。

所以虽然底层是同一个解析器，但通过 Mingling 的 `picker` 特性来使用，才能和 `#[command]`、`#[chain]`、`#[renderer]` 以及补全等机制无缝配合。
