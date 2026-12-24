### Environment
- platform: darwin arm64
- cpu: Apple M5 Max
- cores: 18
- calcit: 0.78.0 (with calcit#3798 Perceus Map/Set O(1) hash trailer, fused map get/unwrap-or & rem/COW fast paths)
- node: v24.4.1
- wasmtime: wasmtime 50.0.0 (ebe5e8df1 2026-10-20)
- rustc: rustc 1.94.0 (4a4ef493e 2026-03-02)
- moon: moon 0.1.20261126 (ccd306a 2026-11-26)
- go: go version go1.23.0 darwin/arm64
- python3: Python 3.13.3

### Median Runtime (ms, lower is better; 1 warmup + 5 samples, all checksums verified)

| Workload | Calcit WASI 0.3 | Calcit JS (V8) | Calcit Native | Rust (-O) | MoonBit WASM-GC | MoonBit JS (V8) | Go | JS (Node V8) | Python 3 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fib_recursive(32)` | 9.30 | 10.53 | 1746.30 | 5.19 | 4.84 | 23.63 | 6.74 | 10.38 | 154.20 |
| `sum_loop(200k)` | 1.22 | 0.573 | 301.84 | 0.700 | 0.523 | 0.746 | 0.818 | 0.583 | 6.90 |
| `adt_eval(14)` | 0.022 | 0.060 | 3.15 | 0.045 | 0.013 | 0.172 | 0.026 | 0.028 | 0.412 |
| `struct_update(50k)` | 0.453 | 0.856 | 154.53 | 0.209 | 0.258 | 0.961 | 0.524 | 0.342 | 14.60 |
| `list_pipeline(20k)` | 0.232 | 0.307 | 45.20 | 0.061 | 0.189 | 1.03 | 0.069 | 0.264 | 0.771 |
| `map_aggregate(20k)` | 0.319 | 0.274 | 51.56 | 0.292 | 0.343 | 1.30 | 0.227 | 0.206 | 1.24 |
| `map_large(50k,4096)` | 0.952 | 0.802 | 143.05 | 0.827 | 0.952 | 4.09 | 1.03 | 0.644 | 3.52 |
