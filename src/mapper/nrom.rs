use rom::Rom;
use mapper::Mapper;

pub struct Nrom {
	rom: Rom,
	is_large: bool,
}

impl Nrom {
  pub fn new(rom: Rom) -> Self {
	let large = rom.prg_rom.len() > 16 * 1024;
    Nrom{
      rom: rom,
      is_large: large
    }
  }
}

// http://wiki.nesdev.com/w/index.php/NROM
impl Mapper for Nrom {
  fn prg_loadb(&mut self, addr: u16) -> u8 {
  	if addr < 0x8000 {
  	  0u8
  	} else if self.is_large {
		self.rom.prg_rom[addr as usize & 0x7fff]
  	} else {
  		self.rom.prg_rom[addr as usize & 0x3fff]
  	}
  }
  
  fn prg_writeb(&mut self, addr: u16, val: u8) {
    if cfg!(test) {
    	// allow writing to the prg if we are in a test
    	if self.is_large {
    	  self.rom.prg_rom[addr as usize & 0x7fff] = val
    	} else {
    	  self.rom.prg_rom[addr as usize & 0x3fff] = val
    	}
    }	
  }
  fn chr_loadb(&mut self, addr: u16) -> u8 {
  	self.rom.chr_rom[addr as usize]
  }
  fn chr_writeb(&mut self, addr: u16, val: u8) {}
}