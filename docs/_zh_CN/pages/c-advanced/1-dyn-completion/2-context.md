<h1 align="center">Shell 上下文</h1>
<p align="center">补全函数里判断“该建议什么”的全部依据，都装在一个 `ShellContext` 里</p>

前面两页你已经知道：补全函数接收一个 `ShellContext`，返回一个 `Suggest`。但 `ShellContext` 到底是什么、里面有哪些字段、每个字段对应命令行的哪一部分？这一页把它的 8 个字段和常用方法逐一拆开，让你能精准地根据用户输入做决策。

> [!NOTE]
> 回到上一篇（[动态补全建议](./1-suggestion.md)）里的例子，你会看到 `ctx.previous_word`、`ctx.current_word`、`ctx.all_words` 这些字段。它们都来自 `ShellContext`，是判断“用户现在处于命令行哪个位置”的关键。

---

## 1. 8 个字段，对应命令行的不同切片

`ShellContext` 完整地描述了一次补全触发时，用户命令行的当前状态。先看它的定义：

```rust
pub struct ShellContext {
    /// 完整的命令行
    /// 对应 shell 标志：[-f, --command-line]
    pub command_line: String,

    /// 光标位置
    /// 对应 shell 标志：[-C, --cursor-position]
    pub cursor_position: usize,

    /// 当前正在输入的词
    /// 对应 shell 标志：[-w, --current-word]
    pub current_word: String,

    /// 上一个词（光标前面的那个词）
    /// 对应 shell 标志：[-p, --previous-word]
    pub previous_word: String,

    /// 命令名
    /// 对应 shell 标志：[-c, --command-name]
    pub command_name: String,

    /// 词索引（当前词在整条命令里的位置）
    /// 对应 shell 标志：[-i, --word-index]
    pub word_index: usize,

    /// 所有词（整条命令按空格拆分后的完整列表）
    /// 对应 shell 标志：[-a, --all-words]
    pub all_words: Vec<String>,

    /// 标识当前补全上下文的 shell 类型
    /// 对应 shell 标志：[-F, --shell-flag]
    pub shell_flag: ShellFlag,
}
```

这 8 个字段可以从不同“粗细”的粒度去看一条命令。下面逐一来解释它们的用途：

| 字段              | 类型          | 用途                                                                          |
| ----------------- | ------------- | ----------------------------------------------------------------------------- |
| `command_line`    | `String`      | 完整命令行原文，适合做整体判断或调试                                          |
| `cursor_position` | `usize`       | 光标在第几个字节/字符处，精确定位用户正在编辑的位置                           |
| `current_word`    | `String`      | 光标所在的、正在输入的那个词，最常用于判断“是否以 `-` 开头”                   |
| `previous_word`   | `String`      | 光标前一个词，最常用于判断“上一个参数是不是某个标志”                          |
| `command_name`    | `String`      | 正在执行的命令名，适合区分不同命令的补全                                      |
| `word_index`      | `usize`       | 当前词在整条命令里的序号，适合判断“这是第几个参数”                            |
| `all_words`       | `Vec<String>` | 全部已输入的词，适合“去掉用户已经输入过的标志”这类去重逻辑                    |
| `shell_flag`      | `ShellFlag`   | 触发补全的是 bash / zsh / fish / powershell 中的哪一个，适合做 shell 特定处理 |

> [!TIP]
> 最常用的两个字段是 `previous_word` 和 `current_word`：
>
> - 用 `previous_word == "--file"` 判断“上一个词是 `--file`，所以现在该填文件”；
> - 用 `current_word.starts_with('-')` 判断“用户正在敲一个标志”。

---

## 2. 常用方法：把判断逻辑封装起来

除了裸字段，`ShellContext` 还提供了几个方法，帮你把最常见的判断写得更可读。它们的签名和用途如下：

```rust
// 检查某个标志是否在命令行里“恰好出现一次”
pub fn filling_argument_first(&self, flag: impl Into<Flag>) -> bool

// 检查“上一个词”是否匹配给定的任一标志
pub fn filling_argument(&self, flag: impl Into<Flag>) -> bool

// 检查用户是否正在输入一个以 '-' 开头的标志
pub fn typing_argument(&self) -> bool

// 过滤掉用户已经输入过的标志参数
pub fn strip_typed_argument(&self, suggest: Suggest) -> Suggest

// 收集命令行里所有以 '-' 开头的标志
pub fn get_typed_arguments(&self) -> HashSet<String>
```

- `filling_argument(["--file", "-f"])`：返回 `true` 表示“上一个词是 `--file` 或 `-f`”，即用户接下来大概率要填这个标志的参数。
- `filling_argument_first(["--insert", "-i"])`：在 `filling_argument` 的基础上再加一层“这个标志只出现一次”，用于“某个标志只该出现一次”的场景。
- `typing_argument()`：判断当前词是否以 `-` 开头；在 Windows 上空词也算“正在输入标志”，以适配不同 shell 的行为差异。
- `get_typed_arguments()`：收集 `all_words` 里所有 `-` 开头的词，常用于“去重”。
- `strip_typed_argument(suggest)`：内部先调 `get_typed_arguments()`，再从 `suggest` 里 `retain` 掉已经被输入的标志。

> [!IMPORTANT]
> 上面这 5 个方法在开启 `picker` 特性后**全部会被标记为 deprecated**，原因是它们在部分 `ParserStyle` 设置下不可靠。第 5 篇会专门说明在 `picker` 下该如何改用其它方式。如果你目前**没有**开启 `picker`，这些方法完全可用。

---

## 3. 一个用 `ShellContext` 方法写补全的例子

把字段和方法结合起来，可以写出更清晰的补全逻辑：

```rust
#[completion(EntryTool)]
fn complete_tool(ctx: ShellContext) -> Suggest {
    // 上一个词是 --file / -f → 接下来应该填文件路径
    if ctx.filling_argument(["--file", "-f"]) {
        return Suggest::file_comp();
    }

    // 用户正在输入一个标志（以 '-' 开头）→ 给出标志候选
    if ctx.typing_argument() {
        return suggest! {
            "--file": "Path to the input file",
            "--verbose": "Enable verbose output",
        };
    }

    // 其它情况不提供建议
    suggest!()
}
```

---

## 4. 最容易被忽略的坑：stdout 不能有杂音

在读完字段和方法之后，有一个**极其重要、也极其容易踩**的约束必须单独强调：**补全脚本是通过读取程序 stdout 来拿候选词的**，所以补全逻辑触发之前，你的程序**不能输出任何东西**。

这条注释直接来自示例源码 `examples/example-completion/src/main.rs`：

```rust
fn main() {
    let program = ThisProgram::new();

    // TIP: 补全脚本会读取 stdout，
    // 所以在 CMDCompletion 被派发之前，务必保证没有任何输出产生。
    program.exec_and_exit();
}
```

如果你在 `main` 里提前 `println!` 了调试信息、启动日志之类的东西，shell 就会把这些文本误当成候选词，导致补全结果完全错乱。

> [!CAUTION]
> 补全触发时，程序输出到 stdout 的**每一行**都可能被 shell 当作一个候选词。调试信息请走 `stderr`，或干脆在补全路径上保持静默。

---

## 小结

`ShellContext` 是补全函数唯一的“眼睛”：8 个字段描述了完整命令行、光标、当前词、上一个词、命令名、词索引、所有词、shell 类型；若干方法则把“判断是否在填某个标志”这类逻辑封装成可读调用。但记住，补全逻辑触发前 stdout 必须保持干净。

> **一句话总结**：补全函数靠 `ShellContext` 看清用户“正在敲什么、敲到哪了”，再用这些信息决定返回什么 `Suggest`，但前提是 stdout 绝不能有杂音。

## 你可能还疑惑的点

### 为什么要区分 `previous_word` 和 `current_word`？

因为补全发生在“用户还没敲完”的那一刻。`current_word` 是光标所在的、尚未完成的词（比如刚敲了 `--rep`）；`previous_word` 是它前面那个已经敲完的词（比如 `greet`）。二者配合才能判断“现在到底在填哪个位置”。

### `cursor_position` 和 `word_index` 有什么区别？

`cursor_position` 是**字节级**的光标位置，反映你在整条命令字符串里的绝对位置；`word_index` 是**词级**的序号，表示当前词是整条命令的第几个词。前者精细、后者更符合“参数序号”的直觉，按需选用。

### 为什么 Windows 上空词也算“正在输入标志”？

不同 shell 在补全时对 `current_word` 的填充行为有差异，Windows 上部分场景会拿到空字符串。框架为兼容性做了特判：Windows 上空词视为“正在输入标志”，让补全体验更一致。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
