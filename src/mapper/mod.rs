// listing out the files to be included in this module
mod nrom;

use rom;

pub trait Mapper {
  fn prg_loadb(&mut self, addr: u16) -> u8;
  fn prg_writeb(&mut self, addr: u16, val: u8);
  fn chr_loadb(&mut self, addr: u16) -> u8;
  fn chr_writeb(&mut self, addr: u16, val: u8);
}

pub fn new_mapper(rom: rom::Rom) -> Box<Mapper+Send> {
  match rom.mapper() {
    0 => Box::new(nrom::Nrom::new(rom)) as Box<Mapper+Send>,
    i => panic!("unknown mapper type {}", i)
  }
}