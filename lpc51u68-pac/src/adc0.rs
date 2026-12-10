#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctrl: Ctrl,
    insel: Insel,
    seq_ctrl: [SeqCtrl; 2],
    seq_gdat: [SeqGdat; 2],
    _reserved4: [u8; 0x08],
    dat: [Dat; 12],
    thr0_low: Thr0Low,
    thr1_low: Thr1Low,
    thr0_high: Thr0High,
    thr1_high: Thr1High,
    chan_thrsel: ChanThrsel,
    inten: Inten,
    flags: Flags,
    startup: Startup,
    calib: Calib,
}
impl RegisterBlock {
    #[doc = "0x00 - ADC Control register. Contains the clock divide value, resolution selection, sampling time selection, and mode controls."]
    #[inline(always)]
    pub const fn ctrl(&self) -> &Ctrl {
        &self.ctrl
    }
    #[doc = "0x04 - Input Select. Allows selection of the temperature sensor as an alternate input to ADC channel 0."]
    #[inline(always)]
    pub const fn insel(&self) -> &Insel {
        &self.insel
    }
    #[doc = "0x08..0x10 - ADC Conversion Sequence-n control register: Controls triggering and channel selection for conversion sequence-n. Also specifies interrupt mode for sequence-n."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `SEQ_CTRLA` register.</div>"]
    #[inline(always)]
    pub const fn seq_ctrl(&self, n: usize) -> &SeqCtrl {
        &self.seq_ctrl[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x10 - ADC Conversion Sequence-n control register: Controls triggering and channel selection for conversion sequence-n. Also specifies interrupt mode for sequence-n."]
    #[inline(always)]
    pub fn seq_ctrl_iter(&self) -> impl Iterator<Item = &SeqCtrl> {
        self.seq_ctrl.iter()
    }
    #[doc = "0x08 - ADC Conversion Sequence-n control register: Controls triggering and channel selection for conversion sequence-n. Also specifies interrupt mode for sequence-n."]
    #[inline(always)]
    pub const fn seq_ctrla(&self) -> &SeqCtrl {
        self.seq_ctrl(0)
    }
    #[doc = "0x0c - ADC Conversion Sequence-n control register: Controls triggering and channel selection for conversion sequence-n. Also specifies interrupt mode for sequence-n."]
    #[inline(always)]
    pub const fn seq_ctrlb(&self) -> &SeqCtrl {
        self.seq_ctrl(1)
    }
    #[doc = "0x10..0x18 - ADC Sequence-n Global Data register. This register contains the result of the most recent ADC conversion performed under sequence-n."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `SEQ_GDATA` register.</div>"]
    #[inline(always)]
    pub const fn seq_gdat(&self, n: usize) -> &SeqGdat {
        &self.seq_gdat[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x18 - ADC Sequence-n Global Data register. This register contains the result of the most recent ADC conversion performed under sequence-n."]
    #[inline(always)]
    pub fn seq_gdat_iter(&self) -> impl Iterator<Item = &SeqGdat> {
        self.seq_gdat.iter()
    }
    #[doc = "0x10 - ADC Sequence-n Global Data register. This register contains the result of the most recent ADC conversion performed under sequence-n."]
    #[inline(always)]
    pub const fn seq_gdata(&self) -> &SeqGdat {
        self.seq_gdat(0)
    }
    #[doc = "0x14 - ADC Sequence-n Global Data register. This register contains the result of the most recent ADC conversion performed under sequence-n."]
    #[inline(always)]
    pub const fn seq_gdatb(&self) -> &SeqGdat {
        self.seq_gdat(1)
    }
    #[doc = "0x20..0x50 - ADC Channel 0 Data register. This register contains the result of the most recent conversion completed on channel 0."]
    #[inline(always)]
    pub const fn dat(&self, n: usize) -> &Dat {
        &self.dat[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x20..0x50 - ADC Channel 0 Data register. This register contains the result of the most recent conversion completed on channel 0."]
    #[inline(always)]
    pub fn dat_iter(&self) -> impl Iterator<Item = &Dat> {
        self.dat.iter()
    }
    #[doc = "0x50 - ADC Low Compare Threshold register 0: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 0."]
    #[inline(always)]
    pub const fn thr0_low(&self) -> &Thr0Low {
        &self.thr0_low
    }
    #[doc = "0x54 - ADC Low Compare Threshold register 1: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 1."]
    #[inline(always)]
    pub const fn thr1_low(&self) -> &Thr1Low {
        &self.thr1_low
    }
    #[doc = "0x58 - ADC High Compare Threshold register 0: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 0."]
    #[inline(always)]
    pub const fn thr0_high(&self) -> &Thr0High {
        &self.thr0_high
    }
    #[doc = "0x5c - ADC High Compare Threshold register 1: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 1."]
    #[inline(always)]
    pub const fn thr1_high(&self) -> &Thr1High {
        &self.thr1_high
    }
    #[doc = "0x60 - ADC Channel-Threshold Select register. Specifies which set of threshold compare registers are to be used for each channel"]
    #[inline(always)]
    pub const fn chan_thrsel(&self) -> &ChanThrsel {
        &self.chan_thrsel
    }
    #[doc = "0x64 - ADC Interrupt Enable register. This register contains enable bits that enable the sequence-A, sequence-B, threshold compare and data overrun interrupts to be generated."]
    #[inline(always)]
    pub const fn inten(&self) -> &Inten {
        &self.inten
    }
    #[doc = "0x68 - ADC Flags register. Contains the four interrupt/DMA trigger flags and the individual component overrun and threshold-compare flags. (The overrun bits replicate information stored in the result registers)."]
    #[inline(always)]
    pub const fn flags(&self) -> &Flags {
        &self.flags
    }
    #[doc = "0x6c - ADC Startup register."]
    #[inline(always)]
    pub const fn startup(&self) -> &Startup {
        &self.startup
    }
    #[doc = "0x70 - ADC Calibration register."]
    #[inline(always)]
    pub const fn calib(&self) -> &Calib {
        &self.calib
    }
}
#[doc = "CTRL (rw) register accessor: ADC Control register. Contains the clock divide value, resolution selection, sampling time selection, and mode controls.\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctrl`] module"]
#[doc(alias = "CTRL")]
pub type Ctrl = crate::Reg<ctrl::CtrlSpec>;
#[doc = "ADC Control register. Contains the clock divide value, resolution selection, sampling time selection, and mode controls."]
pub mod ctrl;
#[doc = "INSEL (rw) register accessor: Input Select. Allows selection of the temperature sensor as an alternate input to ADC channel 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`insel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`insel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@insel`] module"]
#[doc(alias = "INSEL")]
pub type Insel = crate::Reg<insel::InselSpec>;
#[doc = "Input Select. Allows selection of the temperature sensor as an alternate input to ADC channel 0."]
pub mod insel;
#[doc = "SEQ_CTRL (rw) register accessor: ADC Conversion Sequence-n control register: Controls triggering and channel selection for conversion sequence-n. Also specifies interrupt mode for sequence-n.\n\nYou can [`read`](crate::Reg::read) this register and get [`seq_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`seq_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@seq_ctrl`] module"]
#[doc(alias = "SEQ_CTRL")]
pub type SeqCtrl = crate::Reg<seq_ctrl::SeqCtrlSpec>;
#[doc = "ADC Conversion Sequence-n control register: Controls triggering and channel selection for conversion sequence-n. Also specifies interrupt mode for sequence-n."]
pub mod seq_ctrl;
#[doc = "SEQ_GDAT (r) register accessor: ADC Sequence-n Global Data register. This register contains the result of the most recent ADC conversion performed under sequence-n.\n\nYou can [`read`](crate::Reg::read) this register and get [`seq_gdat::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@seq_gdat`] module"]
#[doc(alias = "SEQ_GDAT")]
pub type SeqGdat = crate::Reg<seq_gdat::SeqGdatSpec>;
#[doc = "ADC Sequence-n Global Data register. This register contains the result of the most recent ADC conversion performed under sequence-n."]
pub mod seq_gdat;
#[doc = "DAT (r) register accessor: ADC Channel 0 Data register. This register contains the result of the most recent conversion completed on channel 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`dat::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dat`] module"]
#[doc(alias = "DAT")]
pub type Dat = crate::Reg<dat::DatSpec>;
#[doc = "ADC Channel 0 Data register. This register contains the result of the most recent conversion completed on channel 0."]
pub mod dat;
#[doc = "THR0_LOW (rw) register accessor: ADC Low Compare Threshold register 0: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`thr0_low::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thr0_low::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@thr0_low`] module"]
#[doc(alias = "THR0_LOW")]
pub type Thr0Low = crate::Reg<thr0_low::Thr0LowSpec>;
#[doc = "ADC Low Compare Threshold register 0: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 0."]
pub mod thr0_low;
#[doc = "THR1_LOW (rw) register accessor: ADC Low Compare Threshold register 1: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 1.\n\nYou can [`read`](crate::Reg::read) this register and get [`thr1_low::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thr1_low::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@thr1_low`] module"]
#[doc(alias = "THR1_LOW")]
pub type Thr1Low = crate::Reg<thr1_low::Thr1LowSpec>;
#[doc = "ADC Low Compare Threshold register 1: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 1."]
pub mod thr1_low;
#[doc = "THR0_HIGH (rw) register accessor: ADC High Compare Threshold register 0: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`thr0_high::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thr0_high::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@thr0_high`] module"]
#[doc(alias = "THR0_HIGH")]
pub type Thr0High = crate::Reg<thr0_high::Thr0HighSpec>;
#[doc = "ADC High Compare Threshold register 0: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 0."]
pub mod thr0_high;
#[doc = "THR1_HIGH (rw) register accessor: ADC High Compare Threshold register 1: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 1.\n\nYou can [`read`](crate::Reg::read) this register and get [`thr1_high::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thr1_high::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@thr1_high`] module"]
#[doc(alias = "THR1_HIGH")]
pub type Thr1High = crate::Reg<thr1_high::Thr1HighSpec>;
#[doc = "ADC High Compare Threshold register 1: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 1."]
pub mod thr1_high;
#[doc = "CHAN_THRSEL (rw) register accessor: ADC Channel-Threshold Select register. Specifies which set of threshold compare registers are to be used for each channel\n\nYou can [`read`](crate::Reg::read) this register and get [`chan_thrsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chan_thrsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@chan_thrsel`] module"]
#[doc(alias = "CHAN_THRSEL")]
pub type ChanThrsel = crate::Reg<chan_thrsel::ChanThrselSpec>;
#[doc = "ADC Channel-Threshold Select register. Specifies which set of threshold compare registers are to be used for each channel"]
pub mod chan_thrsel;
#[doc = "INTEN (rw) register accessor: ADC Interrupt Enable register. This register contains enable bits that enable the sequence-A, sequence-B, threshold compare and data overrun interrupts to be generated.\n\nYou can [`read`](crate::Reg::read) this register and get [`inten::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inten::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inten`] module"]
#[doc(alias = "INTEN")]
pub type Inten = crate::Reg<inten::IntenSpec>;
#[doc = "ADC Interrupt Enable register. This register contains enable bits that enable the sequence-A, sequence-B, threshold compare and data overrun interrupts to be generated."]
pub mod inten;
#[doc = "FLAGS (rw) register accessor: ADC Flags register. Contains the four interrupt/DMA trigger flags and the individual component overrun and threshold-compare flags. (The overrun bits replicate information stored in the result registers).\n\nYou can [`read`](crate::Reg::read) this register and get [`flags::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flags::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flags`] module"]
#[doc(alias = "FLAGS")]
pub type Flags = crate::Reg<flags::FlagsSpec>;
#[doc = "ADC Flags register. Contains the four interrupt/DMA trigger flags and the individual component overrun and threshold-compare flags. (The overrun bits replicate information stored in the result registers)."]
pub mod flags;
#[doc = "STARTUP (rw) register accessor: ADC Startup register.\n\nYou can [`read`](crate::Reg::read) this register and get [`startup::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`startup::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@startup`] module"]
#[doc(alias = "STARTUP")]
pub type Startup = crate::Reg<startup::StartupSpec>;
#[doc = "ADC Startup register."]
pub mod startup;
#[doc = "CALIB (rw) register accessor: ADC Calibration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`calib::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`calib::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@calib`] module"]
#[doc(alias = "CALIB")]
pub type Calib = crate::Reg<calib::CalibSpec>;
#[doc = "ADC Calibration register."]
pub mod calib;
