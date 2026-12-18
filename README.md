# Rattle Candles

A fixed-point OHLCV aggregator for [Anthropic Rattle](https://github.com/anthropics/rattle). It turns ordered `timestamp:price:quantity` trades into epoch-aligned fixed-second candles. The window boundary kernel targets formal verification with AnTT.

使用 8 位定点数的离线 K 线聚合库，含 AnTT 窗口边界形式化验证契约：把按时间排序的逐笔成交聚合为固定秒数的 OHLCV。窗口按 Unix 时间戳对齐，边界成交进入下一个窗口，跨过的空窗口不会生成假数据。

## Run / 运行

```sh
./candles 60 59:100:1 60:110:2 61:90:3 180:120:1
```

Exact output:

```text
0-60 O=100.00000000 H=100.00000000 L=100.00000000 C=100.00000000 V=1.00000000 N=1
60-120 O=110.00000000 H=110.00000000 L=90.00000000 C=90.00000000 V=5.00000000 N=2
180-240 O=120.00000000 H=120.00000000 L=120.00000000 C=120.00000000 V=1.00000000 N=1
```

- Timestamp is an unsigned whole number of seconds. Price and quantity are positive decimals with at most 8 places.
- Trades must be ordered; equal timestamps keep input order. Volume is the sum of quantities and overflow is rejected.
- A candle covers `[start, end)`: timestamp `60` is not inside `0-60`. Empty `120-180` is intentionally absent.

## API · 窗口与精度

| Input / 输入 | Rule / 定义 | Example / 示例 |
| --- | --- | --- |
| `aggregate(trades, 60)` | First, max, min, last trade in each nonempty minute | `[60, 120)` → O=110, H=110, L=90, C=90 |
| Quantity / 数量 | Sum per window; `SCALE = 100_000_000` for prices and quantities | 2 + 3 → 5 |
| Bucket / 窗口起点 | `timestamp − timestamp % interval` | 61 − 1 → 60 |

## Native Rattle and local preview

On x86-64 Linux with AVX2 and the [upstream toolchain](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) in `../anthropics-rattle/rattle`:

```sh
./candles --native test
./candles --native 60 59:100:1 60:110:2
bazel test //:candles_test
bazel run //cli:candles -- 60 59:100:1 60:110:2
```

On other platforms `./candles` uses the local rustc 1.85+ compatibility entry. `./candles test` runs the focused library checks. The shared `.rt` aggregation remains the same; [the native window function](src/window.rt) adds a `requires`/`ensures` contract, while [the compatibility entry](compat/lib.rs) supplies its Rust reference implementation. Use `./candles --local test` to force the preview. [AnTT configuration](proofs/Lib.antt) selects the default tactic.

## Interactive Web Counterparts · 在线交互工具

Related browser workflows by [HoldWins Quant Engineering](https://holdwins.com). These references do not imply identical implementation or rounding.

- [Candlestick replay](https://holdwins.com/en/kline/) · [K 线回放](https://holdwins.com/kline/)

## Status & License · 验证与许可

Only the local rustc preview was tested. Native x86-64 Linux AVX2 Rattle compilation and AnTT proof checking have not been run. Experimental formal-methods reference, not exchange settlement advice.

仅验证了本地兼容版，尚未执行原生 Rattle 构建及 AnTT 证明检查。本项目用于研究，不作为交易所结算依据。

[MIT License](LICENSE) — Copyright (c) 2026 HoldWins Quant Engineering
