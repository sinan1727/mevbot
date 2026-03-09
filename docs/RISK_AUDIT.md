# RISK_AUDIT.md — Top 10 Kritik Riskler ve Güvenlik Denetimi (KANKA STANDARD)

Bu doküman projenin (MEV Agent/Rust tabanlı arbitrage/listing motoru) en tepe 10 riskli noktasını, nedenlerini ve önerilen invariant/test planını içerir.

## 1. Honeypot ve Scam Contract (Contract Risk)
- **Neden:** `scout.rs` ile otomatik listelemeler yakalandığında direkt trade açılırsa sahte kontratlarda sonsuz kilitlenme (honeypot/fee tax %100) olabilir.
- **Teşhis:** `integrity.rs` içinde 1 dolarlık Canary Probe ve hex bytecode tespiti ('f3' - '00' dizilimi) yapılıyor ama yetersiz olabilir.
- **Önerilen Test (Invariant):** Proxy veya Upgradeable kontratlar için `SimulationEngine` içinde %100 sellability (alış-satış simülasyonu) assert eden test yazılmalı. Proxy owner blacklist fonksiyonu mocklanarak adversarial test çalıştırılmalı.

## 2. PnL (Equity) Drift ve Fee Atlanması (Accounting Risk)
- **Neden:** PnL hesabı yalnızca `balance delta` ile yapılırsa (ya da `exchange_fee` hesabı constant olarak alınırsa) karlar fake/paper görünecektir. 
- **Önerilen Test (Invariant):** Tüm PnL formülleri şöyle olmalı: `equity_now = balance + Σ(qty * current_bid_price)`. Test senaryosu: `constant price` simüle edilerek spread=0 ve gas>0 ortamında net PnL negatif (zarar) çıkmalı.

## 3. Ghost Fills (Execution Risk)
- **Neden:** Mempool relay'de işlem (transaction) pending kalmasına rağmen iptal (`cancel`) veya failed olduktan sonra veritabanında "Success" gösterilebilir. Sistem sahte başarılı tradelerle beslenebilir.
- **Önerilen Test (Invariant):** `tests/accounting_invariants.rs` içinde: Cancel/Revert edilen tx'ten gelen hiçbir miktar (qty) equity hesabına eklenmemeli. Loglarda `receipt_status != 1` ise `reject` kodları atılmalı.

## 4. Latency / Front-running Sömürüsü (Competition Risk)
- **Neden:** Fırsat bulunduğunda 3. parti MEV botlar (competitors) liquidity pool'u çoktan boşaltabilir. İşlem `GhostRelay` üzerinden gitse bile slippage toleransı yüksekse kötü fiyattan dolum gerçekleşir.
- **Önerilen Test (Invariant):** High latency degradation testi. 100ms, 500ms ve 1000ms delay eklendiğinde sistemin fill-reject oranının artması ve PnL grafiğinin çökmesi assert edilmeli.

## 5. Partial Fills ve Kalan Envanter (Inventory Drift Risk)
- **Neden:** Bot DEX'te (PancakeSwap vs) swap yaparken, likidite yetersizliği nedeniyle partial fill yaşanırsa, elde long/short coinler kalabilir.
- **Önerilen Test (Invariant):** Maksimum Inventory Cap testi. Açık pozisyon (USD cinsi) sınırı aştığında stop/halt atması test edilmeli (`max open orders / symbol limiti`).

## 6. Sabit Gas ve Slippage Tahminleri (Pricing Risk)
- **Neden:** `main.rs` içinde `BASE_GAS_USD: f64 = 0.12` gibi hardcode bir modelle hesaplama yapılıyor. Spike anlarında (gas=1000 Gwei) margin patlar.
- **Önerilen Test (Invariant):** Gas x2 ve x10 spikeleri dataset (synthetic) üzerinden aktarılmalı ve backtest'in trade girmekten vazgeçtiği veya Expected Net Edge Score'un negatife döndüğü assert edilmelidir.

## 7. Determinism Kırılması (Testing Risk)
- **Neden:** Multithreading event-loop (`pairs.rs` içindeki mpsc ring buffer kapasitesinin timeout/flush ile çalışması) nedeniyle iki farklı run aynı sonucu vermeyebilir.
- **Önerilen Test (Invariant):** Aynı dataset (`data/golden/`) 2 kez ardı ardına aynı seed kullanılarak çalıştırıldığında `golden_trades.json` ve `golden_metrics.json` dosyalarının %100 diff vermeden hash eşitliği sağlaması.

## 8. Timestamp / Lookahead Leakage (Data Integrity)
- **Neden:** Model backtest esnasında `chrono::Local::now()` veya `SystemTime` üzerinden zaman dilimini çekerse (ki `scout.rs` içinde `chrono::Local::now()` kullanımı görünmekte) işlem verisinin dışına (geleceğe) çıkılabilir.
- **Önerilen Test (Invariant):** Sistem saatinin mocklanması (Time reverse test). Veriler ters çevrilmiş sırayla sisteme dahil edildiğinde sistem rastgele veya sürekli zarar yazmalı, "fake karlar" sunmamalı.

## 9. Liquidation / Pool Depth Eksikliği (Logic Risk)
- **Neden:** Bot "gap %0.10" gördüğünde swap girmek ister, ama 10,000 dolar yerine sadece 50 dolarlık likidite olabilir (`price_impact`).
- **Önerilen Test (Invariant):** Pool `reserve_in` ve `reserve_out` okumalarının swap size ile olan oranının (`trade_size / pool_liquidity`) her trade öncesi Slippage sınırını kırma testi zorunlu olmalı. Eğer spread=1% ise net negatif döndürmeli.

## 10. Memory Allocation & Blocking Operasyonlar (Performance Risk)
- **Neden:** Rust ile yazılsa bile async (Tokio) yapısındaki `block_on` veya JSON serialization/deserialization işlemleri microsecond latency gerektiren projede darboğaz (bottleneck) yaratabilir (`LatencyTracker` max_us değerlerinde uçuşlar).
- **Önerilen Test (Invariant):** CPU hotspots profiling. 10k event simülasyonunda `p99_us` değerinin belirli bir us sınırını geçmediği test edilmelidir.
