# calcit-benchmarks

在线浏览 `calcit.cirru` 源码：[Calcit Viewer — `calcit-lang/calcit-benchmarks`](https://repo.calcit-lang.org/calcit-viewer/?repo=calcit-lang/calcit-benchmarks)

## 状态与仓库边界

- **仓库状态**：**`experimental`（实验性微基准对比仓库，非生产性能结论，不随业务功能发布库版本）**。
- **职责**：独立维护 Calcit 多后端（WASI 0.3 Perceus RC、Typed Core JS、Native 解释器）与多语言（Rust、MoonBit WASM-GC / JS、Go、Node.js V8 JS、Python 3）在相同算法与校验和约束下的微基准负载、统一调度脚本 `run.mjs`，以及 `results/` 目录下的评估快照存档。
- **非职责**：Calcit 编译器、类型检查器、标准库及后端正确性门禁维护在 [`calcit-lang/calcit`](https://github.com/calcit-lang/calcit)；FFI 与 WebAssembly Component 绑定生成维护在 [`calcit-lang/calcit-bindgen`](https://github.com/calcit-lang/calcit-bindgen)。
- **契约与 Source of Truth**：6 项基准的算法定义、静态类型 schema 与跨后端 `:tests` 以 `calcit.cirru`（命名空间 `bench-suite.main`）为准，统一预期校验和与目标调度协议以 `run.mjs`（`BENCH:<id>:<median>:<min>:<max>:<checksum>` 及进程内导出函数）为准。
- **兼容矩阵**：
  - `calcit` CLI：`0.78.0`（声明于 `deps.cirru`）
  - `@calcit/procs`：`0.78.0`（声明于 `package.json`）
  - Node.js：`>= 22`（CI 使用 Node.js `24` 与 Yarn `4.18.0`）
  - 可选对照工具链（`run.mjs` 自动探测，缺失时自动跳过）：`wasmtime`（支持 WASI 0.3 async stackful component）、`rustc`、`moon`（MoonBit `wasm-gc` 与 `js`）、`go`、`python3`
- **版本与发布策略**：本仓库仅作为基准实验与历史回归记录仓库，不发布 npm / crates / Calcit 模块包，不随业务功能迭代版本号；升级 Calcit 版本时同步更新 `deps.cirru`、`package.json` 并在 `results/` 记录新基线。
- **关联议题**：跨仓库职责拆分总索引见 [`calcit-lang/calcit#549`](https://github.com/calcit-lang/calcit/issues/549)。

## 6 个基准负载

所有 Calcit 负载均具备显式静态 schema 与 definition `:tests`，通过 `calcit calcit.cirru test --backend native,js,wasm --require-match` 验证 Native / JS / WASM 三端语义与校验和一致：

| 负载 ID | 默认规模 | 预期校验和 | 主要考察维度 |
| --- | --- | ---: | --- |
| `fib_recursive` | `n = 32` | `2178309` | 递归函数调用栈与标量算术吞吐 |
| `sum_loop` | `n = 200,000` | `999899587` | 尾递归 `loop`/`recur` 与紧凑循环代码生成、取模吞吐 |
| `adt_eval` | `depth = 14` | `66970` | 递归代数数据类型（`defenum`）、穷尽 `match` 与堆节点回收（Perceus RC / GC / `Box`） |
| `struct_update` | `n = 50,000` | `506498624` | 6 字段名义结构体（`defstruct`）构造分配与字段访问 |
| `list_pipeline` | `n = 20,000` | `299980000` | 持久化不可变 `List` 构建与高阶 `.filter` / `.map` / `.fold` 流水线 |
| `map_aggregate` | `n = 20,000` | `200010000` | 持久化不可变 `Map`（256 桶）查找更新聚合与 `Option` 解包 |

## 验证与运行命令

```bash
# 安装 JS 运行时依赖（@calcit/procs）
yarn install

# 校验 calcit.cirru 静态类型与 Native / JS / WASM 三端定义测试
yarn test:calcit

# 运行当前机器已安装的全部目标并输出 Markdown 表格（支持通过 CALCIT_BIN 指定 calcit 可执行文件）
yarn bench

# 输出结构化 JSON 结果
yarn bench:json

# 仅运行指定目标子集
node run.mjs --only=calcit-wasi,calcit-js,calcit-native,rust,moonbit-wasm-gc,go,js,python
```

## 历史基线存档

`results/` 目录保存带环境元数据的实测快照：

- `results/2026-12-24-m5-max-baseline.md`：Apple M5 Max 全目标（Calcit WASI 0.3 / JS / Native、Rust、MoonBit WASM-GC / JS、Go、Node V8 JS、Python 3）基线表格。
- `results/2026-12-24-m5-max-baseline.json`：同批次完整机器可读样本（含 `median_ms`、`min_ms`、`max_ms` 与校验和）。

## 限制

- Calcit 的 `List` 与 `Map` 采用持久化不可变结构共享，而 Rust（`Vec`/`HashMap`）、MoonBit（`Array`/`Map`）、Go（`slice`/`map`）、JS（`Array`/`Map`）与 Python（`list`/`dict`）均使用各自惯用可变集合，因此 `list_pipeline` 与 `map_aggregate` 对比的是两类惯用集合模型的端到端开销。
- Calcit 的 `Number` 在各后端统一表示为 IEEE-754 `f64`，其余静态语言实现使用有符号 64 位整数 `i64`，所有算术中间值均取模控制在精确整数范围内以保证校验和严格一致。
- 所有目标均在进程内先完成 1 次热身并核对校验和，再采样 5 次取中位数（`median_ms`），计时范围排除编译器构建与子进程启动耗时。
- 微基准负载体量较小且易受内联、逃逸分析与 JIT 热身策略影响，结果仅用于追踪编译器 lowering 演进与相对趋势，不能替代真实业务负载评估。
