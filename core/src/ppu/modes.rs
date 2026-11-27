use crate::utils::Cycle;

const HBLANK_LEN: Cycle = Cycle::Clock(204);
const VBLANK_LEN: Cycle = Cycle::Clock(456);
const OAM_READ_LEN: Cycle = Cycle::Clock(80);
const VRAM_READ_LEN: Cycle = Cycle::Clock(172);

const VBLANK_LINE_START: u8 = 143;
const VBLANK_LINE_END: u8 = VBLANK_LINE_START + 10;

#[derive(PartialEq, Eq)]
pub enum LcdResults {
    NoAction,
    RenderFrame,
}

#[derive(PartialEq, Eq, Copy, Clone)]
pub enum LcdModeType {
    HBlank,
    VBlank,
    OAMReadMode,
    VRAMReadMode,
}

impl LcdModeType {
    pub fn get_idx(&self) -> u8 {
        match self {
            LcdModeType::HBlank => 0,
            LcdModeType::VBlank => 1,
            LcdModeType::OAMReadMode => 2,
            LcdModeType::VRAMReadMode => 3,
        }
    }
}

pub struct Lcd {
    mode: LcdModeType,
    cycles: Cycle,
    line: u8,
}

impl Lcd {
    pub fn new() -> Self {
        Self {
            mode: LcdModeType::HBlank,
            cycles: Cycle::Clock(0),
            line: 0,
        }
    }

    pub fn step(&mut self, cycles: Cycle) -> LcdResults {
        self.cycles += cycles;
        let mut result = LcdResults::NoAction;

        match self.mode {
            LcdModeType::HBlank => {
                if self.cycles >= HBLANK_LEN {
                    self.cycles -= HBLANK_LEN;
                    result = LcdResults::RenderFrame;
                } else {
                    self.mode = LcdModeType::OAMReadMode;
                }
            }
            LcdModeType::VBlank => {
                if self.cycles >= VBLANK_LEN {
                    self.cycles -= VBLANK_LEN;
                    self.line += 1;

                    if self.line > VBLANK_LINE_END {
                        self.mode = LcdModeType::OAMReadMode;
                        self.line = 0;
                    }
                }
            }
            LcdModeType::OAMReadMode => {
                if self.cycles >= OAM_READ_LEN {
                    self.cycles -= OAM_READ_LEN;
                    self.mode = LcdModeType::VRAMReadMode;
                }
            }
            LcdModeType::VRAMReadMode => {
                if self.cycles >= VRAM_READ_LEN {
                    self.cycles -= VRAM_READ_LEN;
                    self.mode = LcdModeType::HBlank;
                }
            }
        }

        result
    }

    pub fn get_line(&self) -> u8 {
        self.line
    }

    pub fn get_mode(&self) -> LcdModeType {
        self.mode
    }
}

impl Default for Lcd {
    fn default() -> Self {
        Self::new()
    }
}
