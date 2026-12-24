# calcit-benchmarks（实验性跨语言与跨后端微基准）

在 [Calcit Viewer](https://repo.calcit-lang.org/calcit-viewer/?repo=calcit-lang/calcit-benchmarks) 中在线浏览本仓库的 `calcit.cirru` 源码。

> **状态与定位**：`experimental`（实验性微基准对比仓库，**非生产性能结论**，不随业务功能发布库版本）。
>
> - **职责**：独立维护 Calcit 多后端（WASI 0.3 Perceus RC、Typed Core JS、Native 解释器）与新生代/主流编程语言（Rust、MoonBit、Go、Node.js V8、Python 3）在统一算法与确定性校验和下的对照代码、运行脚本及历史评测记录（`results/`）。
> - **非职责**：Calcit 编译器、运行时与三端语义一致性门禁的唯一事实来源仍位于主仓库 [`calcit-lang/calcit`](https://github.com/calcit-lang/calcit)（主仓库仅保留针对 Calcit 自身的回归测试，不存放其他语言的对照代码或评测报告）。

## 6 个基准负载

Calcit 实现位于根目录 `calcit.cirru`，每个负载均具备显式静态类型签名与定义级 `:tests`：

| 负载 | 规模 | 确定性校验和 | 主要考察维度 |
| --- | --- | ---: | --- |
| `fib_recursive` | `n = 32` | `2178309` | 递归函数调用栈与标量算术 |
| `sum_loop` | `n = 200,000` | `999899587` | 尾递归 / 紧凑循环代码生成与取模吞吐 |
| `adt_eval` | `depth = 14` | `66970` | 递归代数数据类型（`defenum`）、穷尽 `match` 与堆对象分配/回收（Perceus RC / GC / `Box`） |
| `struct_update` | `n = 50,000` | `506498624` | 不可变 6 字段名义结构体（`defstruct`）分配与字段读取 |
| `list_pipeline` | `n = 20,000` | `299980000` | 持久化不可变 `List` 构建（含线性循环 COW）与高阶 `.filter` / `.map` / `.fold` |
| `map_aggregate` | `n = 20,000` | `200010000` | 持久化 `Map` 读写聚合（256 桶，含线性循环 COW）与 `Option` 解包 |

## 运行与验证命令

```bash
# 安装依赖（Calcit >= 0.78.0）
yarn install

# 验证 Calcit Snapshot 严格类型与 Native / JS / WASM 三端测试一致性
yarn test:calcit

# 运行本机已安装的全部语言对照（未安装的工具链会自动跳过）
yarn bench

# 输出结构化 JSON 评测结果（可用于写入 results/）
yarn bench:json

# 仅运行指定目标或指定自定义 calcit 二进制
CALCIT_BIN=/path/to/calcit node run.mjs --only=calcit-wasi,calcit-js,moonbit-wasm-gc,moonbit-js,rust
```

## 最新实测基线（Apple M5 Max，2026-12-24）

完整原始输出与 JSON 记录见 `results/2026-12-24-m5-max-post-cow.md` 与 `results/2026-12-24-m5-max-post-cow.json`（含 [`calcit#3797`](https://github.com/calcit-lang/calcit/pull/3797) 线性循环集合累加器 COW 特化；优化前基线对照保存在 `results/2026-12-24-m5-max-baseline.{md,json}`，单位 `ms`，越低越好，1 次热身 + 5 次采样取中位数）：

| Workload | Calcit WASI 0.3 | Calcit JS (V8) | Calcit Native | Rust (-O) | MoonBit WASM-GC | MoonBit JS (V8) | Go | JS (Node V8) | Python 3 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fib_recursive(32)` | 9.26 | 10.31 | 1749.55 | 4.65 | 5.46 | 24.58 | 4.84 | 10.60 | 156.88 |
| `sum_loop(200k)` | 1.21 | 0.573 | 298.75 | 0.697 | 0.543 | 0.745 | 0.637 | 0.594 | 6.91 |
| `adt_eval(14)` | 0.023 | 0.049 | 3.12 | 0.043 | 0.013 | 0.171 | 0.021 | 0.028 | 0.417 |
| `struct_update(50k)` | 0.601 | 0.929 | 154.51 | 0.194 | 0.268 | 0.955 | 0.391 | 0.318 | 14.39 |
| `list_pipeline(20k)` | 0.241 | 0.287 | 44.86 | 0.062 | 0.196 | 1.65 | 0.054 | 0.277 | 0.857 |
| `map_aggregate(20k)` | 2.83 | 0.268 | 51.08 | 0.270 | 0.358 | 1.33 | 0.181 | 0.210 | 1.24 |

## 限制

- Calcit 的 `List` 与 `Map` 为持久化不可变语义（尾递归不逃逸累加器在编译期特化为写时复制原地复用），而其他对照语言使用各自惯用的可变集合（`Vec`/`HashMap`、`Array`/`Map`、`slice`/`map`、`list`/`dict`）。
- Calcit 的 `Number` 在三端统一为 IEEE-754 `f64`，Rust、MoonBit 与 Go 对照代码使用 `i64`（所有中间值均非负且控制在 `10^9 + 7` 模数内以保证精确等价）。
- 计时口径为进程内热身后 5 次采样的中位数，不包含进程启动与 AOT/JIT 编译耗时。
- 微基准受 CPU 睿频、JIT 内联阈值与数据规模影响显著，仅用于追踪后端演进趋势与定位短板，不代表真实业务全链路吞吐。
