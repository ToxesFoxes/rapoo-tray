import frida, sys, time
pid = int(sys.argv[1]); dur = float(sys.argv[2]); out = open(sys.argv[3], 'w', encoding='utf-8')
s = frida.attach(pid)
sc = s.create_script(open(sys.argv[4], encoding='utf-8').read())
sc.on('message', lambda m, d: (out.write((m.get('payload') or str(m)) + '\n'), out.flush()))
sc.load(); time.sleep(dur); s.detach()
