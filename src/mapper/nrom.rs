use rom::Rom;
use mapper::Mapper;

pub struct Nrom {
	rom: Rom,
}

impl Nrom {
  pub fn new(rom: Rom) -> Self {
    Nrom{
      rom: rom,
    }
  }
}

impl Mapper for Nrom {
  fn prg_loadb(&mut self, addr: u16) -> u8 {
  	0
  }
  fn prg_writeb(&mut self, addr: u16, val: u8) {}
  fn chr_loadb(&mut self, addr: u16) -> u8 {
  	0
  }
  fn chr_writeb(&mut self, addr: u16, val: u8) {}
}