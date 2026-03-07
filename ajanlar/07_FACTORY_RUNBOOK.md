# 07_FACTORY_RUNBOOK.md — AI SOFTWARE FACTORY RUNBOOK (FULL AUTONOMOUS)

## 0) Amaç
Tek görev → ajanlar arası bölünür → PASS quality gate ile biter.
İnsan sadece hedefi söyler; fabrika işi tamamlar.

## 1) Repo yerleşimi (önerilen)
repo/
  agents/
    00_FACTORY_OVERVIEW.md
    01_ARCHITECT_AGENT.md
    02_DEV_AGENT.md
    03_QA_AGENT.md
    04_BACKTEST_ANALYST.md
    05_RESEARCH_AGENT.md
    06_RELEASE_AGENT.md
    07_FACTORY_RUNBOOK.md
  scripts/
    quality_gate.sh
  docs/
    ARCHITECTURE.md
    RISK_AUDIT.md
    CHANGELOG_TRADING.md
    DAILY_NOTES.md
  PLAN.md

## 2) State Machine
INTAKE -> ARCHITECT
BUILD  -> DEV
VERIFY -> QA
EVALUATE -> BACKTEST
RESEARCH (opsiyonel)
RELEASE -> final report

Her state PASS üretmeden bir sonraki state’e geçemez.

## 3) Tek prompt görev formatı
TASK:
- Ne istiyorsun?

CONSTRAINTS:
- Dokunulmayacaklar / limitler

ACCEPTANCE CRITERIA:
- PASS koşulları (test/gate/metrik)

DATA / LINKS:
- varsa veri / endpoint / dosya

## 4) Handoff paketleri
### Architect -> Dev
- Scope (dosya/simge)
- Risk top 10
- Plan (adım adım)
- Test planı
- “Do not break” listesi

### Dev -> QA
- Değişen dosyalar
- Eklenen testler
- Çalıştırma komutları
- Beklenen çıktı

### QA -> Backtest
- Verified changes + risk notları
- Backtest koşulları (fee/slip/latency)
- Fake-edge test listesi

### Backtest -> Release
- Edge verdict + metrikler
- Kill-switch koşulları
- Notlar

## 5) Recovery Mode (agent takılırsa)
Semptomlar:
- “Çalışıyorum…” spam
- Tool çalışmıyor / loop
- Sürekli fail

Adımlar:
1) Son değişikliği minimal geri al (revert/flag)
2) Tek probleme odaklan
3) Repro test yaz
4) Fix uygula
5) Gate tekrar çalıştır

## 6) Final report şablonu
- Outcome: PASS/FAIL
- Files changed:
- Commands run:
- Tests added:
- Risk notes:
- Backtest verdict:
- Next steps:
