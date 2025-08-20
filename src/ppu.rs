use mapper::Mapper;
use memory::Memory;

use std::cell::RefCell;
use std::rc::Rc;

const SCREEN_WIDTH: u16 = 256;
const SCREEN_HEIGHT: u16 = 240;

const CYCLES_PER_SCANLINE: u64 = 114;
const VBLANK_SCANLINE: u16 = 241;
const LAST_SCANLINE: u16 = 261;

const STATUS_VBLANK: u8 = 0x80;

#[derive(Copy, Clone)]
struct sprite {
	x: u8,
	y: u8,
	tile_index: u8,
	attrs: u8,
}

struct Vram {
	rom: Rc<RefCell<Box<Mapper+Send>>>,
	nametables: [u8; 0x800],
	pallete: [u8; 0x20],
}

impl Memory for Vram {
  fn loadb(&mut self, addr: u16) -> u8 {
    0
  }
  fn writeb(&mut self, addr: u16, val: u8) {
    if addr < 0x2000 {
    	let mut rom = self.rom.borrow_mut();
    	rom.chr_writeb(addr, val)
    } else if addr < 0x3f00 {
    	self.nametables[(addr & 0x7ff) as usize] = val
    } else if addr < 0x4000 {
    	self.pallete[(addr & 0x1f) as usize] = val
    	// TODO mirror sprite background color?
    }
  }
}
pub struct Ppu {
  cycles: u64,
  status: u8,
  control: u8,
  scroll: u8,
  address: u8,
  mask: u8,
  scanline: u16,

  vram: Vram,
  sprites: [sprite; 64],
}

pub enum PpuResult {
  Irq,
  Nmi,
  Nop
}

impl Ppu {
  pub fn new(memory: Rc<RefCell<Box<Mapper+Send>>>) -> Ppu {
  	Ppu{
  	  cycles: 0,
  	  status: 0,
  	  control: 0,
  	  mask: 0,
  	  scroll: 0,
  	  address: 0,
  	  scanline: 0,
  	  vram: Vram {
  	    rom: memory,
  	    nametables: [0; 0x800],
  	    pallete: [0; 0x20],
  	  },
  	  sprites: [sprite{
  	  	x: 0,
  	  	y: 0,
  	  	tile_index: 0,
  	  	attrs: 0,
  	  }; 64],
  	}
  }

  fn set_status(&mut self, flag: u8, is_set: bool) {
  	if is_set {
  		self.status |= flag;
  	} else {
  		self.status &= !flag;
  	}
  }
  
  pub fn step(&mut self, run_until: u64) -> PpuResult {
	// occationally a cpu instruction might take more then one scanline??
    loop {
      let next_scanline = self.cycles + CYCLES_PER_SCANLINE;
      println!("ppu step {} {}", next_scanline, run_until);
      
      // haven't processed enough to render a scan line
      if next_scanline > run_until {
      	break
      }
      
      self.scanline += 1;
      println!("SCANLINE!!!! {}", self.scanline);

      match self.scanline {
        VBLANK_SCANLINE => {
          //panic!("start vblank");
          self.set_status(STATUS_VBLANK, true);
        }
        LAST_SCANLINE => {
          self.set_status(STATUS_VBLANK, false);
          self.scanline = 0;
          //panic!("complete screen {}", LAST_SCANLINE)
        }
        a if a < SCREEN_HEIGHT => {
          self.draw_scanline();
        }
        a if a > VBLANK_SCANLINE => { println!("vblank") }
        _ => { }
      }
      
      
      self.cycles += CYCLES_PER_SCANLINE;
    }
  	PpuResult::Nop
  }

  fn draw_scanline(&mut self) {
  	panic!("drawing scanline")
  }

  pub fn draw_screen_if_needed(&mut self) {}
}

impl Memory for Ppu {
  fn loadb(&mut self, addr: u16) -> u8 {
    match addr & 0x0007 {
      0x00 => { self.control }
      0x01 => { self.mask }
      0x02 => { let res = self.status; self.set_status(STATUS_VBLANK, false); res }
      0x03 => { panic!("OAMADDR") }
      0x04 => { panic!("OAMDATA") }
      0x05 => { 0 }
      0x06 => { 0 }
      0x07 => { panic!("PPUDATA") }
      _ => { panic!("can't happen") }
    }
  }
  fn writeb(&mut self, addr: u16, val: u8) {
    match addr & 0x0007 {
      0x00 => { self.control = val }
      0x01 => { self.mask = val }
      0x02 => { panic!("PPUSTATUS") }
      0x03 => { panic!("OAMADDR") }
      0x04 => { panic!("OAMDATA") }
      0x05 => { self.scroll = val } //TODO: fix this to support the correct values
      0x06 => { self.address = val } //TODO: fix this to support the correct values
      0x07 => { self.vram.writeb(addr, val) }
      _ => { panic!("can't happen") }
    }
  }
}

#[cfg(test)]
mod test {
	#[test]
	fn ppu() {}
}