#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Interrupt {
    VBlank = 0x01,
    LCDC = 0x02,
    Timer = 0x04,
    Serial = 0x08,
    JoyPad = 0x10,
}

#[repr(transparent)]
#[derive(Clone, Copy, Default)]
pub struct InterruptFlags(u8);

impl InterruptFlags {
    const VALID: u8 = 0b0001_1111;

    #[allow(dead_code, reason = "used by tests and direct register initialization")]
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    #[allow(dead_code, reason = "used by tests and raw register access")]
    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn contains(self, interrupt: Interrupt) -> bool {
        self.0 & interrupt as u8 != 0
    }

    pub fn insert(&mut self, interrupt: Interrupt) {
        self.0 |= interrupt as u8;
    }

    pub fn remove(&mut self, interrupt: Interrupt) {
        self.0 &= !(interrupt as u8);
    }

    pub fn write(&mut self, bits: u8) {
        self.0 = bits & Self::VALID;
    }
}

#[repr(u8)]
#[allow(dead_code)]
pub enum Joypad {
    Both = 0x00,
    Buttons = 0x10,
    Directional = 0x20,
    None = 0x30,
}

impl From<u8> for Joypad {
    fn from(value: u8) -> Self {
        match value & 0x30 {
            0x00 => Joypad::Both,
            0x10 => Joypad::Buttons,
            0x20 => Joypad::Directional,
            0x30 => Joypad::None,
            _ => unreachable!(),
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Default)]
pub struct TimerControl(u8);

impl TimerControl {
    const CLOCK_SELECT: u8 = 0b11;
    const ENABLE: u8 = 1 << 2;
    const VALID: u8 = Self::ENABLE | Self::CLOCK_SELECT;

    #[allow(dead_code, reason = "used by tests and direct register initialization")]
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub fn write(&mut self, bits: u8) {
        self.0 = bits & Self::VALID;
    }

    pub const fn enabled(self) -> bool {
        self.0 & Self::ENABLE != 0
    }

    pub const fn period_cycles(self) -> u16 {
        match self.0 & Self::CLOCK_SELECT {
            0 => 1024,
            1 => 16,
            2 => 64,
            3 => 256,
            _ => unreachable!(),
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Default)]
pub struct DMGPalette(u8);

impl DMGPalette {
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    pub const fn map_color(self, color_index: u8) -> u8 {
        (self.0 >> ((color_index & 0b11) * 2)) & 0b11
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Default)]
pub struct LCDControl(u8);

impl LCDControl {
    const BG_AND_WINDOW_ENABLE_PRIORITY: u8 = 1 << 0;
    const OBJ_ENABLE: u8 = 1 << 1;
    const OBJ_DOUBLE_HEIGHT: u8 = 1 << 2;
    const BG_TILE_MAP: u8 = 1 << 3;
    const BG_AND_WINDOW_TILE_DATA_AREA: u8 = 1 << 4;
    const WINDOW_ENABLE: u8 = 1 << 5;
    const WINDOW_TILE_MAP_DATA_AREA: u8 = 1 << 6;
    const LCD_PPU_ENABLE: u8 = 1 << 7;

    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    #[expect(dead_code, reason = "raw register access is useful for diagnostics and serialization")]
    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn bg_and_window_enable_priority(self) -> bool {
        self.0 & Self::BG_AND_WINDOW_ENABLE_PRIORITY != 0
    }

    pub const fn obj_enable(self) -> bool {
        self.0 & Self::OBJ_ENABLE != 0
    }

    pub const fn obj_double_height(self) -> bool {
        self.0 & Self::OBJ_DOUBLE_HEIGHT != 0
    }

    pub const fn bg_tile_map(self) -> bool {
        self.0 & Self::BG_TILE_MAP != 0
    }

    pub const fn bg_and_window_tile_data_area(self) -> bool {
        self.0 & Self::BG_AND_WINDOW_TILE_DATA_AREA != 0
    }

    pub const fn window_enable(self) -> bool {
        self.0 & Self::WINDOW_ENABLE != 0
    }

    pub const fn window_tile_map_data_area(self) -> bool {
        self.0 & Self::WINDOW_TILE_MAP_DATA_AREA != 0
    }

    pub const fn lcd_ppu_enable(self) -> bool {
        self.0 & Self::LCD_PPU_ENABLE != 0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum PPUMode {
    HBlank = 0,
    VBlank = 1,
    OAMScan = 2,
    Drawing = 3,
}

#[repr(transparent)]
#[derive(Clone, Copy, Default)]
pub struct LCDStatus(u8);

impl LCDStatus {
    const PPU_MODE: u8 = 0b11;
    const INTERRUPT_SELECT: u8 = 0b0111_1000;

    pub const fn bits(self) -> u8 {
        self.0
    }

    #[allow(dead_code, reason = "used by tests and planned STAT mode ownership")]
    pub fn ppu_mode(self) -> PPUMode {
        match self.0 & Self::PPU_MODE {
            0 => PPUMode::HBlank,
            1 => PPUMode::VBlank,
            2 => PPUMode::OAMScan,
            3 => PPUMode::Drawing,
            _ => unreachable!(),
        }
    }

    pub fn set_ppu_mode(&mut self, mode: PPUMode) {
        self.0 = (self.0 & !Self::PPU_MODE) | mode as u8;
    }

    pub fn write(&mut self, value: u8) {
        self.0 = (self.0 & !Self::INTERRUPT_SELECT) | (value & Self::INTERRUPT_SELECT);
    }

    /// Whether any selected STAT interrupt source is currently active.
    pub fn interrupt_active(self) -> bool {
        const LYC_EQUAL: u8 = 1 << 2;
        const LYC_SELECT: u8 = 1 << 6;
        let mode_select = match self.ppu_mode() {
            PPUMode::HBlank => 1 << 3,
            PPUMode::VBlank => 1 << 4,
            PPUMode::OAMScan => 1 << 5,
            PPUMode::Drawing => 0,
        };
        self.0 & mode_select != 0 || (self.0 & LYC_EQUAL != 0 && self.0 & LYC_SELECT != 0)
    }

    pub fn set_lyc_equal(&mut self, equal: bool) {
        const LYC_EQUAL: u8 = 1 << 2;
        if equal {
            self.0 |= LYC_EQUAL;
        } else {
            self.0 &= !LYC_EQUAL;
        }
    }
}

/// Memory-mapped registers spanning $FE00-$FFFF.
#[repr(C)]
pub struct IORegisters {
    /// $FE00-$FE9F
    pub sprites: [u8; 160],
    _prohibited: [u8; 96],
    /// $FF00
    pub joypad: u8,
    /// $FF01
    pub serial_transfer_data: u8,
    pub serial_transfer_control: u8,
    _padding0: u8,
    /// $FF04
    pub timer_divider: u8,
    /// $FF05
    pub timer_tima: u8,
    /// $FF06
    pub timer_tma: u8,
    /// $FF07
    pub timer_tac: TimerControl,
    _padding1: [u8; 7],
    /// $FF0F
    pub interrupts: InterruptFlags,
    /// $FF10-$FF25
    pub audio: [u8; 22],
    _padding2: [u8; 10],
    /// $FF30-$FF3F
    pub wave_pattern: [u8; 16],
    /// $FF40
    pub lcd_control: LCDControl,
    /// $FF41
    pub lcd_stat: LCDStatus,
    /// $FF42
    pub lcd_scy: u8,
    /// $FF43
    pub lcd_scx: u8,
    /// $FF44
    pub lcd_y: u8,
    /// $FF45
    pub lcd_yc: u8,
    /// $FF46
    pub oam_dma_source_address: u8,
    /// $FF47
    pub bg_palette_data: DMGPalette,
    /// $FF48
    pub object_palette_0: DMGPalette,
    /// $FF49
    pub object_palette_1: DMGPalette,
    /// $FF4A
    pub wy: u8,
    /// $FF4B
    pub wx: u8,
    _padding3: [u8; 3],
    /// $FF4F
    pub vram_bank_select: u8,
    /// $FF50
    pub bootrom_disable: u8,
    /// $FF51-$FF55
    pub vram_dma: [u8; 5],
    _padding4: [u8; 18],
    /// $FF68-$FF6B
    pub bg_object_pallets: [u8; 4],
    _padding5: [u8; 4],
    /// $FF70
    pub wram_bank_select: u8,
    _padding6: [u8; 15],
    /// $FF80-$FFFE
    pub hram: [u8; 0x7f],
    /// $FFFF
    pub interrupt_enable: InterruptFlags,
}

#[cfg(test)]
mod tests {
    use super::{
        DMGPalette, IORegisters, Interrupt, InterruptFlags, LCDControl, LCDStatus, PPUMode,
        TimerControl,
    };

    #[test]
    fn register_types_preserve_byte_layout() {
        assert_eq!(std::mem::size_of::<LCDControl>(), 1);
        assert_eq!(std::mem::align_of::<LCDControl>(), 1);
        assert_eq!(std::mem::size_of::<LCDStatus>(), 1);
        assert_eq!(std::mem::align_of::<LCDStatus>(), 1);
        assert_eq!(std::mem::size_of::<TimerControl>(), 1);
        assert_eq!(std::mem::align_of::<TimerControl>(), 1);
        assert_eq!(std::mem::size_of::<DMGPalette>(), 1);
        assert_eq!(std::mem::align_of::<DMGPalette>(), 1);
        assert_eq!(std::mem::size_of::<InterruptFlags>(), 1);
        assert_eq!(std::mem::align_of::<InterruptFlags>(), 1);
        assert_eq!(std::mem::size_of::<IORegisters>(), 0x200);
        assert_eq!(std::mem::align_of::<IORegisters>(), 1);
        assert_eq!(std::mem::offset_of!(IORegisters, lcd_control), 0x140);
        assert_eq!(std::mem::offset_of!(IORegisters, lcd_stat), 0x141);
        assert_eq!(std::mem::offset_of!(IORegisters, lcd_scy), 0x142);
        assert_eq!(std::mem::offset_of!(IORegisters, lcd_scx), 0x143);
        assert_eq!(std::mem::offset_of!(IORegisters, timer_tac), 0x107);
        assert_eq!(std::mem::offset_of!(IORegisters, wy), 0x14a);
        assert_eq!(std::mem::offset_of!(IORegisters, wx), 0x14b);
        assert_eq!(std::mem::offset_of!(IORegisters, bg_palette_data), 0x147);
        assert_eq!(std::mem::offset_of!(IORegisters, object_palette_0), 0x148);
        assert_eq!(std::mem::offset_of!(IORegisters, object_palette_1), 0x149);
    }

    #[test]
    fn lcd_control_exposes_named_bits() {
        let control = LCDControl::from_bits(0b1000_0110);

        assert!(control.obj_enable());
        assert!(control.obj_double_height());
        assert!(!control.window_enable());
        assert!(control.lcd_ppu_enable());
    }

    #[test]
    fn lcd_status_updates_mode_without_changing_other_bits() {
        let mut status = LCDStatus(0b1111_1100);

        status.set_ppu_mode(PPUMode::Drawing);

        assert_eq!(status.bits(), 0b1111_1111);
        assert_eq!(status.ppu_mode(), PPUMode::Drawing);
    }

    #[test]
    fn timer_control_exposes_enable_and_clock_period() {
        assert!(!TimerControl::from_bits(0).enabled());

        for (select, period) in [(0, 1024), (1, 16), (2, 64), (3, 256)].iter().copied() {
            let control = TimerControl::from_bits((1 << 2) | select);

            assert!(control.enabled());
            assert_eq!(control.period_cycles(), period);
        }
    }

    #[test]
    fn dmg_palette_maps_each_color_pair() {
        let palette = DMGPalette::from_bits(0b00_01_10_11);

        assert_eq!(palette.map_color(0), 3);
        assert_eq!(palette.map_color(1), 2);
        assert_eq!(palette.map_color(2), 1);
        assert_eq!(palette.map_color(3), 0);
    }

    #[test]
    fn interrupt_flags_track_named_sources() {
        let mut flags = InterruptFlags::from_bits(0);

        flags.insert(Interrupt::Timer);
        assert!(flags.contains(Interrupt::Timer));
        assert_eq!(flags.bits(), Interrupt::Timer as u8);

        flags.remove(Interrupt::Timer);
        assert!(!flags.contains(Interrupt::Timer));
    }
}
