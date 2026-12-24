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
| `fib_recursive(32)` | 9.57 | 10.60 | 1663.53 | 5.17 | 4.83 | 20.95 | 6.68 | 10.40 | 155.92 |
| `sum_loop(200k)` | 1.21 | 0.572 | 296.41 | 0.703 | 0.523 | 0.632 | 0.821 | 0.583 | 6.80 |
| `adt_eval(14)` | 0.023 | 0.050 | 3.10 | 0.044 | 0.013 | 0.174 | 0.029 | 0.030 | 0.411 |
| `struct_update(50k)` | 0.552 | 0.933 | 148.33 | 0.209 | 0.215 | 0.891 | 0.522 | 0.318 | 14.32 |
| `list_pipeline(20k)` | 0.260 | 246.39 | 44.37 | 0.066 | 0.193 | 1.67 | 0.071 | 0.265 | 0.772 |
| `map_aggregate(20k)` | 2.82 | 92.63 | 49.74 | 0.290 | 0.397 | 1.31 | 0.219 | 0.211 | 1.15 |
