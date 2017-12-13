use std::io::{self, Read};
use std::fmt;

// the string constant NES\0xA1
const NES: [u8; 4] = [78, 69, 83, 26];

// possible error codes from loading invalid files
pub enum RomLoadError {
  // and invalid file format was used
  InvalidFormatError,
  // an io error occured when reading the file
  IoError(io::Error),
}

impl From<io::Error> for RomLoadError {
  fn from(error: io::Error) -> Self {
    RomLoadError::IoError(error)
  }
}

impl fmt::Debug for RomLoadError {
 fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
 	match self {
 		&RomLoadError::InvalidFormatError => write!(f, "Invalid file format"),
 		&RomLoadError::IoError(ref err) => write!(f, "{}", err),
 	}
 }
}


// The Rom holds all the data read from the .nes file
pub struct Rom {
  // header contains flag related to mirroring, and the legth of the different memory blocks
  header: Header,

  // prg_rom is the actual program to be run
  pub prg_rom: Vec<u8>,

  // chr_rom holds misc data used by the executable program, sprits etc
  pub chr_rom: Vec<u8>,
}

impl Rom {
  pub fn new_empty() -> Rom {
  	Rom{
  	  header: Header{
        nes: [0,0,0,0],
        prg_rom_size: 0,
        chr_rom_size: 0,
        flag6: 0,
        flag7: 0,
        prg_ram_size: 0,
        flag9: 0,
        flag10: 0,
        zero: [0,0,0,0,0],
      },
      prg_rom: vec![0; 16384],
      chr_rom: vec![0; 8192],
  	}
  }
  pub fn load(r: &mut Read) -> Result<Rom, RomLoadError> {
    match Header::new(r) {
      Ok(header) => {
	    // allocate vecotors of the right size
	    let mut prg = vec![0; header.prg_rom_size as usize * 16384];
	    let mut chr = vec![0; header.chr_rom_size as usize * 8192];
	    
	    // load the data into the vectors   			
	    try!(r.read_exact(&mut prg));
	    try!(r.read_exact(&mut chr));
	    
	    let rom = Rom{
	      header: header,
	      prg_rom: prg,
	      chr_rom: chr,
	    };
        Ok(rom)
      }
      Err(err) => Err(err),
    }
  }
  
  pub fn has_trainer(&self) -> bool {
  	false
  }

  pub fn mapper(&self) -> u8 {
  	((self.header.flag6 & 0xf0) >> 4) | (self.header.flag7 & 0xf0)
  }
}

impl fmt::Display for Rom {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(f, "rom -- prg_size: {} chr_size: {} ram_size: {} has_trainer: {} mapper: {}",
      self.header.prg_rom_size,
      self.header.chr_rom_size,
      self.header.prg_ram_size,
      self.has_trainer(),
      self.mapper())
  }
}

struct Header {
	nes: [u8; 4],
	prg_rom_size: u8,
	chr_rom_size: u8,
	flag6: u8,
	flag7: u8,
	prg_ram_size: u8,
	flag9: u8,
	flag10: u8,
	zero: [u8; 5],
}

impl Header {
  fn new(r: &mut Read) -> Result<Header, RomLoadError> {
    let mut bytes = [0u8; 16];
    try!(r.read_exact(&mut bytes));
    Ok(Header{
    	nes: [
    		bytes[0],
    		bytes[1],
    		bytes[2],
    		bytes[3],		
    	],
    	prg_rom_size: bytes[4],
    	chr_rom_size: bytes[5],
    	flag6: bytes[6],
    	flag7: bytes[7],
    	prg_ram_size: bytes[8],
    	flag9: bytes[9],
    	flag10: bytes[10],
    	zero: [0; 5],
    })		    
  }
}

