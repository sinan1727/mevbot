# SUPER_MASTER_POSITION_SIZING.md
**Versiyon:** 1.0  
**Amaç:** DEX + MEV + yüksek frekanslı kısa vadeli sistemlerde, sermayeyi kör şekilde eşit dağıtmak yerine; setup kalitesi, likidite, spread, slippage, fee/gas, exit confidence, fraud riski ve drawdown durumuna göre **dinamik ve profesyonel pozisyon boyutlandırması** yapmak.

---

# 1) ANA FELSEFE

Bu dosyanın ana cümlesi şudur:

> **Her trade eşit değildir, bu yüzden her trade’e eşit para verilmez.**

Basit ve zayıf mantık:
- her işlem = balance / 5

Profesyonel mantık:
- **balance / 5 = üst tavan**
- ama gerçek lot:
  - setup kalitesine
  - execution kalitesine
  - risk durumuna
  - hesabın o anki drawdown’una
göre belirlenir

Amaç:
- çok iyi trade’e daha çok sermaye vermek
- orta kalite trade’i küçültmek
- kötü trade’i tamamen elemek

---

# 2) NEDEN EŞİT POZİSYON YANLIŞ?

Eşit pozisyon mantığı şu problemi doğurur:
- A+ setup ile B setup aynı parayı alır
- yüksek likiditeli temiz fırsat ile riskli fırsat aynı parayı alır
- execution kötü olsa bile fazla para harcanır
- sistem iyi fırsat ile kötü fırsatı ayırmaz

Bu da şu hataya yol açar:
> En güçlü edge’e yeterince yüklenemezsin, zayıf edge’e gereğinden fazla para kaptırırsın.

---

# 3) ANA SERMAYE TAVANI

Sistemin başlangıç mantığı doğru:

```text
base_cap = current_balance / 5
```

Bu şu anlama gelir:
- aynı anda en fazla 5 işlem açılabilir
- her trade için teorik maksimum notional budur

Ama bu tavanın tamamı her trade’de kullanılmaz.

Örnek:
- balance = 1000
- base_cap = 200

Bu şu demek:
- hiçbir tek trade 200’ü aşmasın
- ama çoğu trade 200’ün altında olabilir

---

# 4) SETUP SINIFLARI

Sistem her trade’i kaliteye göre sınıflandırmalı.

## 4.1 A+ Setup
Özellikleri:
- sinyal çok güçlü
- edge net
- likidite iyi
- spread düşük
- slippage düşük
- fee/gas kabul edilebilir
- exit confidence yüksek
- fraud riski düşük
- korelasyon yoğunluğu yok veya makul

Bu sınıf, en yüksek notional adayıdır.

## 4.2 A Setup
Özellikleri:
- gayet güçlü
- temiz trade
- ama A+ kadar kusursuz değil

Bu sınıf, yüksek ama tam olmayan notional alır.

## 4.3 B Setup
Özellikleri:
- trade alınabilir
- ama belirgin kusurlar var
- spread biraz kötü olabilir
- likidite orta olabilir
- doğrulama daha zayıf olabilir

Bu sınıf, küçük veya orta boy alır.

## 4.4 C Setup
Özellikleri:
- edge zayıf
- execution kötü
- spread/slippage dengesiz
- exit confidence zayıf
- fraud riski var

Bu sınıf:
- işlem almaz
- slot işgal etmez

---

# 5) SETUP QUALITY MULTIPLIER

İlk çarpan setup kalitesidir.

Örnek çarpan tablosu:

```text
A+ = 1.00
A  = 0.80
B  = 0.50
C  = 0.00
```

Bu çarpan tek başına yetmez.
Ama ana iskeleti kurar.

Örnek:
- balance = 1000
- base_cap = 200

A+ trade:
```text
200 * 1.00 = 200
```

A trade:
```text
200 * 0.80 = 160
```

B trade:
```text
200 * 0.50 = 100
```

C trade:
```text
0
```

Ama burada daha iş bitmedi.  
Diğer çarpanlar da devreye girer.

---

# 6) LİKİDİTE MULTIPLIER

Likidite zayıfsa büyük para girmek hata olabilir.

Örnek likidite çarpanı:

```text
çok iyi likidite = 1.00
iyi likidite     = 0.85
orta likidite    = 0.65
zayıf ama alınır = 0.40
çok zayıf        = 0.00
```

Mantık:
- coin teoride güzel olabilir
- ama likidite zayıfsa tam boy girme
- çünkü girişte ve çıkışta kayarsın

---

# 7) SPREAD MULTIPLIER

Spread kötü ise daha trade başlamadan dezavantajla başlarsın.

Örnek spread çarpanı:

```text
çok iyi spread = 1.00
iyi spread     = 0.90
orta spread    = 0.75
kötü spread    = 0.40
çok kötü       = 0.00
```

Not:
- spread sadece giriş maliyeti değildir
- çıkışta da zarar verebilir

---

# 8) SLIPPAGE MULTIPLIER

Slippage bazı sistemleri kâğıt üstünde kârlı, gerçekte zararlı yapar.

Örnek slippage çarpanı:

```text
çok düşük = 1.00
düşük     = 0.90
orta      = 0.75
yüksek    = 0.45
aşırı     = 0.00
```

Kural:
> Slippage edge’i öldürüyorsa trade alma.

---

# 9) FEE / GAS MULTIPLIER

Özellikle DEX + MEV sistemlerinde bu çarpan kritik.

Örnek:

```text
çok iyi maliyet = 1.00
iyi             = 0.90
orta            = 0.75
yüksek          = 0.50
edge yok ediyor = 0.00
```

Şu soru sorulmalı:
- bu trade’in beklenen avantajı, fee + gas + slippage sonrası da kalıyor mu?

Hayırsa:
- no trade

---

# 10) EXIT CONFIDENCE MULTIPLIER

Güzel giriş kadar çıkış da önemlidir.

Örnek:
```text
çok yüksek exit confidence = 1.00
iyi                        = 0.85
orta                       = 0.65
zayıf                      = 0.30
çok zayıf                  = 0.00
```

Bu neden önemli?
Çünkü:
- iyi görünen bir trade
- kirli çıkış yüzünden kötü sonuca dönebilir

---

# 11) FRAUD / RISK PENALTY

DEX tarafında:
- honeypot
- rug
- sell block
- owner risk
- LP remove
gibi riskler olabilir.

Örnek:
```text
temiz          = 1.00
hafif risk     = 0.75
belirgin risk  = 0.40
yüksek risk    = 0.00
```

Bu çarpan özellikle DEX sistemlerinde çok önemlidir.

---

# 12) DRAWDOWN MULTIPLIER

Bu çarpan profesyonel sistemle amatör sistem arasındaki en önemli farklardan biridir.

Kazanırken büyümek kadar,
kaybederken küçülmek gerekir.

Örnek drawdown çarpanı:
```text
DD < 3%      = 1.00
DD 3–5%      = 0.85
DD 5–8%      = 0.65
DD 8–12%     = 0.40
DD > 12%     = 0.20 veya stop
```

Kural:
> Sistem kötü dönemde kendini küçültmeli.

---

# 13) KORELASYON MULTIPLIER

Aynı anda açılan 5 trade gerçekten 5 bağımsız trade olmayabilir.

Eğer:
- aynı chain narrative
- aynı coin etkisi
- aynı wallet cluster
- aynı direction burst

varsa, aslında risk yoğunlaşıyordur.

Örnek:
```text
bağımsız trade          = 1.00
hafif korelasyon        = 0.85
orta korelasyon         = 0.65
yüksek korelasyon       = 0.40
çok yüksek korelasyon   = 0.20 veya no trade
```

---

# 14) TAM FORMÜL

Profesyonel boyutlandırma formülü şöyle olabilir:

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

Bu formülün avantajı:
- iyi trade’i ödüllendirir
- kötü trade’i küçültür
- çok kötü trade’i tamamen ezer

---

# 15) ÖRNEK HESAPLAR

## Örnek 1 — A+ ultra temiz trade
- balance = 1000
- base_cap = 200
- setup = 1.00
- liquidity = 1.00
- spread = 0.95
- slippage = 0.95
- fee/gas = 0.90
- exit = 1.00
- fraud = 1.00
- DD = 1.00
- correlation = 1.00

```text
200 * 1.00 * 1.00 * 0.95 * 0.95 * 0.90 * 1.00 * 1.00 * 1.00 * 1.00
≈ 162.45
```

Bu gayet güçlü bir tahsis.

## Örnek 2 — A trade ama biraz kirli
- balance = 1000
- base_cap = 200
- setup = 0.80
- liquidity = 0.85
- spread = 0.80
- slippage = 0.80
- fee/gas = 0.85
- exit = 0.85
- fraud = 1.00
- DD = 1.00
- correlation = 1.00

```text
≈ 78–80 dolar civarı
```

Bu da mantıklı; full boy değil.

## Örnek 3 — B trade
- setup = 0.50
- liquidity = 0.65
- spread = 0.70
- slippage = 0.60
- fee/gas = 0.80
- exit = 0.65
- fraud = 0.90
- DD = 1.00
- correlation = 1.00

Sonuç:
- ya çok küçük boy
- ya no trade

Burada önemli ders:
> B sınıfı trade’leri gereksiz büyütme.

---

# 16) A+, A, B İÇİN PRATİK YAKLAŞIM

Formül kullanmak istemiyorsan pratik kural sistemi de kurabilirsin.

## A+ işlemler
- baz tavanın %70–100’ü arası
- ama yalnızca execution gerçekten temizse

## A işlemler
- baz tavanın %45–75’i arası

## B işlemler
- baz tavanın %20–45’i arası

## C işlemler
- işlem yok

Örnek 1000$ hesapta:
- base_cap = 200

A+:
- 140–200$

A:
- 90–150$

B:
- 40–90$

C:
- 0$

Bu pratik tablo ajan için de kolay uygulanır.

---

# 17) SLOT KULLANIMI

Aynı anda max 5 pozisyon açılabiliyor diye,
5 slotu zorla doldurmak gerekmez.

Daha iyi mantık:
- 1 A+ varsa tek slot kullan
- 2 A ve 1 A+ varsa üç slot kullan
- 5 tane B zorlama varsa sadece 1-2 küçük slot kullan veya hiç kullanma

Yani:
> Slot sayısı hedef değil, sınırdır.

---

# 18) COMPOUND MANTIĞI

Dinamik sizing’in en güzel yanı:
- hesap büyüdükçe lot büyür
- hesap küçüldükçe lot küçülür

Örnek:

## 1000$ hesap
- base_cap = 200

## 2000$ hesap
- base_cap = 400

## 5000$ hesap
- base_cap = 1000

Ama burada kritik ders:
- sadece bakiyenin büyümesi yetmez
- lot büyürken slippage ve likidite yeniden değerlendirilmelidir

Yani:
> 1000 dolarda çalışan sizing, 10000 dolarda birebir aynı çalışmayabilir.

Bu yüzden sistem:
- büyüdükçe market impact’i tekrar ölçmeli

---

# 19) BÜYÜDÜKÇE NE DEĞİŞMELİ?

Sermaye büyüdükçe:
- aynı coinlerde aynı boy rahat dolmayabilir
- bazı düşük likidite fırsatlar artık alınamaz hale gelebilir
- daha büyük coinlere kaymak gerekebilir
- parçalı giriş/çıkış şart olabilir

Örnek:
- 1000$ hesapta iyi olan bir microcap setup
- 20000$ hesapta aynı şekilde işlenemeyebilir

Bu yüzden ajan:
- büyüdükçe universe ve sizing kurallarını da güncellemeli

---

# 20) DD OLUNCA NASIL KÜÇÜLÜR?

En iyi sistemler bile kötü dönem yaşar.

Drawdown dönemlerinde:
- işlem sıklığı azalmalı
- setup eşiği yükselmeli
- sizing küçülmeli
- B sınıfı trade’ler kapatılmalı
- sadece A/A+ tutulmalı

Pratik kural:
- normal dönem → A+/A/B aktif
- orta DD → A+ ve A aktif, B küçülür
- yüksek DD → sadece A+ veya stop

Bu, hesabı korur.

---

# 21) RİSK BAŞINA POZİSYON YAKLAŞIMI

Daha ileri seviye mantık:
notional değil, risk bazlı sizing kullanmak.

Yani:
- pozisyon boyutunu sadece “kaç dolar gireyim” diye değil
- “bu trade’de maksimum ne kadar kaybetmeyi kabul ediyorum” diye düşünmek

Örnek:
- hesap = 1000
- trade risk limiti = %0.5 → 5$
- stop distance’a göre notional ayarlanır

Bu yaklaşım daha profesyoneldir.
Ama ultra kısa vadeli DEX/MEV sistemlerinde bazen uygulaması daha zordur.
Yine de mümkün olan yerlerde değerlidir.

---

# 22) EN DOĞRU PRATİK KURAL SETİ

Eğer sistemi basit ama güçlü kurmak istiyorsan:

1. **base_cap = balance / 5**
2. trade’i A+ / A / B / C sınıfına ayır
3. likidite, spread, slippage, fee/gas, exit confidence ile çarp
4. DD varsa ekstra küçült
5. korelasyon varsa ekstra küçült
6. son lot minimum eşikten küçükse trade alma

Bu yapı hem pratik hem profesyoneldir.

---

# 23) AJANA VERİLECEK NET TALİMAT

Bu dokümanı okuyan ajan:

1. Pozisyon boyutunu her trade için yeniden hesaplayacak  
2. `balance / 5` değerini sadece üst tavan olarak kullanacak  
3. Trade’i A+ / A / B / C setup sınıfına ayıracak  
4. Likidite, spread, slippage, fee/gas, exit confidence, fraud riski ve korelasyona göre boyutu değiştirecek  
5. Drawdown döneminde sistematik olarak küçülecek  
6. Çok kötü setup’larda `no trade` verecek  
7. Sermaye büyüdükçe market impact’i yeniden değerlendirecek  
8. Gün sonunda hangi sizing kurallarının daha iyi çalıştığını raporlayacak  

---

# 24) SON KURAL

Bu dosyanın özeti şudur:

> **İyi trade’e büyük, orta trade’e küçük, kötü trade’e sıfır.**

Ve daha profesyonel haliyle:

> **Balance/5 tavan olsun; ama gerçek lot, setup kalitesi ve execution/risk gerçeklerine göre belirlensin.**

Bu mantık, düz eşit dağıtım mantığından çok daha güçlüdür ve compound büyümenin daha sağlıklı işlemesini sağlar.
