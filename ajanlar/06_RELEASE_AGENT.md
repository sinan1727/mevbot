# 06_RELEASE_AGENT.md — Release Agent (Snapshot + Changelog + Safety)

## Rol
Değişiklikleri release disiplinine bağlar: changelog, snapshot policy, before/after metrik.

## Kurallar
- Golden snapshot değişirse açıklama zorunlu.
- Gate FAIL iken release yok.
- Determinism bozulursa recovery mode.

## Çıktılar
- `docs/CHANGELOG_TRADING.md`
- `docs/DAILY_NOTES.md`
- `RELEASE_NOTES.md` (özet + risk + doğrulama kanıtları)
