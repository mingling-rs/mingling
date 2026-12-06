<h1 align="center">使用 Mlint 检查 Mingling 代码</h1>
<p align="center">
    用 Mlint 守住你的 Mingling 代码质量
</p>

写 Rust 时，编译器能帮你抓类型错误，但抓不到"写法不符合框架惯例"这种更微妙的问题。比如在 Mingling 里，一个本该返回退出码的地方直接调了 `exit()`，编译器不会报错，程序也能跑——但这恰恰绕过了框架的退出码机制，埋下隐患。

Mlint（Mingling Linter）就是专门盯这类问题的检查器：它不看你有没有类型错误，而是看你的**代码有没有踩中 Mingling 的坑**。`mling` 把它做成了 `lint` 命令，让你随时能跑一次体检。

> [!IMPORTANT]
> Mlint 目前仍处于**开发中**状态（README 里明确标注了 "Linter (In Development)"），规则数量和输出格式都还会继续变化。现在用它来做自查完全没问题，但别把它当成已经稳定的生产门槛。

## 检查当前包：mling lint

最常用的用法，是在项目目录里直接跑：

```bash
mling lint
```

它会检查**当前包**（也就是你所在目录所属的那个 workspace 成员）的代码质量。默认情况下，它只挑出代码问题，不牵扯编译。

## 检查整个 workspace：mling lint --workspace

如果你的项目是一个多成员的 workspace，想在根目录一次性把所有成员都查一遍，加上 `--workspace`：

```bash
mling lint --workspace
```

这个标志会遍历每一个 workspace 成员，而不是只盯着当前包。对于"一个仓库里放了主程序和几个辅助 crate"的典型结构，这能帮你一次性看全。

## 看不懂报告？用 explain

Mlint 的报告里会带一个 **lint 名**（比如 `direct_exit_invoke`）。如果你不知道这条规则到底在说什么，别猜，用 `explain` 问它：

```bash
mling explain <LINT>
```

例如：

```bash
mling explain direct_exit_invoke
```

它会打印这条 lint 的标题、作者、默认级别，以及一段解释：

```bash,simulation
~# mling explain direct_exit_invoke
Direct Exit Invocation

  Name   : #[mlint[warn(direct_exit_invoke)]
  Author : Weicao-CatilGrass

Detects direct `exit(...)` calls (i.e. `std::process::exit`) inside
functions annotated with `#[chain]`, `#[renderer]`, `#[command]`,
`#[completion]`, or `#[help]`.
```

> [!TIP]
> 忘了某个 lint 的确切名字时，可以随便传一个不存在的名字试试——`explain` 会报 "No such lint"，并顺带把**当前可用的所有 lint 名**列出来，正好当目录用。

## 命令速查

| 命令                     | 作用                          |
| ------------------------ | ----------------------------- |
| `mling lint`             | 检查当前包的代码质量          |
| `mling lint --workspace` | 检查整个 workspace 的所有成员 |
| `mling explain <LINT>`   | 解释某个 lint 的含义          |

---

## 小结

Mlint 是 Mingling 的"代码体检工具"：`mling lint` 检查当前包，加 `--workspace` 检查整个 workspace，看不懂报告时用 `mling explain <LINT>` 查含义。它抓的是编译器不管、但会伤到框架正确用法的那些坑。

记住这三点就够用了：

1. `mling lint` 查当前包，`mling lint --workspace` 查全 workspace。
2. `mling explain <LINT>` 解释任何一条 lint。
3. Mlint 还在开发中，规则与输出会持续演进。

## 你可能还疑惑的点

### lint 和 cargo check / clippy 有什么区别？

`cargo check` 检查的是**能否编译**，`cargo clippy` 检查的是**通用 Rust 风格**，而 Mlint 检查的是**Mingling 框架特有的正确用法**（比如是否绕过了框架机制）。三者互补，不重叠。想让它们一起跑，可以参考本系列「Rust Analyzer 支持」一页的 `ra-lint-check` / `ra-lint-clippy`。

### 为什么默认只查当前包，不直接查全部？

为了快和聚焦。大多数时候你只关心自己正在改的那个包，查整个 workspace 会拖慢反馈。需要看全局时，显式加 `--workspace` 就行。

### 我可以关掉某条 lint 吗？

Mlint 支持在代码里用 `#[mlint(allow(...))]`、`#[mlint(warn(...))]`、`#[mlint(deny(...))]` 这类属性做逐处覆盖（具体语法以你当前版本为准）。这属于 Mlint 自身的特性，`explain` 输出的 `Name` 行里那个 `warn(...)` 里的内容，就是该 lint 的默认级别。

<p align="center" style="font-size: 0.85em; color: gray;">
    Written by @Weicao-CatilGrass
</p>
