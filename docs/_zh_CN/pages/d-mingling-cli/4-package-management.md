<h1 align="center">管理安装的命令行</h1>
<p align="center">
    安装、启用、卸载你的命令行程序
</p>

写完一个 Mingling 程序，你总会想把它真正装进自己的环境里跑一跑：不只是 `cargo run`，而是像系统里其他命令一样，随时在终端里敲它的名字就能用。

`mling` 的包管理命令就是干这个的：它把你的项目**装进 Mingling 的包列表**，让你能启用、禁用、查看、卸载。比起手写脚本或记一堆路径，这套命令把"装一个自己写的 CLI"这件事收敛成了几个清晰的动词。

## 先确保 mling 本身装对了

在管你的包之前，先确认 `mling` 自己装得对。这里有个常见的坑要避开：

> [!WARNING]
> 不建议用 `cargo install` 从 crates.io 安装 `mingling-cli`，因为它**不包含初始化脚本**。正确做法是去 [GitHub releases](https://github.com/mingling-rs/mingling/releases) 下载预构建版本，再加载 release 里附带的 `load_mling` 脚本完成安装。

`mling` 会随 `mingling@0.4` 及之后的版本一起发布，预构建包就在那里，照着 README 加载 `load_mling` 即可。

## 安装项目：mling install

在项目目录里，一句命令把当前项目装进 Mingling 包列表：

```bash
mling install
```

它实际做了三件事：用 `cargo build --release` 构建你的程序、把产物（可执行文件 + 补全脚本）复制到包目录、然后在数据目录下登记成 `名称@版本` 的形式：

```bash,simulation
~# mling install
Installed: /home/you/.local/share/mingling/packages/your-cli@0.1.0
Copy: /home/you/.local/share/mingling/packages/your-cli@0.1.0/your-cli
```

> [!TIP]
> 想在安装后**立即启用**，可以加 `--enable`：`mling install --enable`。它会装完直接帮你跑一次 `pkg-enable`，省一步手动操作。

## 启用与禁用：pkg-enable / pkg-disable

安装只是把文件放进了包列表，要让命令真正可用，还需要**启用**它：

```bash
mling pkg-enable your-cli@0.1.0
```

启用后（按 README 的说法，**重启一下你的 shell**），就能直接敲命令了：

```bash,simulation
~# your-cli
Hello, Mingling!
```

当你测试完了、不想让这个命令继续占着环境，可以禁用掉：

```bash
mling pkg-disable your-cli
```

> [!NOTE]
> `pkg-enable` 接受的是"包规格"：`your-cli`、`your-cli@0.1`、`your-cli@0.1.0` 都可以，它会选一个匹配的最新版本。而 `pkg-disable` 只接受包名（不带 `@`），一次禁用一个包。

## 查看与卸载：pkg-show / uninstall

想看本地到底装了哪些包、哪个被启用，用 `pkg-show`：

```bash
mling pkg-show
```

它会列出已安装的包及其版本；被启用的包会以高亮形式标出当前启用的版本。

不再需要某个包时，用 `uninstall` 卸载：

```bash
mling uninstall your-cli
```

`uninstall` 支持几种写法：

| 写法                               | 作用                           |
| ---------------------------------- | ------------------------------ |
| `mling uninstall`                  | 在项目内卸载当前项目对应的版本 |
| `mling uninstall <name>`           | 卸载该包的所有已安装版本       |
| `mling uninstall <name>@<version>` | 只卸载指定版本                 |

## 命令速查

把包管理相关的命令收拢成一张表：

| 命令                       | 作用                                 |
| -------------------------- | ------------------------------------ |
| `mling install`            | 构建并安装当前项目到 Mingling 包列表 |
| `mling install --enable`   | 安装后立即启用                       |
| `mling pkg-enable <name>`  | 启用指定包                           |
| `mling pkg-disable <name>` | 禁用指定包                           |
| `mling pkg-show`           | 查看本地已安装的包                   |
| `mling uninstall <name>`   | 卸载指定包（或指定版本）             |

---

## 小结

`mling` 的包管理，把"装一个自己写的 CLI"拆成了几个清晰的动词：`install` 装进包列表，`pkg-enable` 启用让它可用，`pkg-show` 查看，`pkg-disable` 临时停用，`uninstall` 彻底卸载。

记住这条主线就够用了：

1. 安装用 `mling install`（要立刻可用就加 `--enable`）。
2. 启用 `mling pkg-enable <name>`、停用 `mling pkg-disable <name>`。
3. 查看 `mling pkg-show`，卸载 `mling uninstall <name>`。

## 你可能还疑惑的点

### install 和 pkg-enable 有什么区别？

`install` 负责**构建并放置文件**（把程序复制进包目录）；`pkg-enable` 负责**启用**（把某个包标记为"可用"）。所以完整流程是：先 `install`，再 `pkg-enable`，二者缺一不可——这也是为什么有 `install --enable` 这个一步到位的组合。

### pkg-disable 和 uninstall 有什么区别？

`pkg-disable` 只是**停用**（命令不再可用），但文件还留在包列表里，随时可以再 `pkg-enable` 回来；`uninstall` 是**删除**，文件从磁盘上清掉，要再用得重新 `install`。

### 为什么 cargo install 不推荐？

`cargo install` 只安装编译好的二进制，**不会带上 Mingling 所需的初始化脚本**（比如 `load_mling`）。少了它，环境就没法正确初始化。因此官方建议从 GitHub release 下载预构建版本，并加载其附带的 `load_mling` 脚本。

<p align="center" style="font-size: 0.85em; color: gray;">
    Written by @Weicao-CatilGrass
</p>
