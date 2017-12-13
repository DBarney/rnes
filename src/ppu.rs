use memory::Memory;

pub struct Ppu {
  
}

pub enum PpuResult {
  Irq,
  Nmi,
  Nop
}

impl Ppu {
  pub fn new() -> Ppu{
  	Ppu{}
  }
  
  pub fn step(&mut self, cycles: u64) -> PpuResult {
  	PpuResult::Nop
  }

  pub fn draw_screen_if_needed(&mut self) {}
}

impl Memory for Ppu {
  fn loadb(&mut self, addr: u16) -> u8 {
    0
  }
  fn writeb(&mut self, addr: u16, val: u8) {

  }
}