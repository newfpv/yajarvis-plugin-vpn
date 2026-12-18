# VPN

**Официальный плагин [YaJarvis](https://github.com/newfpv/YaJarvis)** · Rust · v0.4.0

WireGuard, VLESS, SOCKS5, HTTP и HTTPS для выбранных сервисов YaJarvis.

[![release](https://img.shields.io/github/v/release/newfpv/yajarvis-plugin-vpn?color=23232e&labelColor=14141b&style=flat-square)](https://github.com/newfpv/yajarvis-plugin-vpn/releases/latest)
[![build](https://img.shields.io/github/actions/workflow/status/newfpv/yajarvis-plugin-vpn/release.yml?label=build&color=23232e&labelColor=14141b&style=flat-square)](https://github.com/newfpv/yajarvis-plugin-vpn/actions)
[![license](https://img.shields.io/badge/license-MIT-23232e?color=23232e&labelColor=14141b&style=flat-square)](LICENSE)

## Что умеет

- Импорт клиентского профиля WireGuard. Туннель работает в процессе плагина.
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

## Проверка prebeta

Версия 0.4.0 с WireGuard доступна в тестовом комплекте. На совместимом ядре prebeta выберите «Плагины → Каталог → Плагин из файла». Загрузите ZIP плагина из того же комплекта для архитектуры своей колонки без распаковки. Ядро сверит контрольную сумму. Сохраните прежнюю конфигурацию перед заменой плагина.

## Установка опубликованной версии

1. Откройте панель колонки с YaJarvis 0.10.0 или новее.
2. **Плагины → Каталог → VPN → Установить.**

Колонка скачает архив из [последнего релиза](https://github.com/newfpv/yajarvis-plugin-vpn/releases/latest), сверит `SHA256SUMS` и дальше будет обновлять плагин сама.

## Настройки

Откройте **Подключения → VPN для Джарвиса** и выберите способ подключения. Отметьте нужные сервисы и нажмите **Проверить связь**.

### WireGuard

1. В панели с поддержкой WireGuard выберите вкладку **WireGuard** и клиентский файл `.conf` до 32 КиБ.
2. Проверьте раздел `[Interface]` с адресом, закрытым ключом и одним или несколькими DNS (до трёх). В профиле нужен один `[Peer]` с ключом сервера, `Endpoint` и `AllowedIPs`. Маршруты должны включать адреса DNS и целевых сервисов.
3. Нажмите **Подключить**. Дождитесь подтверждения соединения и отдельно проверьте доступность выбранных сервисов.

Профиль содержит закрытый ключ и хранится в настройках колонки. Не публикуйте его и резервные копии. Плагин не выполняет команды из файла и не меняет системные маршруты.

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
