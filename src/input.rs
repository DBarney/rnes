use memory::Memory;

pub struct Input{
	
}

impl Input {
  pub fn new() -> Input {
  	Input{}
  }
}

impl Memory for Input {
  fn loadb(&mut self, addr: u16) -> u8 {
    0
  }
  fn writeb(&mut self, addr: u16, val: u8) {

  }
}