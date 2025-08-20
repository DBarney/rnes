extern crate sdl2;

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
use sdl2::pixels::Color;

use std::cell::RefCell;
use std::rc::Rc;

fn main() {
  let sdl_context = sdl2::init().unwrap();
  let video_subsystem = sdl_context.video().unwrap();
 
  let window = video_subsystem.window("rnes", 256, 240)
    .position_centered()
    .build()
    .unwrap();
  let mut canvas = window.into_canvas().build().unwrap();
   
  canvas.set_draw_color(Color::RGB(0, 255, 255));
  canvas.clear();
  canvas.present();
  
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

  let mapper = mapper::new_mapper(rom);
  let mapper = Rc::new(RefCell::new(mapper));
  let input = input::Input::new();
  let apu = apu::Apu::new();
  let ppu = ppu::Ppu::new(mapper.clone());
  let memory = memory::Mem::new(mapper, input, apu, ppu);
  cpu::Cpu::new(memory)
}


