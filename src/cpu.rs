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
      	println!("{} => {}",v,stringify!($fun));
      	$this.$fun(v);
      	$this.cycles += $cycle;
      	return;
      } )* )*
      a => {}
    };
  )
}
macro_rules! match_read_write {
  ($this:ident, $in:expr, { $( $fun:ident; [ $($code:pat => $store:ident = $load:ident; $cycle:expr),+ ] ),+ }) => (
    match $in {
      $( $( $code => {
      	let v = $this.$load();
      	print!("{} => {}",v,stringify!($fun));
      	let res = $this.$fun(v);
      	println!(" => {}",res);
      	$this.$store(res);
      	$this.cycles += $cycle;
      	return;
      } )* )*
      a => {}
    };
  )
}
macro_rules! match_write {
  ($this:ident, $in:expr, { $( $fun:ident; [ $($code:pat => $store:ident; $cycle:expr),+ ] ),+ }) => (
    match $in {
      $( $( $code => {
        print!("{}",stringify!($fun));
      	let res = $this.$fun();
      	println!(" => {}",res);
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

  cycles: u64,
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
  // flag helpers
  fn set_flag(&mut self, flag: u8, set: bool) {
  	if set {
  		self.flags |= flag
  	} else {
  		self.flags &= !flag
  	}
  }

  fn get_flag(&mut self, flag: u8) -> bool {
  	self.flags & flag == flag
  }
  
  // the most basic memory access functions
  fn loadb(&mut self, addr: u16) -> u8 {
  	self.memory.loadb(addr)
  }
  fn writeb(&mut self, addr: u16, val: u8) {
  	self.memory.writeb(addr, val)
  }

  fn loadw(&mut self, addr: u16) -> u16 {
    self.memory.loadw(addr)
  }
  fn writew(&mut self, addr: u16, val: u16) {
    self.memory.writew(addr, val)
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
  fn sac(&mut self, val: u8) { self.a = val }

  fn lim(&mut self) -> u8 { self.pc_bump_loadb() }
  // no store because we can't change the rom

  fn lz(&mut self) -> u8 { let addr = self.pc_bump_loadb() as u16; self.loadb(addr) }
  fn sz(&mut self, val: u8) { let addr = self.pc_bump_loadb() as u16; self.writeb(addr as u16, val) }
  
  fn lzx(&mut self) -> u8 { let addr = self.pc_bump_loadb() as u16 + self.x as u16; self.loadb(addr & 0xff) }
  fn szx(&mut self, val: u8) { let addr = self.pc_bump_loadb() as u16 + self.x as u16; self.writeb(addr & 0xff, val) }
  
  fn lzy(&mut self) -> u8 { let addr = self.pc_bump_loadb() as u16 + self.y as u16; self.loadb(addr & 0xff) }
  fn szy(&mut self, val: u8) { let addr = self.pc_bump_loadb() as u16 + self.y as u16; self.writeb(addr & 0xff, val) }

  // only used by branch instructions.
  fn lr(&mut self) -> u8 { self.pc_bump_loadb() } //TODO: fix this
  
  fn la(&mut self) -> u8 { let addr = self.pc_bump_loadw(); self.loadb(addr) }
  fn sa(&mut self, val: u8) { let addr = self.pc_bump_loadw(); self.writeb(addr, val) }

  fn lax(&mut self) -> u8 { let addr = self.pc_bump_loadw() + self.x as u16; self.loadb(addr) }
  fn sax(&mut self, val: u8) { let addr = self.pc_bump_loadw() + self.x as u16; self.writeb(addr, val) }
  
  fn lay(&mut self) -> u8 { let addr = self.pc_bump_loadw() + self.y as u16; self.loadb(addr)  }
  fn say(&mut self, val: u8) { let addr = self.pc_bump_loadw() + self.y as u16; self.writeb(addr, val) }

  // only used by jmp
  fn li(&mut self) -> u16 { self.pc_bump_loadw() }
  // no store needed

  // double check the as u8 as u16 stuff
  fn _ix(&mut self) -> u16 { let addr = self.x as u16 + self.pc_bump_loadb() as u16; self.loadw(addr & 0xff) }
  fn lix(&mut self) -> u8 { let addr = self._ix(); self.loadb(addr) }
  fn six(&mut self, val: u8) { let addr = self._ix(); self.writeb(addr as u16, val) }

  fn _iy(&mut self) -> u16 { let addr = self.pc_bump_loadb(); self.y as u16 + self.loadw(addr as u16) }
  fn liy(&mut self) -> u8 { let addr = self._iy(); self.loadb(addr) }
  fn siy(&mut self, val: u8) { let addr = self._iy(); self.writeb(addr as u16, val) }

  // stack operations
  fn pushw(&mut self, val: u16) {
    let addr = self.s as u16;
  	self.writew(addr, val);
  	self.s -= 2;
  }

  fn pushb(&mut self, val: u8) {
  	let addr = self.s as u16;
  	self.writeb(addr, val);
  	self.s -= 1;
  }

  fn peekw(&mut self) -> u16 {
    let addr = self.s as u16;
  	self.loadw(addr)
  }

  fn peekb(&mut self) -> u8 {
  	let addr = self.s as u16;
  	self.loadb(addr)
  }

  fn popw(&mut self) -> u16 {
  	self.s += 2;
  	self.peekw()
  }

  fn popb(&mut self) -> u8 {
  	self.s += 1;
  	self.peekb()
  }

  // instruction helpers
  fn setzn(&mut self, val: u8) {
    self.set_flag(ZERO_FLAG, val == 0);
    self.set_flag(NEGATIVE_FLAG, (val & 0x80) != 0);
  }

  // instruction implementation
  fn adc(&mut self, val: u8) {
  	let mut res: u16 = self.a as u16;
  	res +=  val as u16;
  	if self.get_flag(CARRY_FLAG) {
  		res += 1
  	}
  	self.set_flag(CARRY_FLAG, res & 0x100 == 0x100);
  	// don't know about the overflow flag
    let res = res as u8;
  	let a = self.a;
  	self.set_flag(OVERFLOW_FLAG, (a ^ val) & 0x80 == 0 && (a ^ res) & 0x80 == 0x80);
  	self.a = res as u8;
  	self.setzn(res as u8)
  }
  fn and(&mut self, val: u8) {
	let res = self.a & val;
	self.a = res;
  	self.setzn(res)
  }
  fn asl(&mut self, val: u8) -> u8 {
    let res: u16 = (val as u16) << 1;
    self.set_flag(CARRY_FLAG, res & 0x100 == 0x100);
    self.setzn(res as u8);
    res as u8
  }
  fn branch(&mut self, val: u8) {
    let neg = val as i8;
  	let pc = self.pc as i32 + neg as i32;
  	self.pc = pc as u16;
  }
  fn bcc(&mut self, val: u8) {
  	if !self.get_flag(CARRY_FLAG) {
  		self.branch(val);
  	}
  }
  fn bcs(&mut self, val: u8) {
  	if self.get_flag(CARRY_FLAG) {
  		self.branch(val);
  	}
  }
  fn beq(&mut self, val: u8) {
  	if self.get_flag(ZERO_FLAG) {
  		self.branch(val);
  	}
  }
  fn bit(&mut self, val: u8) {
    let res = self.a & val;
    self.set_flag(ZERO_FLAG, res == 0);
    self.set_flag(OVERFLOW_FLAG, res & 0x40 == 0x40);
    self.set_flag(NEGATIVE_FLAG, res & 0x80 == 0x80);
  }
  fn bmi(&mut self, val: u8) {
    if self.get_flag(NEGATIVE_FLAG) {
      self.branch(val);
    }
  }
  fn bne(&mut self, val: u8) {
    if !self.get_flag(ZERO_FLAG) {
      self.branch(val);
    }
  }
  fn bpl(&mut self, val: u8) {
    if !self.get_flag(NEGATIVE_FLAG) {
      self.branch(val);
    }
  }
  fn brk(&mut self) {
    let pc = self.pc;
    let flags = self.flags;
    self.pushw(pc);
    self.pushb(flags);

	let addr = self.loadw(BRK_ADDRESS);
	self.pc = addr;
    self.set_flag(BREAK_FLAG, true);
  }
  fn bvc(&mut self, val: u8) {
  	if !self.get_flag(OVERFLOW_FLAG) {
  		self.branch(val);
  	}
  }
  fn bvs(&mut self, val: u8) {
  	if self.get_flag(OVERFLOW_FLAG) {
  		self.branch(val);
  	}
  }
  fn clc(&mut self) { self.set_flag(CARRY_FLAG, false) }
  fn cld(&mut self) { self.set_flag(DECIMAL_FLAG, false) }
  fn cli(&mut self) { self.set_flag(IRQ_FLAG, false) }
  fn clv(&mut self) { self.set_flag(OVERFLOW_FLAG, false) }
  fn _cmp(&mut self, x: u8, y :u8) {
  	let res = x as u16 - y as u16;
  	self.set_flag(CARRY_FLAG, (res & 0x100) == 0);
  	self.setzn(res as u8);
  }
  fn cmp(&mut self, val: u8) {
  	let a = self.a;
  	self._cmp(a, val);
  }
  fn cpx(&mut self, val: u8) {
  	let x = self.x;
  	self._cmp(x, val);
  }
  fn cpy(&mut self, val: u8) {
  	let y = self.y;
  	self._cmp(y, val);
  }
  fn dec(&mut self, val: u8) -> u8 {
    let res = val - 1;
    self.setzn(res);
    res
  }
  fn dex(&mut self) {
    let x = self.x;
    self.x = self.dec(x);
  }
  fn dey(&mut self) {
    let y = self.y;
    self.y = self.dec(y);
  }
  fn eor(&mut self, val: u8) {
  	let res = self.a ^ val;
  	self.setzn(res);
  }
  fn inc(&mut self, val: u8) -> u8 {
    let res = val + 1;
    self.setzn(res);
    res
  }
  fn inx(&mut self) {
    let x = self.x;
    self.x = self.inc(x);
  }
  fn iny(&mut self) {
    let y = self.y;
    self.y = self.inc(y);
  }
  fn jmp(&mut self, val: u16) { // jmp takes a u16
  	self.pc = val
  }
  fn jsr(&mut self, val: u16) {
    let pc = self.pc - 1;
    self.pushw(pc);
    self.pc = val
  }
  fn lda(&mut self, val: u8) {
    self.a = val;
    self.setzn(val);
  }
  fn ldx(&mut self, val: u8) {
    self.x = val;
    self.setzn(val);
  }
  fn ldy(&mut self, val: u8) {
    self.y = val;
    self.setzn(val);
  }
  fn lsr(&mut self, val: u8) -> u8 {
    let res = val >> 1;
    self.set_flag(CARRY_FLAG, val & 1 == 1);
    self.setzn(res);
    res
  }
  fn nop(&mut self, val: u8) { } // left intentionally blank
  fn ora(&mut self, val: u8) {
  	let res = self.a | val;
  	self.setzn(res);
  }
  fn pha(&mut self) {
    let a = self.a;
    self.pushb(a);
  }
  fn php(&mut self) {
    let flags = self.flags;
    self.pushb(flags);
  }
  fn pla(&mut self) {
  	self.a = self.popb()
  }
  fn plp(&mut self) {
  	self.flags = self.popb()
  }
  fn rol(&mut self, val: u8) -> u8 {
    let mut res = val << 1;
    if self.get_flag(CARRY_FLAG) {
    	res |= 1;
    }
    self.set_flag(CARRY_FLAG,res & 0x80 == 0x80);
    self.setzn(res);
    res
  }
  fn ror(&mut self, val: u8) -> u8 {
    let mut res = val >> 1;
    if self.get_flag(CARRY_FLAG) {
    	res |= 0x80;
    }
    self.set_flag(CARRY_FLAG,res & 0x01 == 0x01);
    self.setzn(res);
    res
  }
  fn rti(&mut self) {
    self.flags = self.popb();
    self.pc = self.popw();
  }
  fn rts(&mut self) {
  	self.pc = self.popw();
  }
  fn sbc(&mut self, val: u8) {
    let mut res = self.a - val;
    if self.get_flag(CARRY_FLAG) {
    	res -= 1;
    }
    self.set_flag(CARRY_FLAG, res & 0x100 == 0 );
    // don't know about the overflow flag
    let a = self.a;
    self.set_flag(OVERFLOW_FLAG, (a ^ res) & 0x80 != 0 && (a ^ val) & 0x80 == 0x80);
    self.a = res;
    self.setzn(res);
  }
  fn sec(&mut self) { self.set_flag(CARRY_FLAG, true) }
  fn sed(&mut self) { self.set_flag(DECIMAL_FLAG, true) }
  fn sei(&mut self) { self.set_flag(IRQ_FLAG, true) }
  fn sta(&mut self) -> u8 { self.a }
  fn stx(&mut self) -> u8 { self.x }
  fn sty(&mut self) -> u8 { self.y }
  fn tax(&mut self) {
    let a = self.a;
  	self.x = a;
  	self.setzn(a)
  }
  fn tay(&mut self) {
    let a = self.a;
  	self.y = a;
  	self.setzn(a)
  }
  fn tsx(&mut self) {
  	let val = self.popb();
  	self.x = val;
  	self.setzn(val);
  }
  fn txa(&mut self) {
  	let x = self.x;
  	self.a = x;
  	self.setzn(x);
  }
  fn txs(&mut self) {
  	let x = self.x;
  	self.pushb(x);
  	
  }
  fn tya(&mut self) {
  	let y = self.y;
  	self.a = y;
  }
  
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
        0xc9 => lim;  2,
        0xc5 => lz;  3,
        0xd5 => lzx; 4,
        0xcd => la;  4,
        0xdd => lax; 4,
        0xd9 => lay; 4,
        0xc1 => lix; 6,
        0xd1 => liy; 5],
      cpx; [
        0xe0 => lim; 2,
        0xe4 => lz; 3,
        0xec => la; 4],
      cpy; [
        0xc0 => lim; 2,
        0xc4 => lz; 3,
        0xcc => la; 4],
      eor; [
        0x49 => lim;  2,
        0x45 => lz;  3,
        0x55 => lzx; 4,
        0x4d => la;  4,
        0x5d => lax; 4,
        0x59 => lay; 4,
        0x41 => lix; 6,
        0x51 => liy; 5],
      lda; [
        0xa9 => lim;  2,
        0xa5 => lz;  3,
        0xb5 => lzx; 4,
        0xad => la;  4,
        0xbd => lax; 4,
        0xb9 => lay; 4,
        0xa1 => lix; 6,
        0xb1 => liy; 5],
      ldx; [
        0xa2 => lim;  2,
        0xa6 => lz;  3,
        0xb6 => lzy; 4,
        0xae => la;  4,
        0xbe => lay; 4],
      ldy; [
        0xa0 => lim;  2,
        0xa4 => lz;  3,
        0xb4 => lzx; 4,
        0xac => la;  4,
        0xbc => lax; 4],
      ora; [
        0x09 => lim;  2,
        0x05 => lz;  3,
        0x15 => lzx; 4,
        0x0d => la;  4,
        0x1d => lax; 4,
        0x19 => lay; 4,
        0x01 => lix; 6,
        0x11 => liy; 5],
      sbc; [
        0xe9 => lim;  2,
        0xe5 => lz;  3,
        0xf5 => lzx; 4,
        0xed => la;  4,
        0xfd => lax; 4,
        0xf9 => lay; 4,
        0xe1 => lix; 6,
        0xf1 => liy; 5]
    });

    // instructions that read and write
    match_read_write!(self, b, {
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
        0x7e => sax = lax; 7]
    });

    match_write!(self, b, {
      sta; [
        0x85 => sz;  3,
        0x95 => szx; 4,
        0x8d => sa;  4,
        0x9d => sax; 5,
        0x99 => say; 5,
        0x81 => six; 6,
        0x91 => siy; 6],
      stx; [
        0x86 => sz;  3,
        0x96 => szy; 4,
        0x8e => sa;  4],
      sty; [
        0x84 => sz;  3,
        0x94 => szx; 4,
        0x8c => sa;  4]
    });

    // all other functions
    match b {
      // jmp, jsr handle different types, so they are here
      0x4c => { println!("jmp"); let addr = self.pc_bump_loadw(); self.jmp(addr); self.cycles += 3}
      0x6c => { println!("jmp"); let addr = self.li(); self.jmp(addr); self.cycles += 3}
      0x20 => { println!("jsr"); let addr = self.pc_bump_loadw(); self.jsr(addr); self.cycles += 6}

      0x00 => { println!("brk"); self.brk(); self.cycles += 7}
      0x18 => { println!("clc"); self.clc(); self.cycles += 2}
      0xd8 => { println!("cld"); self.cld(); self.cycles += 2}
      0x58 => { println!("cli"); self.cli(); self.cycles += 2}
      0xb8 => { println!("clv"); self.clv(); self.cycles += 2}
      0xca => { println!("dex"); self.dex(); self.cycles += 2}
      0x88 => { println!("dey"); self.dey(); self.cycles += 2}
      0x38 => { println!("inx"); self.inx(); self.cycles += 2}
      0xc8 => { println!("iny"); self.iny(); self.cycles += 2}
      0x48 => { println!("pha"); self.pha(); self.cycles += 3}
      0x08 => { println!("php"); self.php(); self.cycles += 3}
      0x68 => { println!("pla"); self.pla(); self.cycles += 4}
      0x28 => { println!("plp"); self.plp(); self.cycles += 4}
      0x40 => { println!("rti"); self.rti(); self.cycles += 6}
      0x60 => { println!("rts"); self.rts(); self.cycles += 6}
      0x38 => { println!("sec"); self.sec(); self.cycles += 2}
      0xf8 => { println!("sed"); self.sed(); self.cycles += 2}
      0x78 => { println!("sei");self.sei(); self.cycles += 2}
      0xaa => { println!("tax"); self.tax(); self.cycles += 2}
      0xa8 => { println!("tay"); self.tay(); self.cycles += 2}
      0xba => { println!("tsx"); self.tsx(); self.cycles += 2}
      0x8a => { println!("sxa"); self.txa(); self.cycles += 2}
      0x9a => { println!("txs");self.txs(); self.cycles += 2}
      0x98 => { println!("tya"); self.tya(); self.cycles += 2}
      code => panic!("unknown opcode {}", code)
    }
  }
  
  pub fn reset(&mut self) {
  	self.pc = self.loadw(RESET_ADDRESS)
  }

  pub fn run(&mut self) {
  	loop {
  	  self.print_regs();
  	  let op = self.pc_bump_loadb();
      // each step of the cpu takes a certain number of cycles
      self.step(op);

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
    let pc = self.pc;
    let op = self.loadb(pc);
    let ca = if self.get_flag(CARRY_FLAG) {"U"} else {"-"};
    let ze = if self.get_flag(ZERO_FLAG) {"U"} else {"-"};
    let ir = if self.get_flag(IRQ_FLAG) {"U"} else {"-"};
    let de = if self.get_flag(DECIMAL_FLAG) {"U"} else {"-"};
    let br = if self.get_flag(BREAK_FLAG) {"U"} else {"-"};
    let ov = if self.get_flag(OVERFLOW_FLAG) {"U"} else {"-"};
    let ne = if self.get_flag(NEGATIVE_FLAG) {"U"} else {"-"};
  	println!("a: {} x: {} y: {} s: {} flags: {}{}{}{}{}{}{} pc: {} op: {}",
  	  self.a,
  	  self.x,
  	  self.y,
  	  self.s,
  	  ca,
  	  ze,
  	  ir,
  	  de,
  	  br,
  	  ov,
  	  ne,
  	  self.pc,
  	  op)
  }

  pub fn run_nmi(&mut self) {}
  pub fn run_irq(&mut self) {}
}

#[cfg(test)]
mod test {
  use super::*;
  use rom::Rom;
  use apu::Apu;
  use ppu::Ppu;
  use input::Input;
  use memory::Mem;
  use mapper;

  use std::cell::RefCell;
  use std::rc::Rc;

  macro_rules! check {
  ($this:ident, $flag:ident, $expected:ident, $msg:expr) => ( assert!(($this.flags & $flag == $flag) == $expected, $msg);)
  }
  macro_rules! carry {
  ($this:ident, $expected:ident) => (
  	check!(
  	  $this,
  	  CARRY_FLAG,
  	  $expected,
  	  if $expected {"carry was not set"}
  	     else {"carry was set"});
  )}
  macro_rules! overflow {
    ($this:ident, $expected:ident) => (
    check!(
      $this,
      OVERFLOW_FLAG,
      $expected,
      if $expected {"overflow was not set"}
         else {"overflow was set"}
    )
  )}
  macro_rules! negative {
    ($this:ident, $expected:ident) => (
    check!(
      $this,
      NEGATIVE_FLAG,
      $expected,
      if $expected {"negative was not set"}
         else {"negative was set"}
    )
  )}
  macro_rules! zero {
    ($this:ident, $expected:ident) => (
    check!(
      $this,
      ZERO_FLAG,
      $expected,
      if $expected {"zero was not set"}
         else {"zero was set"}
    )
  )}
  macro_rules! brk {
    ($this:ident, $expected:ident) => (
    check!(
      $this,
      BREAK_FLAG,
      $expected,
      if $expected {"break was not set"}
         else {"break was set"}
    )
  )}

  fn fake_cpu() -> Cpu {
    let rom = Rom::new_empty();
    let mapper = mapper::new_mapper(rom);
    let mapper = Rc::new(RefCell::new(mapper));
    let input = Input::new();
    let apu = Apu::new();
    let ppu = Ppu::new(mapper.clone());
    let memory = Mem::new(mapper, input, apu, ppu);
    Cpu::new(memory)
  }
  #[test]
  fn lac() {
    let cpu = &mut fake_cpu();
    cpu.a = 10;
    assert!(cpu.lac() == 10, "value was not loaded from accumulator");
  }
  #[test]
  fn lim() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.writeb(0, 123);
    let res = cpu.lim();
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    assert!(res == 123, "byte was not read correctly");
  }
  #[test]
  fn lz() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.writeb(0, 123);
    cpu.sz(234);
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    cpu.pc = 0;
    let res = cpu.lz();
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    assert!(res == 234, "byte was not read correctly {}", res)
  }
  #[test]
  fn lzx() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.writeb(0, 0x80);
    cpu.x = 0xff;
    cpu.szx(234);
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    cpu.pc = 0;
    let res = cpu.lzx();
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    assert!(res == 234, "byte was not read correctly {}", res);
  }
  #[test]
  fn lzy() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.writeb(0, 0x80);
    cpu.y = 0xff;
    cpu.szy(234);
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    cpu.pc = 0;
    let res = cpu.lzy();
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    assert!(res == 234, "byte was not read correctly {}", res);
  }
  #[test]
  fn lr() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.writeb(0, 0x80);
    let res = cpu.lr();
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    assert!(res == 0x80, "byte was not read correctly {}", res);
  }
  #[test]
  fn la() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.writew(0, 0xcafe);
    cpu.sa(234);
    assert!(cpu.pc == 2, "pc was not incremented correctly");
    cpu.pc = 0;
    let res = cpu.la();
    assert!(cpu.pc == 2, "pc was not incremented correctly");
    assert!(res == 234, "byte was not read correctly {}", res);
  }
  #[test]
  fn lax() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.x = 1;
    cpu.writew(0, 0xcafe);
    cpu.sax(234);
    assert!(cpu.pc == 2, "pc was not incremented correctly");
    cpu.pc = 0;
    let res = cpu.lax();
    assert!(cpu.pc == 2, "pc was not incremented correctly");
    assert!(res == 234, "byte was not read correctly {}", res);
  }
  #[test]
  fn lay() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.y = 1;
    cpu.writew(0, 0xcafe);
    cpu.say(234);
    assert!(cpu.pc == 2, "pc was not incremented correctly");
    cpu.pc = 0;
    let res = cpu.lay();
    assert!(cpu.pc == 2, "pc was not incremented correctly");
    assert!(res == 234, "byte was not read correctly {}", res);
  }
  #[test]
  fn li() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.writew(0, 0xcafe);
    let res = cpu.li();
    assert!(cpu.pc == 2, "pc was not incremented correctly");
    assert!(res == 0xcafe, "byte was not read correctly {}", res);
  }
  #[test]
  fn lix() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.x = 0xff;
    cpu.writeb(0, 0x77);
    cpu.writeb(0x76, 123);
    cpu.six(0xfe);
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    cpu.pc = 0;
    let res = cpu.lix();
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    assert!(res == 0xfe, "byte was not read correctly {}", res);
  }
  #[test]
  fn liy() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.y = 0xff;
    cpu.writeb(0, 0x77);
    cpu.writeb(0x77, 123);
    cpu.siy(0xfe);
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    cpu.pc = 0;
    let res = cpu.liy();
    assert!(cpu.pc == 1, "pc was not incremented correctly");
    assert!(res == 0xfe, "byte was not read correctly {}", res);
  }

  #[test]
  fn adc() {
  	let cpu = &mut fake_cpu();
  	cpu.adc(0);
  	assert!(cpu.a == 0, "adding zero works");
  	zero!(cpu, true);

    cpu.a = 0;
  	cpu.adc(1);
  	assert!(cpu.a == 1, "adding does not not work");
  	carry!(cpu, false);
  	overflow!(cpu, false);
  	negative!(cpu, false);

    cpu.a = 1;
  	cpu.adc(252);
  	assert!(cpu.a == 253, "adding a large number works");
  	negative!(cpu, true);

  	cpu.a = 1;
  	cpu.adc(0xff);
  	assert!(cpu.a == 0, "carrying over addition does not work");
  	carry!(cpu, true);
  	cpu.adc(0);
  	assert!(cpu.a == 1, "the acrried value was not added in correctly");

  	assert!(false, "overflow flag is not implemented");
  }
  #[test]
  fn and() {
    let cpu = &mut fake_cpu();
    cpu.and(1);
    assert!(cpu.a == 0, "bitwise comparision was sucessfull");
    negative!(cpu, false);
    zero!(cpu, true);

    cpu.a = 0xff;
    cpu.and(0xff);
    assert!(cpu.a == 0xff, "bitwise comparision was sucessfull");
    negative!(cpu, true);
    zero!(cpu, false);
  }
  #[test]
  fn asl() {
  	let cpu = &mut fake_cpu();
  	cpu.asl(0);
  	zero!(cpu, true);
  	assert!(cpu.asl(1) == 2, "left shift was unsucessfull");
  	zero!(cpu, false);
  	negative!(cpu, false);
  	let res = cpu.asl(0xff);
  	assert!(res == 0xfe, "left shift was unsucessful {}", res);
    carry!(cpu, true);
    negative!(cpu, true);
  }
  #[test]
  fn bcc() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.bcc(10);
    assert!(cpu.pc == 10, "should have branched");
    
    cpu.pc = 0xff;
    cpu.bcc(0xff); // 0xff is -1
    assert!(cpu.pc == 0xfe, "should have branched backwards {}", cpu.pc);

    cpu.set_flag(CARRY_FLAG, true);
    cpu.pc = 0;
    cpu.bcc(10);
    assert!(cpu.pc == 0, "should not have branched");
  }
  #[test]
  fn bcs() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.bcs(10);
    assert!(cpu.pc == 0, "should not have branched");

    cpu.set_flag(CARRY_FLAG, true);
    cpu.bcs(10);
    assert!(cpu.pc == 10, "should have branched");
  }
  #[test]
  fn beq() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.beq(10);
    assert!(cpu.pc == 0, "should not have branched");

    cpu.set_flag(ZERO_FLAG, true);
    cpu.beq(10);
    assert!(cpu.pc == 10, "should have branched");
  }
  #[test]
  fn bit() {
    let cpu = &mut fake_cpu();
    cpu.a = 0xff;
    cpu.bit(0);
    zero!(cpu, true);
    overflow!(cpu, false);
    negative!(cpu, false);

    cpu.bit(0xff);
    zero!(cpu, false);
    overflow!(cpu, true);
    negative!(cpu, true);

  }
  #[test]
  fn bmi() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.bmi(10);
    assert!(cpu.pc == 0, "should not have branched");

    cpu.set_flag(NEGATIVE_FLAG, true);
    cpu.bmi(10);
    assert!(cpu.pc == 10, "should have branched");
  }
  #[test]
  fn bne() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.bne(10);
    assert!(cpu.pc == 10, "should have branched");

    cpu.pc = 0;
    cpu.set_flag(ZERO_FLAG, true);
    cpu.bne(10);
    assert!(cpu.pc == 0, "should not have branched");
  }
  #[test]
  fn bpl() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.set_flag(NEGATIVE_FLAG, false);
    cpu.bpl(10);
    assert!(cpu.pc == 10, "should have branched");

    cpu.pc = 0;
    cpu.set_flag(NEGATIVE_FLAG, true);
    cpu.bpl(10);
    assert!(cpu.pc == 0, "should not have branched");
  }
  #[test]
  fn brk() {
    let cpu = &mut fake_cpu();
    cpu.writew(BRK_ADDRESS, 0xcafe);

    cpu.brk();
    assert!(cpu.pc == 0xcafe, "break address was not loaded correctly {}", cpu.pc);
    brk!(cpu, true);
    
  }
  #[test]
  fn bvc() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.bvc(10);
    assert!(cpu.pc == 10, "should have branched");

    cpu.pc = 0;
    cpu.set_flag(OVERFLOW_FLAG, true);
    cpu.bvc(10);
    assert!(cpu.pc == 0, "should not have branched");
  }
  #[test]
  fn bvs() {
    let cpu = &mut fake_cpu();
    cpu.pc = 0;
    cpu.bvs(10);
    assert!(cpu.pc == 0, "should not have branched");

    cpu.pc = 0;
    cpu.set_flag(OVERFLOW_FLAG, true);
    cpu.bvs(10);
    assert!(cpu.pc == 10, "should have branched");
  }
  #[test]
  fn clc() {
    let cpu = &mut fake_cpu();
    cpu.set_flag(CARRY_FLAG, true);
    cpu.clc();
    assert!(!cpu.get_flag(CARRY_FLAG), "should have been cleared");
  }
  #[test]
  fn cld() {
    let cpu = &mut fake_cpu();
    cpu.set_flag(DECIMAL_FLAG, true);
    cpu.cld();
    assert!(!cpu.get_flag(DECIMAL_FLAG), "should have been cleared");
  }
  #[test]
  fn cli() {
    let cpu = &mut fake_cpu();
    cpu.set_flag(IRQ_FLAG, true);
    cpu.cli();
    assert!(!cpu.get_flag(IRQ_FLAG), "should have been cleared");
  }
  #[test]
  fn clv() {
    let cpu = &mut fake_cpu();
    cpu.set_flag(OVERFLOW_FLAG, true);
    cpu.clv();
    assert!(!cpu.get_flag(OVERFLOW_FLAG), "should have been cleared");
  }
  #[test]
  fn _cmp() {
    let cpu = &mut fake_cpu();
    cpu._cmp(1,1);
    carry!(cpu, true);
    zero!(cpu, true);
    negative!(cpu, false);

    cpu._cmp(0xff, 0);
    negative!(cpu, true);
  }
  #[test]
  fn dec() {
    let cpu = &mut fake_cpu();
    cpu.dec(1);
    zero!(cpu, true);
    negative!(cpu, false);
    cpu.dec(0xff);
    zero!(cpu, false);
    negative!(cpu, true);
  }
  #[test]
  fn eor() {
    let cpu = &mut fake_cpu();
    cpu.a = 0;
    cpu.eor(0xff);
    negative!(cpu, true);
    zero!(cpu, false);

    cpu.eor(0);
    negative!(cpu, false);
    zero!(cpu, true);
  }
  #[test]
  fn inc() {
    let cpu = &mut fake_cpu();
    assert!(cpu.inc(1) == 2, "inc was incorrect");
    negative!(cpu, false);
    zero!(cpu, false);
    assert!(cpu.inc(0xfe) == 0xff, "inc was incorrect");
    negative!(cpu, true);
    zero!(cpu, false);
  }
  #[test]
  fn jmp() {
    let cpu = &mut fake_cpu();
    cpu.jmp(0xcafe);
    assert!(cpu.pc == 0xcafe, "jmp didn't move the pc");
  }
  #[test]
  fn jsr() {
    let cpu = &mut fake_cpu();
    cpu.pc = 10;
    cpu.jsr(0xcafe);
    assert!(cpu.pc == 0xcafe, "jmp didn't move the pc");
    cpu.s += 2;
    assert!(cpu.peekw() == 9, "pc was not pushed correctly {}", cpu.peekw());
  }
  #[test]
  fn lda() {
    let cpu = &mut fake_cpu();
    cpu.lda(10);
    assert!(cpu.a == 10, "a was not loaded correctly");
  }
  #[test]
  fn ldx() {
    let cpu = &mut fake_cpu();
    cpu.ldx(10);
    assert!(cpu.x == 10, "x was not loaded correctly");
  }
  #[test]
  fn ldy() {
    let cpu = &mut fake_cpu();
    cpu.ldy(10);
    assert!(cpu.y == 10, "y was not loaded correctly");
  }
  #[test]
  fn lsr() {
  	let cpu = &mut fake_cpu();
  	assert!(cpu.lsr(1) == 0, "right shift was unsucessfull");
  	zero!(cpu, true);
  	carry!(cpu, true);
    assert!(cpu.lsr(2) == 1, "right shift was unsucessfull");
    zero!(cpu, false);
    carry!(cpu, false);
  }
  #[test]
  fn ora() {
    let cpu = &mut fake_cpu();
    cpu.a = 0;
    cpu.ora(0);
    zero!(cpu, true);
    negative!(cpu, false);
    cpu.ora(0xff);
    zero!(cpu, false);
    negative!(cpu, true);
  }
  #[test]
  fn pha() {
    let cpu = &mut fake_cpu();
    cpu.a = 123;
    cpu.pha();
    cpu.s += 1;
  	assert!(cpu.peekb() == 123, "a was not pushed correctly {}", cpu.peekb());
  }
  #[test]
  fn php() {
    let cpu = &mut fake_cpu();
    cpu.flags = 123;
    cpu.php();
    cpu.s += 1;
  	assert!(cpu.peekb() == 123, "flags was not pushed correctly {}", cpu.peekb());
  }
  #[test]
  fn pla() {
    let cpu = &mut fake_cpu();
    cpu.a = 0;
    cpu.pushb(123);
    cpu.pla();
  	assert!(cpu.a == 123, "a was not pulled correctly {}", cpu.a);
  }
  #[test]
  fn plp() {
    let cpu = &mut fake_cpu();
    cpu.flags = 0;
    cpu.pushb(123);
    cpu.plp();
  	assert!(cpu.flags == 123, "flags was not pulled correctly {}", cpu.flags);
  }
  #[test]
  fn rol() {
  	let cpu = &mut fake_cpu();
  	assert!(cpu.rol(0xff) == 0xfe, "rotate was incorrect");
  	carry!(cpu, true);
  	zero!(cpu, false);
  	assert!(cpu.rol(0) == 1, "rotate didn't carry");
  }
  #[test]
  fn ror() {
  	let cpu = &mut fake_cpu();
  	assert!(cpu.ror(0xff) == 0x7f, "rotate was incorrect");
  	carry!(cpu, true);
  	zero!(cpu, false);
  	assert!(cpu.ror(0) == 0x80, "rotate didn't carry");
  }
  #[test]
  fn rti() {
  	let cpu = &mut fake_cpu();
  	cpu.pushw(0xcafe);
  	cpu.pushb(12);
  	cpu.rti();
  	assert!(cpu.pc == 0xcafe, "pc was pulled incorrectly {}", cpu.pc);
  	assert!(cpu.flags == 12, "flags was pulled incorrectly {}", cpu.flags);
  }
  #[test]
  fn rts() {
  	let cpu = &mut fake_cpu();
  	cpu.pushw(0xcafe);
  	cpu.rts();
  	assert!(cpu.pc == 0xcafe, "pc was pulled incorrectly {}", cpu.pc);
  }
  #[test]
  fn sbc() {
  	let cpu = &mut fake_cpu();
  	cpu.a = 1;
  	cpu.sbc(1);
  	zero!(cpu, true);

  	cpu.a = 0xff;
  	cpu.sbc(0);
  	negative!(cpu, true);
  	carry!(cpu, true);
  	assert!(false, "overflow flag is not implemented");
  }
  #[test]
  fn sec() {
    let cpu = &mut fake_cpu();
    cpu.set_flag(CARRY_FLAG, false);
    cpu.sec();
    assert!(cpu.get_flag(CARRY_FLAG), "should have been set");
  }
  #[test]
  fn sed() {
    let cpu = &mut fake_cpu();
    cpu.set_flag(DECIMAL_FLAG, false);
    cpu.sed();
    assert!(cpu.get_flag(DECIMAL_FLAG), "should have been set");
  }
  #[test]
  fn sei() {
    let cpu = &mut fake_cpu();
    cpu.set_flag(IRQ_FLAG, false);
    cpu.sei();
    assert!(cpu.get_flag(IRQ_FLAG), "should have been set");
  }
  #[test]
  fn sta() {}
  #[test]
  fn stx() {}
  #[test]
  fn sty() {}
  #[test]
  fn tax() {}
  #[test]
  fn tay() {}
  #[test]
  fn tsx() {}
  #[test]
  fn txa() {}
  #[test]
  fn txs() {}
  #[test]
  fn tya() {}
}