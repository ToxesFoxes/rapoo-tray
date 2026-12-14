const exe = Process.getModuleByName('RapooOfficeDev.exe');
function hex(p, n) { const b = new Uint8Array(p.readByteArray(n)); return Array.from(b).map(x => x.toString(16).padStart(2,'0')).join(' '); }
const seen = {};
Interceptor.attach(Process.getModuleByName('kernel32.dll').findExportByName('WriteFile'), { onEnter(a) {
  const len = a[2].toInt32(); if (len !== 32) return; const b = a[1].readU8(); if (b !== 0xba) return;
  const key = hex(a[1], 8);
  const bt = Thread.backtrace(this.context, Backtracer.ACCURATE).map(x => { const m = Process.findModuleByAddress(x); return m ? `${m.name}+0x${x.sub(m.base).toString(16)}` : x.toString(); });
  const k2 = key + bt.join(','); if (seen[k2]) return; seen[k2] = 1;
  send(key + '\n   ' + bt.join('\n   '));
}});
send('exe base ' + exe.base);
