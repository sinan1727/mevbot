mod integrity;
mod pairs;
mod scout;

pub mod core;
pub mod data;
pub mod execution;
pub mod risk;
pub mod simulation;
pub mod strategy;

use ethers::prelude::*;
use futures_util::{SinkExt, StreamExt};
use integrity::IntegrityWall;
use pairs::{create_event_channel, LatencyTracker, PAIRS, ArbEvent, ArbDir};
use rand::Rng;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tokio::sync::Mutex;
use tokio::time::{interval, Duration, Instant};
use url::Url;

// --- CONFIG & REALISM SETTINGS v7.0 ---
const BASE_GAS_USD: f64 = 0.12; 
const PRIORITY_FEE_USD: f64 = 0.03;
const BRIBE_USD: f64 = 0.05;
const GAP_THRESHOLD_PCT: f64 = 0.10; // Aggressive but realistic
const BLOCK_TIME_SEC: u64 = 3; // BSC Specific

// --- HONEYPOT & SAFETY ---
const SIMULATED_SAFE_SCORE: u8 = 85;

#[derive(Deserialize, Debug)]
struct BinanceTrade { #[serde(rename = "p")] price: String }

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub enum OpportunityTag {
    Fillable,
    OutbidRisk,
    StaleState,
    RevertRisk,
    SimOnlyEdge,
    NegativePnL,
}

impl std::fmt::Display for OpportunityTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

// --- SESSION STATS MOTORU ---
pub struct SessionStats {
    pub ops_seen: u64,
    pub valid_ops: u64,
    pub fillable_ops: u64,
    pub net_profit: f64,
    pub outbids: u64,
    pub reverts: u64,
    pub stale: u64,
    pub latencies: Vec<u128>,
}

impl SessionStats {
    pub fn new() -> Self {
        Self { ops_seen: 0, valid_ops: 0, fillable_ops: 0, net_profit: 0.0, outbids: 0, reverts: 0, stale: 0, latencies: vec![] }
    }
}

// --- SHADOW EXECUTION ENGINE v7.0 ---
pub struct ShadowExecution {
    pub balance: f64,
}

impl ShadowExecution {
    pub fn new(bal: f64) -> Self { Self { balance: bal } }

    /// USER REQ: Uniswap V2 Reserve Math (x*y=k)
    pub fn get_amount_out(amount_in: f64, reserve_in: f64, reserve_out: f64) -> f64 {
        if amount_in <= 0.0 || reserve_in <= 0.0 || reserve_out <= 0.0 { return 0.0; }
        let amount_in_with_fee = amount_in * 997.5; // 0.25% PCS V2 Fee
        let numerator = amount_in_with_fee * reserve_out;
        let denominator = (reserve_in * 1000.0) + amount_in_with_fee;
        numerator / denominator
    }

    pub fn shadow_run(&self, evt: &ArbEvent, pos_size: f64, stats: &mut SessionStats) -> (f64, OpportunityTag) {
        let mut rng = rand::thread_rng();
        stats.ops_seen += 1;

        // 1. FIXED COSTS (Gas + Prio + Bribe)
        let total_costs = BASE_GAS_USD + PRIORITY_FEE_USD + BRIBE_USD;

        // 2. SLIPPAGE via REAL RESERVE MATH (Mocking reserves for current price)
        // Assume pool has 1M USD liquidity for mock-to-real transition
        let reserve_usd = 1_000_000.0; 
        let reserve_token = reserve_usd / evt.dex_price;
        
        // Buy on DEX: amount_in is pos_size, reserve_in is reserve_usd
        let amount_out = Self::get_amount_out(pos_size, reserve_usd, reserve_token);
        let actual_dex_value = amount_out * evt.cex_price; // Value at CEX price
        let slip_usd = pos_size - actual_dex_value;

        // 3. ADVERSARIAL COMPETITION MODEL
        let lat_ms = evt.decision_latency_us as f64 / 1000.0;
        stats.latencies.push(evt.decision_latency_us);

        // STALE: If blocks move or latency > 5ms (BSC is fast)
        if lat_ms > 4.5 {
            stats.stale += 1;
            return (-total_costs, OpportunityTag::StaleState);
        }

        // OUTBID: 25% chance of being outbid on high-margin txs
        if evt.gap_pct.abs() > 0.5 && rng.gen_bool(0.25) {
            stats.outbids += 1;
            return (-total_costs, OpportunityTag::OutbidRisk);
        }

        // REVERT: Simulated safety/honeypot revert
        if rng.gen_bool(0.04) {
            stats.reverts += 1;
            return (-total_costs, OpportunityTag::RevertRisk);
        }

        // 4. NET CALCULATION
        let gross_pnl = pos_size * (evt.gap_pct.abs() / 100.0);
        let net = gross_pnl - total_costs - slip_usd;

        if net <= 0.0 {
            return (net, OpportunityTag::NegativePnL);
        }

        stats.valid_ops += 1;
        stats.fillable_ops += 1;
        stats.net_profit += net;
        (net, OpportunityTag::Fillable)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let bsc_wss_url = std::env::var("BSC_WSS_URL").unwrap_or_else(|_| "wss://bsc.publicnode.com".to_string());
    let is_quiet = std::env::var("QUIET_MODE").unwrap_or_else(|_| "false".to_string()) == "true";

    println!("┌─────────────────────────────────────────────────────────────┐");
    println!("│  KADIRGA-X ALPHA ENGINE v7.0 — ADVERSARIAL SHADOW MODE      │");
    println!("│  \"Targets: BSC Mainnet | Logic: Real Reserve + Competition\" │");
    println!("└─────────────────────────────────────────────────────────────┘");

    let _ = std::fs::remove_file("kad_audit_x.csv");
    let shadow_exec = Arc::new(Mutex::new(ShadowExecution::new(1000.0)));
    let stats = Arc::new(Mutex::new(SessionStats::new()));
    
    // Header
    {
        let header = "Timestamp,Pair,CEX,DEX,Gap,Latency_Us,Sizing,Gas_Costs,Slip_Usd,Net,Balance,Tag\n";
        let _ = std::fs::write("kad_audit_x.csv", header);
    }

    let bnb_price_shared = Arc::new(Mutex::new(600.0_f64));
    let (event_tx, mut event_rx) = create_event_channel();

    for (pool_addr, cex_ws, label, mode, is_bridge, dex_label) in PAIRS.iter() {
        let cex_price_ref = Arc::new(Mutex::new(0.0_f64));
        let cex_price_clone = cex_price_ref.clone();
        let bnb_ref = bnb_price_shared.clone();
        let tx_clone = event_tx.clone();
        
        let ws_str = *cex_ws;
        tokio::spawn(async move {
            loop {
                if let Ok((ws_stream, _)) = connect_async(Url::parse(ws_str).unwrap()).await {
                    let (_, mut read) = ws_stream.split();
                    while let Some(Ok(Message::Text(text))) = read.next().await {
                        if let Ok(trade) = serde_json::from_str::<BinanceTrade>(&text) {
                            if let Ok(p) = trade.price.parse::<f64>() { *cex_price_clone.lock().await = p; }
                        }
                    }
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });

        tokio::spawn(pairs::spawn_pair_worker(pairs::WorkerConfig {
            pair_label: *label, pool_address: *pool_addr, mode: *mode, is_bridge: *is_bridge,
            dex_label: *dex_label, cex_price_ref, bridge_price_ref: bnb_ref, event_tx: tx_clone,
            bsc_ws_url: Box::leak(bsc_wss_url.clone().into_boxed_str()), gap_threshold_pct: GAP_THRESHOLD_PCT,
        }));
    }

    // Reporting Task
    let r_stats = stats.clone();
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(30));
        loop {
            interval.tick().await;
            let s = r_stats.lock().await;
            let avg_lat = if s.latencies.is_empty() { 0.0 } else { s.latencies.iter().sum::<u128>() as f64 / s.latencies.len() as f64 };
            println!("\n📊 [KADIRGA REPORT] Bal: ${:.2} | Opps: {} | Net: ${:.4} | Lat: {:.1}µs", (1000.0 + s.net_profit), s.ops_seen, s.net_profit, avg_lat);
            println!("   └─ Outbids: {} | Reverts: {} | Stale: {} | Fillable: {}", s.outbids, s.reverts, s.stale, s.fillable_ops);
        }
    });

    while let Some(evt) = event_rx.recv().await {
        if evt.gap_pct.abs() > MAX_REALISTIC_GAP_PCT || evt.cex_price < 0.001 { continue; }
        
        let mut s_lock = stats.lock().await;
        let mut e_lock = shadow_exec.lock().await;
        
        let current_bal = 1000.0 + s_lock.net_profit;
        let pos_size = if evt.gap_pct.abs() > 0.4 { current_bal * 0.15 } else { current_bal * 0.06 };

        let (net, tag) = e_lock.shadow_run(&evt, pos_size, &mut *s_lock);
        
        if !is_quiet && (tag == OpportunityTag::Fillable || net.abs() > 1.0) {
            println!("⚔️ [{}] {:<12} | Net: ${:>7.4} | Lat: {:>5}µs | Gap: {:.2}%", evt.pair, tag.to_string(), net, evt.decision_latency_us, evt.gap_pct);
        }

        let log_entry = format!(
            "{},{},{:.4},{:.4},{:.3},{},{:.2},{:.2},{:.2},{:.4},{:.2},{}\n",
            chrono::Local::now().to_rfc3339(), evt.pair, evt.cex_price, evt.dex_price, 
            evt.gap_pct, evt.decision_latency_us, pos_size, (BASE_GAS_USD + PRIORITY_FEE_USD + BRIBE_USD), 
            0.0, net, (1000.0 + s_lock.net_profit), tag
        );
        let _ = append_to_audit_log(&log_entry);
    }
    Ok(())
}

fn append_to_audit_log(entry: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open("kad_audit_x.csv")?;
    file.write_all(entry.as_bytes())?;
    file.flush()
}
