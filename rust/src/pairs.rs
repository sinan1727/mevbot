#![allow(dead_code)]
use ethers::prelude::*;
use std::str::FromStr;
/// === PHASE 20: Parallel Multi-Pair Worker System ===
/// 5+ BSC pairs monitored concurrently with Ring Buffer event queuing
/// and sub-millisecond decision latency tracking.
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use tokio::time::{Duration, Instant};

// ─── PAIR DEFINITIONS ──────────────────────────────────────────────────────
/// Each entry: (PancakeSwap V2 Pool Address, Binance WS Symbol, Human Label)
pub const PAIRS: &[(&str, &str, &str)] = &[
    (
        "0x16b9a82891338f9bA80E2D6970FddA79D1eb0daE", // BNB/USDT PCS V2
        "wss://stream.binance.com:9443/ws/bnbusdt@aggTrade",
        "BNB/USDT",
    ),
    (
        "0x7EFaEf62fDdCCa950418312c6C91Aef321375A00", // USDT/BUSD PCS V2
        "wss://stream.binance.com:9443/ws/ethusdt@aggTrade",
        "ETH/USDT",
    ),
    (
        "0x0eD7e52944161450477ee417DE9Cd3a859b14fD0", // CAKE/BNB PCS V2
        "wss://stream.binance.com:9443/ws/cakeusdt@aggTrade",
        "CAKE/USDT",
    ),
    (
        "0x58F876857a02D6762E0101bb5C46A8c1ED44Dc16", // BNB/BUSD PCS V2
        "wss://stream.binance.com:9443/ws/solusdt@aggTrade",
        "SOL/USDT",
    ),
    (
        "0x74E4716E431f45807DCF19f284c7aA99F18a4fbc", // ETH/BNB PCS V2
        "wss://stream.binance.com:9443/ws/xrpusdt@aggTrade",
        "XRP/USDT",
    ),
];

// ─── RING BUFFER ───────────────────────────────────────────────────────────
/// Zero-allocation concurrent event queue using tokio mpsc channels.
/// Event = (pair_label, cex_price, dex_price, gap_pct, decision_latency_us)
#[derive(Debug, Clone)]
pub struct ArbEvent {
    pub pair: &'static str,
    pub cex_price: f64,
    pub dex_price: f64,
    pub gap_pct: f64,
    pub direction: ArbDir,
    pub decision_latency_us: u128, // microseconds
    pub signal_ts: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArbDir {
    BuyDexSellCex,
    BuyCexSellDex,
}

impl std::fmt::Display for ArbDir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArbDir::BuyDexSellCex => write!(f, "BuyDEX→SellCEX"),
            ArbDir::BuyCexSellDex => write!(f, "BuyCEX→SellDEX"),
        }
    }
}

/// Create a ring-buffer channel. Returns (sender, receiver).
/// Buffer capacity = 64 events — enough for all pairs simultaneously.
pub fn create_event_channel() -> (mpsc::Sender<ArbEvent>, mpsc::Receiver<ArbEvent>) {
    mpsc::channel::<ArbEvent>(64)
}

// ─── ABI ───────────────────────────────────────────────────────────────────
ethers::contract::abigen!(
    PancakePairWorker,
    r#"[
        function getReserves() external view returns (uint112 reserve0, uint112 reserve1, uint32 blockTimestampLast)
    ]"#,
);

// ─── LATENCY TRACKER ───────────────────────────────────────────────────────
/// Tracks rolling average latency across all workers.
pub struct LatencyTracker {
    pub samples: Vec<u128>, // microseconds
    pub max_samples: usize,
}

impl LatencyTracker {
    pub fn new(max_samples: usize) -> Self {
        Self {
            samples: Vec::with_capacity(max_samples),
            max_samples,
        }
    }

    pub fn record(&mut self, latency_us: u128) {
        if self.samples.len() >= self.max_samples {
            self.samples.remove(0);
        }
        self.samples.push(latency_us);
    }

    pub fn avg_us(&self) -> f64 {
        if self.samples.is_empty() {
            return 0.0;
        }
        self.samples.iter().sum::<u128>() as f64 / self.samples.len() as f64
    }

    pub fn min_us(&self) -> u128 {
        *self.samples.iter().min().unwrap_or(&0)
    }

    pub fn max_us(&self) -> u128 {
        *self.samples.iter().max().unwrap_or(&0)
    }

    pub fn p99_us(&self) -> u128 {
        if self.samples.is_empty() {
            return 0;
        }
        let mut sorted = self.samples.clone();
        sorted.sort_unstable();
        let idx = (sorted.len() as f64 * 0.99) as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    pub fn bench_report(&self) -> String {
        format!(
            "LatencyBench {{ avg: {:.1}µs | min: {}µs | max: {}µs | p99: {}µs | target: <1000µs (<1ms) }}",
            self.avg_us(),
            self.min_us(),
            self.max_us(),
            self.p99_us()
        )
    }
}

// ─── PAIR WORKER ───────────────────────────────────────────────────────────
/// Spawns a Tokio task that polls `getReserves()` for a single pair
/// and pushes ArbEvent → ring buffer channel if gap > threshold.
pub async fn spawn_pair_worker(
    pair_label: &'static str,
    pool_address: &'static str,
    cex_price_ref: Arc<Mutex<f64>>,
    event_tx: mpsc::Sender<ArbEvent>,
    bsc_rpc_url: &'static str,
    gap_threshold_pct: f64,
) {
    let provider = match Provider::<Http>::try_from(bsc_rpc_url) {
        Ok(p) => Arc::new(p),
        Err(e) => {
            eprintln!("[{pair_label}] RPC init error: {e}");
            return;
        }
    };

    let pair_addr = match H160::from_str(pool_address) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("[{pair_label}] Invalid address: {e}");
            return;
        }
    };

    let contract = PancakePairWorker::new(pair_addr, provider);
    let mut poll_interval = tokio::time::interval(Duration::from_millis(1000));
    let mut last_signal_price: f64 = 0.0;

    loop {
        poll_interval.tick().await;

        // ── Latency clock starts HERE (decision timing)
        let decision_start = Instant::now();

        let cex_price = *cex_price_ref.lock().await;
        if cex_price < 0.001 {
            continue;
        }
        if (cex_price - last_signal_price).abs() < 0.0001 {
            continue;
        }

        if let Ok(reserves) = contract.get_reserves().call().await {
            let r0 = reserves.0 as f64 / 1e18;
            let r1 = reserves.1 as f64 / 1e18;
            if r1 == 0.0 {
                continue;
            }

            let dex_price = r0 / r1;
            let gap_pct = ((dex_price - cex_price) / cex_price) * 100.0;

            if gap_pct.abs() > gap_threshold_pct {
                last_signal_price = cex_price;

                let decision_latency_us = decision_start.elapsed().as_micros();

                let direction = if gap_pct > 0.0 {
                    ArbDir::BuyDexSellCex // DEX cheaper than CEX — buy DEX, sell CEX
                } else {
                    ArbDir::BuyCexSellDex // CEX cheaper than DEX — buy CEX, sell DEX
                };

                let event = ArbEvent {
                    pair: pair_label,
                    cex_price,
                    dex_price,
                    gap_pct,
                    direction,
                    decision_latency_us,
                    signal_ts: Instant::now(),
                };

                // Push to ring buffer — non-blocking, drop if full (burst protection)
                let _ = event_tx.try_send(event);
            }
        }
    }
}
