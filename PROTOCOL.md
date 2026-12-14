# Rapoo MT760 HID protocol

Reverse-engineered from RapooOfficeDev.exe (Frida trace of HID calls + disassembly of the packet
builder) and verified against a live mouse.

Receiver: `VID 24AE / PID 1870`. Control channel: interface `MI_01`, collection `Col04`
(usage page `FF00`, usage `000E`). Requests go out as output report `0xBA` (32 bytes); the answer is
read with `HidD_GetInputReport` for report `0xBA`.

## Request (32 bytes)

| byte | value |
|------|-------|
| 0 | `BA` — report ID |
| 1 | `A5` — device/channel ID (`this+0x460` in the vendor app; always `A5` for the MT760 receiver) |
| 2 | opcode |
| 3 | length |
| 4..7 | address, u32 LE |
| 8.. | payload (writes) |

## Response (GetInputReport `0xBA`)

`[0]` status: `01` = ready, `02` = not ready yet (poll again after ~50–100 ms).
For memory reads (`A4`) data starts at `[4]`.

## Opcodes

| op | meaning | response |
|----|---------|----------|
| `AA` | battery | `[1]` 1 = discharging, 2 = charging; `[2]` percent (vendor app clamps to 100) |
| `A3` | firmware version | `[1..4]` u32 LE |
| `A4` | read config memory (len, addr) | data from `[4]` |
| `A5` | write config memory (len, addr, data) | status |
| `A1 A2 A7 AD AE B0` | pairing / RF / service — not analysed, don't poke |

## Config memory (read with `A4`)

| addr | len | meaning |
|------|-----|---------|
| `0x638` | 14 | DPI table: 7 × u16 LE in 50-DPI units (`10 16 1a 20 30 40 50` → 800…4000) |
| `0x646` | 1 | `06` — probably number of levels − 1 |
| `0x648` | 1 | **current DPI level** (0-based) |
| `0x649..0x64B` | 3 | neighbouring fields, preserved when writing the DPI level (report rate is likely here) |
| `0x600`, `0x618` | 24 | button mapping |
| `0x660` | 24 | misc settings |

## Setting the DPI level (same as the vendor's `setDpiIndex`)

1. Read `A4 len=8 addr=0x648` → `d[0..3]` (response bytes `[4..7]`).
2. Write `BA A5 A5 04 48 06 00 00 <level> d[1] d[2] d[3]`.

The vendor app polls `0x648` about every 10 s and on events.
