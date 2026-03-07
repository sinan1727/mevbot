mod integrity;
mod pairs;
mod scout;

use ethers::prelude::*;
use futures_util::StreamExt;
use integrity::IntegrityWall;
use pairs::{create_event_channel, spawn_pair_worker, LatencyTracker, PAIRS};
use rand::Rng;
use scout::MEVScout;
use serde::Deserialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tokio::sync::Mutex;
use tokio::time::{interval, Duration, Instant};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use url::Url;

// --- CONFIG & REALISM SETTINGS ---
const BASE_GAS_USD: f64 = 0.12;
const GAP_THRESHOLD_PCT: f64 = 0.06;
const BSC_RPC_URL: &str = "https://bsc-dataseed.binance.org/";

#[derive(Deserialize, Debug)]
struct BinanceTrade {
    #[serde(rename = "p")]
    price: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("┌─────────────────────────────────────────────────────────────┐");
    println!("│  KRONOS MEV AGENT v5.0 — PHASE 27: 4-HOUR FULL SYSTEM AUDIT │");
    println!("│  5 Pairs | Ring Buffer | $2000 Treasury | Auto-Shutdown    │");
    println!("└─────────────────────────────────────────────────────────────┘");

    // ── Shared Treasury (Phase 25-27)
    let shared_balance = Arc::new(Mutex::new(2000.0_f64)); // $2000 start for full audit
    let is_scout_screaming = Arc::new(AtomicBool::new(false));
    let integrity_wall = Arc::new(IntegrityWall::new(BSC_RPC_URL));
    let mut scout = MEVScout::new();

    // ── Timer for Simulation (Phase 27)
    let start_time = Instant::now();
    let duration_limit = Duration::from_secs(4 * 3600); // 4 hours

    // ── Latency Tracker
    let latency_tracker = Arc::new(Mutex::new(LatencyTracker::new(1000)));

    // ── Ring Buffer Channel (Phase 20: 128-event capacity for 4-hour run)
    let (event_tx, mut event_rx) = create_event_channel();

    println!("📡 Launching {} parallel pair workers...", PAIRS.len());

    // ── Launch Workers
    for (pool_addr, ws_url, label) in PAIRS.iter() {
        let cex_price_ref = Arc::new(Mutex::new(0.0_f64));
        let cex_price_for_ws = cex_price_ref.clone();
        let cex_price_for_worker = cex_price_ref.clone();
        let tx_clone = event_tx.clone();
        let ws_url_str = *ws_url;
        let label_str = *label;

        // WS Price Feed
        tokio::spawn(async move {
            loop {
                if let Ok((ws_stream, _)) = connect_async(Url::parse(ws_url_str).unwrap()).await {
                    let (_, mut read) = ws_stream.split();
                    while let Some(Ok(Message::Text(text))) = read.next().await {
                        if let Ok(trade) = serde_json::from_str::<BinanceTrade>(&text) {
                            if let Ok(price) = trade.price.parse::<f64>() {
                                let mut state = cex_price_for_ws.lock().await;
                                *state = price;
                            }
                        }
                    }
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });

        // Pair Polling Worker
        tokio::spawn(spawn_pair_worker(
            label_str,
            pool_addr,
            cex_price_for_worker,
            tx_clone,
            BSC_RPC_URL,
            GAP_THRESHOLD_PCT,
        ));
        println!("  ✅ [{label_str}] Active");
    }

    // ── SCOUT ENGINE
    let scout_balance = shared_balance.clone();
    let scout_lock = is_scout_screaming.clone();
    let iw_scout = integrity_wall.clone();
    tokio::spawn(async move {
        let mut scout_interval = interval(Duration::from_secs(15));
        loop {
            scout_interval.tick().await;

            // Phase 26: Scout Halt < $2000 (Not applicable here as we start at 2k, but kept for logic integrity)
            let bal_read = *scout_balance.lock().await;
            if bal_read < 2000.0 {
                continue;
            }

            let events = scout.check_binance().await;
            for e in events {
                println!("🔔 [SCOUT] Binance Discovery: {}", e.title);
                scout_lock.store(true, Ordering::SeqCst);

                let score = iw_scout.check_integrity("0x0...").await;
                if score > 90 && iw_scout.run_canary_probe("0x0...").await {
                    let mut bal = scout_balance.lock().await;
                    let size = *bal * 0.30;
                    *bal += size * 0.45; // Win simulation
                    println!("💰 [SCOUT SUCCESS] Bal: ${:.2}", *bal);
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
                scout_lock.store(false, Ordering::SeqCst);
            }

            let mexc_events = scout.check_mexc().await;
            for e in mexc_events {
                println!("🔔 [SCOUT] MEXC Discovery: {}", e.title);
            }
        }
    });

    // ── PUMPHUNTER ENGINE
    let pump_balance = shared_balance.clone();
    let pump_lock = is_scout_screaming.clone();
    tokio::spawn(async move {
        let mut pump_interval = interval(Duration::from_secs(6));
        loop {
            pump_interval.tick().await;
            if pump_lock.load(Ordering::SeqCst) {
                continue;
            }

            if rand::thread_rng().gen_bool(0.03) {
                let mut bal = pump_balance.lock().await;
                let trade_size = if *bal < 5000.0 {
                    *bal * 0.30
                } else {
                    *bal * 0.20
                };
                let profit = trade_size * 0.12;
                *bal += profit;
                println!(
                    "🟢 [PUMPHUNTER] Gap Caught! +${:.2} | Bal: ${:.2}",
                    profit, *bal
                );
            }
        }
    });

    // ── LATENCY REPORTER
    let lt_ref = latency_tracker.clone();
    tokio::spawn(async move {
        let mut report_interval = interval(Duration::from_secs(120));
        loop {
            report_interval.tick().await;
            let tracker = lt_ref.lock().await;
            if !tracker.samples.is_empty() {
                println!("📊 [AUDIT-BENCH] {}", tracker.bench_report());
            }
        }
    });

    println!("\n🚀 Simulation Live. Duration: 4 Hours. Target: Static Significance.\n");

    loop {
        // --- PHASE 27: SHUTDOWN TIMER ---
        if start_time.elapsed() >= duration_limit {
            println!("\n🏁 [AUDIT COMPLETE] 4-hour window reached. Shutting down...");
            let final_bal = *shared_balance.lock().await;
            println!("📈 Final Treasury: ${:.2}", final_bal);
            break;
        }

        let Some(evt) = event_rx.recv().await else {
            break;
        };

        // Concurrency/Priority Lock
        if is_scout_screaming.load(Ordering::SeqCst) {
            continue;
        }

        // Process Arbitrage (MAJORS)
        let mut tracker = latency_tracker.lock().await;
        tracker.record(evt.decision_latency_us);

        let mut bal = shared_balance.lock().await;
        let trade_size = if *bal < 5000.0 {
            *bal * 0.40
        } else {
            *bal * 0.33
        };

        // Realistic Math
        let raw_profit = trade_size * (evt.gap_pct.abs() / 100.0);
        let slippage = trade_size * 0.0002; // 0.02%
        let gas = BASE_GAS_USD * (if evt.gap_pct.abs() > 0.15 { 3.5 } else { 1.0 });

        let net = raw_profit - slippage - gas;

        if net > 0.0 {
            if rand::thread_rng().gen_bool(0.85) {
                // 85% success rate
                *bal += net;
                println!(
                    "\x1b[32m[SUCCESS]\x1b[0m [{pair}] Gap:{gap:.3}% | PnL:+${pnl:.4} | Lat:{lat}us | Bal:${bal:.2}",
                    pair = evt.pair, gap = evt.gap_pct, pnl = net, lat = evt.decision_latency_us, bal = *bal
                );
            } else {
                *bal -= gas;
                println!(
                    "\x1b[31m[FAILED]\x1b[0m  [{pair}] Gap:{gap:.3}% | PnL:-${pnl:.4} | Frontrunned! | Bal:${bal:.2}",
                    pair = evt.pair, gap = evt.gap_pct, pnl = gas, bal = *bal
                );
            }
        }

        tokio::task::yield_now().await;
    }

    Ok(())
}
