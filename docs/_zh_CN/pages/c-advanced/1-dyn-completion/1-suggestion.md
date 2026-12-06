<h1 align="center">动态补全建议</h1>
<p align="center">用一个 `Suggest` 值，把“你想建议什么”完整地表达出来</p>

在上一页（[增加补全功能](./0-guide.md)）里，你已经知道补全函数最终要返回一个 `Suggest`。但 `Suggest` 到底是什么？它怎么表达“一组候选”“文件补全”这些不同的意图？`suggest!` 宏又有哪些写法？这一页就把这个“补全结果的容器”彻底讲清楚。

---

## 1. `Suggest`：补全结果只有两种可能

`Suggest` 是一个**枚举**，只有两个变体：

```rust
pub enum Suggest {
    /// 一组具体的候选建议（BTreeSet 保证按文本排序、且无重复）
    Suggest(BTreeSet<SuggestItem>),
    /// 请求 shell 退回默认的文件路径补全
    FileCompletion,
}
```

- `Suggest(BTreeSet<SuggestItem>)`：带出一组候选词。`BTreeSet` 会自动**按文本排序**并**去重**，你不需要自己处理。
- `FileCompletion`：告诉 shell“我这里没有候选，请用你默认的文件补全”。它是 `Suggest` 的 `#[default]` 变体，也就是当一个命令没有显式补全规则时的兜底行为。

> [!NOTE]
> 单看“候选集合”还不够，因为每个候选词本身也可能带描述。所以集合里的元素类型是 `SuggestItem`，它又分两种：
>
> - `Simple(String)`：只有候选文本；
> - `WithDescription(String, String)`：候选文本 + 描述。
>
> 候选文本是用户选中后会**插入到命令行**里的字符串；描述则是展示给用户看的辅助说明。

---

## 2. `suggest!`：用内联语法构造 `Suggest`

手写 `Suggest::Suggest(...)` 太啰嗦，所以 Mingling 提供了一个 `suggest!` 宏（**仅在 `comp` 特性下可用**）。它支持三种写法：

```rust
// ① 空建议：什么都不建议
suggest!()

// ② 简单候选（无描述）
suggest! { "--flag1", "--flag2" }

// ③ 带描述的候选： "文本": "描述"
suggest! {
    "--name": "User's name",
    "--age":  "User's age",
}

// ④ 混合写法：同一组里可以既有带描述的、也有不带描述的
suggest! {
    "--name": "User's name",
    "--verbose"
}
```

写成 `suggest!` 后，它会被展开成一个 `Suggest::Suggest(...)`，其中每个 `"文本": "描述"` 对应一个 `WithDescription`，每个单独的 `"文本"` 对应一个 `Simple`。

> [!TIP]
> 描述文字会以悬浮气泡 / 提示的形式展示给用户，适合用来解释一个标志“是干什么的”。如果候选本身自解释（比如文件名、子命令名），就用不带描述的写法即可。

---

## 3. `file_comp()`：退回 shell 的文件补全

有时候，你的补全函数判断下来“这个位置该填的是一个文件路径”，但你并不想自己枚举目录内容——直接把它交给 shell 最省事：

```rust
// 构造一个 FileCompletion 变体
Suggest::file_comp()
```

它等价于 `Suggest::FileCompletion`，是一个 `const fn`，可以放心地在任何地方调用。什么时候用？典型场景是“上一个词是 `--file` 或 `-f`”这类明显要接路径的参数。

```rust
#[completion(EntryTool)]
fn complete_tool(ctx: ShellContext) -> Suggest {
    // 用户刚输入了 --file，接下来应该填文件路径
    if ctx.filling_argument(["--file", "-f"]) {
        return Suggest::file_comp(); // 交给 shell 做文件补全
    }
    // 其它情况给一组固定候选
    suggest! { "build", "run", "test" }
}
```

> [!IMPORTANT]
> 注意 `filling_argument` 在开启 `picker` 特性后会被标记为 deprecated，因为它在部分 `ParserStyle` 下不可靠。第 5 篇会专门讨论这一点。在这里先用它展示“文件补全”的触发时机，如果没开 `picker` 就没有这个问题。

---

## 4. `combine()`：合并两组建议

如果不同分支各自产生了一组候选，你想把它们并起来，可以用 `combine()`：

```rust
pub fn combine(self, other: impl Into<Self>) -> Self
```

它的语义很直接：

- 若 `self` 和 `other` **都是** `Suggest::Suggest`，就把两个 `BTreeSet` 取并集返回（依然保持排序与去重）；
- 若 `self` 是 `Suggest::FileCompletion`，则**原样返回** `FileCompletion`，不管 `other` 是什么。

换句话说：**文件补全一旦“占了先”，就不会被后面的建议覆盖**。这也符合直觉——已经决定交给 shell 了，就不该再混入自定义候选。

```rust
// 两个候选集各自独立
let a: Suggest = ["foo", "bar"].into();
let b: Suggest = ["baz"].into();

// 合并后是 {bar, baz, foo}（BTreeSet 自动排序）
let combined = a.clone().combine(b);

// FileCompletion 与任何东西合并，结果仍是 FileCompletion
let still_file = Suggest::FileCompletion.combine(a);
assert_eq!(still_file, Suggest::FileCompletion);
```

---

## 5. 一个基于 `ShellContext` 返回不同建议的完整示例

把上面这些拼起来，就是一个“看上下文给建议”的典型补全函数。下面以 `greet` 命令为例：

```rust
#[completion(EntryGreet)]
fn complete_greet_entry(ctx: ShellContext) -> Suggest {
    // 分支一：正在补全 greet 后面的位置 → 给一组“名字”候选
    if ctx.previous_word == "greet" {
        return suggest! {
            "Bob": "Likes to pass messages",
            "Alice": "Likes to receive messages",
            "World"
        };
    }

    // 分支二：正在补全 --repeat 参数的值 → 这里刻意不提供建议
    if ctx.previous_word == "-r" || ctx.previous_word == "--repeat" {
        return suggest! {}; // 空建议集
    }

    // 分支三：用户正在输入 '-' 开头（想补全标志）→ 给出标志候选
    if ctx.current_word.starts_with('-') {
        return suggest! {
            "-r": "Number of repetitions",
            "--repeat": "Number of repetitions",
        };
    }

    // 兜底：不提供建议（也可改成 Suggest::file_comp()）
    suggest!()
}
```

这段代码展示了 `Suggest` 使用的**核心思路**：用 `ShellContext` 里的 `previous_word`、`current_word` 判断“用户现在处于命令行的哪个位置”，再返回对应的 `Suggest`。`ShellContext` 具体有哪些字段、每个字段代表什么，正是下一页的主题。

---

## 小结

`Suggest` 是补全结果的统一容器，只有“一组候选”和“文件补全”两种形态。`suggest!` 让你用内联语法快速构造候选，`file_comp()` 一键退回 shell 默认行为，`combine()` 负责把多组候选合并（且文件补全优先级最高）。

> **一句话总结**：补全函数返回的 `Suggest`，要么用 `suggest!` 塞进一组（可带描述的）候选，要么用 `file_comp()` 把难题甩回给 shell。

## 你可能还疑惑的点

### `suggest!` 里为什么有的写 `"文本"`、有的写 `"文本": "描述"`？

这是宏语法层面的区分：冒号左侧是候选文本，右侧是描述。不带冒号的写法相当于 `Simple(text)`，带冒号的写法相当于 `WithDescription(text, desc)`。两者可以混在同一个 `suggest!` 块里。

### `combine()` 为什么不提供“文件补全覆盖候选”的选项？

因为 `FileCompletion` 的语义是“让 shell 接管”，一旦决定接管，再叠加自定义候选只会产生矛盾。框架刻意让 `FileCompletion` 在合并时“吞掉”一切，保持行为可预测。

### 描述文字会被所有 shell 展示吗？

不一定。描述是否能显示、如何显示，取决于最终生成的那份补全脚本以及 shell 本身。第 4 篇会讲到脚本的生成与分发。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
