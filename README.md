# rapoo-tray

A tiny Windows tray app for the **Rapoo MT760** mouse — battery level and DPI without the 200 MB vendor software.

![Tray icons: 84 %, charging, 35 %, 7 %, disconnected — on dark and light taskbars](docs/icons.png)

- Battery percent drawn right in the tray icon, with a charge bar (blue = charging, green / yellow / red by level).
- Tooltip and menu show battery, current DPI and level.
- Switch DPI level from the menu.
- "Start with Windows" toggle, reconnects when the receiver is replugged.
- ~0.5 MB exe, ~14 MB RAM (vs. ~210 MB for RapooOfficeDev). No Qt, no services, no network.

Tested with the MT760 on its 2.4 GHz receiver (`USB 24AE:1870`). Other Rapoo mice that use the same
software (MT760 Mini, MT760NL) may work but are untested.

## Install

Grab `rapoo-tray.exe` from [Releases](../../releases) and run it, or build it yourself:

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File install.ps1
```

`install.ps1` copies the exe to `C:\Program Files\RapooTray\` (one UAC prompt) and enables autostart
for the current user (`HKCU\...\Run\RapooTray`). `-NoAutostart` skips the latter.

Close the official RapooOfficeDev before using it — both talk over the same HID channel.

## Why not in Windows Settings?

Windows only shows battery for Bluetooth devices. The MT760 talks through its own 2.4 GHz receiver with a
vendor protocol, so getting it into *Bluetooth & devices* would need a signed virtual HID driver. The tray
icon is the practical answer.

## How it works

The protocol was reverse-engineered from RapooOfficeDev with Frida and a disassembler; see
[PROTOCOL.md](PROTOCOL.md). In short: output report `0xBA` on the receiver's vendor collection
(`FF00:000E`), `BA A5 <op> <len> <addr32>`; `AA` returns battery, `A4`/`A5` read/write the mouse config
memory (DPI table at `0x638`, current level at `0x648`).

Polling: DPI every 3 s, battery every 60 s.

Dev helpers:

| command | what |
|---|---|
| `cargo run --example status` | print battery and DPI |
| `cargo run --example probe -- all` | read-only dump of known config addresses |
| `cargo run --example enum` | list the receiver's HID collections |
| `tools/re/` | Frida tracer and disassembly scripts used for the RE |

## Русский

Лёгкий трей для мыши Rapoo MT760: заряд прямо на иконке, текущий DPI, смена уровня DPI из меню,
автозапуск. Заменяет официальный RapooOfficeDev (~210 МБ) — exe 0,5 МБ, ~14 МБ памяти.
Установка — `install.ps1` (копирует в Program Files и включает автозапуск). Протокол — в
[PROTOCOL.md](PROTOCOL.md).

---

Not affiliated with Rapoo. "Rapoo" and "MT760" are trademarks of their owner.
Licensed under [MIT](LICENSE).
