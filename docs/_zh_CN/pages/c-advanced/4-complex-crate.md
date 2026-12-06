<h1 align="center">项目结构管理</h1>
<p align="center">
    大项目怎么拆成多个 Crate，又不破坏框架约定
</p>

当你的 CLI 只有两三个命令时，把所有代码塞进一个 `main.rs` 完全没问题。
但命令一旦多起来（几十个、上百个），你就需要一个清晰的目录结构，
甚至需要把某些逻辑拆成独立的 Crate 来复用、测试、并行开发。

这一页讲的是 Mingling 对"多 Crate 项目"的**约束**和**建议**：
哪些东西必须留在一起，哪些东西可以放心拆出去。

## 一条铁律：单 Crate 架构

Mingling 的架构有一个非常明确的规定——**命令与行为之间的绑定层，必须集中在同一个 Crate 中**。

这里的"绑定层"指的是：

- `dispatcher!("...", EntryXxx)` 这种**命令名 → 入口类型**的注册；
- `#[chain]` 这种**类型 → 处理函数**的注册；
- `#[renderer]` 这种**类型 → 渲染函数**的注册。

它们共同组成了"某个命令名最终会走到哪段代码"的**总调度表**（由 `gen_program!()` 生成）。
这张表必须在编译期被完整地烧录进**同一个 Crate**，不能跨 Crate 分散。

> [!IMPORTANT]
> 这是 Mingling 的**架构底线**。如果你的业务需求真的需要拆分"绑定层"，
> 请酌情考虑——因为那已经超出了框架所支持的边界。

## 什么可以拆出去？

"绑定层必须集中"不等于"整个项目只能有一个 Crate"。相反，有两类东西是**推荐**拆出去的：

### 1. 框架无关的业务逻辑

你的命令处理函数里，真正干活的代码（解析、计算、读写文件、调用外部服务……）
往往和 Mingling 一点关系都没有。这部分可以抽成独立的库 Crate，保持纯净、可单测：

```rust
// my-domain/src/lib.rs —— 完全不依赖 Mingling
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

主 Crate 里的 Chain 只负责"接参数 → 调业务函数 → 产出结果类型"，
把副作用和业务逻辑交给这个库。

### 2. 可拆分拓展点：Setup / Resource / Hook

Mingling 的三大拓展点本身就是为"拆"设计的：

- **Setup**：把一组初始化逻辑打包成可插拔组件（前面 Setup 章节讲过）；
- **Resource**：把某个全局状态封装成独立类型；
- **Hook**：把横切关注点（日志、统计）独立出来。

它们可以分别放在不同的模块甚至子 Crate 里，只要最终通过 `program.with_setup(...)` /
`with_resource(...)` / `with_hook(...)` 在主 Crate 的入口装配起来即可。

> [!TIP]
> 一句话记忆：**"怎么调"必须在一起，"干什么"可以拆出去。**

## `gen_program!()` 的位置

`gen_program!()` 负责把前面所有注册信息收集起来，生成那个总调度表。
因此它有两个硬性要求：

1. 必须和所有绑定层在**同一个 Crate**；
2. 必须放在 `main.rs` / `lib.rs` / `bin/*.rs` 的**文件尾部**。

原因很简单：`gen_program!()` 只能收集"在它之前已经展开"的注册。
如果后面还有 `dispatcher!` / `#[chain]` / `#[renderer]`，它们就来不及被纳入调度表了。

```rust
// src/main.rs —— gen_program!() 必须在最后
fn main() {
    // ...装配...
}

dispatcher!("greet", EntryGreet);
// ...其它命令、Chain、Renderer...

gen_program!(); // 必须放尾部
```

## 建议的多 Crate 组织

一个典型的、符合"Mingling 哲学"的大项目，可以长这样：

```file-tree
/Cargo.toml # workspace 根
/crates
    /my-app # 主 crate：所有绑定层都在这
        /Cargo.toml
        /src
            /main.rs # 入口 + gen_program!() 在尾部
            /program.rs # 装配：with_setup / with_resource / with_hook
            /commands
                /mod.rs
                /greet.rs # greet 的 Entry/Chain/Renderer
                /calc.rs # calc 的 Entry/Chain/Renderer
    /my-domain # 框架无关的业务逻辑 crate
        /Cargo.toml
        /src
            /lib.rs
            /calc.rs # 纯计算，不依赖 Mingling
    /my-setups # 可复用的 Setup / Resource / Hook
        /Cargo.toml
        /src
            /lib.rs
            /logger_setup.rs
```

- `my-app`：唯一的"绑定层之家"，命令如何路由到行为，全在这里；
- `my-domain`：干净的领域逻辑，可以被其它项目复用，也能用普通单测覆盖；
- `my-setups`：把可插拔的初始化/状态/横切逻辑独立成库。

## 分层关系

```mermaid
flowchart TD
    A["my-app<br/>绑定层 + gen_program!()"] --> B["my-setups<br/>Setup / Resource / Hook"]
    A --> C["my-domain<br/>框架无关业务逻辑"]
    C --> D["外部服务 / 文件 / 网络"]
```

主 Crate 是"指挥官"，它引用另外两个 Crate，但绑定层本身不分裂。

---

## 小结

- Mingling 遵循**单 Crate 架构**：Dispatcher / Chain / Renderer 的注册（绑定层）必须集中在一个 Crate；
- 框架无关的业务逻辑、以及 Setup / Resource / Hook 拓展点，都可以拆成独立 Crate；
- `gen_program!()` 必须和绑定层同 Crate，且放在 `main.rs` / `lib.rs` / `bin/*.rs` 的**尾部**；
- 大项目建议：主 Crate（绑定层）+ 领域 Crate（业务）+ 拓展点 Crate（可插拔组件）。

一句话：绑定层集中在一起，业务和拓展点各自成家。

## 你可能还疑惑的点

### 为什么绑定层不能拆？拆了会怎样？

因为 `gen_program!()` 是在**编译期**通过宏展开收集所有注册信息、生成一张静态调度表。
宏展开是"按 Crate 内可见顺序"进行的，跨 Crate 的注册无法被同一个宏统一收集，
所以框架干脆把这条边界定为"同一 Crate"。

### 我只有一个 `main.rs`，需要关心这些吗？

不需要。这一页是给"项目大到需要拆分"的人看的。小项目单文件完全够用，
等你命令多到 `main.rs` 上千行时，再回来按这里的约定拆即可。

<p align="center" style="font-size: 0.85em; color: gray;">Written by @Weicao-CatilGrass</p>
