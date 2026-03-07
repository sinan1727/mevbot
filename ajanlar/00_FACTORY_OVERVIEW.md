# 00_FACTORY_OVERVIEW.md — FULL AUTONOMOUS AI FACTORY

## Amaç
Bu repo’da bir “yazılım fabrikası” çalışır:
- **Architect** → plan/harita/risk
- **Dev** → implement + test + gate
- **QA** → bug avı + kanıt
- **Backtest Analyst** → edge gerçek mi?
- **Research** → strateji/feature/ML
- (Opsiyonel) **Release** → changelog/snapshot policy

## Non‑Negotiate (Asla çiğnenmez)
- **Quality Gate olmadan feature yok**
- **Test yoksa değişiklik yok**
- **Determinism zorunlu**
- **Backtest’te SystemTime::now() / gerçek zaman kaynakları yasak**
- **Golden snapshot değişirse açıklama zorunlu**
- **Panik refactor yok** (küçük, güvenli, geri alınabilir değişiklikler)

## “İlk 60 dakika” açılış akışı
1) Repo’yu aç → `agents/` dokümanlarını oku
2) Mevcut build/test komutlarını keşfet
3) Quality Gate’i kur/çalıştır (PASS hedef)
4) Mimari harita + risk audit çıkar
5) Golden replay + snapshot diff kontrolü (varsa)
6) Adversarial testler
7) Sonra feature/strateji

## Tek komut standardı (öneri)
- `./scripts/quality_gate.sh` (varsa)
- veya `make test` / `pytest` / `cargo test` proje standardına göre

## Rapor standardı
Her ajan çıktısını şu formatta verir:
- **What changed / What learned**
- **Evidence** (test çıktısı, metrik, diff)
- **Next step**
