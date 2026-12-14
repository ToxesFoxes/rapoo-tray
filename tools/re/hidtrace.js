const handles = {};
const pending = {};
function hex(p, n) { if (p.isNull() || n <= 0) return ''; const b = new Uint8Array(p.readByteArray(Math.min(n, 96))); return Array.from(b).map(x => x.toString(16).padStart(2,'0')).join(' '); }
function ts() { return (Date.now() % 1000000).toString().padStart(6,'0'); }
function hk(mod, name, cb) { const m = Process.findModuleByName(mod); const a = m ? m.findExportByName(name) : null; if (a) Interceptor.attach(a, cb(name)); else send('nohook ' + name); }
hk('kernel32.dll', 'CreateFileW', n => ({ onEnter(a){ this.p = a[0].readUtf16String(); }, onLeave(r){ if (this.p && /hid|usb/i.test(this.p)) { handles[r.toInt32()] = this.p; send(`${ts()} OPEN ${r} ${this.p}`);} } }));
hk('kernel32.dll', 'CloseHandle', n => ({ onEnter(a){ const h=a[0].toInt32(); if (handles[h]) { delete handles[h]; } } }));
hk('kernel32.dll', 'WriteFile', n => ({ onEnter(a){ const h=a[0].toInt32(), len=a[2].toInt32(); if (handles[h] !== undefined || (len>=8 && len <= 65)) send(`${ts()} W h=${h} len=${len} ${hex(a[1],len)}`); } }));
hk('kernel32.dll', 'ReadFile', n => ({ onEnter(a){ this.h=a[0].toInt32(); this.b=a[1]; this.len=a[2].toInt32(); this.ov=a[4]; this.nr=a[3]; }, onLeave(r){ if (!(this.len>=8 && this.len<=65) && handles[this.h]===undefined) return; if (!this.ov.isNull()) pending[this.ov.toString()] = {h:this.h,b:this.b,len:this.len}; if (r.toInt32()) { const n=this.nr.isNull()?this.len:this.nr.readU32(); send(`${ts()} R h=${this.h} ${hex(this.b,n)}`);} } }));
hk('kernel32.dll', 'GetOverlappedResult', n => ({ onEnter(a){ this.ov=a[1].toString(); this.nr=a[2]; }, onLeave(r){ const p=pending[this.ov]; if (p && r.toInt32()) { send(`${ts()} R~ h=${p.h} ${hex(p.b,this.nr.readU32())}`); delete pending[this.ov]; } } }));
for (const f of ['HidD_SetFeature','HidD_SetOutputReport']) hk('hid.dll', f, n => ({ onEnter(a){ send(`${ts()} ${n} h=${a[0].toInt32()} ${hex(a[1],a[2].toInt32())}`); } }));
for (const f of ['HidD_GetFeature','HidD_GetInputReport']) hk('hid.dll', f, n => ({ onEnter(a){ this.h=a[0].toInt32(); this.b=a[1]; this.l=a[2].toInt32(); send(`${ts()} ${n}> h=${this.h} ${hex(this.b,4)}`);}, onLeave(r){ send(`${ts()} ${n}< h=${this.h} ok=${r} ${hex(this.b,this.l)}`); } }));
send('hooks ready');

