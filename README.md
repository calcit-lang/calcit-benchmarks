# calcit-benchmarks（实验性跨语言与跨后端微基准）

在 <a href="https://repo.calcit-lang.org/calcit-viewer/?repo=calcit-lang/calcit-benchmarks" target="_blank" rel="noopener noreferrer">Calcit Viewer</a> 中在线浏览本仓库的 `calcit.cirru` 源码。

> **状态与定位**：`experimental`（实验性微基准对比仓库，**非生产性能结论**，不随业务功能发布库版本）。
>
> - **职责**：独立维护 Calcit 多后端（WASI 0.3 Perceus RC、Typed Core JS、Native 解释器）与新生代/主流编程语言（Rust、MoonBit、Go、Node.js V8、Python 3）在统一算法与确定性校验和下的对照代码、运行脚本及历史评测记录（`results/`）。
> - **非职责**：Calcit 编译器、运行时与三端语义一致性门禁的唯一事实来源仍位于主仓库 [`calcit-lang/calcit`](https://github.com/calcit-lang/calcit)（主仓库仅保留针对 Calcit 自身的回归测试，不存放其他语言的对照代码或评测报告）。

## 7 个基准负载

Calcit 实现位于根目录 `calcit.cirru`，每个负载均具备显式静态类型签名与定义级 `:tests`：

| 负载 | 规模 | 确定性校验和 | 主要考察维度 |
| --- | --- | ---: | --- |
| `fib_recursive` | `n = 32` | `2178309` | 递归函数调用栈与标量算术 |
| `sum_loop` | `n = 200,000` | `999899587` | 尾递归 / 紧凑循环代码生成与取模吞吐 |
| `adt_eval` | `depth = 14` | `66970` | 递归代数数据类型（`defenum`）、穷尽 `match` 与堆对象分配/回收（Perceus RC / GC / `Box`） |
| `struct_update` | `n = 50,000` | `506498624` | 不可变 6 字段名义结构体（`defstruct`）分配与字段读取 |
| `list_pipeline` | `n = 20,000` | `299980000` | 持久化不可变 `List` 构建（含线性循环 COW）与高阶 `.filter` / `.map` / `.fold` |
| `map_aggregate` | `n = 20,000`（256 桶） | `200010000` | 中等规模持久化 `Map` 读写聚合与 `Option` 解包 |
| `map_large` | `n = 50,000`（4,096 桶） | `250024993` | 大键集持久化 `Map` 哈希桶扩容、随机查找与原地写时复制吞吐 |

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

完整原始输出与 JSON 记录见 `results/2026-12-24-m5-max-post-wasm-hash.md` 与 `results/2026-12-24-m5-max-post-wasm-hash.json`（含 [`calcit#3797`](https://github.com/calcit-lang/calcit/pull/3797) 线性循环集合累加器 COW 特化与 [`calcit#3798`](https://github.com/calcit-lang/calcit/pull/3798) Perceus WASM `Map`/`Set` 开放寻址哈希桶索引、融合 `.unwrap-or (.get m k)` 及常量除数求余快速路径；历史阶段基线保存在 `results/2026-12-24-m5-max-baseline.{md,json}` 与 `results/2026-12-24-m5-max-post-cow.{md,json}`，单位 `ms`，越低越好，1 次热身 + 5 次采样取中位数）：

| Workload | Calcit WASI 0.3 | Calcit JS (V8) | Calcit Native | Rust (-O) | MoonBit WASM-GC | MoonBit JS (V8) | Go | JS (Node V8) | Python 3 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fib_recursive(32)` | 9.30 | 10.53 | 1746.30 | 5.19 | 4.84 | 23.63 | 6.74 | 10.38 | 154.20 |
| `sum_loop(200k)` | 1.22 | 0.573 | 301.84 | 0.700 | 0.523 | 0.746 | 0.818 | 0.583 | 6.90 |
| `adt_eval(14)` | 0.022 | 0.060 | 3.15 | 0.045 | 0.013 | 0.172 | 0.026 | 0.028 | 0.412 |
| `struct_update(50k)` | 0.453 | 0.856 | 154.53 | 0.209 | 0.258 | 0.961 | 0.524 | 0.342 | 14.60 |
| `list_pipeline(20k)` | 0.232 | 0.307 | 45.20 | 0.061 | 0.189 | 1.03 | 0.069 | 0.264 | 0.771 |
| `map_aggregate(20k)` | 0.319 | 0.274 | 51.56 | 0.292 | 0.343 | 1.30 | 0.227 | 0.206 | 1.24 |
| `map_large(50k,4096)` | 0.952 | 0.802 | 143.05 | 0.827 | 0.952 | 4.09 | 1.03 | 0.644 | 3.52 |

## 限制

- Calcit 的 `List` 与 `Map` 为持久化不可变语义（尾递归不逃逸累加器在编译期特化为写时复制原地复用），而其他对照语言使用各自惯用的可变集合（`Vec`/`HashMap`、`Array`/`Map`、`slice`/`map`、`list`/`dict`）。
- Calcit 的 `Number` 在三端统一为 IEEE-754 `f64`，Rust、MoonBit 与 Go 对照代码使用 `i64`（所有中间值均非负且控制在 `10^9 + 7` 模数内以保证精确等价）。
- 计时口径为进程内热身后 5 次采样的中位数，不包含进程启动与 AOT/JIT 编译耗时。
- 微基准受 CPU 睿频、JIT 内联阈值与数据规模影响显著，仅用于追踪后端演进趋势与定位短板，不代表真实业务全链路吞吐。
