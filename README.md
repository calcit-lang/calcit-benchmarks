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

## 最新实测基线（Apple M5 Max，2026-12-26，Calcit 0.80.5）

完整原始输出与 JSON 记录见 `results/2026-12-26-m5-max-0.80.5.md` 与 `results/2026-12-26-m5-max-0.80.5.json`（含 [`calcit#3808`](https://github.com/calcit-lang/calcit/pull/3808) Perceus WASM / Typed JS 循环与结构体热路径优化、[`calcit#3817`](https://github.com/calcit-lang/calcit/pull/3817) Typed Core JS `Map` 单次查找 + `let` 绑定 `loop` 展开 + `List` 高阶内联、[`calcit#3818`](https://github.com/calcit-lang/calcit/pull/3818) Native 解释器零分配惰性调用栈与连续作用域复用，以及 [`calcit#3821`](https://github.com/calcit-lang/calcit/pull/3821) Perceus WASM 小函数内联、尾循环名义结构体标量化 SROA、安全整数区间 `.rem` 与受支配 SSA `Map` 单次槽位复用；历史阶段基线保存在 `results/2026-12-24-m5-max-*.{md,json}` 与 `results/2026-12-26-m5-max-0.80.x-post-js-native.{md,json}`，单位 `ms`，越低越好，1 次热身 + 5 次采样取中位数）：

| Workload | Calcit WASI 0.3 | Calcit JS (V8) | Calcit Native | Rust (-O) | MoonBit WASM-GC | MoonBit JS (V8) | Go | JS (Node V8) | Python 3 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fib_recursive(32)` | 9.82 | 11.35 | 423.30 | 3.09 | 5.78 | 23.44 | 4.59 | 11.03 | 171.04 |
| `sum_loop(200k)` | 0.565 | 0.604 | 15.41 | 0.543 | 0.590 | 0.731 | 0.615 | 0.583 | 7.31 |
| `adt_eval(14)` | 0.022 | 0.038 | 0.527 | 0.033 | 0.017 | 0.182 | 0.021 | 0.035 | 0.439 |
| `struct_update(50k)` | 0.151 | 0.338 | 38.99 | 0.162 | 0.287 | 0.978 | 0.420 | 0.331 | 15.59 |
| `list_pipeline(20k)` | 0.132 | 0.204 | 6.07 | 0.046 | 0.206 | 1.77 | 0.064 | 0.282 | 0.823 |
| `map_aggregate(20k)` | 0.186 | 0.273 | 10.43 | 0.229 | 0.366 | 1.42 | 0.207 | 0.225 | 1.30 |
| `map_large(50k,4096)` | 0.621 | 0.875 | 34.39 | 0.643 | 1.06 | 4.41 | 0.871 | 0.681 | 3.81 |

## 限制

- Calcit 的 `List` 与 `Map` 为持久化不可变语义（尾递归不逃逸累加器在编译期特化为写时复制原地复用），而其他对照语言使用各自惯用的可变集合（`Vec`/`HashMap`、`Array`/`Map`、`slice`/`map`、`list`/`dict`）。
- Calcit 的 `Number` 在三端统一为 IEEE-754 `f64`，Rust、MoonBit 与 Go 对照代码使用 `i64`（所有中间值均非负且控制在 `10^9 + 7` 模数内以保证精确等价）。
- 计时口径为进程内热身后 5 次采样的中位数，不包含进程启动与 AOT/JIT 编译耗时。
- 微基准受 CPU 睿频、JIT 内联阈值与数据规模影响显著，仅用于追踪后端演进趋势与定位短板，不代表真实业务全链路吞吐。
