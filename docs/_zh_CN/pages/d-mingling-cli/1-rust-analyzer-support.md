<h1 align="center">Rust Analyzer 支持</h1>
<p align="center">
    把 Mlint 检查无缝嵌入 Rust Analyzer 的实时诊断
</p>

平时写代码，你最想要的状态是"边写边发现问题"，而不是等代码写完、再手动跑一遍检查。可现实里往往有两套检查各自为政：一边是 Mlint 的代码质量规则，一边是 `cargo check` / `cargo clippy` 的编译诊断，你得分别跑、分别看。

Mingling CLI 的 `ra-lint-*` 系列命令，就是来把这两条线**合并成一条**的：它们在一条命令里同时跑 lint 和编译器检查，再把结果合并输出。于是你只需把它交给 Rust Analyzer，编辑器里就能同时看到"代码质量问题"和"编译错误"。

## 三个 `ra-lint-*` 命令

先看一张表，把这三个命令的作用对齐：

| 命令             | 作用                                                       |
| ---------------- | ---------------------------------------------------------- |
| `ra-lint`        | 只跑 `mling lint`，并按 Rust Analyzer 能解析的格式输出结果 |
| `ra-lint-check`  | 跑 `mling lint` + `cargo check`，合并输出两份诊断          |
| `ra-lint-clippy` | 跑 `mling lint` + `cargo clippy`，合并输出两份诊断         |

它们的共同点，是都**面向 Rust Analyzer 输出**：内部会自动带上 `--message-format=json`，让 RA 能逐条解析诊断、定位到具体行列；同时也会带上 `--workspace`，检查的是整个 workspace，而不是只盯着你当前所在的那个包。

> [!NOTE]
> 换句话说，`ra-lint-check` 和 `ra-lint-clippy` 的差别只在于第二步用哪个编译器检查：`check` 快、够日常用；`clippy` 更严格，会额外给你一堆风格与最佳实践建议。两者第一步的 `mling lint` 完全一样。

## 让 Rust Analyzer 接管检查

要把它们接进编辑器，只需要改 Rust Analyzer 的配置文件（VS Code 里通常是工作区的 `.vscode/settings.json`）：

```jsonc
{
  // 用 `mling ra-lint-check` 接管 Rust Analyzer 的 check
  "rust-analyzer.check.overrideCommand": ["mling", "ra-lint-check"],
  "rust-analyzer.checkOnSave": true,
}
```

这样一来，Rust Analyzer 原本调用 `cargo check` 的动作，就被 `mling ra-lint-check` 替换掉了。于是每次保存（`checkOnSave` 为 `true`）时，你会同时拿到：

- Mlint 报告的代码质量问题；
- `cargo check` 报告的编译诊断。

两者被合并进同一个输出流，编辑器能像对待普通编译错误一样，把它们标黄、标红、显示在"问题"面板里。

> [!TIP]
> 如果你更想要 Clippy 的严格建议，把 `overrideCommand` 里的值换成 `["mling", "ra-lint-clippy"]` 即可。两者用法完全一致，只是第二步不同。

## 一条命令的完整示例

在不经过编辑器的前提下，你也可以直接在终端里体验 `ra-lint-check` 做了什么：

```bash
mling ra-lint-check
```

它会先跑 `mling lint`，再跑 `cargo check`，最后把两边的诊断合并打印。相比手动 `mling lint && cargo check`，它省去了"结果散在两处、需要自己比对"的麻烦。

> [!IMPORTANT]
> 这套整合目前依托于 Mlint，而 Mlint 本身还处于**开发中**状态（详见本系列「使用 Mlint 检查 Mingling 代码」一页）。`ra-lint-*` 的输出格式会随 Mlint 一起演进，接入生产流程前请先确认版本行为。

---

## 小结

`ra-lint-check` 与 `ra-lint-clippy` 的价值，在于把"代码质量检查"和"编译诊断"**收进同一条命令、同一个输出流**。你只要在 Rust Analyzer 的配置里写上一行 `"rust-analyzer.check.overrideCommand"`，编辑器就能同时反馈两类问题，不用再手动来回切。

记住这三点就够用了：

1. `ra-lint-check` = lint + `cargo check`，`ra-lint-clippy` = lint + `cargo clippy`。
2. 用 `"rust-analyzer.check.overrideCommand": ["mling", "ra-lint-check"]` 接管 check。
3. 三个命令都会自动带上 `--workspace` 和 `--message-format=json`。

## 你可能还疑惑的点

### `ra-lint-check` 和 `ra-lint-clippy` 该选哪个？

日常开发建议先上 `ra-lint-check`：它快，反馈足够及时。等你想要更严格、更全面的风格审查时，再切到 `ra-lint-clippy`。两者可以按需来回换，配置只差一个命令名。

### `ra-lint` 和 `ra-lint-check` 有什么区别？

`ra-lint` **只跑 Mlint**，不碰 `cargo check`；`ra-lint-check` 则是"lint + check"二合一。如果你只想在编辑器里看到 Mlint 的报告、不想引入编译检查，那就用 `ra-lint`。

### 为什么一定要输出 JSON 格式？

Rust Analyzer 依赖结构化的诊断数据（文件路径、行列号、级别、消息）才能在编辑器里精确定位。`--message-format=json` 就是给 RA 提供这种"机器可读"的格式，普通人类反而不必关心它。

<p align="center" style="font-size: 0.85em; color: gray;">
    Written by @Weicao-CatilGrass
</p>
