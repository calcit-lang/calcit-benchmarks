### Environment
- platform: darwin arm64
- cpu: Apple M5 Max
- cores: 18
- calcit: 0.78.0
- node: v24.4.1
- wasmtime: wasmtime 50.0.0 (ebe5e8df1 2026-10-20)
- rustc: rustc 1.94.0 (4a4ef493e 2026-03-02)
- moon: moon 0.1.20261126 (ccd306a 2026-11-26)
- go: go version go1.23.0 darwin/arm64
- python3: Python 3.13.3

### Median Runtime (ms, lower is better; 1 warmup + 5 samples, all checksums verified)

| Workload | Calcit WASI 0.3 | Calcit JS (V8) | Calcit Native | Rust (-O) | MoonBit WASM-GC | MoonBit JS (V8) | Go | JS (Node V8) | Python 3 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fib_recursive(32)` | 9.26 | 10.31 | 1749.55 | 4.65 | 5.46 | 24.58 | 4.84 | 10.60 | 156.88 |
| `sum_loop(200k)` | 1.21 | 0.573 | 298.75 | 0.697 | 0.543 | 0.745 | 0.637 | 0.594 | 6.91 |
| `adt_eval(14)` | 0.023 | 0.049 | 3.12 | 0.043 | 0.013 | 0.171 | 0.021 | 0.028 | 0.417 |
| `struct_update(50k)` | 0.601 | 0.929 | 154.51 | 0.194 | 0.268 | 0.955 | 0.391 | 0.318 | 14.39 |
| `list_pipeline(20k)` | 0.241 | 0.287 | 44.86 | 0.062 | 0.196 | 1.65 | 0.054 | 0.277 | 0.857 |
| `map_aggregate(20k)` | 2.83 | 0.268 | 51.08 | 0.270 | 0.358 | 1.33 | 0.181 | 0.210 | 1.24 |
