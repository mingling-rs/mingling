<h1 align="center">构建补全脚本</h1>
<p align="center">你写的补全函数，靠一份 shell 脚本才能真正“接上”用户按下的 Tab 键</p>

前面三页你都在写 Rust：开启 `comp`、用 `#[completion]` 注册补全函数、让函数返回 `Suggest`。但还有一个问题悬而未决——**shell 怎么知道该在用户按 `Tab` 时去调用你的程序？**

答案就是**补全脚本**。它是 shell 和你的程序之间的“翻译官”：当用户按下补全键，shell 根据脚本约定调用你的程序，把 `ShellContext` 信息作为参数传进去，你的程序把 `Suggest` 渲染成候选词打到 stdout，shell 再把这些候选词显示出来。这一页就讲清楚脚本是怎么生成、怎么命名、以及怎么让 shell 自动加载的。

> [!NOTE]
> 如果你对“程序怎么把 `Suggest` 变成 stdout 候选词”好奇，那是框架内部 `CompletionHelper` 干的事，你不需要关心。你只需要知道：**脚本会读 stdout**（这也是上一篇反复强调 stdout 必须干净的原因）。

---

## 1. 脚本在编译期自动生成

好消息是：脚本**完全不需要手写**。当 `comp` 特性开启时，`gen_program!()` 会在展开之初自动调用一次 `build_comp!()`，后者在**编译期**执行补全脚本的构建逻辑，然后把结果写到磁盘上，自己则展开为空（不留任何运行时代码）。

整个过程对你是透明的：

```rust
// 放在文件末尾，且必须在 comp 特性开启时才会触发脚本构建
gen_program!();
```

只要你在 `Cargo.toml` 里开了 `comp`，跑一次 `cargo build`，脚本就已经生成好了。

> [!TIP]
> 你也可以**手动**调用 `build_comp!()` 来自定义二进制名：
>
> ```rust
> // 使用当前包名（CARGO_PKG_NAME）
> mingling::macros::build_comp!();
>
> // 或指定一个具体的二进制名
> mingling::macros::build_comp!("mybin");
> ```
>
> 默认情况下 `gen_program!()` 内部就是调用无参的 `build_comp!()`，即使用 `CARGO_PKG_NAME`。

---

## 2. 输出目录与命名规则

脚本被写到 `target/mingling/` 目录下（目标目录通过 `cargo metadata` 解析得到）。命名规则是：

```plaintext
{二进制名}_comp{扩展名}
```

其中 `{二进制名}` 默认就是 `CARGO_PKG_NAME`。例如一个叫 `example-completion` 的包，会生成：

```file-tree
/target/mingling/example-completion_comp.ps1   # PowerShell 脚本
/target/mingling/example-completion_comp.zsh   # Zsh 脚本
/target/mingling/example-completion_comp.sh    # Bash 脚本
/target/mingling/example-completion_comp.fish  # Fish 脚本
```

> [!NOTE]
> 扩展名与 shell 的对应关系：`bash` → `.sh`、`zsh` → `.zsh`、`fish` → `.fish`、`powershell` → `.ps1`。脚本内部已经把二进制名替换进去了，直接 source 即可。

---

## 3. 支持哪几种 shell

`build_comp!()` 目前会为以下四种 shell 各生成一份脚本：

| shell      | 扩展名  | 状态    |
| ---------- | ------- | ------- |
| Bash       | `.sh`   | ✅ 生成 |
| Zsh        | `.zsh`  | ✅ 生成 |
| Fish       | `.fish` | ✅ 生成 |
| PowerShell | `.ps1`  | ✅ 生成 |

源码里其实还预留了 `Elvish`（`.elv`）和 `Nushell`（`.nu`）的模板，但**它们的补全逻辑尚未完善，暂时被排除在生成列表之外**（相关调用在源码里被注释掉了）。所以当前可用的就是上面四种。

> [!IMPORTANT]
> 四种脚本是**无条件全量生成**的，与目标平台无关。也就是说，即使在 Windows 上构建，也会生成 Bash/Zsh/Fish 脚本；反之亦然。你只需要挑选自己当前 shell 对应的那一份来加载。

---

## 4. 让 shell 自动 source 脚本

生成脚本只是第一步，还得让 shell **在启动时自动加载**它，补全才会生效。基本思路是：把脚本路径追加到你 shell 的配置文件里，用 `source`（或等价命令）执行。

以 Bash 为例，假设二进制名是 `example-completion`：

```bash,simulation
~# echo "source \"$(pwd)/target/mingling/example-completion_comp.sh\"" >> ~/.bashrc
```

其它 shell 的做法同理，只是配置文件与加载命令不同：

| shell      | 配置文件                     | 加载方式                     |
| ---------- | ---------------------------- | ---------------------------- |
| Bash       | `~/.bashrc`                  | `source ..._comp.sh`         |
| Zsh        | `~/.zshrc`                   | `source ..._comp.zsh`        |
| Fish       | `~/.config/fish/config.fish` | `source ..._comp.fish`       |
| PowerShell | `$PROFILE`                   | `. ..._comp.ps1`（点号加载） |

> [!TIP]
> 把脚本路径写成**绝对路径**最稳妥，避免因为当前工作目录变化而找不到文件。加载之后，重开一个终端（或重新 `source` 配置文件），再试试在你命令后面按 `Tab`，就能看到补全候选了。

---

## 5. 完整流程回顾

到这里，整个补全链路就闭环了。用一张图把它串起来：

```mermaid
flowchart LR
    A[写补全函数<br/>#[completion]] --> B[gen_program! 在编译期<br/>调用 build_comp!]
    B --> C[生成四种 shell 脚本<br/>到 target/mingling/]
    C --> D[shell 启动时 source 脚本]
    D --> E[用户按 Tab]
    E --> F[脚本调用程序并传 ShellContext]
    F --> G[程序返回 Suggest 渲染到 stdout]
    G --> H[shell 显示候选词]
```

> [!NOTE]
> 这个流程里有两处“编译期”与“运行期”的分工：**脚本生成**发生在编译期（`build_comp!()`），**补全计算**发生在运行期（用户按 `Tab` 时调用你的程序）。理解这一点，就能明白为什么 `gen_program!()` 必须放在文件末尾、以及为什么 stdout 必须保持干净。

---

## 小结

补全脚本是 shell 与你程序之间的桥梁，它由 `gen_program!()` 在编译期自动调用 `build_comp!()` 生成，输出到 `target/mingling/`，命名为 `{二进制名}_comp{扩展名}`，覆盖 Bash / Zsh / Fish / PowerShell 四种 shell。你只需在 shell 配置里 `source` 对应脚本即可启用。

> **一句话总结**：开启 `comp` 后，`gen_program!()` 会在编译期自动把四种 shell 的补全脚本生成到 `target/mingling/`，你 source 一下就能用。

## 你可能还疑惑的点

### 为什么脚本生成在编译期，而不是运行时？

因为生成脚本只需要“二进制名”这个信息，与运行状态无关，放在编译期能保证每次构建产物都自带最新脚本，省去运行时开销。这也是 `build_comp!()` 会“展开为空”的原因——它只做编译期的副作用。

### 我可以只生成某一种 shell 的脚本吗？

目前 `build_comp!()` 会一次性生成全部四种脚本，没有只生成某一种的开关。你只需加载自己 shell 对应的那一份，多出来的脚本不影响使用。

### Elvish 和 Nushell 为什么不支持？

源码里已经预留了它们的模板，但注释明确说明“补全逻辑尚未完成，暂时从生成列表里排除”。等它们完善后，大概率会以同样的方式补上。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
