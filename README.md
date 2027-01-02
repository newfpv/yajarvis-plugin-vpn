# VPN

**Официальный плагин [YaJarvis](https://github.com/newfpv/YaJarvis)** · Rust · v0.6.0

WireGuard, AmneziaWG, VLESS, Hysteria2, SOCKS5, HTTP и HTTPS для выбранных сервисов YaJarvis.

[![release](https://img.shields.io/github/v/release/newfpv/yajarvis-plugin-vpn?color=23232e&labelColor=14141b&style=flat-square)](https://github.com/newfpv/yajarvis-plugin-vpn/releases/latest)
[![build](https://img.shields.io/github/actions/workflow/status/newfpv/yajarvis-plugin-vpn/release.yml?label=build&color=23232e&labelColor=14141b&style=flat-square)](https://github.com/newfpv/yajarvis-plugin-vpn/actions)
[![license](https://img.shields.io/badge/license-MIT-23232e?color=23232e&labelColor=14141b&style=flat-square)](LICENSE)

## Что умеет

- Импорт клиентского профиля WireGuard или AmneziaWG. Туннель работает в процессе плагина.
- Подключение по ссылке VLESS, в том числе с REALITY и XHTTP.
- Подключение по ссылке Hysteria2 (`hysteria2://` или `hy2://`).
- Подписки со списком серверов и балансировщиками.
- Или прокси SOCKS5 / HTTP / HTTPS.
- Через туннель идут только выбранные сервисы, остальное — напрямую.
- Работает на самой колонке, без роутера и компьютера.

## Примеры

| Скажите | Что будет |
|---|---|
| Gemini, ChatGPT | Через VPN |
| Алиса, умный дом | Без задержек |
| Telegram-бот | Как настроите |

## Установка

1. Откройте панель колонки с YaJarvis 0.10.0 или новее.
2. **Настройки → Каталог → VPN → Установить.**

Колонка скачает архив из [последнего релиза](https://github.com/newfpv/yajarvis-plugin-vpn/releases/latest), сверит `SHA256SUMS` и дальше будет обновлять плагин сама.

## Настройки

Откройте страницу плагина **VPN** в настройках и выберите способ подключения. В блоке **Через VPN** включите нужные сервисы, потом нажмите **Проверить**.

### VLESS и Hysteria2

Вставьте ссылку в поле **Ссылка VPN или прокси** и нажмите **Сохранить**. Адрес подписки добавляется отдельно, в разделе **Подписки**.

- Для Hysteria2 нужен YaJarvis 0.11.10 или новее.
- XHTTP работает в режимах `auto` и `packet-up`. Режим `stream-up` пока недоступен.
- VMess, Trojan, Shadowsocks и первая Hysteria не поддерживаются.

### WireGuard (нужен YaJarvis 0.11.0 или новее)

1. Выберите вкладку **WireGuard** и клиентский файл `.conf` до 32 КиБ.
2. Проверьте раздел `[Interface]` с адресом, закрытым ключом и одним или несколькими DNS (до трёх). В профиле нужен один `[Peer]` с ключом сервера, `Endpoint` и `AllowedIPs`. Маршруты должны включать адреса DNS и целевых сервисов.
3. Нажмите **Подключить**. Дождитесь подтверждения соединения и отдельно проверьте доступность выбранных сервисов.

### AmneziaWG

Настраивается там же, на вкладке **WireGuard**: выберите `.conf` от AmneziaWG, плагин сам распознает его параметры. Поддерживаются AmneziaWG 1.x, 2.0, 3.0 и 3.1.

- Нужен файл в формате **AmneziaWG native** (`.conf`). Ключ `vpn://` и файл `.vpn` не подходят.
- Параметры `J1`–`J3` и `Itime` из AmneziaWG 1.5 не поддерживаются: выгрузите профиль заново.
- Для колонки нужен отдельный профиль: один ключ на двух устройствах сразу работать не будет.

Профиль содержит закрытый ключ и хранится в настройках колонки. Не публикуйте его и резервные копии. Плагин не выполняет команды из файла и не меняет системные маршруты.

## Доступ

- Отдельный процесс, общается с ядром по JSON-RPC через stdin/stdout.

## Как устроен

```
plugin.json      манифест: id, версия, права
plugin/src/      процесс плагина: JSON-RPC с ядром
vendor/          движок WireGuard/AmneziaWG (форк wgproxyrs)
build.sh         сборка arm64 и armv7
.github/         тесты, сборка и релиз по тегу
```

## Разработка

```sh
cargo test --locked --workspace   # тесты
sh build.sh                       # dist/jarvis-plugin-arm64.zip и jarvis-plugin-armv7.zip
```

Для `build.sh` нужны Rust, [zig](https://ziglang.org) и `cargo-zigbuild`.

**Выпуск версии.** Поднимите `version` в `plugin.json` и отправьте тег:

```sh
git tag v1.2.3 && git push origin v1.2.3
```

GitHub Actions соберёт архив и `SHA256SUMS` и опубликует релиз. Версию в каталоге обновите в
[`plugins/index.json`](https://github.com/newfpv/YaJarvis/blob/main/plugins/index.json) ядра.

Свой плагин можно начать с этого репозитория — как писать плагины, рассказано в [PLUGIN-AGENT.md](https://github.com/newfpv/YaJarvis/blob/main/docs/PLUGIN-AGENT.md).

## Лицензия

MIT
