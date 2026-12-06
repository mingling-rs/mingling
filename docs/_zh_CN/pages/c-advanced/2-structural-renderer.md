<h1 align="center">结构化渲染器</h1>
<p align="center">
    用 --json / --yaml 把结果交给机器读
</p>

在前面的章节里，Renderer 一直负责"把结果变成人眼看得舒服的文本"。但命令行程序不只是给人用的，
还经常被脚本、管道、`jq`、CI 工具消费。这种时候，一行一行的人类友好文本反而很难解析。

Mingling 为此准备了**结构化渲染器（Structural Renderer）**：它不调用你的纯文本 `#[renderer]`，
而是把结果类型序列化成 **JSON** / **YAML** / **TOML** / **RON** 等机器可读格式。

## 为什么要它？

想象你有一个 `render` 命令，它算出某个人的信息。给人看时你希望输出：

```bash,simulation
~# my-cli render Bob 22
Bob is 22 years old
```

但给脚本看时，你更希望拿到：

```bash,simulation
~# my-cli render Bob 22 --json
{"member_name":"Bob","member_age":22}
```

同一个命令、同一份数据，却有两种呈现方式。结构化渲染器就是用来实现这层"格式切换"的。

## 启用特性

结构化渲染器不是默认开启的，需要你在 `Cargo.toml` 里打开特性：

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }

[dependencies.mingling]
path = "../../mingling"
features = [
    "structural_renderer",
    "yaml_serde_fmt",
    "picker",
]
```

几个特性之间的关系要记清楚：

| 特性                       | 作用                                                              |
| -------------------------- | ----------------------------------------------------------------- |
| `structural_renderer`      | 开启结构化渲染，**默认已包含 JSON**（`--json` / `--json-pretty`） |
| `json_serde_fmt`           | 单独开启 JSON（通常已被 `structural_renderer` 带上）              |
| `yaml_serde_fmt`           | 追加 `--yaml`                                                     |
| `toml_serde_fmt`           | 追加 `--toml`                                                     |
| `ron_serde_fmt`            | 追加 `--ron` / `--ron-pretty`                                     |
| `structural_renderer_full` | 一键带上 JSON + YAML + TOML + RON                                 |

> [!TIP]
> 只想输出 JSON + YAML 时，最小组合就是上面示例里的
> `structural_renderer` + `yaml_serde_fmt`。

## 注册 `StructuralRendererSetup`

光开特性还不够，你还需要一个 Setup 来接收用户的 `--json` / `--yaml` 参数。
它就是 `StructuralRendererSetup`：

```rust
use mingling::setup::picker::StructuralRendererSetup;

fn main() {
    let mut program = ThisProgram::new();
    // 让程序能识别 --json / --yaml 等标志
    program.with_setup(StructuralRendererSetup);
    let _ = program.exec();
}
```

> [!NOTE]
> 当你开启了 `picker` 特性时，使用 `mingling::setup::picker::StructuralRendererSetup`；
> 未开启 `picker` 时，使用 `mingling::setup::StructuralRendererSetup`（它已被标记为 deprecated，
> 建议优先用 picker 版本）。

## 结果类型：`#[derive(StructuralData, Serialize, Grouped)]`

结构化渲染器通过 `serde` 把类型序列化。因此，**要被结构化输出的类型**需要同时满足三件事：

```rust
use mingling::{Grouped, StructuralData};
use serde::Serialize;

#[derive(StructuralData, Serialize, Grouped)]
struct Info {
    #[serde(rename = "member_name")]
    name: String,
    #[serde(rename = "member_age")]
    age: i32,
}
```

三个 derive 各司其职：

- `StructuralData`：标记"这个类型可以走结构化渲染"；
- `Serialize`：让 `serde` 知道怎么序列化字段；
- `Grouped`：让 Mingling 认识这个类型（和普通结果类型一样）。

> [!IMPORTANT]
> `serde` 的 `#[serde(rename = "...")]` 会决定 JSON / YAML 里的键名。
> 它和你的纯文本 Renderer 完全无关，只影响结构化输出。

## 命名结构体 vs newtype 元组

这是本页最重要的一条经验：

> **想得到漂亮的结构输出，请用命名结构体，而不是 newtype 元组包装。**

命名结构体里的每个字段都有名字，序列化后一目了然：

```json
{ "member_name": "Bob", "member_age": 22 }
```

但如果你图省事，用一个元组 newtype 把数据包起来（比如 `struct Info((String, i32))`），
字段没有名字，序列化后会被塞进一个叫 `inner` 的键里：

```json
{ "inner": ["Bob", 22] }
```

虽然也能用，但可读性差了不少，尤其当字段多了以后完全看不出每个数字代表什么。
所以只要你要输出结构，就**老老实实写命名结构体**。

## 完整示例

把上面的内容拼起来，就是一个完整可运行的程序：

```rust
use mingling::setup::picker::StructuralRendererSetup;
use mingling::{prelude::*, Grouped, StructuralData};
use serde::Serialize;
use std::io::Write;

dispatcher!("render", EntryRender);

fn main() {
    let mut program = ThisProgram::new();
    // 注册结构化渲染器，接收 --json / --yaml
    program.with_setup(StructuralRendererSetup);
    let _ = program.exec();
}

// 用命名结构体作为输出类型，字段名会变成 JSON / YAML 的键
#[derive(StructuralData, Serialize, Grouped)]
struct Info {
    #[serde(rename = "member_name")]
    name: String,
    #[serde(rename = "member_age")]
    age: i32,
}

#[chain]
fn parse_render(prev: EntryRender) -> Next {
    // 从参数里依次取出名字和年龄
    let (name, age) = prev
        .pick_or_default(arg![String])
        .pick_or_default(arg![i32])
        .unwrap();
    Info { name, age }.to_render()
}

// 可选的纯文本 Renderer：只有没传 --json / --yaml 时才生效
#[renderer]
fn render_info(prev: Info) -> RenderResult {
    let mut render_result = RenderResult::new();
    writeln!(render_result, "{} is {} years old", prev.name, prev.age).ok();
    render_result
}

gen_program!();
```

> [!NOTE]
> 这里用到了 `arg![String]` / `pick_or_default`，它们来自 `picker` 特性。
> 关于参数解析，详见 [参数解析 - picker](pages/6-argument-parse-picker)。

## 三种输出对比

同一个命令，带上不同的标志，输出完全不一样：

```bash,simulation
~# my-cli render Bob 22
Bob is 22 years old
~# my-cli render Bob 22 --json
{"member_name":"Bob","member_age":22}
~# my-cli render Bob 22 --yaml
member_name: Bob
member_age: 22
```

第一条走的是你的纯文本 `#[renderer]`，后面两条则完全绕开它，直接由 `serde` 完成序列化。

## 它是怎么决定用哪种输出的？

```mermaid
flowchart TD
    A["Chain 产出 Info"] --> B{"用户传了 --json / --yaml 吗?"}
    B -- 是 --> C["结构化渲染<br/>serde 序列化"]
    B -- 否 --> D["纯文本 #[renderer]<br/>render_info"]
    C --> E["RenderResult"]
    D --> E
```

`StructuralRendererSetup` 在程序启动时检查这些标志，一旦命中就把
`program.structural_renderer_name` 设成对应的格式。后续渲染时，
框架发现设了结构化渲染器，就会跳过纯文本 Renderer，改用 `serde`。

> [!IMPORTANT]
> 这意味着：你的纯文本 `#[renderer]` 只是"兜底"。
> 只要用户加了 `--json` / `--yaml`，它就不会被执行。

---

## 小结

- 结构化渲染器让同一个命令能输出 JSON / YAML 等机器可读格式；
- 用 `structural_renderer`（含 JSON）特性开启，`yaml_serde_fmt` 追加 YAML；
- 用 `StructuralRendererSetup` 接收 `--json` / `--yaml`；
- 结果类型用 `#[derive(StructuralData, Serialize, Grouped)]`；
- **用命名结构体，别用 newtype 元组**，否则会得到 `{"inner":[...]}`；
- 纯文本 `#[renderer]` 只在没有结构化标志时生效。

一句话：结构化渲染器给"给人看"的输出加了一个"给机器读"的平行版本。

## 你可能还疑惑的点

### 为什么 `#[renderer]` 和 `StructuralData` 要同时写？

因为它们服务于两种完全不同的场景：`#[renderer]` 负责人类友好的文本输出，
`StructuralData` 负责序列化。缺了前者，不带 `--json` 时就没有输出；缺了后者，
带上 `--json` 时框架不知道该怎么序列化。

### 我能在命名结构体里用 `Option`、`Vec` 等嵌套类型吗？

可以。只要你的类型整体实现了 `Serialize`，`serde` 就能递归地序列化嵌套字段，
结构化渲染器不关心字段类型有多复杂，它只负责调用 `serde`。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
