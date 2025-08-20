use apu::Apu;
use ppu::Ppu;
use input::Input;
use mapper::Mapper;

use std::cell::RefCell;
use std::rc::Rc;

/*
Memory Layout:
0x10000 
        PRG_ROM upper bank
0x0c000 
        PRG_ROM lower bank
0x08000 
        SRAM
0x06000 
        Expansion ROM
0x04020 
        I/O Registers
0x04000 
        Mirrors 0x02000-0x02007
0x02008 
        I/O Registers
0x02000 
        Mirrors 0x00000-0x00800
0x00800 
        RAM
0x00200 
        Stack
0x00100
        Zero Page
0x00000
*/

pub trait Memory {
  // load/write byte vaules
  fn loadb(&mut self, addr: u16) -> u8;
  fn writeb(&mut self, addr: u16, val: u8);

  // load/write word values
  fn loadw(&mut self, addr: u16) -> u16 {
    self.loadb(addr) as u16 | (self.loadb(addr + 1) as u16) << 8
  }

  fn writew(&mut self, addr: u16, val: u16) {
    let low: u8 = (val & 0xff) as u8;
    let high: u8 = (val >> 8 & 0xff) as u8;
    self.writeb(addr, low);
    self.writeb(addr + 1, high);
    let res = self.loadw(addr);
    assert!(res == val, "wrong value was written {} {}", res, val)
  }
}

struct Ram {
	ram: [u8; 0x800],
}

/*
Zero Page refers to addresses in the range $0000-$00FF,
that is the first page in memory and is used by certain
addressing modes to allow quicker execution [4]. Memory
locations $0000-$07FF are mirrored three times at $0800-$1FFF.
This means that, for example, any data written to $0000
will also be written to $0800, $1000 and $1800.
*/
fn mirror(addr: u16) -> usize{
  // the &0x7ff does the mirroring for us
  addr as usize & 0x7ff
}
  
impl Memory for Ram {
  fn loadb(&mut self, addr: u16) -> u8 {
    self.ram[mirror(addr)]
  }
  fn writeb(&mut self, addr: u16, val: u8) {
    self.ram[mirror(addr)] = val
  }
}

pub struct Mem {
  ram: Ram,
  mapper: Rc<RefCell<Box<Mapper+Send>>>,
  input: Input,
  
  pub apu: Apu,
  pub ppu: Ppu,
}

impl Mem {
  pub fn new(mapper: Rc<RefCell<Box<Mapper+Send>>>, input: Input, apu: Apu, ppu: Ppu) -> Mem {
    Mem{
      ram: Ram{
      	ram: [0; 0x800],
      },
      mapper: mapper,
      input: input,
      apu: apu,
      ppu: ppu,
    }
  }
}
impl Memory for Mem {
  fn loadb(&mut self, addr: u16) -> u8 {
    if addr < 0x2000 {
      self.ram.loadb(addr)
    } else if addr < 0x4000 {
      self.ppu.loadb(addr)
    } else if addr < 0x4016 {
      self.input.loadb(addr)
    } else if addr < 0x4018 {
      self.apu.loadb(addr)
    } else if addr < 0x6000 {
      0
    } else {
      let mut mapper = self.mapper.borrow_mut();
      mapper.prg_loadb(addr)
    }
  }
  fn writeb(&mut self, addr: u16, val: u8) {
    if addr < 0x2000 {
      self.ram.writeb(addr, val)
    } else if addr < 0x4000 {
      self.ppu.writeb(addr, val)
    } else if addr < 0x4016 {
      self.input.writeb(addr, val)
    } else if addr < 0x4018 {
      self.apu.writeb(addr, val)
    } else if addr < 0x6000 {
	  // do nothing?
    } else {
      let mut mapper = self.mapper.borrow_mut();
      mapper.prg_writeb(addr, val)
    }
  }
}