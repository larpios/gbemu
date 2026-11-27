use crate::utils::BitOp;

#[derive(Copy, Clone)]
pub struct Tile {
    pixels: [[u8; 8]; 8],
}

impl Tile {
    pub fn new() -> Self {
        Self {
            pixels: [[0; 8]; 8],
        }
    }

    pub fn read_u8(&self, offset: u16) -> u8 {
        if offset > 15 {
            panic!("Offset too large to fit in this tile");
        }
        let row = (offset / 2) as usize;
        let bit = (offset % 2) as u8;
        let mut ret = 0;
        for i in 0..8 {
            ret <<= 1;
            ret |= if self.pixels[row][i].get_bit_at(bit) {
                1
            } else {
                0
            };
        }
        ret
    }

    pub fn write_u8(&mut self, offset: u16, val: u8) {
        if offset > 15 {
            panic!("Offset too large to fit in this tile");
        }
        let row = (offset / 2) as usize;
        let bit = (offset % 2) as u8;
        for i in 0..8 {
            self.pixels[row][7 - i].set_bit_at(bit, val.get_bit_at(i as u8));
        }
    }
}
