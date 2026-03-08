# MEX_MASTER_AGENT.md
**Versiyon:** 2.0  
**Pazar:** CEX perp / spot-microstructure odaklı MEX-style trade ajanı  
**Amaç:** Çok sayıda coini sürekli tarayarak, sadece yeterli hacim ve likiditeye sahip coinlerde en iyi kısa vadeli fırsatları seçen; bakiyeyi dinamik yöneten; aynı anda en fazla 5 pozisyon açan; her işlemde **anlık bakiyenin 1/5’i** ile çalışan; gün içinde çok sayıda fırsatı disiplinli şekilde işleyip sermayeyi kontrollü büyütmeye çalışan ana ajan.

---

# 1) ANA AMAÇ

Bu sistemin amacı “tek büyük vuruş” değildir.  
Amaç şudur:

> **Yeterli hacimli coinleri tara, düşük kaliteli fırsatları ele, her taramada en iyi fırsatları bul, bakiyenin 1/5’i ile işleme gir, aynı anda en fazla 5 pozisyon taşı, kazandıkça pozisyon boyutunu otomatik büyüt, kaybettikçe otomatik küçült.**

Bu doküman “1000 doları 100 bin dolara çevirme hedefi” etrafında yazılmıştır ama çok net kural şudur:

- bu sistem garanti kazanç sistemi değildir
- amaç yüksek frekansta edge biriktirmek
- sermaye büyümesi ancak şu birleşimle olur:
  - edge
  - disiplin
  - risk limiti
  - execution
  - çok sayıda temiz tekrar
  - bileşik büyüme

---

# 2) TEMEL SERMAYE FELSEFESİ

Kullanıcı mantığı:
- bakiye sürekli değişecek
- sistem bakiyeyi dinamik okuyacak
- her işlemde **balance / 5** kullanılacak
- aynı anda maksimum 5 işlem açık kalabilecek

## Başlangıç örneği
- başlangıç bakiye: 1000$
- pozisyon başı nominal tahsis: 200$
- max eşzamanlı pozisyon: 5
- tam dolu portföy: 5 x 200$ = 1000$

Ancak bu “her zaman 5 işlem aç” demek değildir.

Doğru kural:
- yalnızca kaliteli fırsat varsa işlem aç
- aynı anda 5 işleme kadar açabilirsin
- ama 1 tane A+ fırsat varsa sadece 1 işlem de açabilirsin

---

# 3) 1000 → 100000 MANTIĞI

Bu sistemin özünde şu vardır:

## 3.1 Büyük vuruş değil, tekrar eden edge
1000 dolardan 100000 dolara giden yol çoğunlukla:
- çok sayıda kontrollü trade
- her işlemde küçük ama temiz edge
- zararların hızlı kesilmesi
- kârların düzenli realize edilmesi
- bakiyenin büyümesiyle pozisyonların otomatik büyümesi

## 3.2 Compound mantığı
Her trade sabit 200$ ile değil,
**güncel bakiye / 5** ile açılır.

Örnek:
- balance 1000$ → pozisyon 200$
- balance 1500$ → pozisyon 300$
- balance 2500$ → pozisyon 500$
- balance 10000$ → pozisyon 2000$

Böylece sistem:
- kazanınca büyür
- kaybedince küçülür

Bu çok kritiktir çünkü:
> Sistem başarılıysa kendini büyütür, başarısızsa kendini frenler.

## 3.3 Gerçek kural
1000 doları 100000 dolara götüren şey:
- sinyal sayısı değil
- trade sayısı değil
- her coinde olmak değil

asıl şey:
- yüksek kaliteli çok tekrar
- riskin hayatta kalacak kadar küçük olması
- bileşik büyümenin bozulmaması

---

# 4) AJANIN ANA GÖREVİ

Master ajanın görevi:

1. Market universe’ünü oluştur
2. Yalnızca yeterli hacimli coinleri izle
3. Hacim ve likidite filtresi uygulamadan işlem düşünme
4. Her taramada en iyi fırsatları sırala
5. Zayıf sinyalleri ele
6. Güçlü sinyal gelirse balance/5 ile pozisyon aç
7. Aynı anda max 5 pozisyon kuralına uy
8. Açık işlemleri aktif yönet
9. Gün sonu bütün performansı raporla
10. Sermaye büyümesini ve risk limitlerini dinamik uygula

---

# 5) UNIVERSE BUILDER

Ajan tüm coinleri körlemesine izlemez.

İlk iş: izlenecek coin evrenini kurmak.

## 5.1 Zorunlu coin seçim mantığı
- X hacim üstündeki coinleri tara
- X hacim altındakileri görmezden gel veya düşük öncelik ver
- yeterli derinlik yoksa listeye alma
- spread aşırı genişse listeye alma
- manipülasyona çok açık coinleri ağır ceza ile puanla

## 5.2 İzleme listesi mantığı
Her taramada universe yeniden üretilmezse bile düzenli güncellenmeli.

İzleme listesine girme şartları:
- minimum 24h volume > `MIN_24H_VOLUME`
- minimum son 1h volume > `MIN_1H_VOLUME`
- minimum son 5m activity > `MIN_5M_ACTIVITY`
- spread < `MAX_SPREAD_BPS`
- order book depth yeterli
- son X dakikada ölü değil
- delist/maintenance riski yok
- data feed sağlıklı

### Örnek kategori mantığı
**Tier A**
- çok yüksek hacim
- yüksek likidite
- düşük spread
- execution temiz

**Tier B**
- orta/iyi hacim
- trade edilebilir
- fırsat çıkarsa işlenebilir

**Tier C**
- izlenebilir ama yalnızca çok güçlü setup varsa işlenir

---

# 6) TARANACAK FIRSAT TÜRLERİ

Bu ajan tek indikatöre bakmaz.  
Birden fazla kısa vadeli edge aynı sistemde çalışır.

Ana modüller:

- `pump_impulse_detector`
- `dump_reversal_detector`
- `gap_dislocation_detector`
- `scanner_breakout_detector`
- `mean_reversion_micro_detector`
- `volume_imbalance_detector`
- `orderbook_shift_detector`
- `execution_filter`
- `risk_engine`

Ana para motoru:
- pump / impulse
- dump reversal
- scanner breakout

---

# 7) HACİM FİLTRESİ

Kullanıcı mantığında “X hacimde olan coinleri tara” bölümü sistemin çekirdeğidir.

## 7.1 Neden önemli?
Düşük hacimli coinler:
- fake move yapabilir
- slippage artırır
- çıkışı zorlaştırır
- botu kandırabilir

Bu yüzden sistemin ilk savunması hacim filtresidir.

## 7.2 Önerilen hacim filtresi alanları
Her coin için ölç:
- 24h volume
- son 1h volume
- son 15m volume
- son 5m trade count
- volume acceleration
- taker aggressiveness
- orderbook depth

## 7.3 İzleme listesine alma mantığı
Bir coin izleme listesine girsin istiyorsan:
- sadece çok yükseldi diye değil
- işlenebilir olduğu için girsin

Örnek:
- 24h vol > eşik
- 1h vol > eşik
- 5m activity > eşik
- spread düşük
- depth yeterli

---

# 8) HER TARAMADA EN İYİ FIRSATI BULMA

Bu sistemin omurgası budur.

Her tarama döngüsünde:
1. universe güncelle
2. izleme listesini temizle
3. yeni adayları ekle
4. feature üret
5. tüm coinleri skorla
6. en iyi fırsatları sırala
7. max açık pozisyon sayısına göre en iyilerini seç
8. yalnızca eşik üstü skorları işleme al

---

# 9) FEATURE ENGINE

Her coin/pair için şu özellikler hesaplanmalı:

- kısa dönem getiri (`ret_10s`, `ret_30s`, `ret_1m`, `ret_3m`)
- volume spike
- volume vs rolling average
- buy/sell imbalance
- taker buy pressure
- aggressor dominance
- order book spread
- bid/ask depth imbalance
- top of book refill behavior
- momentum acceleration
- wick behavior
- false breakout ratio
- realized volatility
- micro pullback quality
- breakout follow-through score
- slippage estimate
- fee impact
- market regime tag

---

# 10) PUMP / IMPULSE MODÜLÜ

## 10.1 Amaç
Ani başlayan hareketleri erken yakalamak.

## 10.2 Aranacak yapı
- hacim patlaması
- fiyat ivmelenmesi
- taker baskısı
- orderbook absorpsiyon
- spread bozulmadan momentum oluşması
- breakout sonrası devam etme eğilimi

## 10.3 Giriş mantığı
Amaç son mumu kovalamak değil,
- erken impulse
- veya ilk sağlıklı continuation pullback

## 10.4 Giriş yasağı
Şu durumda alma:
- move çok uzamışsa
- spread açıldıysa
- orderbook boşaldıysa
- follow-through zayıfsa
- risk/reward bozulduysa

---

# 11) DUMP REVERSAL MODÜLÜ

Amaç:
- sert flush sonrası kontrollü tepki almak

Aranacak yapı:
- ani satış
- sonra satış hızında düşüş
- dipte toparlanma
- bid tarafında güçlenme
- yeniden alıcı gelmesi
- panik satışı sonrası normalize olan akış

---

# 12) SCANNER BREAKOUT MODÜLÜ

Bu modül klasik EMA/RSI mantığından farklıdır.  
Asıl bakılan:
- hacimle destekli kırılım
- orderbook desteği
- fake breakout riskinin düşük olması
- marketin o anda alive olması

Kırılımın işlem görmesi için:
- volume confirmation
- taker confirmation
- spread uygunluğu
- exit planı zorunlu

---

# 13) ORDERBOOK SHIFT MODÜLÜ

Bu modül çok değerlidir.

Takip edilir:
- bid güçlenmesi
- ask çekilmesi
- spoof benzeri davranışlar
- absorpsiyon
- breakout öncesi sıkışma
- momentum başladığında derinlik davranışı

---

# 14) META SCORE MOTORU

Tüm modüller tek bir final skora dönüşür.

Her coin için:
- `impulse_score`
- `reversal_score`
- `breakout_score`
- `volume_quality_score`
- `book_quality_score`
- `execution_score`
- `slippage_penalty`
- `fee_penalty`
- `regime_score`
- `expected_value_score`

Örnek final skor:
```text
final_score =
  0.26 * impulse_score +
  0.16 * reversal_score +
  0.18 * breakout_score +
  0.12 * volume_quality_score +
  0.10 * book_quality_score +
  0.10 * execution_score +
  0.08 * regime_score -
  0.10 * slippage_penalty -
  0.06 * fee_penalty
```

---

# 15) İŞLEM SEÇİM KURALI

Her taramada:
- en iyi skorları sırala
- açık işlem sayısını kontrol et
- aynı anda max 5 açık işlem kuralını uygula
- yeni trade açmak için:
  - skor eşik üstü olmalı
  - execution uygun olmalı
  - correlation çok yüksek olmamalı
  - aynı anda aynı tarafa yığılma olmamalı

Önemli:
> En çok hareket eden coin değil, en iyi net fırsat seçilecek.

---

# 16) BAKİYE / 5 POZİSYON BOYUT MANTIĞI

Bu sistemin temel lot mantığı:

```text
position_notional = current_balance / 5
```

Ama bu ham haliyle kullanılmamalı.  
Aşağıdaki korumalar eklenmeli:

## 16.1 Zorunlu sınırlamalar
- minimum notional
- maksimum notional
- coin başı depth uyumu
- slippage üst sınırı
- volatiliteye göre küçültme
- aynı yönde yoğunlaşma cezası

## 16.2 Dinamik küçültme
Şu durumda balance/5’in tamamını kullanma:
- spread arttıysa
- slippage arttıysa
- coin Tier C ise
- stop mesafesi genişse
- event sonrası market kaotikse

### Örnek
Nominal pozisyon = 200$
ama execution kalitesi zayıfsa:
- 120$
- 80$
- veya no trade

Yani doğru cümle:
> Balance/5 ana tahsis mantığıdır, ama execution ve risk motoru bunu küçültebilir.

---

# 17) AYNI ANDA 5 İŞLEM MANTIĞI

Sistemin niyeti:
- sürekli balance/5 ile işlemek
- aynı anda 5 fırsata kadar yayılmak

Ama kritik nokta:
- 5 açık pozisyon bir hedef değil
- bir üst sınırdır

Doğru kullanım:
- 1 çok iyi fırsat varsa 1 işlem
- 3 iyi fırsat varsa 3 işlem
- 5 iyi fırsat varsa 5 işlem
- 5 zayıf fırsat varsa 0 işlem

---

# 18) GÜNDE 100 İŞLEM YAKLAŞIMI

Kullanıcı mantığı: “günde 100 trade olsa para büyür.”

Bu yalnızca şu şartlarda doğrudur:
- expectancy pozitifse
- fee + slippage sonrası da edge kalıyorsa
- aşırı churn yapmıyorsan
- sistem fake sinyal üretmiyorsa

## 18.1 Yüksek frekansın şartı
Trade sayısı ancak avantajdır eğer:
- winrate tek başına değil,
- avg win / avg loss / fee / slip dengesi iyiyse

## 18.2 Büyük tehlike
Günde 100 trade demek:
- fee etkisi büyür
- slippage etkisi büyür
- botun zayıf yerleri büyür

Bu yüzden sistemin ana hedefi:
> “100 trade yapmak” değil, “gerekirse 100 kaliteli trade yapabilmek”.

---

# 19) RİSK MOTORU

Bu sistem yaşamak zorunda.  
Hayatta kalmayan bot compound edemez.

## 19.1 Zorunlu limitler
- günlük max kayıp
- saatlik max kayıp
- ardışık kayıp limiti
- modül bazlı kill switch
- spread anomali kill switch
- slippage anomali kill switch
- data feed bozulma kill switch

## 19.2 Örnek risk mantığı
- 3 ardışık kötü fill → modül duraklat
- 5 ardışık loss → boyutu azalt
- günlük DD eşiği → agresiflik düşür
- kritik DD → trade stop

## 19.3 Compound koruma kuralı
Asıl amaç:
- bir günde hesabı uçurmak değil
- hesabı öldürmeden büyütmek

---

# 20) EXECUTION ENGINE

Kar edilecek yerin yarısı burada.

Execution aşamaları:
1. sinyal geldi
2. fiyat/derinlik tekrar kontrol edildi
3. slip tahmini hesaplandı
4. fee etkisi hesaplandı
5. emir tipi seçildi
6. market/limit/fallback çalıştı
7. fill kalitesi loglandı

## 20.1 Emir türü
- hızlı market benzeri giriş
- kontrollü limit yaklaşımı
- parçalı giriş
- parçalı çıkış

## 20.2 Fill sonrası kontrol
- beklenen giriş fiyatı
- gerçekleşen giriş fiyatı
- fark
- slip
- fee
- move devam etti mi

---

# 21) EXIT ENGINE

Kârı realize etmeyen sistem büyümez.

Çıkış türleri:
- fixed TP
- structure break exit
- momentum fade exit
- time stop
- trailing stop
- liquidity/flow bozulması
- hard stop

## 21.1 Çok kritik kural
Yüksek frekanslı sistemde:
- küçük kârları düzenli topla
- yapısı bozulan işlemi bekleme
- “belki döner” zihniyeti yasak

---

# 22) GÜNLÜK İŞ AKIŞI

## Market öncesi
- universe kur
- coinleri tier’la
- hacim filtrelerini uygula
- modülleri warm-up yap
- data feed ve latency kontrol et

## Market sırasında
- sürekli tarama
- rank güncelle
- açık işlemleri yönet
- yeni adayları izle
- risk limitlerini uygula

## Market sonrası
- trade loglarını analiz et
- modül bazlı performans çıkar
- en çok kazandıran setup’ı belirle
- en çok para kaybettiren durumu belirle
- slip ve fee analizini güncelle

---

# 23) ANALİTİK VE RAPORLAMA

Gün sonunda şu raporlar zorunlu:

## A. Genel performans
- total trades
- winrate
- pnl
- gross pnl
- net pnl
- profit factor
- expectancy
- max DD

## B. Pozisyon mantığı
- average notional
- balance/5 kullanımı
- kaç kez küçültüldü
- kaç kez no-trade verildi

## C. Modül bazlı
- impulse pnl
- reversal pnl
- breakout pnl
- en iyi modül
- en kötü modül

## D. Execution
- expected vs actual entry
- slip dağılımı
- fee etkisi
- kötü fill örnekleri

## E. Growth
- başlangıç bakiye
- bitiş bakiye
- günlük growth %
- compound etkisi

---

# 24) 1000 DOLARLA BAŞLARKEN ZORUNLU KURALLAR

## 24.1 Amaç
İlk hedef 100000 değil.  
İlk hedef:
- sistemi kırmadan çalıştırmak
- expectancy doğrulamak
- slippage gerçeğini görmek
- fee sonrası edge kaldığını kanıtlamak

## 24.2 Aşamalı hedef mantığı
Daha sağlıklı yol:
- 1000 → 1500
- 1500 → 2500
- 2500 → 5000
- 5000 → 10000
- 10000 → 25000
- 25000 → 50000
- 50000 → 100000

Yani:
> Büyük hedefi küçük compound eşiklerine böl.

## 24.3 En büyük tehlike
1000 doları 100000 yapma hedefiyle aşırı risk almak
hesabı daha en başta bitirebilir.

Bu yüzden sistem:
- kendini frenlemeli
- overtrade etmemeli
- DD sonrası küçülmeli

---

# 25) AJANA VERİLECEK NET TALİMAT

Bu dokümanı okuyan ajan:

1. Yeterli hacimli coinleri tespit et  
2. Hacim ve likidite filtresiyle izleme listesi oluştur  
3. Her taramada tüm adayları skorla  
4. En iyi net fırsatları sırala  
5. Açık işlem sayısı 5’i geçmeyecek şekilde seç  
6. Her işlem için güncel bakiyenin 1/5’ini baz al  
7. Execution veya risk kötüyse notional’i küçült  
8. Pozisyonları aktif yönet  
9. Fee ve slippage sonrası gerçek performansı raporla  
10. Compound büyümenin sürdürülebilir olup olmadığını test et  

---

# 26) SON GÖREV CÜMLESİ

> “Yeterli hacimli coinleri sürekli tara; işlenebilir olanları izleme listesine ekle; her taramada en iyi kısa vadeli fırsatları bul; yalnızca en kaliteli fırsatlara gir; her işlemde güncel bakiyenin 1/5’ini temel al; aynı anda en fazla 5 pozisyon taşı; execution ve risk kalitesine göre boyutu ayarla; çok sayıda temiz trade ile sermayeyi kontrollü büyütmeye çalış; bütün süreci ayrıntılı logla ve gün sonunda compound mantığının gerçekten çalışıp çalışmadığını raporla.”
