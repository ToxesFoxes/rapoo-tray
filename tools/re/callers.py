import struct,capstone,sys
d=open(r"C:/Program Files (x86)/Rapoo/RapooOfficeDev/RapooOfficeDev.exe",'rb').read()
IB=0x400000; TV=0x1000; TR=0x400; TS=1845760
target=int(sys.argv[1],16); lo=int(sys.argv[2],16); hi=int(sys.argv[3],16)
t=d[TR:TR+TS]
md=capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
for i in range(lo-TV,hi-TV):
    if t[i]==0xe8 and TV+i+5+struct.unpack_from('<i',t,i+1)[0]==target:
        s=TV+i; off=s-TV+TR
        ins=[x for x in md.disasm(d[off-0x40:off+5], IB+s-0x40)]
        print('==',hex(s)); [print('   ',f"{x.mnemonic} {x.op_str}") for x in ins[-12:]]
