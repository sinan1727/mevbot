#![allow(dead_code)]
use ethers::prelude::*;
/// === PHASE 20: Parallel Multi-Pair Worker System ===
/// 5+ BSC pairs monitored concurrently with Ring Buffer event queuing
/// and sub-millisecond decision latency tracking.
use futures_util::stream::StreamExt;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use tokio::time::{Duration, Instant};

/// --- PHASE 28: Multi-DEX Router Addresses ---
pub const PANCAKE_ROUTER: &str = "0x10ED43C718714eb63d5aA57B78B54704E256024E";
pub const BISWAP_ROUTER: &str = "0x3a6dAf86FDc07D701449445c8014E7E102f6A96C";
pub const APESWAP_ROUTER: &str = "0xcF0feBd3f17DEf5ad10b03430509695C401f8101";

/// Each entry: (Pool Address, Binance WS, Label, T0/T1 Mode, Uses Bridge, DEX Label)
pub const PAIRS: &[(&str, &str, &str, u8, bool, &str)] = &[
    (
        "0x16b9a82891338f9bA80E2D6970FddA79D1eb0daE", // BNB/USDT PCS V2
        "wss://stream.binance.com:9443/ws/bnbusdt@aggTrade",
        "BNB/USDT",
        0,
        false,
        "PANCAKE",
    ),
    (
        "0x74E4716E431f45807DCF19f284c7aA99F18a4fbc", // ETH/WBNB PCS V2
        "wss://stream.binance.com:9443/ws/ethusdt@aggTrade",
        "ETH/USDT",
        1,
        true,
        "PANCAKE",
    ),
    (
        "0x0eD7e52944161450477ee417DE9Cd3a859b14fD0", // CAKE/WBNB PCS V2
        "wss://stream.binance.com:9443/ws/cakeusdt@aggTrade",
        "CAKE/USDT",
        1,
        true,
        "PANCAKE",
    ),
    (
        "0x58F876857a02D6762E0101bb5C46A8c1ED44Dc16", // WBNB/BUSD PCS V2
        "wss://stream.binance.com:9443/ws/bnbusdt@aggTrade",
        "BNB/BUSD",
        2,
        false,
        "PANCAKE",
    ),
    // --- BISWAP Pairs ---
    (
        "0x789fAECdbc09fE3e74B700F9f2be1d9cDF8d0D96", // BNB/USDT Biswap
        "wss://stream.binance.com:9443/ws/bnbusdt@aggTrade",
        "BNB/USDT",
        0,
        false,
        "BISWAP",
    ),
    // --- TRIANGLE ARB PAIRS ---
    (
        "0x7EFaEf62fDdCCa950418312c6C91Aef321375A00", // USDT/BUSD PCS V2
        "wss://stream.binance.com:9443/ws/bnbusdt@aggTrade", // Dummy
        "USDT/BUSD",
        0,
        false,
        "PANCAKE",
    ),
    (
        "0xA478c2975Ab1Ea57f81C28ad306610019316dBA1", // CAKE/BUSD PCS V2
        "wss://stream.binance.com:9443/ws/cakeusdt@aggTrade",
        "CAKE/BUSD",
        2,
        false,
        "PANCAKE",
    ),
    (
        "0x0eD7e52944161450477ee417DE9Cd3a859b14fD0", // CAKE/WBNB PCS V2 (RAW)
        "wss://stream.binance.com:9443/ws/cakeusdt@aggTrade",
        "CAKE/BNB",
        1,
        false, // RAW BNB per CAKE
        "PANCAKE",
    ),
    (
        "0xf270726D6386C835ba8B48F6E86BB86Bc56FE6A4", // CAKE/USDT Biswap
        "wss://stream.binance.com:9443/ws/cakeusdt@aggTrade",
        "CAKE/USDT",
        2,
        false,
        "BISWAP",
    ),
];

// ─── RING BUFFER ───────────────────────────────────────────────────────────
/// Zero-allocation concurrent event queue using tokio mpsc channels.
/// Event = (pair_label, cex_price, dex_price, gap_pct, decision_latency_us)
#[derive(Debug, Clone)]
pub struct ArbEvent {
    pub pair: &'static str,
    pub dex: &'static str,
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
        function getReserves() external view returns (uint112 reserve_0, uint112 reserve_1, uint32 blockTimestampLast)
        event Sync(uint112 reserve_0, uint112 reserve_1)
        event Mint(address indexed sender, uint256 amount0, uint256 amount1)
    ]"#
);

ethers::contract::abigen!(
    PancakeFactory,
    r#"[
        event PairCreated(address indexed token0, address indexed token1, address pair, uint256)
    ]"#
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

// ─── WORKER CONFIG ────────────────────────────────────────────────────────
pub struct WorkerConfig {
    pub pair_label: &'static str,
    pub pool_address: &'static str,
    pub mode: u8,
    pub is_bridge: bool,
    pub dex_label: &'static str,
    pub cex_price_ref: Arc<Mutex<f64>>,
    pub bridge_price_ref: Arc<Mutex<f64>>,
    pub event_tx: mpsc::Sender<ArbEvent>,
    pub bsc_ws_url: &'static str,
    pub gap_threshold_pct: f64,
}

// ─── PAIR WORKER ───────────────────────────────────────────────────────────
/// Spawns a WebSocket event listener for Sync logs.
pub async fn spawn_pair_worker(cfg: WorkerConfig) {
    let pair_label = cfg.pair_label;
    let dex_label = cfg.dex_label;
    let mut last_signal_price: f64 = 0.0;
    let mut event_count = 0;

    loop {
        if let Ok(provider) = Provider::<Ws>::connect(cfg.bsc_ws_url).await {
            let provider = Arc::new(provider);
            let pair_addr = match H160::from_str(cfg.pool_address) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("[{pair_label}] Invalid address: {e}");
                    return;
                }
            };

            let contract = PancakePairWorker::new(pair_addr, provider.clone());
            let sync_event = contract.sync_filter();

            if let Ok(mut stream) = sync_event.subscribe().await {
                println!("📡 [{dex_label}] [{pair_label}] WebSocket Listener Active");

                while let Some(Ok(log)) = stream.next().await {
                    event_count += 1;
                    if event_count % 100 == 0 {
                        println!(
                            "💓 [{dex_label}] [{pair_label}] Heartbeat: 100 Sync events processed"
                        );
                    }

                    let decision_start = Instant::now();
                    let cex_price = *cfg.cex_price_ref.lock().await;
                    if cex_price < 0.001 {
                        continue;
                    }

                    let r0 = log.reserve_0 as f64 / 1e18;
                    let r1 = log.reserve_1 as f64 / 1e18;
                    if r0 == 0.0 || r1 == 0.0 {
                        continue;
                    }

                    let dex_price = match cfg.mode {
                        0 => r0 / r1,
                        1 => {
                            if cfg.is_bridge {
                                (r1 / r0) * (*cfg.bridge_price_ref.lock().await)
                            } else {
                                r1 / r0
                            }
                        }
                        2 => r1 / r0,
                        3 => r0 / r1,
                        _ => r0 / r1,
                    };

                    let current_cex = if cfg.mode == 3 { 1.0000 } else { cex_price };
                    let gap_pct = ((dex_price - current_cex) / current_cex) * 100.0;

                    if gap_pct.abs() > cfg.gap_threshold_pct {
                        if (cex_price - last_signal_price).abs() < 0.00001 {
                            continue;
                        }
                        last_signal_price = cex_price;

                        let decision_latency_us = decision_start.elapsed().as_micros();
                        let direction = if gap_pct > 0.0 {
                            ArbDir::BuyCexSellDex
                        } else {
                            ArbDir::BuyDexSellCex
                        };

                        let event = ArbEvent {
                            pair: pair_label,
                            dex: dex_label,
                            cex_price,
                            dex_price,
                            gap_pct,
                            direction,
                            decision_latency_us,
                            signal_ts: Instant::now(),
                        };

                        let _ = cfg.event_tx.try_send(event);
                    }
                }
            }
            eprintln!("⚠️ [{pair_label}] Sync stream dropped. Reconnecting...");
        } else {
            eprintln!("⚠️ [{pair_label}] WSS connect failed. Retrying in 5s...");
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}
