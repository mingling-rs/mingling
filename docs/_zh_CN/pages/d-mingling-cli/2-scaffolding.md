<h1 align="center">通过模板创建项目</h1>
<p align="center">
    从模板一键生成项目骨架，再按清单补全
</p>

写一个新的 Mingling 项目，最枯燥的部分不是业务逻辑，而是**搭骨架**：`Cargo.toml` 怎么配、目录怎么摆、入口和子命令怎么组织。这些步骤几乎每个项目都一样，却又琐碎得让人提不起劲。

`mling` 的项目脚手架（`proj-init`）就是来解决这件事的：它从一个**模板仓库**里拉取现成骨架，生成一个 `checklist.toml` 让你填几个关键项，再据此把整个项目"展开"出来。你不需要从零手写，只需要回答"这个项目叫什么、要哪些东西"。

## 第一步：设置模板源

模板从哪里来，由 `mling` 的一个配置项决定。先用 `cfg` 把它设置好：

```bash
mling cfg tmpl-source https://github.com/mingling-rs/tmpl.git
```

`cfg` 是 `mling` 的配置命令，这里把 `tmpl-source` 这个键的值设成了模板仓库地址。如果你不设置，`mling` 会退回默认的 `mingling-rs/tmpl` 仓库。

> [!TIP]
> `cfg` 还有几种读法值得记住：`mling cfg <KEY>` 打印单个键的值；`mling cfg <KEY> --pair` 以 `"key" = "value"` 的形式输出；不带参数直接 `mling cfg` 会列出全部配置项，可以配合 `grep` 查找。

## 第二步：用模板初始化项目

设置好模板源后，就能用 `proj-init` 指定要用的模板。模板的写法是 `<ref>@<variant>`，`ref` 是仓库里的标签 / 分支 / 提交哈希，`variant` 是仓库里的一个子目录（即"哪一种模板变体"）：

```bash
mling proj-init 0.4@basic
```

这条命令的意思是：用模板源的 `0.4` 这个标签下的 `basic` 变体来初始化项目。执行后，`mling` 会把模板拉取下来，并在你的当前目录生成一个 `checklist.toml`：

```bash,simulation
~# mling proj-init 0.4@basic
Template copied.

Fill out ./checklist.toml and run `mling proj-init` again to generate the project.
```

到这里它**只做了一半**：模板被复制到了本地，`checklist.toml` 也摆到了你面前，等你填。

## 第三步：填写 checklist.toml

打开这个清单，把里面的关键信息补全。最常见的是程序名、描述这类字段：

```bash
nano ./checklist.toml
```

具体要填哪些项，取决于模板自己声明了哪些参数。原则很简单：**把该填的填上**，剩下的交给 `mling`。

## 第四步：再次执行 proj-init 完成生成

填好清单后，再次执行 `mling proj-init`（这次不带模板参数）：

```bash
mling proj-init
```

`mling` 发现当前目录已经有 `checklist.toml`，就会跳过"拉模板"这一步，直接按你填的内容把项目**展开**出来：

```bash,simulation
~# mling proj-init
Generated: ./Cargo.toml
Generated: ./src/main.rs
Generated: ./src/lib.rs
```

> [!NOTE]
> 第二次 `proj-init` 之所以不带参数也能工作，是因为它不再需要模板地址了——模板已经在第一次执行时缓存进了 `.mling/` 目录。它现在要做的是：读取你填好的 `checklist.toml`，配合模板里的规则，渲染出最终的项目文件。

## 第五步：在项目里添加类

项目骨架就位后，你可能还想往里加子命令、资源等"类"。这就要用到 `class-add`：

```bash
mling class-add <CLASS> <NAME>
```

- `<CLASS>` 是类**类型**，由模板在 `.mling/classes.toml` 里预先注册，比如常见的 `subcommand`（子命令）。
- `<NAME>` 是你给这个实例起的名字。

举个例子，添加一个叫 `greet` 的子命令：

```bash
mling class-add subcommand greet
```

执行后，`mling` 会从 `.mling/classes.toml` 里找到 `subcommand` 这个类模板，按命名规则生成对应文件：

```bash,simulation
~# mling class-add subcommand greet
Added: ./src/command/greet.rs
```

> [!IMPORTANT]
> `class-add` 依赖项目里的 `.mling/classes.toml` 来知道"有哪些类类型、每个类怎么生成"。因此它**必须在项目目录内运行**（`mling` 会向上找最近的 `.mling` 目录），并且类类型必须是模板已注册的。

## 命令速查

把本页涉及的命令收拢成一张表：

| 命令                              | 作用                            |
| --------------------------------- | ------------------------------- |
| `mling cfg tmpl-source <url>`     | 设置模板源                      |
| `mling proj-init <ref>@<variant>` | 拉取模板并生成 `checklist.toml` |
| `mling proj-init`                 | 按填好的清单生成项目            |
| `mling class-add <CLASS> <NAME>`  | 在项目里创建指定类型的类        |

---

## 小结

`proj-init` 用"模板 + 清单"两步，把搭骨架这件重复劳动变成了**先选模板、再填几个字段**。`class-add` 则继续在这一地基上，帮你按模板规则批量产出子命令、资源等部件。

记住这条流程就够用了：

1. `mling cfg tmpl-source <url>` 设模板源（可省略，有默认值）。
2. `mling proj-init 0.4@basic` 拉模板、生成 `checklist.toml`。
3. 填完清单，再跑 `mling proj-init` 生成项目。
4. 需要新部件时用 `mling class-add <CLASS> <NAME>`。

## 你可能还疑惑的点

### `tmpl-source` 设置一次之后要每次重设吗？

不用。`cfg` 写进的是 `mling` 的用户配置（存在数据目录下的 `mling-cfg.json` 里），会持久保存。设一次，以后所有 `proj-init` 都会用它，除非你再改。

### `checklist.toml` 到底要填什么？

由模板决定。它本质上是模板作者向你收集的一串参数（比如程序名、作者、要开启的选项）。照着文件里已有的占位符填即可；填完后，`mling` 会把这些值代入模板，渲染出最终文件。

### `class-add` 里的 `<CLASS>` 在哪看有哪些可选？

可以看项目里的 `.mling/classes.toml`，那里登记了所有可用的类类型。命令行里输入 `mling class-add ` 后按补全键，通常也能列出可选类型（只要你在项目目录内）。

### 第二次 `proj-init` 不带模板参数，它怎么知道用哪个模板？

第一次执行时，模板已经被缓存到 `.mling/tmpl-cache/`。第二次执行检测到已有 `checklist.toml`，就直接进入"按清单生成"阶段，从缓存里读模板，不再需要地址。

<p align="center" style="font-size: 0.85em; color: gray;">
    Written by @Weicao-CatilGrass
</p>
