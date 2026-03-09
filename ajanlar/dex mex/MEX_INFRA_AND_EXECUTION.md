# MEX_INFRA_AND_EXECUTION.md
**Versiyon:** 2.0  
**Amaç:** MEX-style yüksek frekanslı coin tarama ve kısa vadeli execution sistemi için altyapı, latency ölçümü, queue yapısı, risk durdurucular ve growth-korumalı işlem motorunu tanımlamak.

---

# 1) ANA FELSEFE

Bu altyapının amacı:
- daha fazla coin taramak
- daha hızlı sinyal üretmek
- daha iyi fill almak
- daha az fırsat kaçırmak
- ama aynı zamanda sistemi fee/slippage yüzünden çürütmemek

Ana cümle:
> Hız önemli ama filtresiz hız değil; ölçülen, loglanan ve kontrollü hız önemli.

---

# 2) COIN TARAMA MİMARİSİ

Sistem aynı anda olabildiğince çok coin izleyebilir ama işlem universe’ü ile izleme universe’ü aynı değildir.

## 2.1 Katmanlı evren
### Layer 1 — Discovery Universe
- geniş market taraması
- yüksek sayıda coin/pair
- sadece kaba filtre

### Layer 2 — Watchlist Universe
- hacim eşiğini geçenler
- aktif hareket olanlar
- spread/depth uygun olanlar

### Layer 3 — Tradable Universe
- execution açısından uygun
- anlık fırsat skoru yüksek
- işlem açılabilir adaylar

Bu mimari hem hızı korur hem gereksiz hesap yükünü azaltır.

---

# 3) TARANACAK METRİKLER

Her coin için mümkünse:
- price
- 24h volume
- 1h volume
- 15m volume
- recent trade count
- spread
- orderbook top depth
- depth imbalance
- micro volatility
- taker buy/sell
- short-term momentum
- breakout continuation score
- reversal recovery score
- expected slip
- fee cost

---

# 4) LATENCY BORU HATTI

Her aşama timestamp’lenmeli:
- data receive time
- normalize done
- feature done
- score done
- rank done
- order create
- order submit
- fill confirm

Ölçülecek alanlar:
- data_delay_ms
- feature_ms
- score_ms
- rank_ms
- order_submit_ms
- fill_ms
- total_signal_to_fill_ms

---

# 5) GÜNDELİK EN BÜYÜK DÜŞMANLAR

- fee erosion
- slippage erosion
- queue lag
- stale watchlist
- false breakout spam
- overtrading
- aynı yönde aşırı yığılma
- düşük kalite fırsatların sanki fırsatmış gibi görünmesi

---

# 6) BALANCE / 5 MOTORUNUN ALTYAPI KURALLARI

## 6.1 Raw formula
```text
base_notional = current_balance / 5
```

## 6.2 Modifier katmanı
Son notional şu etkenlerle çarpılsın:
- liquidity_modifier
- spread_modifier
- slip_modifier
- regime_modifier
- drawdown_modifier
- confidence_modifier

### Örnek
```text
final_notional =
  base_notional *
  liquidity_modifier *
  confidence_modifier *
  drawdown_modifier
```

Böylece sistem:
- büyürken kontrollü büyür
- kötü şartlarda otomatik küçülür

---

# 7) AYNI ANDA 5 İŞLEM KURALININ DOĞRU UYGULANMASI

Bu kural zorla 5 açık trade değildir.

Doğru mantık:
- max concurrency = 5
- quality threshold altı hiçbir fırsat alınmaz
- aynı korelasyon grubunda yoğunluk sınırı olur
- aynı anda aynı yönde çok benzer trade’ler ceza alır

---

# 8) 100 TRADE / GÜN SENARYOSU

Sistem günde 100 trade yapabiliyorsa bu ancak şu durumda iyidir:
- avg edge > fee + slip
- execution stabil
- stop disiplini var
- false positive oranı kontrol altında

Bunu anlamak için zorunlu raporlar:
- trade başına net expectancy
- fee sonrası expectancy
- slip sonrası expectancy
- ilk 20 trade ile son 20 trade kalite farkı
- yoğun saatlerde performans farkı

---

# 9) WATCHLIST YÖNETİMİ

Watchlist statik olmamalı.

Her döngüde:
- yeni yüksek hacimli coinleri ekle
- aktivitesi düşenleri çıkar
- spread bozulanları düşür
- delist/maintenance riskli olanları kapat
- anlık sıcak coinleri önceliklendir

---

# 10) EXECUTION KORUMALARI

İşlem açmadan önce:
- spread check
- slip check
- fee impact
- size vs depth uyumu
- last-moment volatility spike
- stale quote kontrolü

İşlem açtıktan sonra:
- structure break
- time stop
- flow decay
- book flip
- adverse acceleration

---

# 11) GROWTH KORUMA PLANI

1000 → 100000 hedefi için en kritik şey:
- hesabı korumak
- compound zincirini kırmamak

Bu yüzden:
- DD arttıkça notional küçülmeli
- kötü günlerde trade sıklığı azalmalı
- modül bazlı durdurucular çalışmalı
- fee/slip kötüleşirse agresiflik azalmalı

### Örnek drawdown modifier
- DD < 3% → 1.00
- DD 3–5% → 0.80
- DD 5–8% → 0.60
- DD > 8% → 0.30 veya stop

---

# 12) AJANA VERİLECEK NET ALTYAPI GÖREVİ

Ajan:
1. Tarama evrenini katmanlı kuracak  
2. Hacim eşiklerini parametrik yapacak  
3. Watchlist’i sürekli güncelleyecek  
4. Her coin için execution öncesi gerçek işlenebilirlik kontrolü yapacak  
5. Balance/5 mantığını modifier’larla birlikte uygulayacak  
6. Aynı anda max 5 işlem kuralını koruyacak  
7. Her aşamayı timestamp ile loglayacak  
8. Gün sonunda growth / risk / fee / slip raporu üretecek  

---

# 13) SON KURAL

Amaç:
- çok trade yapmak değil
- çok kaliteli trade yapabilmek

Amaç:
- 5 slotu doldurmak değil
- 5 slotu sadece hak eden fırsatlara vermek

Amaç:
- 1000 doları hızlıca patlatmak değil
- kontrollü şekilde büyütüp compound zincirini korumak
