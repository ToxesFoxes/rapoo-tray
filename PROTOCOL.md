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

# Machenike G5 Pro HID protocol (2.4 GHz receiver, Xbox mode)

Worked out from the vendor DLL and from static analysis of the official firmware images (gamepad
`GDF-G560279` 0240110a, receiver `GDF-G760307` 0231204a; both are JieLi pi32v2 chips).

Receiver: `VID 2345 / PID E02F`, interface `MI_02`, usage `FFA0:0001`. Requests are output report `05`,
answers arrive as input report `04`, mixed with a constant stick stream (opcode `07`, ~180 reports/s).

Frame: `<report> <len> <op> [payload] 01`, where `len` counts every byte after the report ID, itself and the final `01` included.

| op | meaning | response |
|----|---------|----------|
| `31` | **battery** | `04 08 31 01 <charging> 01 <percent> <low> 01` |
| `09 00` | gamepad project, version, hardware | `04 0f 09 56 02 79 ...` |
| `84 01 01` / `84 01 02` | the same for the gamepad / the receiver | |
| `5c` | active profile, 1-based | `04 04 5c <n> 01` |

`31` is not used by the vendor software. In the firmware its handler only copies variables into the reply.
The level is one of 10, 25, 50, 75, 100: the firmware derives it from the battery voltage by thresholds,
so nothing finer is available and
no command returns the raw voltage. While charging the voltage is lifted and the level is wrong (75 turned into
100 as soon as the cable went in); a "fully charged" flag exists in the firmware but is not in the reply. The receiver answers `84 01 02` itself and passes other requests on to the
gamepad, so there is no reply while the gamepad is off.

Other opcodes write settings or start calibration, pairing and firmware update: don't probe blindly.
