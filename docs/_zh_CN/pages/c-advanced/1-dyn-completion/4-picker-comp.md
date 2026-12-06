<h1 align="center">和 arg-picker 一起使用</h1>
<p align="center">当补全遇上 `arg!` 参数解析，既要避免重复建议，也要小心那些 deprecated 的方法</p>

前面的补全示例里，你已经见过 `arg!` 的身影——它来自 `picker` 特性，用来声明并解析命令行参数（如 `-r`/`--repeat`）。当**补全系统**和 **picker** 同时启用时，两者会共享同一套参数声明，于是衍生出一些需要特别处理的问题：如何判断用户是否在填某个 `arg!` 声明的标志？如何避免把“用户已经输入过的参数”再建议一遍？以及为什么某些方法在 `picker` 下被标记为 deprecated？这一页就把这些坑一次讲清。

> [!NOTE]
> 如果你还没接触过 `picker`，可以先回到本教程讲解 `arg!` / `pick_or` 的章节补个课。这一页默认你已经知道 `arg![repeat: u8, 'r']` 是在声明一个“短标志 `-r`、长标志 `--repeat`、类型为 `u8`”的参数。

---

## 1. 判断是否在填某个 `arg!` 声明的标志

补全函数最常做的判断之一，就是“用户是不是刚输入了 `-r` 或 `--repeat`，接下来要填它的值”。在示例 `examples/example-completion/src/main.rs` 里，这是通过检查 `ctx.previous_word` 完成的：

```rust
#[completion(EntryGreet)]
fn complete_greet_entry(ctx: ShellContext) -> Suggest {
    // ...

    // 当用户刚输入了 -r 或 --repeat 时
    if ctx.previous_word == "-r" || ctx.previous_word == "--repeat" {
        return suggest! {}; // 不提供建议（这个位置通常由 shell 继续处理）
    }

    // ...
}
```

这里的 `-r` 与 `--repeat` 正是 `arg![repeat: u8, 'r']` 所声明的短/长标志。换句话说，**补全函数通过 `previous_word` 与 `arg!` 声明的标志名对齐**，来判断“光标是否正落在某个参数的值的位置”。

> [!TIP]
> 如果你希望这个位置退回文件补全，把 `suggest! {}` 换成 `Suggest::file_comp()` 即可。选择“空建议”还是“文件补全”，取决于这个参数后面期望填的是什么。

---

## 2. 去掉用户已输入过的参数：`retain` 逻辑

当用户在命令行里敲 `-` 想补全标志时，你可能会给出 `-r`、`--repeat` 两条候选。但如果用户**已经输入过** `-r`，再建议 `-r` 就没意义了，甚至会造成重复。示例代码用一段 `retain` 逻辑来解决：

```rust
// 当用户正在输入 '-' 开头的内容（想补全标志）时
if ctx.current_word.starts_with('-') {
    // 收集用户已经在命令行里输入过的所有词
    let typed: Vec<&str> = ctx.all_words.iter().map(String::as_str).collect();

    // 先给出完整的标志候选
    let mut set = suggest! {
        "-r": "Number of repetitions",
        "--repeat": "Number of repetitions",
    };

    // 把“已经被输入过的标志”从候选里去掉，避免重复建议
    if let Suggest::Suggest(items) = &mut set {
        items.retain(|item| !typed.contains(&item.suggest().as_str()));
    }
    return set;
}
```

核心思路分三步：

1. 用 `ctx.all_words` 拿到用户已经输入的全部词；
2. 用 `suggest!` 构造完整的标志候选集；
3. 用 `BTreeSet::retain` 把“已经出现在 `typed` 里”的候选项剔除。

> [!IMPORTANT]
> 这里直接拿 `ctx.all_words` 做**精确字符串匹配**（`contains(&item.suggest().as_str())`），而不是依赖框架某个“自动去重”方法。这正是接下来要说的重点：在 `picker` 下，框架自带的那几个去重/判断方法不可靠，需要你像这样**手动过滤**。

---

## 3. `strip_typed_argument` 在 picker 下已 deprecated

你可能会好奇：明明框架提供了 `strip_typed_argument`（以及 `filling_argument`、`typing_argument`、`get_typed_arguments` 等）来做“去重”，为什么示例还要手动 `retain`？

答案就写在源码里。`suggest.rs` 中 `strip_typed_argument` 的 deprecation 注释是：

> When using the `picker` feature, this method does not work under all `ParserStyle` settings and should be avoided in favor of alternative completion filtering approaches.

翻译过来就是：**开启 `picker` 特性后，这些方法在部分 `ParserStyle` 设置下无法正常工作，应改用其它过滤方式**。同样的 deprecation 标注也出现在 `ShellContext` 的 `filling_argument`、`filling_argument_first`、`typing_argument`、`get_typed_arguments` 上。

所以示例里没有调用 `ctx.strip_typed_argument(...)`，而是手写了上面那段 `retain` 逻辑——这正是“改用其它过滤方式”的推荐做法。

> [!CAUTION]
> 如果你**同时开启了 `comp` 和 `picker`**，编译时这些 deprecated 方法会触发警告。最稳妥的做法是：判断“是否在填标志”用 `ctx.previous_word == "..."` 这种**直接比较**；去重用 `ctx.all_words` + `retain` 这种**手动过滤**。

---

## 4. 完整对照：直接比较 vs. deprecated 方法

把“推荐写法”和“应避免的写法”放在一起对照，会更直观：

```rust
#[completion(EntryGreet)]
fn complete_greet_entry(ctx: ShellContext) -> Suggest {
    // ✅ 推荐：直接用 previous_word 比较，判断是否在填某个标志
    if ctx.previous_word == "-r" || ctx.previous_word == "--repeat" {
        return suggest! {};
    }

    // ✅ 推荐：手动 retain，去掉已输入过的标志
    if ctx.current_word.starts_with('-') {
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

    suggest!()
}
```

```rust
// ❌ 在开启 picker 时，这些方法可能在某些 ParserStyle 下失效
// if ctx.filling_argument(["--repeat", "-r"]) { ... }
// if ctx.typing_argument() { ... }
// ctx.strip_typed_argument(suggest! { ... })
```

> [!NOTE]
> 如果你**没有**开启 `picker`，这些 deprecated 方法其实是可用的，而且写起来更简洁。这里的“应避免”是**仅针对同时开启 `picker` 的场景**。是否开启 `picker`，取决于你是否用到 `arg!`/`pick_or` 这套参数解析。

---

## 5. 回到全貌：`arg!` 声明与补全保持一致

最后强调一个容易被忽略的**维护性要点**：`arg!` 声明的标志名，和补全函数里硬编码的 `"-r"`、`"--repeat"` 是**两份独立的字符串**。当你改了 `arg![repeat: u8, 'r']` 里的标志名，别忘了同步改补全函数里的 `previous_word` 判断和候选列表，否则补全会和真实参数对不上。

> [!TIP]
> 在团队或长期维护的项目里，可以考虑把这些标志名提取成常量，让 `arg!` 声明与补全逻辑引用同一份，减少“改了一处忘了另一处”的风险。

---

## 小结

补全与 `picker` 共存时，核心有两点：用 `ctx.previous_word` 直接比较来判断“是否在填某个 `arg!` 标志”；用 `ctx.all_words` + `retain` 手动去掉用户已输入过的参数。同时要意识到 `strip_typed_argument` 等一批方法在 `picker` 下已被 deprecated，应避免依赖。

> **一句话总结**：开 `picker` 后，把“判断位置”和“去重”都改成手动实现（`previous_word` 比较 + `all_words`/`retain`），别依赖那批 deprecated 的辅助方法。

## 你可能还疑惑的点

### 为什么这些方法只在 `picker` 下失效？

`picker` 支持多种 `ParserStyle`（参数解析风格），不同风格下 `ShellContext` 的某些字段语义会变化，导致基于固定假设实现的方法（比如“上一个词等于标志”）不再可靠。框架因此统一把它们标记为 deprecated，引导你改用与具体风格解耦的手动判断。

### 手动 `retain` 和 `strip_typed_argument` 有什么本质区别？

`strip_typed_argument` 内部也是调用 `get_typed_arguments()` 再 `retain`，逻辑类似，但它在 `picker` 下对“哪些词算已输入”的判断可能出错。手动 `retain` 让你完全掌控匹配规则（这里是精确字符串匹配），因此更稳妥。

### 如果我没开 `picker`，还能用 `filling_argument` 吗？

可以。deprecation 的触发条件是 `feature = "picker"`。没开 `picker` 时这些方法完全可用，且写起来更简洁，是当时推荐的简洁写法。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
