# wgproxyrs (форк)

Библиотечная часть [wgproxyrs](https://github.com/yukiproz/wgproxyrs) 0.3.0 (MIT) с поддержкой AmneziaWG.

Отличия от оригинала:

- `boringtun` заменён на его форк [awgtun](https://github.com/AYastrebov/awgtun) 0.12.0 (BSD-3-Clause), закреплён по коммиту. Без AWG-параметров протокол остаётся обычным WireGuard.
- `src/config.rs`: параметры AmneziaWG из `[Interface]` и диапазон в `PersistentKeepalive`.
- `src/tunnel.rs`: `WgTunnel::with_amnezia`; перед каждым рукопожатием уходят сигнатурные и мусорные пакеты; срок сессии учитывает `RejectAfterTime`.
- `src/tunnel.rs`: если системные часы прыгнули вперёд, а связи нет, рукопожатие начинается заново с верным временем.
- Убраны `src/main.rs` и зависимости `rand_core`, `libc`.
