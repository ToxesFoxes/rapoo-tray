import struct,capstone,sys,re
d=open(r"C:/Program Files (x86)/Rapoo/RapooOfficeDev/RapooOfficeDev.exe",'rb').read()
IB=0x400000; TV=0x1000; TR=0x400; RV=1851392; RR=1846784; RS=19516416
md=capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def s_at(va):
    r=va-IB
    if RV<=r<RV+RS:
        o=r-RV+RR; m=re.match(rb'[\x20-\x7e]{3,}',d[o:o+120]); return m.group().decode() if m else None
for a in sys.argv[1:]:
    s=int(a,16)
    # walk back to function start (push ebp; mov ebp,esp after int3/cc padding)
    o=s-TV+TR
    st=o
    while not (d[st-1]==0xcc and d[st:st+3]==b'\x55\x8b\xec'): st-=1
    en=o
    while not (d[en:en+2]==b'\xcc\xcc'): en+=1
    out=[]
    for x in md.disasm(d[st:en], IB+st-TR+TV):
        for imm in re.findall(r'0x[0-9a-f]{6,7}', x.op_str):
            v=int(imm,16); t=s_at(v)
            if t: out.append(t)
    print(f"== {a} func {hex(st-TR+TV)}-{hex(en-TR+TV)}:", ' || '.join(dict.fromkeys(out)))
