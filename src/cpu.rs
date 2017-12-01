/*
Most of this file is coming from:
 http://obelisk.me.uk/6502/reference.html
 http://wiki.nesdev.com/w/index.php/NES_reference_guide#Emulation_reference
*/
use memory::Mem;
use memory::Memory;
use ppu;

macro_rules! match_read {
  ($this:ident, $in:expr, { $( $fun:ident; [ $($code:pat => $load:ident; $cycle:expr),+ ] ),+ }) => (
    match $in {
      $( $( $code => {
      	let v = $this.$load();
      	$this.$fun(v);
      	$this.cycles += $cycle;
      	return;
      } )* )*
      a => {}
    };
  )
}
macro_rules! match_write {
  ($this:ident, $in:expr, { $( $fun:ident; [ $($code:pat => $store:ident = $load:ident; $cycle:expr),+ ] ),+ }) => (
    match $in {
      $( $( $code => {
      	let v: u16 = $this.$load() as u16;
      	let res: u16 = $this.$fun(v);
      	$this.$store(res);
      	$this.cycles += $cycle;
      	return;
      } )* )*
      a => {}
    };
  )
}

const CARRY_FLAG:    u8 = 1 << 0;
const ZERO_FLAG:     u8 = 1 << 1;
const IRQ_FLAG:      u8 = 1 << 2;
const DECIMAL_FLAG:  u8 = 1 << 3;
const BREAK_FLAG:    u8 = 1 << 4;
const OVERFLOW_FLAG: u8 = 1 << 6;
const NEGATIVE_FLAG: u8 = 1 << 7;

const NMI_ADDRESS:   u16 = 0xfffa;
const RESET_ADDRESS: u16 = 0xfffc;
const BRK_ADDRESS:   u16 = 0xfffe;

pub struct Cpu {
  pub memory: Mem,

  // registers for the CPU
  a:     u8,
  x:     u8,
  y:     u8,
  s:     u8,
  flags: u8,
  pc:    u16,

  cycles: u8,
}

impl Cpu {
  pub fn new(memory: Mem) -> Cpu {
    Cpu{
      memory: memory,
      a: 0,
      x: 0,
      y: 0,
      s: 0xfd,
      flags: 0x24,
      pc: 0xc000,

      cycles: 0,
    }
  }
  // the most basic memory access functions
  fn loadb(&mut self, addr: u16) -> u8 {
  	self.memory.loadb(addr)
  }
  fn writeb(&mut self, addr: u16, val: u8) {
  	self.memory.writeb(addr, val)
  }

  fn loadw(&mut self, addr: u16) -> u16 {
  	self.loadb(addr) as u16 | ((self.loadb(addr + 1) as u16) << 8)
  }
  fn writew(&mut self, addr: u16, val: u16) {
  	self.writeb(addr, val as u8);
  	self.writeb((addr + 1) >> 8, (val >> 8) as u8)
  }

  fn loadw_zp(&mut self, addr: u8) -> u16 {
  	self.loadw(addr as u16)
  }
  fn writew_zp(&mut self, addr: u8, val: u16) {
  	self.writew(addr as u16, val)
  }
  
  // a little more complex
  fn pc_bump_loadb(&mut self) -> u8 {
    let pc = self.pc;
  	let val = self.loadb(pc as u16);
  	self.pc += 1;
  	val
  }
  fn pc_bump_loadw(&mut self) -> u16 {
  	self.pc_bump_loadb() as u16 | ((self.pc_bump_loadb() as u16) << 8 )
  }
  
  // highest order memory load functions
  fn lac(&self) -> u8 { self.a }
  fn sac(&mut self, val: u16) { self.a = val as u8 }

  fn lim(&mut self) -> u16 { self.pc_bump_loadb() as u16}
  // no store because we can't change the rom

  fn lz(&mut self) -> u16 { let addr = self.pc_bump_loadb() as u16; self.loadb(addr) as u16 }
  fn sz(&mut self, val: u16) { let addr = self.pc_bump_loadb() as u16; self.writeb(addr as u16, val as u8)}
  
  fn lzx(&mut self) -> u16 { self.x as u16 + self.lz() }
  fn szx(&mut self, val: u16) { let addr = self.pc_bump_loadb() as u16 + self.x as u16; self.writeb(addr as u16, val as u8)}
  
  fn lzy(&mut self) -> u16 { self.y as u16 + self.lz() }
  fn szy(&mut self, val: u16) { let addr = self.pc_bump_loadb() as u16 + self.y as u16; self.writeb(addr as u16, val as u8)}
  
  fn lr(&mut self) -> u16 { self.pc as u16 + self.pc_bump_loadb() as u16 }
  fn sr(&mut self, val: u16) { let addr = self.pc as u16 + self.pc_bump_loadb() as u16; self.writeb(addr, val as u8)}
  
  fn la(&mut self) -> u16 { self.pc_bump_loadw() }
  fn sa(&mut self, val: u16) { let addr = self.pc_bump_loadw(); self.writew(addr, val) }

  fn lax(&mut self) -> u16 { self.x as u16 + self.la() }
  fn sax(&mut self, val: u16) { let addr = self.x as u16 + self.pc_bump_loadw(); self.writew(addr, val) }
  
  fn lay(&mut self) -> u16 { self.y as u16 + self.la() }
  fn say(&mut self, val: u16) { let addr = self.y as u16 + self.pc_bump_loadw(); self.writew(addr, val) }
  
  fn li(&mut self) -> u16 { self.pc_bump_loadw() }
  // no store needed

  // double check the as u8 as u16 stuff
  fn _ix(&mut self) -> u16 { let addr = self.x + (self.pc_bump_loadw() as u8); self.loadw_zp(addr) }
  fn lix(&mut self) -> u16 { let addr = self._ix(); self.loadw_zp(addr as u8) }
  fn six(&mut self, val: u16) { let addr = self._ix() as u8; self.writew_zp(addr, val) }

  fn _iy(&mut self) -> u16 { let addr = self.pc_bump_loadw() as u8; self.y as u16 + self.loadw_zp(addr) }
  fn liy(&mut self) -> u16 { let addr = self._iy() as u8; self.loadw_zp(addr) }
  fn siy(&mut self, val: u16) { let addr = self._iy() as u8; self.writew_zp(addr, val) }



  // instruction implementation
  fn adc(&mut self, val: u16) {}
  fn and(&mut self, val: u16) {}
  fn asl(&mut self, val: u16) -> u16 { 0 }
  fn bcc(&mut self, val: u16) {}
  fn bcs(&mut self, val: u16) {}
  fn beq(&mut self, val: u16) {}
  fn bit(&mut self, val: u16) {}
  fn bmi(&mut self, val: u16) {}
  fn bne(&mut self, val: u16) {}
  fn bpl(&mut self, val: u16) {}
/*
The BRK instruction forces the generation of an interrupt request. 
The program counter and processor status are pushed on the stack then
the IRQ interrupt vector at $FFFE/F is loaded into the PC and the
break flag in the status set to one.

	Carry Flag			Not affected
	Zero Flag			Not affected
	Interrupt Disable	Not affected
	Decimal Mode Flag	Not affected
	Break Command		Set to 1
	Overflow Flag		Not affected
	Negative Flag		Not affected
*/
  fn brk(&mut self) {}
  fn bvc(&mut self, val: u16) {}
  fn bvs(&mut self, val: u16) {}
  fn clc(&mut self) {}
  fn cld(&mut self) {}
  fn cli(&mut self) {}
  fn clv(&mut self) {}
  fn cmp(&mut self, val: u16) {}
  fn cpx(&mut self, val: u16) {}
  fn cpy(&mut self, val: u16) {}
  fn dec(&mut self, val: u16) -> u16 { 0 }
  fn dex(&mut self) {}
  fn dey(&mut self) {}
  fn eor(&mut self, val: u16) {}
  fn inc(&mut self, val: u16) -> u16 { 0 }
  fn inx(&mut self) {}
  fn iny(&mut self) {}
  fn jmp(&mut self, val: u16) {}
  fn jsr(&mut self, val: u16) {}
  fn lda(&mut self, val: u16) {}
  fn ldx(&mut self, val: u16) {}
  fn ldy(&mut self, val: u16) {}
  fn lsr(&mut self, val: u16) -> u16 { 0 }
  fn nop(&mut self, val: u16) {}
  fn ora(&mut self, val: u16) {}
  fn pha(&mut self) {}
  fn php(&mut self) {}
  fn pla(&mut self) {}
  fn plp(&mut self) {}
  fn rol(&mut self, val: u16) -> u16 { 0 }
  fn ror(&mut self, val: u16) -> u16 { 0 }
  fn rti(&mut self) {}
  fn rts(&mut self) {}
  fn sbc(&mut self, val: u16) {}
  fn sec(&mut self) {}
  fn sed(&mut self) {}
  fn sei(&mut self) {}
  fn sta(&mut self, val: u16) -> u16 { 0 }
  fn stx(&mut self, val: u16) -> u16 { 0 }
  fn sty(&mut self, val: u16) -> u16 { 0 }
  fn tax(&mut self) {}
  fn tay(&mut self) {}
  fn tsx(&mut self) {}
  fn txa(&mut self) {}
  fn txs(&mut self) {}
  fn tya(&mut self) {}
  
  fn step (&mut self, b: u8) {
    // instructions that just read
    match_read!(self, b, {
      adc; [
        0x69 => lim; 2,
        0x65 => lz;  3,
        0x75 => lzx; 4,
        0x6D => la;  4,
        0x7D => lax; 4,
        0x79 => lay; 4,
        0x61 => lix; 6,
        0x71 => liy; 5],
      and; [
        0x29 => lim; 2,
        0x25 => lz;  3,
        0x35 => lzx; 4,
        0x2D => la;  4,
        0x3D => lax; 4,
        0x39 => lay; 4,
        0x21 => lix; 6,
        0x31 => liy; 5],
      bcc; [0x90 => lr; 2],
      bcs; [0xb0 => lr; 2],
      beq; [0xf0 => lr; 2],
      bit; [
        0x24 => lz; 3,
        0x2c => la; 4],
      bmi; [0x30 => lr; 2],
      bne; [0xd0 => lr; 2],
      bpl; [0x10 => lr; 2],
      bvc; [0x50 => lr; 2],
      bvs; [0x70 => lr; 2],
      cmp; [
        0xc9 => li;  2,
        0xc5 => lz;  3,
        0xd5 => lzx; 4,
        0xcd => la;  4,
        0xdd => lax; 4,
        0xd9 => lay; 4,
        0xc1 => lix; 6,
        0xd1 => liy; 5],
      cpx; [
        0xe0 => li; 2,
        0xe4 => lz; 3,
        0xec => la; 4],
      cpy; [
        0xc0 => li; 2,
        0xc4 => lz; 3,
        0xcc => la; 4],
      eor; [
        0x49 => li;  2,
        0x45 => lz;  3,
        0x55 => lzx; 4,
        0x4d => la;  4,
        0x5d => lax; 4,
        0x59 => lay; 4,
        0x41 => lix; 6,
        0x51 => liy; 5],
      jmp; [
        0x4c => la; 3,
        0x6c => li; 3],
      jsr; [0x20 => la; 6],
      lda; [
        0xa9 => li;  2,
        0xa5 => lz;  3,
        0xb5 => lzx; 4,
        0xad => la;  4,
        0xbd => lax; 4,
        0xb9 => lay; 4,
        0xa1 => lix; 6,
        0xb1 => liy; 5],
      ldx; [
        0xa2 => li;  2,
        0xa6 => lz;  3,
        0xb6 => lzy; 4,
        0xae => la;  4,
        0xbe => lay; 4],
      ldy; [
        0xa0 => li;  2,
        0xa4 => lz;  3,
        0xb4 => lzx; 4,
        0xac => la;  4,
        0xbc => lax; 4],
      ora; [
        0x09 => li;  2,
        0x05 => lz;  3,
        0x15 => lzx; 4,
        0x0d => la;  4,
        0x1d => lax; 4,
        0x19 => lay; 4,
        0x01 => lix; 6,
        0x11 => liy; 5],
      sbc; [
        0xe9 => li;  2,
        0xe5 => lz;  3,
        0xf5 => lzx; 4,
        0xed => la;  4,
        0xfd => lax; 4,
        0xf9 => lay; 4,
        0xe1 => lix; 6,
        0xf1 => liy; 5]
    });

    // instructions that read and write
    match_write!(self, b, {
      asl; [
        0x0a => sac = lac; 2,
        0x06 => sz = lz;   5,
        0x16 => szx = lzx; 6,
        0x0e => sa = la;   6,
        0x1e => sax = lax; 7],
      rol; [
        0x21 => sa = la;   2,
        0x26 => sz = lz;   5,
        0x36 => szx = lzx; 6,
        0x2e => sa = la;   6,
        0x3e => sax = lax; 7],
      dec; [
      	0xc6 => sz = lz;   5,
      	0xd6 => szx = lzx; 6,
      	0xce => sa = la;   6,
      	0xde => sax = lax; 7],
      inc; [
        0xe6 => sz = lz;   5,
        0xf6 => szx = lzx; 6,
        0xee => sa = la;   6,
        0xfe => sax = lax; 7],
      lsr; [
        0x41 => sa = la;   2,
        0x46 => sz = lz;   5,
        0x56 => szx = lzx; 6,
        0x4e => sa = la;   6,
        0x5e => sax = lax; 7],
      ror; [
        0x61 => sa = la;   2,
        0x66 => sz = lz;   5,
        0x76 => szx = lzx; 6,
        0x6e => sa = la;   6,
        0x7e => sax = lax; 7],
      sta; [
        0x85 => sz = lz;   3,
        0x95 => szx = lzx; 4,
        0x8d => sa = la;   4,
        0x9d => sax = lax; 5,
        0x99 => say = lay; 5,
        0x81 => six = lix; 6,
        0x91 => siy = liy; 6],
      stx; [
        0x86 => sz = lz;   3,
        0x96 => szy = lzy; 4,
        0x8e => sa = la;   4],
      sty; [
        0x84 => sz = lz;   3,
        0x94 => szx = lzx; 4,
        0x8c => sa = la;   4]
      }
    );

    // all other functions
    match b {
      0x00 => { self.brk(); self.cycles += 7}
      0x18 => { self.clc(); self.cycles += 2}
      0xd8 => { self.cld(); self.cycles += 2}
      0x58 => { self.cli(); self.cycles += 2}
      0xb8 => { self.clv(); self.cycles += 2}
      0xca => { self.dex(); self.cycles += 2}
      0x88 => { self.dey(); self.cycles += 2}
      0x38 => { self.inx(); self.cycles += 2}
      0xc8 => { self.iny(); self.cycles += 2}
      0x48 => { self.pha(); self.cycles += 3}
      0x08 => { self.php(); self.cycles += 3}
      0x68 => { self.pla(); self.cycles += 4}
      0x28 => { self.plp(); self.cycles += 4}
      0x40 => { self.rti(); self.cycles += 6}
      0x60 => { self.rts(); self.cycles += 6}
      0x38 => { self.sec(); self.cycles += 2}
      0xf8 => { self.sed(); self.cycles += 2}
      0x78 => { self.sei(); self.cycles += 2}
      0xaa => { self.tax(); self.cycles += 2}
      0xa8 => { self.tay(); self.cycles += 2}
      0xba => { self.tsx(); self.cycles += 2}
      0x8a => { self.txa(); self.cycles += 2}
      0x9a => { self.txs(); self.cycles += 2}
      0x98 => { self.tya(); self.cycles += 2}
      code => panic!("unknown opcode {}", code)
    }
  }
  
  pub fn reset(&mut self) {
  	self.pc = RESET_ADDRESS
  }

  pub fn run(&mut self) {
  	loop {
      // each step of the cpu takes a certain number of cycles
      self.step(0);

      // update the sounds being played
      self.memory.apu.step(self.cycles);
		
      // depending on how far the ppu has processed we might trigger an irq or an nmi
      match self.memory.ppu.step(self.cycles) {
        ppu::PpuResult::Irq      => self.run_irq(),
        ppu::PpuResult::Nmi      => self.run_nmi(),
        ppu::PpuResult::Nop      => {},
      };
		    
      // update the screen with a new frame
      self.memory.ppu.draw_screen_if_needed();
  	}
  }

  // dumps the current state of the cpu registers
  fn print_regs(&mut self) {
  	println!("a: {} x: {} y: {} s: {} flags: {} pc: {}", self.a, self.x, self.y, self.s, self.flags, self.pc)
  }

  pub fn run_nmi(&mut self) {}
  pub fn run_irq(&mut self) {}
}