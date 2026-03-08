# DEX_GAP_MASTER_PLAN.md
**Versiyon:** 1.0  
**Amaç:** DEX + MEV tarafında özellikle **pump/dump sırasında oluşan gap’leri** ve **yeni çıkan coinlerdeki gap/momentum yapılarını** trade etmek için; tarama, sınıflandırma, wallet scoring, ML, execution, pozisyon boyutlandırma, veri toplama, labeling, analytics ve altyapıyı tek planda birleştiren ana master doküman.

---

# 1) ANA VİZYON

Bu sistemin ana amacı şudur:

> **DEX piyasasında oluşan her hareketi değil, özellikle pump/dump ve fresh listing sırasında oluşan gerçek, sömürülebilir gap’leri bulmak; bunları trade edilebilirlik açısından sınıflandırmak; en kaliteli fırsatlara daha fazla sermaye vermek; kötü fırsatları elemek; execution sonrası da net edge bırakan işlemlerle sermayeyi kontrollü büyütmek.**

Bu planın merkezi:
- klasik EMA/RSI bot mantığı değil
- direction tahmini değil
- ham “çok trade açalım” mantığı değil

Asıl merkez:
- gap
- tradeability
- execution
- exit quality
- dynamic sizing
- missed opportunity analizi
- wallet destekli ranking
- ML ile fake gap eleme

---

# 2) TEMEL DÜŞÜNCE: DIRECTION DEĞİL, TRADEABILITY

Bu planın en önemli fikri şu:

> DEX’te para çoğu zaman fiyatın yönünü bilmekten değil, **hangi hareketin gerçekten trade edilmeye değer olduğunu anlamaktan** gelir.

Bu yüzden sistemin ana soruları şunlar olmalı:
- burada gap var mı?
- bu gap gerçek mi sahte mi?
- bu gap’te giriş yapılabilir mi?
- bu gap’te çıkış yapılabilir mi?
- slippage/fee/gas sonrası hâlâ edge kalıyor mu?
- geç mi kaldık?
- bu hareketin ömrü ne kadar?

Yani sistem:
- sadece “yukarı gider mi?” demez
- “bu hareket sömürülebilir mi?” diye sorar

Bu, klasik trading zihniyetinden execution trading zihniyetine geçiştir.

---

# 3) ANA STRATEJİ ODAĞI

Bu master planın ana para motorları:

## 3.1 Pump Gap
Pump başlangıcında oluşan hızlı yukarı gap’ler

## 3.2 Dump Gap
Panik satışla aşağı boşalan ve sonra tepki veren gap’ler

## 3.3 Fresh Listing / New Coin Gap
Yeni çıkan coinlerde ilk fiyat keşfi sırasında oluşan boşluklar

## 3.4 Liquidity Event Gap
LP add / LP remove / derinlik bozulması sonrası oluşan sapmalar

## 3.5 Wallet-Triggered Gap
Güçlü wallet akışı sonrası oluşan kısa ömürlü dislocation

## 3.6 Route / Venue Gap
Aynı varlığın farklı DEX/route üzerindeki kısa süreli executable farkları

Bu planın kalbi:
> özellikle **pump/dump gap** ve **new coin gap** trade etmektir.

---

# 4) KATMANLI MİMARİ

Sistem tek aşamada çalışmaz.
Katmanlı mimari kullanır.

## Katman 1 — Discovery Layer
Amaç:
- mümkün olduğunca fazla coin/pair/pool taramak

Kaynaklar:
- DexScreener
- GeckoTerminal
- Birdeye
- DEXTools
- chain event stream
- pair creation eventleri
- LP add/remove eventleri
- wallet eventleri
- route/price kaynakları

Bu katmanda:
- kaba filtre var
- detaylı skor yok
- sadece aday çıkar

## Katman 2 — Watchlist Layer
Amaç:
- işlenebilir aday evreni oluşturmak

Şartlar:
- minimum liquidity
- minimum volume
- minimum recent activity
- trade edilebilir route
- makul spread
- kabul edilebilir slippage
- canlı market
- veri akışı sağlıklı

Bu katmanda “her şeyi izleme” değil,
“işlenebilirleri izleme” mantığı vardır.

## Katman 3 — Signal Layer
Amaç:
- adaylar için feature ve modül skorları üretmek

Modüller:
- pump gap detector
- dump reversal gap detector
- new listing gap detector
- liquidity event detector
- wallet flow detector
- arb/dislocation detector
- mev opportunity detector
- fraud guard
- execution filter

## Katman 4 — Ranking Layer
Amaç:
- fırsatları kaliteye göre sıralamak

Burada:
- A+ / A / B / C setup sınıflaması
- tradeability score
- fake gap riski
- exitability score
- expected net edge
hesaplanır

## Katman 5 — Allocation Layer
Amaç:
- iyi fırsata daha çok, kötü fırsata daha az veya sıfır sermaye vermek

## Katman 6 — Execution Layer
Amaç:
- giriş
- yönetim
- çıkış
- failed execution handling

## Katman 7 — Analytics Layer
Amaç:
- alınan trade’leri analiz etmek
- kaçan trade’leri analiz etmek
- hangi modül gerçekten para kazandırıyor görmek
- hangi kuralın işe yaradığını bulmak

---

# 5) GAP TANIMI

Buradaki gap, klasik hisse senedi grafik boşluğu gibi düşünülmemeli.

Bu planda gap demek:
- ani fiyat boşalması
- liquidity vakumu
- kısa süreli dislocation
- fiyatın kısa sürede dengeden kopması
- büyük orderflow patlaması sonrası fiyatın sıçraması
- fresh listing sonrası ilk dengesiz keşif hareketi
- panic sell sonrası aşağı aşırı taşma
- executable route farkı

Yani:
> **orderflow ve likidite dengesizliğinin kısa süreli fiyat sıçramasına dönüşmesi**.

---

# 6) NEDEN GAP TRADE MANTIĞI GÜÇLÜ?

## 6.1 Daha somut
Gap ölçülebilir:
- gap size
- VWAP farkı
- local mean farkı
- route fiyat farkı
- pullback derinliği
- alpha decay hızı

## 6.2 Kısa ömürlü edge
Gap’ler genelde:
- ya devam eder
- ya kapanır
- ya hızlı bozulur

Bu classification için iyidir.

## 6.3 Execution ile direkt bağlantılı
Gap varsa hemen şu sorular doğar:
- slippage ne?
- spread ne?
- exit ne kadar temiz?
- geç kaldık mı?

Bu da sistemi profesyonelleştirir.

## 6.4 ML için doğru zemin
Direction modeli yerine:
- tradeable gap
- fake gap
- exitability
- decay
etiketleri üretilebilir

---

# 7) ANA MODÜLLER

## 7.1 Pump Gap Detector
Amaç:
- ignition kısmını yakalamak

Aranacak yapı:
- volume spike
- buyer spike
- tx count spike
- price acceleration
- liquidity vakumu
- continuation yapısı
- spread bozulmadan hareket
- wallet desteği

En iyi giriş:
- ilk temiz ignition
- veya ilk sağlıklı continuation pullback

## 7.2 Dump Gap / Reversal Detector
Amaç:
- sert satış sonrası oluşan tepki gap’ini almak

Aranacak yapı:
- panic sell
- aşırı taşma
- sell pressure düşüşü
- recovery bids
- spread normalleşmesi
- ilk temiz dönüş

## 7.3 Fresh Listing / New Coin Gap Detector
Amaç:
- yeni çıkan coinlerdeki ilk fiyat dengesizliğini sömürmek

Takip:
- pair age
- token age
- LP add
- ilk swaplar
- wallet kümesi
- sniper war riski
- ilk satış absorpsiyonu
- exit yapılabilirlik

## 7.4 Liquidity Event Detector
Amaç:
- LP add/remove ve derinlik değişimlerinden edge çıkarmak

Takip:
- LP add
- LP remove
- liquidity migration
- depth jump
- depth collapse

## 7.5 Wallet Flow Detector
Amaç:
- güçlü wallet akışlarını sinyal güçlendirici olarak kullanmak

Takip:
- high win-rate wallet
- deployer ilişkili wallet
- clustered buying
- suspicious distribution
- insider pattern

## 7.6 Arb / Dislocation Detector
Amaç:
- short-lived executable price farklarını görmek

Takip:
- same-chain DEX farkı
- route price farkı
- timing lag
- venue/route mismatch

## 7.7 MEV Opportunity Detector
Amaç:
- zincir üstünde kısa ömürlü execution edge görmek

Takip:
- pending tx etkileri
- liquidity move
- block-level imbalance
- inclusion yarışına duyarlı edge

Not:
Bu modül yalnızca uygulanabilir ve risk-fayda dengesi temiz fırsatları değerlendirmeli.

## 7.8 Fraud Guard
Amaç:
- scam/rug/honeypot riskini elemek

Takip:
- sell block
- honeypot riski
- owner privilege
- LP remove riski
- deployer riski
- suspicious bytecode/behavior

---

# 8) WATCHLIST MANTIĞI

Watchlist, bu planın omurgasıdır.

Sadece sinyal görmek yetmez.
Önce işlenebilir aday evreni kurmak gerekir.

## Watchlist’e giriş şartları
- liquidity > eşik
- volume > eşik
- recent activity > eşik
- spread < eşik
- expected slippage < eşik
- route var
- market canlı
- fraud riski tolere edilebilir

## Watchlist dinamik olmalı
Her döngüde:
- yeni aday ekle
- ölü coin çıkar
- spread bozulanı düşür
- slippage bozulanı düşür
- sıcak fırsatı öne al

---

# 9) FEATURE SET

Her snapshot/event için tutulacak ana feature grupları:

## Fiyat / yapı
- `ret_1s`
- `ret_3s`
- `ret_5s`
- `ret_10s`
- `ret_30s`
- `gap_size_pct`
- `gap_velocity`
- `gap_acceleration`
- `distance_from_vwap`
- `distance_from_local_mean`
- `distance_from_twap`

## Hacim / akış
- `volume_spike`
- `tx_count_spike`
- `buyer_spike`
- `seller_spike`
- `buy_sell_imbalance`
- `taker_buy_ratio`
- `unique_wallet_count`

## Likidite / execution
- `liquidity_usd`
- `depth_top_x`
- `spread_bps`
- `expected_slippage_bps`
- `route_count`
- `best_route_quality`
- `exit_route_quality`

## Yapısal / risk
- `token_age_minutes`
- `pair_age_minutes`
- `lp_change_pct`
- `wallet_quality_score`
- `fraud_flag_score`
- `deployer_risk_score`

## Zamanlama
- `time_since_gap_start_ms`
- `time_since_first_spike_ms`
- `time_since_lp_add_ms`
- `time_since_listing_ms`

## Piyasa / rejim
- `regime_tag`
- `micro_volatility`
- `alpha_decay_hint`
- `correlation_cluster`

---

# 10) ML FELSEFESİ

Bu plan ML’yi “yukarı mı gider aşağı mı gider” için değil,
**gap’in trade edilmeye değer olup olmadığını anlamak için** kullanır.

Yani ML tarafında ana hedef direction değil:
- tradeability
- fake gap eleme
- exitability
- alpha decay tahmini

---

# 11) XGBOOST / LIGHTGBM NEREDE KULLANILIR?

İlk aşamada en mantıklı modeller:

## 11.1 Tradeable Gap Classifier
Soru:
- bu gap trade alınır mı?

Çıktı:
- `tradeable_gap_probability`

## 11.2 Fake Gap Detector
Soru:
- bu görülen gap sahte mi?

Çıktı:
- `fake_gap_probability`

## 11.3 Exitability Model
Soru:
- bu trade’de temiz çıkış fırsatı oluşur mu?

Çıktı:
- `exitability_score`

## 11.4 Alpha Decay Model
Soru:
- bu edge ne kadar yaşar?

Çıktı:
- `expected_edge_life_ms`
veya
- decay bucket

## 11.5 Wallet-Assisted Confidence Model
Soru:
- wallet akışı bu setup’ı ne kadar güçlendiriyor?

Çıktı:
- `wallet_boost_score`

Bence ilk üç model çekirdek, diğerleri geliştirici katman.

---

# 12) LLM NEREDE KULLANILIR?

LLM ana fiyat modeli olmamalı.

Daha doğru kullanım alanları:
- sosyal spike metinlerini özetleme
- contract / deployer davranışını açıklama
- wallet cluster davranışını yorumlama
- rapor üretimi
- narrative classification
- haber/telegram/twitter bağlamı

Çekirdek sayısal karar için:
> tabular booster modeller daha uygundur.

---

# 13) WALLET SKORU

Wallet tarafı güçlü ama kör copy-trading tehlikelidir.

## Yanlış yaklaşım
- kazanan wallet aldı → direkt kopyala

## Doğru yaklaşım
- wallet hareketini feature olarak kullan
- ana modele +puan ver
- ama likidite/spread/slippage/fraud filtresi zorunlu olsun

## Wallet score bileşenleri
- geçmiş erken giriş başarısı
- fresh pair performansı
- dump sonrası dip toplama başarısı
- rug ilişkisi
- hold süresi
- distribution davranışı
- realized PnL geçmişi

## Wallet feature örnekleri
- `wallet_quality_score`
- `smart_money_inflow_score`
- `clustered_wallet_entry_score`
- `deployer_related_wallet_flag`

En doğru model:
> copy trading değil, wallet-assisted ranking

---

# 14) SNAPSHOT DATASET PLANI

Eski veri azsa canlı veriyle veri seti oluşturulur.

## Snapshot ne zaman alınır?
- gap threshold aşılınca
- volume spike olunca
- buyer spike olunca
- LP add sonrası ilk move olunca
- sharp dump olunca
- sharp recovery olunca
- new pair keşfedilince
- wallet signal oluşunca

## Snapshot’ta hangi kolonlar olsun?
- `timestamp`
- `chain`
- `token`
- `pair`
- `gap_type`
- tüm feature’lar
- o anki modül skorları
- `setup_pre_class`
- `expected_slippage_bps`
- `spread_bps`
- `liquidity_usd`
- `wallet_quality_score`
- `fraud_flag_score`
- `token_age_minutes`
- `pair_age_minutes`

## Sonraki outcome pencereleri
Her snapshot için:
- +5s
- +15s
- +30s
- +60s
- +180s

Bu pencerelerde ölç:
- MFE
- MAE
- realized after-cost edge
- exitability
- continuation/fade
- alpha decay

---

# 15) LABELING PLANI

## Ana label: tradeable_gap
Bu snapshot’tan sonra:
- makul notional ile girilse
- fee/slippage/gas sonrası
- net edge kalıyor mu?

```text
tradeable_gap = 1 / 0
```

## Fake gap label
- ilk bakışta güzel
- ama follow-through yok
- ya da exit kötü
- ya da hızla bozuluyor

```text
fake_gap = 1 / 0
```

## Exitability label
- belirli süre içinde temiz çıkış vardı mı?

```text
exitable = 1 / 0
```

## Gap tipi
- continuation_gap
- fade_gap
- dead_gap

## Alpha decay label
- 0–1s
- 1–3s
- 3–10s
- 10s+

Bu, infra ve execution kararında kritik olur.

---

# 16) TRADEABILITY-FIRST RANKING

Bu planın en güçlü taraflarından biri:

> En çok giden coin değil, en yüksek **tradeability skoru** olan coin seçilir.

Yani sistem:
- teorik en iyi fırsatı değil
- executable en iyi fırsatı arar

Örnek final tradeability skoru:

```text
final_tradeability_score =
  0.25 * tradeable_gap_probability +
  0.15 * exitability_score +
  0.10 * wallet_quality_score +
  0.10 * liquidity_quality_score +
  0.10 * spread_quality_score +
  0.10 * slippage_quality_score +
  0.08 * pump_gap_score +
  0.07 * dump_gap_score +
  0.05 * listing_gap_score -
  0.15 * fake_gap_probability -
  0.10 * fraud_risk_score
```

Bu skor sonra:
- A+ / A / B / C setup sınıflamasına dönüşür

---

# 17) SETUP SINIFLARI

## A+ Setup
- çok temiz gap
- execution iyi
- slippage düşük
- spread düşük
- wallet desteği var
- fraud riski düşük
- exit confidence yüksek

## A Setup
- iyi ama kusursuz değil

## B Setup
- trade alınabilir ama kusurlu

## C Setup
- elenecek

Ana ilke:
> Kötü gap slot ve sermaye tüketmez.

---

# 18) POZİSYON BOYUTLANDIRMA

Bu planda:
- `balance / 5` sadece üst tavan

Gerçek boyut şu çarpanlarla belirlenir:
- setup quality
- liquidity
- spread
- slippage
- fee/gas
- exit confidence
- fraud penalty
- drawdown
- correlation

Örnek formül:

```text
final_position_size =
  (current_balance / 5) *
  setup_quality_multiplier *
  liquidity_multiplier *
  spread_multiplier *
  slippage_multiplier *
  fee_gas_multiplier *
  exit_confidence_multiplier *
  fraud_penalty *
  drawdown_multiplier *
  correlation_multiplier
```

Yani:
- A+ işlem daha büyük boy alır
- B küçük alır
- C sıfır olur

---

# 19) MAX 5 POZİSYON KURALI

Sistem aynı anda en fazla 5 pozisyon taşır.
Ama:
- 5 slotu doldurmak hedef değildir
- sadece hak eden trade slot alır

Yani:
- 1 tane A+ varsa 1 işlem
- 3 tane iyi fırsat varsa 3 işlem
- 5 tane zorlama B varsa 0 veya çok az işlem

---

# 20) KORELASYON VE YOĞUNLAŞMA

Aynı anda açılan 5 trade bazen aynı trade’in kopyası olabilir.

Kontroller:
- aynı chain narrative mi?
- aynı yön patlaması mı?
- aynı wallet cluster mı?
- aynı ana coin etkisi mi?

Yoğunlaşma varsa:
- boyutu küçült
- slot cezası uygula
- bazılarını ele

---

# 21) EXECUTION MOTORU

İşlem öncesi kontrol:
- route var mı
- spread kabul edilebilir mi
- slippage edge’i öldürüyor mu
- fee/gas sonrası trade hâlâ mantıklı mı
- exit yapılabilir mi
- mev/front-run riski var mı

İşlem sonrası log:
- expected entry
- actual entry
- expected slip
- actual slip
- fee/gas
- fill quality
- route quality

---

# 22) EXIT MANTIĞI

Ham haliyle “sonuna kadar tut” mantığı tehlikeli olabilir.
Daha doğru yapı:
- çekirdek kârı kilitle
- bir kısmı structure ile taşı
- küçük kısmı runner bırak

Örnek:
- %40 erken realize
- %30 structure ile yönet
- %30 trigger/trailing ile maksimumu dene

Bu özellikle pump gap’lerde mantıklıdır.

---

# 23) MISSED OPPORTUNITY ENGINE

Bu planın gizli altın madeni budur.

Sadece alınan trade’leri değil,
kaçan trade’leri de logla.

Neden kaçtı?
- latency
- slot doluluğu
- watchlist’e geç girdi
- spread filtresi
- slippage filtresi
- risk filtresi
- model düşük skor verdi
- execution başarısız oldu

Bazen sistemin problemi yanlış trade almak değil,
doğru trade’i sürekli kaçırmaktır.

---

# 24) ALPHA DECAY CURVE

Bu planın çok kritik ama az konuşulan parçası:

Her gap için ölç:
- 100ms sonra edge ne?
- 300ms sonra ne?
- 1s sonra ne?
- 3s sonra ne?
- 10s sonra ne?

Bu sana şunu söyler:
- hangi setup infra bağımlı
- hangisi yavaş oyuncuya da fırsat veriyor
- hangisine büyük boy girilir
- hangisi iyi server/node olmadan anlamsız

Bu, infra yatırım kararında çok değerlidir.

---

# 25) INFRA PLANI

Bu sistem için önemli altyapı parçaları:
- düşük gecikmeli server/VPS
- iyi RPC/node
- websocket health monitoring
- primary + backup feed
- event timestamp zinciri
- signal-to-fill ölçümü
- reconnect/failover sistemi

Ölçülecek temel latency alanları:
- ws event delay
- feature build ms
- rank ms
- signal-to-order ms
- order-to-broadcast ms
- fill ms
- total signal-to-fill ms

---

# 26) DRAWNDOWN VE COMPOUND KORUMA

Sistem kötü dönemde küçülmeli.

Örnek:
- DD < 3% → normal
- DD 3–5% → küçül
- DD 5–8% → daha çok küçül
- DD > 8% → ciddi küçülme veya stop

Amaç:
- 1000 doları hızlı patlatmak değil
- compound zincirini korumak

Sağlıklı büyüme:
- 1000 → 1500
- 1500 → 2500
- 2500 → 5000
- 5000 → 10000
- 10000 → 25000
- 25000 → 50000
- 50000 → 100000

---

# 27) AŞAMALI UYGULAMA PLANI

## Faz 1 — Gap Scanner ve Watchlist
- discovery kur
- watchlist kur
- liquidity/volume/spread/slippage filtreleri

## Faz 2 — Feature ve Snapshot
- gap feature set oluştur
- snapshot üret
- outcome toplama sistemi kur

## Faz 3 — Rule-Based Ranking
- rules ile tradeability score üret
- A+ / A / B / C sınıflaması yap
- dynamic sizing bağla

## Faz 4 — Labeling ve Offline ML
- tradeable_gap label
- fake_gap label
- exitability label
- decay label
- XGBoost / LightGBM eğit

## Faz 5 — Wallet-Assisted Ranking
- wallet score üret
- modele feature olarak bağla

## Faz 6 — Execution ve Infra Optimizasyonu
- latency logla
- alpha decay karşılaştır
- missed opportunity engine kur

## Faz 7 — Sürekli İyileştirme
- feature importance analiz et
- hangi gap türü para kazandırıyor bul
- hangi filtre edge’i artırıyor bul
- sizing kurallarını rafine et

---

# 28) AJANA VERİLECEK NET TALİMAT

Bu dokümanı okuyan ajan:

1. DEX + MEV tarafında gap odaklı master sistem kur  
2. Özellikle pump/dump gap ve new coin gap’lerini merkez al  
3. Discovery → Watchlist → Signal → Ranking → Allocation → Execution → Analytics katmanlarını kur  
4. Snapshot veri toplama ve labeling sistemi oluştur  
5. Önce rule-based tradeability ranking kur  
6. Sonra XGBoost / LightGBM ile `tradeable_gap`, `fake_gap` ve `exitability` modellerini eğit  
7. Wallet hareketlerini kör kopya değil feature olarak kullan  
8. A+ / A / B / C setup sınıflaması yap  
9. Dinamik pozisyon boyutlandırma uygula  
10. Missed opportunity ve alpha decay analizlerini raporla  
11. Fee/slippage/gas sonrası gerçek edge’i hesapla  
12. Hangi gap türünün gerçekten para kazandırdığını sayısal olarak göster  

---

# 29) SON CÜMLE

Bu planın özü şudur:

> **DEX’te başarı, fiyat yönünü tahmin etmekten çok; özellikle pump/dump ve yeni coin hareketlerinde oluşan gap’lerin hangisinin gerçekten trade edilmeye değer olduğunu anlamakta yatar.** Bu yüzden sistem; gap odaklı tarama, wallet-assisted scoring, ML ile fake gap eleme, exitability analizi, dinamik sizing, execution kalitesi ve missed opportunity incelemesini tek çatı altında birleştirmelidir.
