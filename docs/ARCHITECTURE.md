# ARCHITECTURE.md — MEV Intelligence Quantitative Engine (Kadirga-X)

Bu belge, `mev-intelligence/rust/src` altındaki aktif Rust trading engine mimarisini açıklamaktadır. Ghost Tools v6.0 ve Multi-Strategy platformunu yansıtır.

## 1. Genel Mimari Haritası (Module Map)

Sistem, ultra-low latency bir event-driven akışa dayanır:
- **`main.rs` (Orchestrator & Execution Engine)**:
  - Çoklu strateji tipleri (`Arbitrage`, `Backrun`, `Liquidation`, `JITLiquidity`) yönetimi.
  - `GhostRelay` modülü üzerinden multi-builder ve private mempool submit (Flashbots, bloXroute vb.).
  - `SimulationEngine` ile karar-artık (pre-trade) karlılık ve slippage simülasyonları.
- **`scout.rs` (CEX Listing & Discovery)**:
  - Binance ve MEXC article / yeni listeleme duyurularını tarayan Web/API scraping motoru.
  - Olası token listelenmelerini tespit edip ana engine trigger'lar.
- **`pairs.rs` (Multi-Pair Worker & Telemetry)**:
  - Concurrent Zero-allocation Ring Buffer (MPSC channel) tabanlı pair dinleyicisi.
  - HFT seviyesi `LatencyTracker` ile `avg`, `min`, `max`, `p99` latency takibi.
- **`integrity.rs` (Risk & Canary Defense)**:
  - Static bytecode analysis ile honeypot tespiti.
  - Canary Probe (öncü işlem) ile 1 dolarlık realistik exit validation'ı (sellability check).

## 2. Veri Akışı (Data Flow)

1. **Ingestion (Veri Toplama)**:  
   - CEX (Binance) websocket üzerinden aggTrade verisi.
   - DEX (PancakeSwap, Biswap vb.) üzerinden Node RPC ile on-chain pool reserve verisi `pairs.rs`.
   - `scout.rs` ile HTML parser scraping.
2. **Feature Flow (Normalizasyon)**:  
   - Piyasadan gelen tickler tek bir standart `ArbEvent` objesine çevrilir (CEX Price vs DEX Price + Latency delta).
3. **Strategy (Sinyaller)**:  
   - `BackrunEngine` ve `LiquidationScanner` (main.rs) on-chain hesaplar (collateral factor, pool impact) yapar.
   - Sinyaller Net Profit (Expected Value) ve Success Rate Estimate üzerinden skorlanır `(gap - gas - slippage > MIN_NET_PROFIT)`.
4. **Execution (İşlem Gönderimi)**:  
   - Onaylanmış `SetupGrade` (Örn. `SNIPER`, `APlus`) işlemi `Simulator` testini geçer.
   - `GhostRelay` kullanılarak işlem blockchain'e private relay üzerinden yönlendirilir.

## 3. Muhasebe ve Raporlama (Accounting & Reporting)

- Bot sadece simülasyon ve profit/loss durumlarını `docs/` altında veya CSV dökümleriyle raporlar (`pnl_by_hour.csv`, vs.).
- `pnl = equity_now - equity_start` hesabı `console_stats` içinde izlenir.
- Gerçek `fee` hesaplaması, `BASE_GAS_USD` üzerinden düşülür, swap komisyonları doğrudan routing sözleşmesinden on-chain hesaplanır (`UniversalRouterDecoder`).
