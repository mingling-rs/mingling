<h1 align="center">增加补全功能</h1>
<p align="center">让命令行在用户按下 Tab 键时，也能“猜”出他接下来想敲什么</p>

用过现代命令行的你，一定对“按一下 `Tab` 自动补全”这件事不陌生：敲 `git co` 再按 `Tab`，shell 会帮你补出 `commit`；敲 `cargo ru` 再按 `Tab`，它会帮你补出 `run`。这种体验会极大地提升输入效率，也间接降低了“打错命令”的概率。

问题在于：**默认的 shell 补全很“笨”**。它最多只能根据你输入过的历史、当前目录下的文件名来做简单匹配，压根不知道你的程序里有哪些子命令、哪些标志、哪些参数值。而 Mingling 提供了**动态补全**能力——让补全逻辑真正由**你自己的代码**驱动，你可以根据用户此刻正在输入什么，返回完全自定义的候选词。

这一页会带你了解动态补全的**全貌**：它是什么、怎么开启、核心的 `#[completion]` 宏怎么用，最后用一个能跑起来的最小示例收尾。之后的四页再分别深入 `Suggest`、`ShellContext`、脚本构建、以及与 `arg-picker` 的配合。

---

## 1. 动态补全是什么

在 Mingling 里，动态补全的“动态”体现在两点：

1. **补全逻辑是 Rust 函数**：不是一张写死的字符串列表，而是一个可以被任意 `if` / `match` / 查库逻辑驱动的函数。
2. **补全函数能拿到“用户此刻的输入状态”**：完整命令行、光标位置、当前正在输入的词、上一个词……这些信息被封装进 `ShellContext` 里，交给你做决策。

最终返回的结果是一个 `Suggest` 值：要么是一组候选建议（`Suggest::Suggest`），要么是告诉 shell“退回到默认的文件补全”（`Suggest::FileCompletion`）。

> [!NOTE]
> 动态补全**不是**在程序运行时被 shell 直接调用的。它的工作方式是：shell 通过一个**补全脚本**，在用户按 `Tab` 时调用你的程序并传入 `ShellContext` 信息；你的程序打印出候选词；shell 再把这些候选词展示给用户。所以“补全脚本”是整个机制的另一半，第 4 篇（构建补全脚本）会专门讲它。

---

## 2. 开启 `comp` 特性

补全能力藏在 `comp` 这个 feature 后面，默认是关闭的。要使用它，你得在 `Cargo.toml` 里显式开启：

```toml
[dependencies.mingling]
path = "../../mingling"     # 以本地开发为例

features = [
    # 开启补全（comp）特性
    "comp",
    # 若要配合 arg! / pick_or 解析参数，还需开启 picker
    "picker",
]
```

> [!IMPORTANT]
> 本系列的第 5 篇会讲到 `picker` 与补全的配合。即使你暂时只做补全、不涉及 `arg!`，也建议先了解 `picker` 这个 feature 的存在，因为后面的一些 API 在开启 `picker` 后会被标记为 deprecated。

---

## 3. `#[completion]`：把函数注册成补全逻辑

开启 `comp` 之后，你就可以用 `#[completion(EntryGreet)]` 这个**属性宏**，把一个普通函数变成“某个入口类型的补全提供者”。它背后做了三件事（你不需要手动处理）：

1. 生成一个实现了 `Completion` trait 的隐藏结构体；
2. 把这个结构体和 `EntryGreet` 这个入口类型绑定起来；
3. **保留你原来的函数**，供你直接调用（不改变原函数签名）。

补全函数的签名规则很宽松，但有几个要点值得先记住：

- 参数里的**拥有所有权的参数**（比如 `ctx: ShellContext`）会被当作“从 shell 状态派生出的数据”，由框架通过 `From<&ShellContext>` 自动构造；
- `&T` / `&mut T` 参数是**资源注入**（和 `#[chain]` 一样）；
- **不要**用 `&ShellContext` 作为参数——引用参数是留给资源注入的，你需要用**拥有所有权**的 `ShellContext`；
- 返回值只要实现了 `Into<Suggest>` 就行：可以是 `Suggest`、`Vec<String>`、`Vec<&str>`、`Vec<(String, String)>`（文本 + 描述），也可以返回 `()` 表示“不提供任何建议”。

一个最小形态的补全函数长这样：

```rust
// 为 EntryGreet 这个入口注册补全逻辑
#[completion(EntryGreet)]
fn complete_greet_entry(ctx: ShellContext) -> Suggest {
    // 简单返回三条候选，不带描述
    suggest! {
        "Bob": "Likes to pass messages",
        "Alice": "Likes to receive messages",
        "World"
    }
}
```

这里的 `suggest!` 是一个**只随 `comp` 特性启用**的宏，用来用内联语法快速构造 `Suggest`。它的详细写法（带描述 / 不带描述 / 空）留到第 2 篇展开。

---

## 4. `gen_program!()` 会自动生成补全脚本

写好了补全函数还不够，shell 还需要一个“桥”才能调用到它。这个桥就是**补全脚本**。

好消息是：你**不需要手写**脚本。当 `comp` 特性开启时，`gen_program!()` 在编译期会自动调用 `build_comp!()`，把补全脚本生成到 `target/mingling/` 目录下，文件名形如 `{CARGO_PKG_NAME}_comp{ext}`。整个过程发生在编译期，对你来说几乎是“零配置”。

> [!TIP]
> `build_comp!()` 也支持手动指定二进制名：`build_comp!("mybin")`。默认情况下它使用当前包的 `CARGO_PKG_NAME`。第 4 篇会详细说明脚本的命名规则和四种 shell 的生成情况。

---

## 5. 最小可运行示例

下面是一个完整的最小示例，它来自 `examples/example-completion`，演示了“`greet` 子命令 + 一个 `-r`/`--repeat` 参数”的补全。你可以直接复现。

**第一步，配置依赖（`Cargo.toml`）：**

```toml
[package]
name = "example-completion"
version = "0.1.0"
edition = "2024"

[dependencies.mingling]
path = "../../mingling"

features = [
    "comp",    # 开启补全
    "picker",  # 开启 arg! / pick_or 参数解析
]
```

**第二步，写主逻辑（`src/main.rs`）：**

```rust
// 引入补全所需的核心类型与宏
use mingling::{ShellContext, Suggest, macros::suggest, prelude::*};
use std::io::Write;

fn main() {
    let program = ThisProgram::new();

    // TIP: 补全脚本会读取 stdout，
    // 所以在 CMDCompletion 被派发之前，务必保证没有任何输出产生。
    program.exec_and_exit();
}

// 为 EntryGreet 注册补全逻辑
#[completion(EntryGreet)]
fn complete_greet_entry(ctx: ShellContext) -> Suggest {
    // 当上一个词是 greet（即正在补全 greet 后面的位置）时
    if ctx.previous_word == "greet" {
        return suggest! {
            "Bob": "Likes to pass messages",
            "Alice": "Likes to receive messages",
            "Hacker": "YOU",
            "World"
        };
    }

    // 当用户正在输入 --repeat 时，不提供任何建议
    if ctx.previous_word == "-r" || ctx.previous_word == "--repeat" {
        return suggest! {}; // 空建议
    }

    // 当用户正在输入 - 开头的内容时（比如想补全标志）
    if ctx.current_word.starts_with('-') {
        // 去掉用户已经输入过的参数，避免重复建议
        let typed: Vec<&str> = ctx.all_words.iter().map(String::as_str).collect();
        let mut set = suggest! {
            "-r": "Number of repetitions",
            "--repeat": "Number of repetitions",
        };
        if let Suggest::Suggest(items) = &mut set {
            items.retain(|item| !typed.contains(&item.suggest().as_str()));
        }
        return set;
    }

    // 其它情况：不提供建议
    // （若想退回 shell 默认的文件补全，可改成：Suggest::file_comp()）
    suggest!()
}

// 声明 greet 子命令对应到 EntryGreet
dispatcher!("greet", EntryGreet);

#[derive(Grouped, Wrap)]
pub struct ResultName((u8, String));

#[chain]
fn handle_greet(args: EntryGreet) -> Next {
    let result: ResultName = args
        .pick_or(arg![repeat: u8, 'r'], || 1)   // 解析 -r / --repeat，缺省为 1
        .pick_or(arg![String], || "World".to_string()) // 解析位置参数，缺省为 "World"
        .unwrap()
        .into();
    result.into()
}

/// 渲染最终问候语。
#[renderer]
fn render_name(result: ResultName) -> RenderResult {
    let (repeat, name) = result.0;
    let mut render_result = RenderResult::new();
    let mut parts = Vec::with_capacity(repeat as usize);
    for _ in 0..repeat {
        parts.push(name.clone());
    }
    writeln!(render_result, "Hello, {}!", parts.join(", ")).ok();
    render_result
}

// 必须在文件末尾：收集所有入口，生成程序骨架并触发补全脚本构建
gen_program!();
```

> [!IMPORTANT]
> `gen_program!()` 必须放在文件**末尾**，因为它在展开时会收集前面所有用 `dispatcher!`、`#[chain]`、`#[renderer]` 等声明的信息。这与本教程前几章的要求一致。

**第三步，运行验证：**

```bash,simulation
~# cargo run --manifest-path examples/example-completion/Cargo.toml --quiet -- greet Alice --repeat 3
Hello, Alice, Alice, Alice!
```

至于“按 `Tab` 时的补全效果”怎么验证，需要先把 `target/mingling/` 下生成的脚本交给 shell 自动 source——这是第 4 篇的内容。现在你只需要知道：**写完上述代码、跑一次 `cargo build`，补全脚本就已经躺在 `target/mingling/` 里了**。

---

## 6. 接下来读什么

这一页只是给你一张“地图”。真正落地补全，还需要逐一把下面的细节搞清楚，而它们正好对应后续四页：

- **第 2 篇《动态补全建议》**：`Suggest` 枚举的两种变体、`suggest!` 宏的完整语法、`file_comp()` 与 `combine()`。
- **第 3 篇《Shell 上下文》**：`ShellContext` 的 8 个字段和常用方法，也就是你判断“该建议什么”的全部依据。
- **第 4 篇《构建补全脚本》**：脚本如何生成、命名规则、四种 shell，以及如何让 shell 自动加载。
- **第 5 篇《和 arg-picker 一起使用》**：当补全和 `arg!` 参数解析共存时，有哪些坑和推荐写法。

---

## 小结

动态补全 = 一个**读 stdout 的补全脚本** + 一个**由你实现的补全函数**。你只需做三件事：开启 `comp` 特性、用 `#[completion(Entry)]` 注册补全函数、在文件末尾保留 `gen_program!()`，脚本就会在编译期自动生成。

> **一句话总结**：用 `#[completion]` 把补全逻辑写成一个接收 `ShellContext`、返回 `Suggest` 的普通函数，剩下的脚本生成交给 `gen_program!()`。

## 你可能还疑惑的点

### 为什么补全函数里不能有任何输出？

因为补全脚本是**通过读取程序 stdout 来拿候选词**的。如果你在补全逻辑触发前 `println!` 了任何东西，shell 就会把那些输出误当成候选词，导致补全结果一团糟。所以在 `main` 里执行 `program.exec_and_exit()` 之前，别输出任何内容。

### `#[completion]` 里的 `EntryGreet` 从哪来？

它来自 `dispatcher!("greet", EntryGreet)` 这条声明：Mingling 会为 `greet` 子命令生成一个 `EntryGreet` 入口类型，而 `#[completion(EntryGreet)]` 就是“把这个函数绑定到 `greet` 的补全”上。

### 返回 `()` 和返回 `suggest!()` 有区别吗？

在这个语境下可以认为等价——都表示“不提供建议”。不过显式返回 `suggest!()`（空建议集）语义更清晰，推荐使用。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
