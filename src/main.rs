// which files to compile and include in the project
mod memory;
mod rom;
mod ppu;
mod apu;
mod input;
mod cpu;
mod mapper;

use std::env;
use std::fs::File;

fn main() {
  let args: Vec<String> = env::args().collect();
  let file = &args[1];
  let cmd = args[2].as_ref();

  let mut cpu = load_rom(file);
  match cmd {
    "--run" => {
      cpu.reset();
      cpu.run()
    }
    "--info" => {}
    _ => panic!("unknown command {}", cmd)
  }
}

pub fn load_rom(file: &String) -> cpu::Cpu {
  println!("Reading {}", file);
  let mut f = File::open(file)
    .expect("File couldn't be opened");

  let rom = rom::Rom::load(&mut f)
    .expect("Unable to load file");
  println!("{}", rom);
  
  let input = input::Input::new();
  let apu = apu::Apu::new();
  let ppu = ppu::Ppu::new();
  let memory = memory::Mem::new(rom, input, apu, ppu);
  cpu::Cpu::new(memory)
}


