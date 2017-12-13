use memory::Memory;

pub struct Apu {

}

impl Apu {
  pub fn new() -> Apu {
    Apu{}
  }

  pub fn step(&mut self, cycles: u64) {
  	
  }
}

impl Memory for Apu {
  fn loadb(&mut self, addr: u16) -> u8 {
    0
  }
  fn writeb(&mut self, addr: u16, val: u8) {

  }
}