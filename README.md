# VPN

**Официальный плагин [YaJarvis](https://github.com/newfpv/YaJarvis)** · Rust · v0.3.9

VLESS или прокси SOCKS5 / HTTP / HTTPS только для выбранных сервисов. Алиса и дом — без задержек.

[![release](https://img.shields.io/github/v/release/newfpv/yajarvis-plugin-vpn?color=23232e&labelColor=14141b&style=flat-square)](https://github.com/newfpv/yajarvis-plugin-vpn/releases/latest)
[![build](https://img.shields.io/github/actions/workflow/status/newfpv/yajarvis-plugin-vpn/release.yml?label=build&color=23232e&labelColor=14141b&style=flat-square)](https://github.com/newfpv/yajarvis-plugin-vpn/actions)
[![license](https://img.shields.io/badge/license-MIT-23232e?color=23232e&labelColor=14141b&style=flat-square)](LICENSE)

## Что умеет

- Подключение по ссылке VLESS (в том числе REALITY).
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
2. **Плагины → Каталог → VPN → Установить.**

Колонка скачает архив из [последнего релиза](https://github.com/newfpv/yajarvis-plugin-vpn/releases/latest), сверит `SHA256SUMS` и дальше будет обновлять плагин сама.

## Настройки

Настраивается на странице плагина в панели: «Плагины» → «VPN». Там же вход в аккаунт, если он нужен.

## Доступ

- Отдельный процесс, общается с ядром по JSON-RPC через stdin/stdout.

## Как устроен

```
plugin.json      манифест: id, версия, права
plugin/src/      процесс плагина: JSON-RPC с ядром
build.sh         сборка arm64 и armv7
.github/         тесты, сборка и релиз по тегу
```

## Разработка

```sh
cargo test --locked --workspace   # тесты
sh build.sh                       # dist/jarvis-plugin-arm64.zip и jarvis-plugin-armv7.zip
PLUGIN_ARCHES=android-arm64 sh build.sh   # dist/jarvis-plugin-android-arm64.zip (Android, нужен ANDROID_NDK_HOME)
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
