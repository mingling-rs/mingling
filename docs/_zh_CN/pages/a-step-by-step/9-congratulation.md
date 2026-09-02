<h1 align="center">🎉 恭喜 🎉</h1>
<p align="center">
    庆祝你完成了 Mingling 入门教程！
</p>

到这里，你已经从一个空项目开始，逐步构建出了一个具备完整基础能力的 Mingling CLI 程序。

## 我们完成了什么？

回顾一下这一路走来，你的程序已经支持：

- ✅ 使用 `#[command]` 定义子命令
- ✅ 使用 `#[renderer]` 将“逻辑”和“呈现”分离
- ✅ 使用 `arg-picker` 解析命令行参数
- ✅ 使用 `EntryFallback` 处理未匹配的命令
- ✅ 使用 `ResExitCode` + `ExitCodeSetup` 控制退出码
- ✅ 使用 `#[help]` + `BasicProgramSetup` 支持 `--help` / `-h`

## 最终代码回顾

这是整个教程最终得到的完整程序：

```rust
// Features: ["picker"]
use mingling::prelude::*;
use mingling::setup::ExitCodeSetup;
use mingling::res::ResExitCode;
use mingling::macros::help;
 
fn main() {
    let mut program = ThisProgram::new();
    program.with_setup(ExitCodeSetup);
    program.exec_and_exit();
}
 
#[derive(Grouped)]
pub struct ResultGreet {
    name: String
}
 
#[command]
pub fn greet(args: Entry) -> ResultGreet {
    let name = args
        .pick(&arg![String])
        .or(|| "Mingling".into())
        .unwrap();
    ResultGreet { name }
}
 
#[renderer]
pub fn render_greet(r: ResultGreet) -> String {
    format!("Hello, {}\n", r.name).into()
}
 
#[help]
pub fn help_greet(_prev: EntryGreet) -> String {
    r"Usage: greet <NAME>
 
Greet someone with a friendly message."
    .into()
}
 
#[help]
pub fn help_global(_prev: EntryFallback) -> String {
    r"Usage: my-cli <COMMAND>
 
Commands:
  greet   Greet someone"
    .into()
}
 
#[renderer]
pub fn render_fallback(
    args: EntryFallback,
    ec: &mut ResExitCode,
) -> String {
    ec.exit_code = 1;
    format!(
        "command \"{}\" not found\n", 
        args.join(" ")
    )
}
 
gen_program!();
```
 
运行效果：

```bash,simulation
~# my-cli greet
Hello, Mingling!
~# my-cli greet Alice
Hello, Alice!
~# my-cli hello
command "hello" not found <<1
~# my-cli --help
Usage: my-cli <COMMAND>
 
Commands:
  greet   Greet someone
~# my-cli greet --help
Usage: greet <NAME>
 
Greet someone with a friendly message.
```
 
## 回顾：每一章你学会了什么？

| 章节 | 核心内容 |
| ---- | ---- |
| 配置项目 | 添加 `mingling` 依赖，验证环境 |
| 编写程序骨架 | `gen_program!()` 生成程序调度核心 |
| 创建子命令 `greet` | `#[command]` + `#[renderer]` 分离逻辑与呈现 |
| 回顾和思考？ | 发现参数解析、回退、帮助等进阶需求 |
| 使用 `arg-picker` 解析参数 | 用 `Entry` + `arg!` 做类型安全的参数解析 |
| 增加回退行为 | 用 `EntryFallback` 响应未匹配命令 |
| 增加退出码处理 | 用 `ResExitCode` + `ExitCodeSetup` 控制退出码 |
| 增加命令帮助 | 用 `#[help]` + `BasicProgramSetup` 提供 `--help` |

## 你已经理解了 Mingling 的核心思想

- **类型和状态驱动**：用类型描述状态，用宏标记行为；
- **编译期集中管理**：`gen_program!()` 在编译期收集所有命令、渲染器与元数据；
- **副作用隔离**：命令负责逻辑，渲染器负责输出，框架负责调度；
- **可测试性**：命令和渲染器都是普通函数，可以独立断言；
- **生态可组合**：解析器可以接入 `arg-picker`，也可以接入 `clap`。

## 下一步可以探索什么？

Mingling 能做的远不止这些。当你准备好后，可以继续了解：

- 更丰富的 **资源系统** 与 Setup / Hook
- **REPL 模式**：在长驻进程中让多条命令共享状态
- **补全系统**：为你的 CLI 提供上下文感知的命令行补全
- **结构化渲染**：一键支持 `--json` 等输出格式
- 仓库中的 [示例项目](https://github.com/mingling-rs/mingling/tree/main/examples)，里面有更多真实场景的完整代码

---

再次恭喜！你已经迈出了使用 Mingling 构建 CLI 的第一步 🎉

接下来，就大胆地去写属于你自己的命令行程序吧！
