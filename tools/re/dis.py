import sys,struct,capstone
d=open(r"C:/Program Files (x86)/Rapoo/RapooOfficeDev/RapooOfficeDev.exe",'rb').read()
IB=0x400000; TEXT_VA=0x1000; TEXT_RO=0x400
md=capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def dis(rva_start, n):
    off=rva_start-TEXT_VA+TEXT_RO
    for i in md.disasm(d[off:off+n], IB+rva_start):
        print(f"{i.address-IB:08x}: {i.mnemonic} {i.op_str}")
a=int(sys.argv[1],16); b=int(sys.argv[2],16) if len(sys.argv)>2 else 0x200
dis(a,b)
