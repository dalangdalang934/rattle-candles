//! Local Rust preview. Native Rattle uses src/window.rt and checks its contract.
#[path = "../src/candles.rt"]
mod candles;

pub use candles::{Candle, Error, SCALE, Trade, aggregate};

mod window {
    pub fn bucket_start(timestamp: u64, interval: u64) -> u64 {
        timestamp - timestamp % interval
    }
}
