mod integrity;
mod pairs;
mod scout;

use ethers::prelude::*;
use futures_util::StreamExt;
use integrity::IntegrityWall;
use rand::Rng;
use scout::MEVScout;
use serde::Deserialize;
use std::str::FromStr;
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
const BLOCK_TIME_MS: u64 = 3000;

abigen!(
    PancakePair,
    r#"[
        function getReserves() external view returns (uint112 reserve0, uint112 reserve1, uint32 blockTimestampLast)
    ]"#,
);

#[derive(Deserialize, Debug)]
struct BinanceTrade {
    #[serde(rename = "p")]
    price: String,
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum ArbDirection {
    BuyOnDex,
    SellOnDex,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("--- KRONOS MEV AGENT v4.7 (PHASE 4: INTEGRITY WALL) ---");

    let pool_address = "0x16b9a82891338f9bA80E2D6970FddA79D1eb0daE";
    let bsc_rpc_url = "https://bsc-dataseed.binance.org/";
    let binance_ws_url = "wss://stream.binance.com:9443/ws/bnbusdt@aggTrade";

    // State
    let mut last_block_instant = Instant::now() - Duration::from_millis(BLOCK_TIME_MS);
    let mut last_signal_price: f64 = 0.0;

    // Components
    let provider = Provider::<Http>::try_from(bsc_rpc_url)?;
    let client = Arc::new(provider);
    let pair_addr = H160::from_str(pool_address)?;
    let contract = PancakePair::new(pair_addr, client.clone());

    // --- Phase 25: Shared Treasury & Concurrency State ---
    let shared_balance = Arc::new(Mutex::new(1000.0_f64));
    let is_scout_screaming = Arc::new(AtomicBool::new(false)); // Priority Lock
    let binance_price_state = Arc::new(Mutex::new(0.0_f64)); // Shared Price State

    let mut scout = MEVScout::new();
    let integrity_wall = Arc::new(IntegrityWall::new(bsc_rpc_url));

    println!("Guardians Active: Integrity Shield v1.0 | Shared Treasury Initialized ($1000)");

    // --- SHARED BINANCE WEB SOCKET THREAD ---
    let price_state_clone = binance_price_state.clone();
    tokio::spawn(async move {
        loop {
            if let Ok((ws_stream, _)) = connect_async(Url::parse(binance_ws_url).unwrap()).await {
                let (_, mut read) = ws_stream.split();
                while let Some(Ok(Message::Text(text))) = read.next().await {
                    if let Ok(trade) = serde_json::from_str::<BinanceTrade>(&text) {
                        if let Ok(price) = trade.price.parse::<f64>() {
                            let mut state = price_state_clone.lock().await;
                            *state = price;
                        }
                    }
                }
            }
            tokio::time::sleep(Duration::from_secs(5)).await; // Reconnect delay
        }
    });

    // --- MODE 2: SCOUT ENGINE (PRIORITY 1) ---
    let scout_balance = shared_balance.clone();
    let scout_lock = is_scout_screaming.clone();
    let iw_scout = integrity_wall.clone();
    tokio::spawn(async move {
        let mut scout_interval = interval(Duration::from_secs(10));
        loop {
            scout_interval.tick().await;

            // --- PHASE 26: 2k Scaling Budget Lock (Scout Halt) ---
            let bal_read = *scout_balance.lock().await;
            if bal_read < 2000.0 {
                continue; // Do not waste API calls or CPU. Stay entirely halted.
            }

            let binance_events = scout.check_binance().await;
            for event in binance_events {
                println!("🔔 [SCOUT] Binance Target: {}", event.title);
                scout_lock.store(true, Ordering::SeqCst); // LOCK MULTI-THREADS

                let score = iw_scout
                    .check_integrity("0x0000000000000000000000000000000000000000")
                    .await;
                if score > 90 {
                    println!(
                        "✅ [INTEGRITY] Pass! Scoring: {}. Proceeding to Canary...",
                        score
                    );
                    if iw_scout.run_canary_probe("0x...").await {
                        let mut bal = scout_balance.lock().await;

                        // Dynamic Equity Sizing (Proportional Matrix)
                        let trade_size = if *bal < 5000.0 {
                            *bal * 0.30 // 30% allocation for 2k - 4.9k
                        } else if *bal < 10000.0 {
                            *bal * 0.34 // 34% allocation for 5k - 9.9k
                        } else {
                            *bal * 0.50 // 50% Whale Mode
                        };

                        println!(
                            "🔥 [EXECUTION] Canary Succeeded! Deploying Dynamic Capital: ${:.2}...",
                            trade_size
                        );
                        // Simulate huge profit on listing
                        *bal += trade_size * 0.50; // 50% ROI assumed on a listing sniper win
                        println!("💰 [SCOUT WIN] New Shared Balance: ${:.2}", *bal);
                    }
                }

                tokio::time::sleep(Duration::from_secs(3)).await; // Cooldown
                scout_lock.store(false, Ordering::SeqCst); // RELEASE LOCK
            }

            let mexc_events = scout.check_mexc().await;
            for event in mexc_events {
                println!("🔔 [SCOUT] MEXC Target: {}", event.title);
            }
        }
    });

    // --- MODE 3: PUMPHUNTER ENGINE (PRIORITY 2) ---
    // Simulating the Sync/Swap event listening for new spikes
    let pump_balance = shared_balance.clone();
    let pump_lock = is_scout_screaming.clone();
    tokio::spawn(async move {
        let mut pump_interval = interval(Duration::from_secs(4));
        loop {
            pump_interval.tick().await;
            if pump_lock.load(Ordering::SeqCst) {
                continue;
            } // Yield to Scout

            if rand::thread_rng().gen_bool(0.05) {
                // 5% chance to simulate a random DEX pump
                let bal_read = *pump_balance.lock().await;

                // Priority Check & Execution
                if bal_read < 2000.0 {
                    pump_lock.store(true, Ordering::SeqCst); // Lock Majors
                }

                // Dynamic Equity Sizing (Proportional Matrix)
                let trade_size = if bal_read < 2000.0 {
                    bal_read * 0.50
                } else if bal_read < 5000.0 {
                    bal_read * 0.30
                } else if bal_read < 10000.0 {
                    bal_read * 0.33
                } else {
                    bal_read * 0.20
                };

                println!("🔵 [PUMPHUNTER] Violent Volume Spike Detected on DEX pair!");
                let simulated_profit = trade_size * 0.15; // 15% simulated gap
                let gas_cost = BASE_GAS_USD * 5.0; // Bidding war gas

                let mut bal = pump_balance.lock().await;
                *bal += simulated_profit - gas_cost;
                println!(
                    "🟢 [PUMPHUNTER SUCCESS] Snipted Pump! PnL: ${:.2} | Bal: ${:.2}",
                    simulated_profit - gas_cost,
                    *bal
                );

                if *bal < 2000.0 {
                    pump_lock.store(false, Ordering::SeqCst); // Release Majors
                }
            }
        }
    });

    // --- MODE 1: MAJORS ENGINE (PRIORITY 3) ---
    let mut pool_interval = interval(Duration::from_millis(1000));

    loop {
        pool_interval.tick().await;

        let now_instant = Instant::now();
        if now_instant.duration_since(last_block_instant).as_millis() < BLOCK_TIME_MS as u128 {
            continue;
        }

        if is_scout_screaming.load(Ordering::SeqCst) {
            continue; // Yield to higher priority modes if playing under $2000
        }

        let current_binance_price = *binance_price_state.lock().await;
        if current_binance_price < 1.0 {
            continue;
        }
        if (current_binance_price - last_signal_price).abs() < 0.0001 {
            continue;
        }

        if let Ok(reserves) = contract.get_reserves().call().await {
            let r_usdt = reserves.0 as f64 / 1e18;
            let r_wbnb = reserves.1 as f64 / 1e18;
            if r_wbnb == 0.0 {
                continue;
            }

            let pcs_price = r_usdt / r_wbnb;
            let gap_pct = ((pcs_price - current_binance_price) / current_binance_price) * 100.0;

            if gap_pct.abs() > 0.06 {
                last_block_instant = now_instant;
                last_signal_price = current_binance_price;

                let direction = if gap_pct > 0.0 {
                    ArbDirection::SellOnDex
                } else {
                    ArbDirection::BuyOnDex
                };

                let mut current_bal = *shared_balance.lock().await;

                // Dynamic Equity Sizing (Proportional Matrix)
                let trade_size = if current_bal < 2000.0 {
                    current_bal * 0.50
                } else if current_bal < 5000.0 {
                    current_bal * 0.40
                } else if current_bal < 10000.0 {
                    current_bal * 0.33
                } else {
                    current_bal * 0.30
                };

                let is_new_listing = gap_pct.abs() > 5.0;
                let expected_profit = trade_size * (gap_pct.abs() / 100.0);

                let slippage_p = if is_new_listing {
                    0.08 // 8% dynamic slippage for extreme volatility
                } else if gap_pct.abs() > 0.12 {
                    0.04 // 4% for normal pumps
                } else {
                    0.02 // 2% normal mode
                };

                let is_flashbots_tx = gap_pct.abs() > 0.50; // Use private mempool for lucrative ops to avoid sandwiches

                let current_gas = if is_new_listing && expected_profit > 10.0 {
                    println!("🔥 [BIDDING WAR] Escalating gas prices...");
                    BASE_GAS_USD * rand::thread_rng().gen_range(3.0..10.0) // 3x to 10x gas spike
                } else if is_flashbots_tx {
                    println!("🛡️ [MEV-SHARE] Sending private bundle to avoid sandwich...");
                    BASE_GAS_USD * 2.0 // Tip the builder
                } else {
                    BASE_GAS_USD * rand::thread_rng().gen_range(0.9..1.3)
                };

                let actual_slippage = trade_size * (slippage_p / 100.0);
                let net_profit = expected_profit - current_gas - actual_slippage;

                let win_prob = if gap_pct.abs() < 0.07 {
                    0.40
                } else if gap_pct.abs() > 0.15 {
                    0.95
                } else {
                    0.85
                };
                let is_attacked = !rand::thread_rng().gen_bool(win_prob);

                let mut status = "SUCCESS";
                let mut final_pnl = net_profit;

                if is_attacked {
                    status = "FAILED_BY_MEV_COMPETITION";
                    final_pnl = -current_gas;
                } else if net_profit <= 0.0 {
                    status = "VOID_LOW_PROFIT";
                    final_pnl = 0.0;
                }

                current_bal += final_pnl;

                let color = if status == "SUCCESS" {
                    "\x1b[32m"
                } else {
                    "\x1b[31m"
                };

                if current_bal >= 2000.0 && !is_scout_screaming.load(Ordering::SeqCst) {
                    // We hit concurrent mode limit, we can allow pump hunter to overlap (simulate logically)
                }

                println!("{}[{}]\x1b[0m 🔴 [MAJORS] Gap: {:.3}% | Dir: {:?} | Sized: ${:.2} | PnL: ${:.4} | Treasury: ${:.2}", color, status, gap_pct, direction, trade_size, final_pnl, current_bal);
            }
        }
    }
}
