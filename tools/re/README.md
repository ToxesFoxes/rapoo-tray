# Reverse-engineering helpers

Used to recover the protocol from RapooOfficeDev (32-bit Qt app). Needs Python 3 with `frida` and `capstone`.

| file | what |
|---|---|
| `hidtrace.js` + `run_trace.py` | Frida script logging `WriteFile`/`ReadFile`/`HidD_*` calls with HID-sized buffers. `python run_trace.py <pid> <seconds> out.log hidtrace.js` |
| `bt.js` | logs backtraces of `0xBA` report writes — leads to the packet builder |
| `dis.py` | disassemble a range of the exe: `python dis.py <rva hex> [len hex]` |
| `callers.py` | list call sites of a function with their preceding instructions: `python callers.py <target rva> <from> <to>` |
| `strrefs.py` | for call sites, show which log strings the enclosing function references |
| `strs.py` | grep ASCII/UTF-16 strings in the exe |

Offsets are for RapooOfficeDev.exe as installed in December 2026 (packet builder at RVA `0x124EA0`).
Paths to the exe are hard-coded at the top of the scripts.
