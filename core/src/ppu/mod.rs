pub mod modes;
mod tile;

use tile::Tile;

use crate::{
    ppu::modes::{Lcd, LcdModeType, LcdResults}, utils::{BitOp, Cycle, DISPLAY_BUFFER, Point, unpack_u8},
};

pub const VRAM_START: u16 = 0x8000;
pub const VRAM_STOP: u16 = 0x9FFF;

pub const LCD_REG_START: u16 = 0xFF40;
pub const LCD_REG_END: u16 = 0xFF4B;
const LCD_REG_SIZE: usize = (LCD_REG_END - LCD_REG_START + 1) as usize;

const TILE_SET_START: u16 = 0x8000;
const TILE_SET_STOP: u16 = 0x97FF;
const TILE_MAP_START: u16 = 0x9800;
const TILE_MAP_STOP: u16 = 0x9FFF;

const BYTES_PER_TILE: u16 = 16;
const NUM_TILES: usize = 384;
const TILE_MAP_SIZE: usize = (TILE_MAP_STOP - TILE_MAP_START + 1) as usize;

/// Address for LCD Controller Register
const LCDC_ADDR: u16 = 0xFF40;

// Bit flags for LCDC
const LCDC_LCD_ENABLED_BIT: u8 = 7;
const LCDC_WNDW_MAP_BIT: u8 = 6;
const LCDC_WNDW_ENABLED_BIT: u8 = 5;
const LCDC_BG_WNDW_TILE_BIT: u8 = 4;
const LCDC_BG_MAP_BIT: u8 = 3;
const LCDC_SPR_SIZE_BIT: u8 = 2;
const LCDC_SPR_ENABLED_BIT: u8 = 1;
const LCDC_BG_WNDW_ENABLED_BIT: u8 = 0;

/// Address for Y Coordinate Register
///
/// The register contains the Y position of the current scanline being rendered
const LY_ADDR: u16 = 0xFF44;
const LYC_ADDR: u16 = 0xFF45;

/// Address for LCD Controller Register
const STAT_ADDR: u16 = 0xFF41;

// Bit flags for STAT
const STAT_LY_LYC_IRQ_BIT: u8 = 6;
const STAT_OAM_IRQ_BIT: u8 = 5;
const STAT_VBLANK_IRQ_BIT: u8 = 4;
const STAT_HBLANK_IRQ_BIT: u8 = 3;
const STAT_LY_EQ_LYC_BIT: u8 = 2;

/// Address for Y position for Viewport
const SCY_ADDR: u16 = 0xFF42;
/// Address for X position for Viewport
const SCX_ADDR: u16 = 0xFF43;

/// Address for Y position for Window
const WY_ADDR: u16 = 0xFF4A;
/// Address for X position for Window
const WX_ADDR: u16 = 0xFF4B;

/// Address for Background Color Palette
const BGP_ADDR: u16 = 0xFF47;

/// Address for Object/Sprite Palette
const OBP0_ADDR: u16 = 0xFF48;
/// Address for Object/Sprite Palette
const OBP1_ADDR: u16 = 0xFF49;
pub struct PpuUpdateResult {
    pub lcd_result: LcdResults,
    pub irq: bool,
}

pub struct Ppu {
    mode: Lcd,
    tiles: [Tile; NUM_TILES],
    maps: [u8; TILE_MAP_SIZE],
    lcd_regs: [u8; LCD_REG_SIZE],
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            mode: Lcd::new(),
            tiles: [Tile::new(); NUM_TILES],
            maps: [0; TILE_MAP_SIZE],
            lcd_regs: [0; LCD_REG_SIZE],
        }
    }

    pub fn update(&mut self, cycles: Cycle) -> PpuUpdateResult {
        let old_mode = self.mode.get_mode();
        let old_line = self.mode.get_line();
        let lcd_result = self.mode.step(cycles);
        let mut stat = self.read_lcd_reg(STAT_ADDR);
        let mut irq = false;

        let scanline = self.mode.get_line();
        if old_line != scanline {
            let lyc = self.read_lcd_reg(LYC_ADDR);
            let lyc_eq = scanline == lyc;
            stat.set_bit_at(STAT_LY_EQ_LYC_BIT, lyc_eq);
            irq = lyc_eq && stat.get_bit_at(STAT_LY_LYC_IRQ_BIT);
            self.write_lcd_reg(LY_ADDR, scanline);
        }

        let mode = self.mode.get_mode();
        if old_mode != mode {
            match mode {
                LcdModeType::HBlank => irq |= stat.get_bit_at(STAT_HBLANK_IRQ_BIT),
                LcdModeType::VBlank => irq |= stat.get_bit_at(STAT_VBLANK_IRQ_BIT),
                LcdModeType::OAMReadMode => irq |= stat.get_bit_at(STAT_OAM_IRQ_BIT),
                _ => {}
            }
        }
        stat &= 0b1111_1100;
        stat |= mode.get_idx();
        self.write_lcd_reg(STAT_ADDR, stat);

        PpuUpdateResult { lcd_result, irq }
    }

    pub fn render(&self) -> [u8; DISPLAY_BUFFER] {
        let mut result = [0xFF; DISPLAY_BUFFER];
        
        if self.is_bg_layer_displayed() {
            self.render_bg(&mut result);
        }

        result
    }

    fn render_bg(&self, data: &mut [u8]) {
        todo!()
    }

    pub fn read_vram(&self, addr: u16) -> u8 {
        match addr {
            TILE_SET_START..=TILE_SET_STOP => {
                let relative_addr = addr - TILE_SET_START;
                let tile_idx = relative_addr / BYTES_PER_TILE;
                let offset = relative_addr % BYTES_PER_TILE;
                self.tiles[tile_idx as usize].read_u8(offset)
            }
            TILE_MAP_START..=TILE_MAP_STOP => {
                let relative_addr = addr - TILE_MAP_START;
                self.maps[relative_addr as usize]
            }
            _ => {
                unreachable!()
            }
        }
    }

    pub fn write_vram(&mut self, addr: u16, val: u8) {
        match addr {
            TILE_SET_START..=TILE_SET_STOP => {
                let relative_addr = addr - TILE_SET_START;
                let tile_idx = relative_addr / BYTES_PER_TILE;
                let offset = relative_addr % BYTES_PER_TILE;
                self.tiles[tile_idx as usize].write_u8(offset, val);
            }
            TILE_MAP_START..=TILE_MAP_STOP => {
                let relative_addr = addr - TILE_MAP_START;
                self.maps[relative_addr as usize] = val;
            }
            _ => {
                unreachable!()
            }
        }
    }

    pub fn read_lcd_reg(&self, addr: u16) -> u8 {
        let relative_addr = addr - LCD_REG_START;
        self.lcd_regs[relative_addr as usize]
    }

    pub fn write_lcd_reg(&mut self, addr: u16, val: u8) {
        let relative_addr = addr - LCD_REG_START;
        self.lcd_regs[relative_addr as usize] = val;
    }

    fn get_bg_palette(&self) -> [u8; 4] {
        unpack_u8(self.read_lcd_reg(BGP_ADDR))
    }

    /// Whether screen is on or off
    pub fn is_lcd_enabled(&self) -> bool {
        let lcdc = self.read_lcd_reg(LCDC_ADDR);
        lcdc.get_bit_at(LCDC_LCD_ENABLED_BIT)
    }

    /// Which tile map is in use for the Window Layer
    pub fn get_window_tile_map_index(&self) -> u8 {
        let lcdc = self.read_lcd_reg(LCDC_ADDR);
        if lcdc.get_bit_at(LCDC_WNDW_MAP_BIT) {
            1
        } else {
            0
        }
    }

    /// Whether the Window Layer is on or off
    pub fn is_window_layer_displayed(&self) -> bool {
        let lcdc = self.read_lcd_reg(LCDC_ADDR);
        // If the Background Layer is disabled, the Window Layer is not displayed as well
        lcdc.get_bit_at(LCDC_WNDW_ENABLED_BIT) && lcdc.get_bit_at(LCDC_WNDW_ENABLED_BIT)
    }

    /// Which tile set is in use
    ///
    /// When this is set to `1`, the first set of tile data is used (0x8000-0x8FFFF), and if `0` then
    /// the second is used instead (0x8800-0x97FF)
    pub fn get_bg_window_tile_set_index(&self) -> u8 {
        let lcdc = self.read_lcd_reg(LCDC_ADDR);
        if lcdc.get_bit_at(LCDC_BG_WNDW_TILE_BIT) {
            1
        } else {
            0
        }
    }

    /// Which tile map is in use for the Background Layer
    pub fn get_bg_tile_map_index(&self) -> u8 {
        let lcdc = self.read_lcd_reg(LCDC_ADDR);
        if lcdc.get_bit_at(LCDC_BG_MAP_BIT) {
            1
        } else {
            0
        }
    }

    /// Check if the sprite size setting is 8x16 or 8x8
    pub fn are_sprites_8x16(&self) -> bool {
        let lcdc = self.read_lcd_reg(LCDC_ADDR);
        lcdc.get_bit_at(LCDC_SPR_SIZE_BIT)
    }

    /// Whether the Sprite Layer is on or off
    pub fn is_sprite_layer_displayed(&self) -> bool {
        let lcdc = self.read_lcd_reg(LCDC_ADDR);
        lcdc.get_bit_at(LCDC_SPR_ENABLED_BIT)
    }

    /// Whether the Background/Window Layer is on or off
    pub fn is_bg_layer_displayed(&self) -> bool {
        let lcdc = self.read_lcd_reg(LCDC_ADDR);
        lcdc.get_bit_at(LCDC_BG_WNDW_ENABLED_BIT)
    }

    fn get_viewport_coords(&self) -> Point {
        let x = self.read_lcd_reg(SCX_ADDR);
        let y = self.read_lcd_reg(SCY_ADDR);
        Point::new(x, y)
    }

    fn get_window_coords(&self) -> Point {
        let x = self.read_lcd_reg(WX_ADDR);
        let y = self.read_lcd_reg(WY_ADDR);
        Point::new(x.saturating_sub(7), y)
    }

    fn get_sprite_palette(&self, idx: u8) -> [u8; 4] {
        match idx {
            0 => unpack_u8(self.read_lcd_reg(OBP0_ADDR)),
            1 => unpack_u8(self.read_lcd_reg(OBP1_ADDR)),
            _ =>  unreachable!()
        }
    }
}

impl Default for Ppu {
    fn default() -> Self {
        Self::new()
    }
}
