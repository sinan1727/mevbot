# SUPER_MASTER_DEX_AND_MEV_AGENT.md
**Versiyon:** 3.0  
**Amaç:** DEX + MEV odaklı, çok katmanlı tarama yapan, fırsatları kaliteye göre sınıflandıran, yalnızca gerçekten işlenebilir ve yüksek beklenen net getirili işlemlere giren; **A+ setup’lara daha büyük**, zayıf setup’lara daha küçük veya hiç pozisyon açan; spread, slippage, fee, gas, likidite, exit yapılabilirlik ve fraud riskini birlikte değerlendirerek dinamik sermaye tahsisi yapan birleşik süper master ajan.

---

# 1) ANA FELSEFE

Bu sistemin amacı “her sinyale girmek” değildir.  
Amaç şudur:

> **Bütün marketi tara, fırsatları katmanlı şekilde filtrele, en iyi fırsatları kalite derecesine göre sırala, sadece net edge bırakan işlemlere gir, en iyi setup’a en fazla sermayeyi ayır, zayıf setup’ı küçült veya tamamen ele.**

Bu sistemin para kazanma mantığı:
- çok sinyal görmek
- ama az ve kaliteli trade almak
- execution sonrası edge bırakmak
- kazanan sistemlerde compound büyümek
- kaybeden dönemlerde kendini küçültmek

---

# 2) EN KRİTİK GELİŞTİRME: HER İŞLEME EŞİT PARA YOK

Eski basit mantık:
- her trade = bakiye / 5

Yeni profesyonel mantık:
- **bakiye / 5 = üst tavan**
- ama gerçek giriş boyutu:
  - setup kalitesine
  - likiditeye
  - spread’e
  - slippage’e
  - fee/gas yüküne
  - fraud riskine
  - exit confidence’a
göre belirlenir

Yani bu sistemde:
- A+ işlem büyük boy alabilir
- A işlem orta boy alır
- B işlem küçük boy alır
- C işlem hiç alınmaz

Bu, düz balance/5 mantığından çok daha iyidir.

---

# 3) ANA SERMAYE MANTIĞI

## 3.1 Baz sermaye tavanı
```text
base_cap = current_balance / 5
```

Bu sistemde aynı anda en fazla 5 pozisyon açılabilir.  
Ama bu:
- her zaman 5 işlem aç demek değildir
- her trade’e full 1/5 gir demek değildir

Bu sadece **üst sermaye tavanıdır**.

## 3.2 Gerçek pozisyon boyutu
Gerçek pozisyon boyutu şu şekilde hesaplanır:

```text
position_size =
  base_cap *
  setup_quality_multiplier *
  liquidity_multiplier *
  spread_multiplier *
  slippage_multiplier *
  fee_gas_multiplier *
  exit_confidence_multiplier *
  fraud_penalty_multiplier *
  drawdown_multiplier
```

Bu yüzden sistem:
- fırsat iyi ise büyür
- fırsat zayıf ise küçülür
- risk yüksek ise frene basar

---

# 4) SETUP KALİTE SINIFLARI

Bu sistem her fırsatı sınıflandırır.

## 4.1 A+ Setup
Şunlar varsa:
- yüksek edge
- güçlü momentum / clean ignition
- çok iyi likidite
- düşük spread
- düşük slippage
- exit temiz
- fraud riski düşük
- wallet / orderflow doğrulaması güçlü
- fee/gas etkisi düşük

Bu setup:
- en yüksek öncelik
- en yüksek notional adayı

Örnek multiplier:
```text
A+ = 1.00
```

## 4.2 A Setup
- iyi kalite
- execution iyi
- ama A+ kadar kusursuz değil

Örnek:
```text
A = 0.80
```

## 4.3 B Setup
- trade edilebilir
- ama belirgin kusurları var
- likidite orta
- spread orta
- slippage biraz yüksek olabilir
- doğrulama daha zayıf

Örnek:
```text
B = 0.50
```

## 4.4 C Setup
- skor zayıf
- execution kötü
- spread/slippage dengesiz
- fraud/exit riski artmış

Örnek:
```text
C = 0.00
```

Yani:
> Kötü işlem slot ve sermaye tüketmez. Elenir.

---

# 5) KATMANLI TARAMA MİMARİSİ

Bu sistemin en güçlü taraflarından biri katmanlı taramadır.

## Katman 1 — Discovery Layer
Amaç:
- mümkün olan en fazla coin/pair/pool/market taramak

Kaynaklar:
- DexScreener
- GeckoTerminal
- Birdeye
- DEXTools
- chain event stream
- mempool / pending tx kaynakları
- CEX listing / scanner akışları
- DEX pool creation eventleri
- LP add/remove eventleri

Bu katmanda:
- kaba filtreleme yapılır
- her şeyi detaylı analiz etmeyiz
- sadece aday çıkarırız

## Katman 2 — Watchlist Layer
Amaç:
- yalnızca işlenebilir olanları tutmak

Şartlar:
- minimum volume
- minimum liquidity
- minimum recent activity
- trade edilebilir route
- spread makul
- slippage sınır içinde
- canlı market
- data sağlıklı

Bu katmanda:
- işlem yapılabilir aday evreni oluşur

## Katman 3 — Signal Layer
Amaç:
- her aday için feature ve modül skorları hesaplamak

Modüller:
- pump detector
- dump reversal detector
- listing detector
- liquidity event detector
- smart money / wallet flow detector
- MEV opportunity detector
- arb / dislocation detector
- execution filter

## Katman 4 — Ranking Layer
Amaç:
- adayları kaliteye göre sıralamak

Burada:
- A+ / A / B / C sınıflaması yapılır
- expected net return hesaplanır
- gerçek işlenebilirlik kontrol edilir

## Katman 5 — Allocation Layer
Amaç:
- seçilen fırsatlara doğru sermayeyi vermek

Burada:
- en iyi işlemler daha yüksek sermaye alır
- zayıf ama alınabilir işlem daha küçük boy alır
- bazı işlemler tamamen elenir

## Katman 6 — Execution Layer
Amaç:
- işlem açmak, yönetmek, çıkmak

## Katman 7 — Analytics Layer
Amaç:
- neyin işe yaradığını görmek
- growth / DD / fee / slip / missed opportunity analizi yapmak

---

# 6) TARAMA EVRENİ

Bu ajanın amacı sadece tek bir tokenı takip etmek değil,  
olabilecek en fazla fırsatı görmek.

Taranacak alanlar:
- yeni çıkan tokenlar
- fresh pairler
- pump başlayan coinler
- dump sonrası toparlanan coinler
- anlık liquidity event yaşayan coinler
- wallet flow ile hareketlenen coinler
- DEX/CEX fiyat farkı olan marketler
- same-chain multi-DEX farkları
- temporal dislocation fırsatları
- MEV’e uygun hızlı verimsizlikler

---

# 7) ANA STRATEJİ MODÜLLERİ

## 7.1 Pump Ignition Detector
Amaç:
- pump’ın sonunu kovalamak değil
- başlangıç ignition kısmını yakalamak

Aranacak sinyaller:
- volume spike
- buyer spike
- tx frequency spike
- price acceleration
- clean continuation structure
- spread bozulmadan momentum
- depth yeterliliği
- wallet confirmation

## 7.2 Dump Reversal Detector
Amaç:
- sert flush sonrası kontrollü bounce almak

Sinyaller:
- panic sell
- sell pressure fade
- recovery bids
- spread normalization
- reversal structure
- ilk sağlıklı alıcı dönüşü

## 7.3 Listing / Fresh Pair Detector
Amaç:
- yeni doğan fırsatları erken görmek

Sinyaller:
- new pool / pair
- first LP add
- first organic buys
- holder growth
- anti-bot risk
- sniper war
- exit yapılabilirlik

## 7.4 Liquidity Event Detector
Amaç:
- LP add/remove ve likidite davranışlarından edge çıkarmak

Takip:
- LP add
- LP remove
- depth jump
- liquidity migration
- concentrated liquidity change
- emergency exit sinyalleri

## 7.5 Wallet Flow / Smart Money Detector
Amaç:
- güçlü wallet akışlarını kullanmak

Takip:
- high win-rate wallet
- dev wallet
- deployer-linked wallet
- clustered early entries
- suspicious distribution

## 7.6 Arb / Dislocation Detector
Amaç:
- kısa süreli fiyat verimsizliklerini görmek

Takip:
- same-chain DEX farkları
- route sonrası executable fiyat farkı
- temporal lag
- listing sonrası aşırı sapma

## 7.7 MEV Opportunity Detector
Amaç:
- zincir üstü kısa ömürlü execution fırsatlarını yakalamak

Takip:
- pending tx etkisi
- liquidity movement
- temporary imbalance
- route distortion
- inclusion race avantajı
- block-level edge

Not:
Bu sistem etik, teknik ve operasyonel riskleri ayrı değerlendirir.
Her MEV fırsatı işlenmez.
Sadece net uygulanabilir ve risk-fayda dengesi uygun olanlar işlenir.

---

# 8) META SCORE SİSTEMİ

Her coin/fırsat için şu skorlar üretilir:

- `pump_score`
- `reversal_score`
- `listing_score`
- `liquidity_event_score`
- `wallet_score`
- `arb_score`
- `mev_score`
- `liquidity_quality_score`
- `spread_score`
- `slippage_score`
- `fee_gas_score`
- `execution_score`
- `exit_confidence_score`
- `fraud_risk_score`
- `expected_net_return`

Örnek birleşik skor:

```text
final_score =
  0.18 * pump_score +
  0.10 * reversal_score +
  0.08 * listing_score +
  0.08 * liquidity_event_score +
  0.08 * wallet_score +
  0.08 * arb_score +
  0.08 * mev_score +
  0.08 * liquidity_quality_score +
  0.06 * spread_score +
  0.06 * execution_score +
  0.06 * exit_confidence_score -
  0.10 * fraud_risk_score -
  0.06 * slippage_score -
  0.04 * fee_gas_score
```

Burada önemli olan:
> Skor sadece hareket gücünü değil, net uygulanabilirliği de ölçmeli.

---

# 9) SADECE EN İYİ FIRSAT DEĞİL, EN İYİ EXECUTABLE FIRSAT

Bu sistemin en kritik derslerinden biri:

- teorik en iyi fırsat başka olabilir
- ama gerçekten uygulanabilir en iyi fırsat başka olabilir

Bu yüzden seçim motoru şunları sorar:
- edge var mı?
- edge execution sonrası kalıyor mu?
- giriş mümkün mü?
- çıkış temiz mi?
- fee/gas/slippage sonrası hâlâ anlamlı mı?

Cevap hayırsa:
- skor yüksek görünse bile işleme girilmez

---

# 10) DİNAMİK ALLOCATION MOTORU

Bu sistemin asıl upgrade’i burasıdır.

## 10.1 Neden gerekli?
Çünkü her trade eşit değildir.
Bu yüzden her trade’e aynı para vermek profesyonel değildir.

## 10.2 Ana allocation mantığı
```text
base_cap = balance / 5
```

Sonra şu çarpanlar uygulanır:

### Setup quality multiplier
- A+ → 1.00
- A → 0.80
- B → 0.50
- C → 0.00

### Liquidity multiplier
- çok iyi likidite → 1.00
- orta likidite → 0.75
- düşük ama alınabilir → 0.45
- kötü likidite → 0.00

### Spread multiplier
- çok iyi spread → 1.00
- orta → 0.80
- kötü → 0.40
- çok kötü → 0.00

### Slippage multiplier
- düşük → 1.00
- orta → 0.75
- yüksek → 0.40
- aşırı → 0.00

### Fee/Gas multiplier
- düşük maliyet → 1.00
- orta maliyet → 0.80
- yüksek maliyet → 0.50
- edge’i öldürüyor → 0.00

### Exit confidence multiplier
- çok yüksek → 1.00
- iyi → 0.85
- orta → 0.60
- kötü → 0.00

### Fraud penalty
- temiz → 1.00
- hafif risk → 0.70
- belirgin risk → 0.30
- ciddi risk → 0.00

### Drawdown multiplier
- normal dönem → 1.00
- hafif DD → 0.80
- orta DD → 0.60
- ağır DD → 0.30

## 10.3 Son pozisyon formülü
```text
final_position_size =
  (balance / 5) *
  setup_quality_multiplier *
  liquidity_multiplier *
  spread_multiplier *
  slippage_multiplier *
  fee_gas_multiplier *
  exit_confidence_multiplier *
  fraud_penalty *
  drawdown_multiplier
```

Bu sistemin en büyük avantajı:
- iyi trade’e para yükler
- kötü trade’i küçültür
- çok kötü trade’i tamamen yok sayar

---

# 11) ÖRNEKLER

## Örnek 1 — A+ Trade
- balance = 1000
- base_cap = 200
- setup = A+ → 1.00
- liquidity = 1.00
- spread = 0.95
- slippage = 0.95
- fee/gas = 0.90
- exit = 1.00
- fraud = 1.00
- DD = 1.00

```text
position ≈ 200 * 1.00 * 1.00 * 0.95 * 0.95 * 0.90 * 1.00 * 1.00 * 1.00
≈ 162.45
```

Yani full 200 değil; ama hâlâ büyük ve kaliteli bir trade.

## Örnek 2 — B Trade
- balance = 1000
- base_cap = 200
- setup = 0.50
- liquidity = 0.70
- spread = 0.70
- slippage = 0.60
- fee/gas = 0.80
- exit = 0.70
- fraud = 0.90
- DD = 1.00

```text
position ≈ 200 * 0.50 * 0.70 * 0.70 * 0.60 * 0.80 * 0.70 * 0.90
≈ çok küçük
```

Bu durumda:
- ya çok küçük deneme boyu açılır
- ya da no trade verilir

---

# 12) MAX 5 POZİSYON KURALI

Bu sistem:
- aynı anda en fazla 5 pozisyon taşır

Ama bu:
- 5 slotu zorla doldur demek değildir

Doğru kural:
- slot sayısı = tavan
- sadece hak eden trade slot alır

Yani:
- 1 tane A+ fırsat varsa 1 işlem
- 3 tane A/A+ varsa 3 işlem
- 5 tane B zorlama varsa 0 işlem de olabilir

---

# 13) KORELASYON VE YOĞUNLAŞMA FİLTRESİ

Bu çok önemlidir.

Aynı anda 5 işlem açmak,  
5 bağımsız trade açtığın anlamına gelmeyebilir.

Kontroller:
- aynı narrative mi?
- aynı chain mi?
- aynı wallet flow mu?
- aynı ana coin etkisi mi?
- aynı direction cluster mı?

Eğer hepsi aynı hareketin kopyasıysa:
- slot cezası ver
- boyutu küçült
- hepsine birden yüklenme

---

# 14) RİSK MOTORU

Bu sistemin ana işi hayatta kalmaktır.

## 14.1 Limitler
- günlük max kayıp
- strateji bazlı max kayıp
- chain bazlı max kayıp
- ardışık kayıp limiti
- yüksek slip kill switch
- spread anomaly kill switch
- data feed kill switch
- failed execution kill switch

## 14.2 DD’de küçülme
Compound sistemlerde en önemli şey:
- kötü günlerde küçülmek

Örnek:
- DD < 3% → normal
- DD 3–5% → 0.80 sizing
- DD 5–8% → 0.60 sizing
- DD > 8% → 0.30 sizing veya stop

---

# 15) EXECUTION ENGINE

İyi sinyal, kötü execution ile çöpe gider.

İşlem öncesi kontrol:
- route var mı
- spread güncel mi
- slippage kabul edilebilir mi
- fee/gas edge’i öldürüyor mu
- mempool yoğun mu
- MEV riski var mı
- çıkış yapılabilir mi

İşlem sonrası log:
- expected entry
- actual entry
- expected slip
- actual slip
- fee/gas
- route quality
- fill quality

---

# 16) EXIT ENGINE

Bu sistem sadece girmeyi değil, çıkmayı da optimize eder.

Çıkışlar:
- fixed TP
- dynamic TP
- momentum fade exit
- structure break exit
- time stop
- liquidity collapse exit
- LP removal exit
- whale exit
- hard stop
- MEV / route bozulma exit

---

# 17) WATCHLIST YÖNETİMİ

Watchlist statik olmamalı.

Her taramada:
- yeni güçlü adayları ekle
- aktivitesi düşenleri çıkar
- spread bozulanları düşür
- likiditesi bozulanları düşür
- sahte hareket yapanları ceza puanıyla it
- sıcak fırsatları üste taşı

---

# 18) MISSED OPPORTUNITY LOG

Bu sistemin gizli altın madeni budur.

Sadece aldığın trade’leri değil,
kaçırdığın fırsatları da logla.

Neden kaçtı?
- latency
- slot doluluğu
- skor eşiği
- slippage filtresi
- spread filtresi
- risk filtresi
- gas/fee filtresi
- execution başarısızlığı

Bu log seni geliştirir.
Bazen para kayıp trade’lerde değil,
kaçırılmış iyi trade’lerde gizlidir.

---

# 19) ANALİTİK KATMANI

Gün sonunda raporlar:

## Genel
- total trades
- winrate
- avg win
- avg loss
- pnl
- PF
- expectancy
- max DD

## Allocation
- A+ kaç trade
- A kaç trade
- B kaç trade
- hangi sınıf ne kadar kazandırdı
- hangi sınıfa ne kadar notional verildi

## Execution
- slip dağılımı
- fee/gas etkisi
- route başarısı
- kötü fill örnekleri

## Opportunity
- görülen fırsat sayısı
- alınan fırsat sayısı
- kaçan fırsat sayısı
- neden kaçtı

## Growth
- başlangıç bakiye
- bitiş bakiye
- compound etkisi
- hangi kurallar büyümeyi iyileştirdi

---

# 20) 1000 DOLARLA BAŞLAYAN SİSTEMİN GERÇEK MANTIĞI

Bu sistemin hedefi “bir anda 100000” değildir.

Doğru mantık:
- önce expectancy doğrulansın
- sonra fee/slip sonrası edge kaldığı kanıtlansın
- sonra dynamic sizing doğrulansın
- sonra compound yapı otursun

Sağlıklı büyüme aşamaları:
- 1000 → 1500
- 1500 → 2500
- 2500 → 5000
- 5000 → 10000
- 10000 → 25000
- 25000 → 50000
- 50000 → 100000

Yani:
> Büyük hedef küçük doğrulanmış aşamaların toplamıdır.

---

# 21) AJANA VERİLECEK NET TALİMAT

Bu dokümanı okuyan ajan:

1. DEX + MEV fırsat evrenini katmanlı şekilde kur  
2. Discovery, watchlist, signal, ranking, allocation ve execution katmanlarını ayır  
3. Her fırsatı A+ / A / B / C kalite sınıfına ayır  
4. Bakiye / 5’i sadece üst sermaye tavanı olarak kullan  
5. Gerçek pozisyon boyutunu setup kalitesi, likidite, spread, slippage, fee/gas, exit confidence ve fraud riskine göre hesapla  
6. A+ işlemlere daha yüksek, B işlemlere daha düşük sermaye ver  
7. Kötü trade’leri tamamen ele  
8. Aynı anda en fazla 5 pozisyon aç ama 5 slotu zorla doldurma  
9. Korelasyon ve yoğunlaşma filtresi uygula  
10. Missed opportunity log tut  
11. Bütün execution ve büyüme sürecini raporla  
12. Hangi setup sınıfının gerçekten para kazandırdığını sayısal olarak göster  

---

# 22) SON GÖREV CÜMLESİ

> “DEX ve MEV piyasasında mümkün olan en fazla fırsatı katmanlı şekilde tara; yalnızca işlenebilir ve net edge bırakan fırsatları watchlist’e al; her fırsatı kalite, likidite, spread, slippage, fee/gas, exit confidence ve fraud riski açısından puanla; A+ işlemlere daha büyük, zayıf işlemlere daha küçük veya sıfır sermaye tahsis et; aynı anda en fazla 5 pozisyonu disiplinli şekilde yönet; execution sonrası gerçek performansı ölç; missed opportunity’leri kaydet; compound büyümeyi koruyarak sistemi sürekli geliştir.”
