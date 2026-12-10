#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x10],
    ahbmatprio: Ahbmatprio,
    _reserved1: [u8; 0x2c],
    systckcal: Systckcal,
    _reserved2: [u8; 0x04],
    nmisrc: Nmisrc,
    asyncapbctrl: Asyncapbctrl,
    _reserved4: [u8; 0x70],
    pioporcap: [Pioporcap; 2],
    _reserved5: [u8; 0x08],
    piorescap: [Piorescap; 2],
    _reserved6: [u8; 0x28],
    presetctrl0: Presetctrl0,
    presetctrl1: Presetctrl1,
    _reserved8: [u8; 0x18],
    presetctrlset: [Presetctrlset; 2],
    _reserved9: [u8; 0x18],
    presetctrlclr: [Presetctrlclr; 2],
    _reserved10: [u8; 0xa8],
    sysrststat: Sysrststat,
    _reserved11: [u8; 0x0c],
    ahbclkctrl0: Ahbclkctrl0,
    ahbclkctrl1: Ahbclkctrl1,
    _reserved13: [u8; 0x18],
    ahbclkctrlset: [Ahbclkctrlset; 2],
    _reserved14: [u8; 0x18],
    ahbclkctrlclr: [Ahbclkctrlclr; 2],
    _reserved15: [u8; 0x38],
    mainclksela: Mainclksela,
    mainclkselb: Mainclkselb,
    clkoutsela: Clkoutsela,
    _reserved18: [u8; 0x04],
    syspllclksel: Syspllclksel,
    _reserved19: [u8; 0x10],
    adcclksel: Adcclksel,
    usbclksel: Usbclksel,
    _reserved21: [u8; 0x04],
    fxcomclksel: [Fxcomclksel; 8],
    _reserved22: [u8; 0x10],
    mclkclksel: Mclkclksel,
    _reserved23: [u8; 0x04],
    frgclksel: Frgclksel,
    _reserved24: [u8; 0x14],
    systickclkdiv: Systickclkdiv,
    _reserved25: [u8; 0x7c],
    ahbclkdiv: Ahbclkdiv,
    clkoutdiv: Clkoutdiv,
    _reserved27: [u8; 0x0c],
    adcclkdiv: Adcclkdiv,
    usbclkdiv: Usbclkdiv,
    _reserved29: [u8; 0x04],
    frgctrl: Frgctrl,
    _reserved30: [u8; 0x08],
    mclkdiv: Mclkdiv,
    _reserved31: [u8; 0x50],
    flashcfg: Flashcfg,
    _reserved32: [u8; 0x08],
    usbclkctrl: Usbclkctrl,
    usbclkstat: Usbclkstat,
    _reserved34: [u8; 0x04],
    freqmectrl: Freqmectrl,
    _reserved35: [u8; 0x04],
    mclkio: Mclkio,
    _reserved36: [u8; 0xdc],
    froctrl: Froctrl,
    _reserved37: [u8; 0x04],
    wdtoscctrl: Wdtoscctrl,
    rtcoscctrl: Rtcoscctrl,
    _reserved39: [u8; 0x70],
    syspllctrl: Syspllctrl,
    syspllstat: Syspllstat,
    syspllndec: Syspllndec,
    syspllpdec: Syspllpdec,
    syspllssctrl0: Syspllssctrl0,
    syspllssctrl1: Syspllssctrl1,
    _reserved45: [u8; 0x68],
    pdsleepcfg0: Pdsleepcfg0,
    pdsleepcfg1: Pdsleepcfg1,
    _reserved47: [u8; 0x08],
    pdruncfg0: Pdruncfg0,
    _reserved48: [u8; 0x0c],
    pdruncfgset0: Pdruncfgset0,
    _reserved49: [u8; 0x0c],
    pdruncfgclr0: Pdruncfgclr0,
    _reserved50: [u8; 0x4c],
    starter0: Starter0,
    _reserved51: [u8; 0x1c],
    starterset0: Starterset0,
    _reserved52: [u8; 0x1c],
    starterclr0: Starterclr0,
    _reserved53: [u8; 0xbc],
    hwwake: Hwwake,
    _reserved54: [u8; 0x0870],
    jtagidcode: Jtagidcode,
    device_id0: DeviceId0,
    device_id1: DeviceId1,
    _reserved57: [u8; 0x0001_f044],
    bodctrl: Bodctrl,
}
impl RegisterBlock {
    #[doc = "0x10 - AHB multilayer matrix priority control"]
    #[inline(always)]
    pub const fn ahbmatprio(&self) -> &Ahbmatprio {
        &self.ahbmatprio
    }
    #[doc = "0x40 - System tick counter calibration"]
    #[inline(always)]
    pub const fn systckcal(&self) -> &Systckcal {
        &self.systckcal
    }
    #[doc = "0x48 - NMI Source Select"]
    #[inline(always)]
    pub const fn nmisrc(&self) -> &Nmisrc {
        &self.nmisrc
    }
    #[doc = "0x4c - Asynchronous APB Control"]
    #[inline(always)]
    pub const fn asyncapbctrl(&self) -> &Asyncapbctrl {
        &self.asyncapbctrl
    }
    #[doc = "0xc0..0xc8 - POR captured value of port n"]
    #[inline(always)]
    pub const fn pioporcap(&self, n: usize) -> &Pioporcap {
        &self.pioporcap[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc0..0xc8 - POR captured value of port n"]
    #[inline(always)]
    pub fn pioporcap_iter(&self) -> impl Iterator<Item = &Pioporcap> {
        self.pioporcap.iter()
    }
    #[doc = "0xd0..0xd8 - Reset captured value of port n"]
    #[inline(always)]
    pub const fn piorescap(&self, n: usize) -> &Piorescap {
        &self.piorescap[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd0..0xd8 - Reset captured value of port n"]
    #[inline(always)]
    pub fn piorescap_iter(&self) -> impl Iterator<Item = &Piorescap> {
        self.piorescap.iter()
    }
    #[doc = "0x100 - Peripheral reset control n"]
    #[inline(always)]
    pub const fn presetctrl0(&self) -> &Presetctrl0 {
        &self.presetctrl0
    }
    #[doc = "0x104 - Peripheral reset control n"]
    #[inline(always)]
    pub const fn presetctrl1(&self) -> &Presetctrl1 {
        &self.presetctrl1
    }
    #[doc = "0x120..0x128 - Set bits in PRESETCTRLn"]
    #[inline(always)]
    pub const fn presetctrlset(&self, n: usize) -> &Presetctrlset {
        &self.presetctrlset[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x120..0x128 - Set bits in PRESETCTRLn"]
    #[inline(always)]
    pub fn presetctrlset_iter(&self) -> impl Iterator<Item = &Presetctrlset> {
        self.presetctrlset.iter()
    }
    #[doc = "0x140..0x148 - Clear bits in PRESETCTRLn"]
    #[inline(always)]
    pub const fn presetctrlclr(&self, n: usize) -> &Presetctrlclr {
        &self.presetctrlclr[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x148 - Clear bits in PRESETCTRLn"]
    #[inline(always)]
    pub fn presetctrlclr_iter(&self) -> impl Iterator<Item = &Presetctrlclr> {
        self.presetctrlclr.iter()
    }
    #[doc = "0x1f0 - System reset status register"]
    #[inline(always)]
    pub const fn sysrststat(&self) -> &Sysrststat {
        &self.sysrststat
    }
    #[doc = "0x200 - AHB Clock control n"]
    #[inline(always)]
    pub const fn ahbclkctrl0(&self) -> &Ahbclkctrl0 {
        &self.ahbclkctrl0
    }
    #[doc = "0x204 - AHB Clock control n"]
    #[inline(always)]
    pub const fn ahbclkctrl1(&self) -> &Ahbclkctrl1 {
        &self.ahbclkctrl1
    }
    #[doc = "0x220..0x228 - Set bits in AHBCLKCTRLn"]
    #[inline(always)]
    pub const fn ahbclkctrlset(&self, n: usize) -> &Ahbclkctrlset {
        &self.ahbclkctrlset[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x220..0x228 - Set bits in AHBCLKCTRLn"]
    #[inline(always)]
    pub fn ahbclkctrlset_iter(&self) -> impl Iterator<Item = &Ahbclkctrlset> {
        self.ahbclkctrlset.iter()
    }
    #[doc = "0x240..0x248 - Clear bits in AHBCLKCTRLn"]
    #[inline(always)]
    pub const fn ahbclkctrlclr(&self, n: usize) -> &Ahbclkctrlclr {
        &self.ahbclkctrlclr[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x240..0x248 - Clear bits in AHBCLKCTRLn"]
    #[inline(always)]
    pub fn ahbclkctrlclr_iter(&self) -> impl Iterator<Item = &Ahbclkctrlclr> {
        self.ahbclkctrlclr.iter()
    }
    #[doc = "0x280 - Main clock source select A"]
    #[inline(always)]
    pub const fn mainclksela(&self) -> &Mainclksela {
        &self.mainclksela
    }
    #[doc = "0x284 - Main clock source select B"]
    #[inline(always)]
    pub const fn mainclkselb(&self) -> &Mainclkselb {
        &self.mainclkselb
    }
    #[doc = "0x288 - CLKOUT clock source select A"]
    #[inline(always)]
    pub const fn clkoutsela(&self) -> &Clkoutsela {
        &self.clkoutsela
    }
    #[doc = "0x290 - PLL clock source select"]
    #[inline(always)]
    pub const fn syspllclksel(&self) -> &Syspllclksel {
        &self.syspllclksel
    }
    #[doc = "0x2a4 - ADC clock source select"]
    #[inline(always)]
    pub const fn adcclksel(&self) -> &Adcclksel {
        &self.adcclksel
    }
    #[doc = "0x2a8 - USB clock source select"]
    #[inline(always)]
    pub const fn usbclksel(&self) -> &Usbclksel {
        &self.usbclksel
    }
    #[doc = "0x2b0..0x2d0 - Flexcomm0 clock source select"]
    #[inline(always)]
    pub const fn fxcomclksel(&self, n: usize) -> &Fxcomclksel {
        &self.fxcomclksel[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2b0..0x2d0 - Flexcomm0 clock source select"]
    #[inline(always)]
    pub fn fxcomclksel_iter(&self) -> impl Iterator<Item = &Fxcomclksel> {
        self.fxcomclksel.iter()
    }
    #[doc = "0x2e0 - MCLK clock source select"]
    #[inline(always)]
    pub const fn mclkclksel(&self) -> &Mclkclksel {
        &self.mclkclksel
    }
    #[doc = "0x2e8 - Fractional Rate Generator clock source select"]
    #[inline(always)]
    pub const fn frgclksel(&self) -> &Frgclksel {
        &self.frgclksel
    }
    #[doc = "0x300 - SYSTICK clock divider"]
    #[inline(always)]
    pub const fn systickclkdiv(&self) -> &Systickclkdiv {
        &self.systickclkdiv
    }
    #[doc = "0x380 - AHB clock divider"]
    #[inline(always)]
    pub const fn ahbclkdiv(&self) -> &Ahbclkdiv {
        &self.ahbclkdiv
    }
    #[doc = "0x384 - CLKOUT clock divider"]
    #[inline(always)]
    pub const fn clkoutdiv(&self) -> &Clkoutdiv {
        &self.clkoutdiv
    }
    #[doc = "0x394 - ADC clock divider"]
    #[inline(always)]
    pub const fn adcclkdiv(&self) -> &Adcclkdiv {
        &self.adcclkdiv
    }
    #[doc = "0x398 - USB clock divider"]
    #[inline(always)]
    pub const fn usbclkdiv(&self) -> &Usbclkdiv {
        &self.usbclkdiv
    }
    #[doc = "0x3a0 - Fractional rate divider"]
    #[inline(always)]
    pub const fn frgctrl(&self) -> &Frgctrl {
        &self.frgctrl
    }
    #[doc = "0x3ac - I2S MCLK clock divider"]
    #[inline(always)]
    pub const fn mclkdiv(&self) -> &Mclkdiv {
        &self.mclkdiv
    }
    #[doc = "0x400 - Flash wait states configuration"]
    #[inline(always)]
    pub const fn flashcfg(&self) -> &Flashcfg {
        &self.flashcfg
    }
    #[doc = "0x40c - USB clock control"]
    #[inline(always)]
    pub const fn usbclkctrl(&self) -> &Usbclkctrl {
        &self.usbclkctrl
    }
    #[doc = "0x410 - USB clock status"]
    #[inline(always)]
    pub const fn usbclkstat(&self) -> &Usbclkstat {
        &self.usbclkstat
    }
    #[doc = "0x418 - Frequency measure register"]
    #[inline(always)]
    pub const fn freqmectrl(&self) -> &Freqmectrl {
        &self.freqmectrl
    }
    #[doc = "0x420 - MCLK input/output control"]
    #[inline(always)]
    pub const fn mclkio(&self) -> &Mclkio {
        &self.mclkio
    }
    #[doc = "0x500 - FRO oscillator control"]
    #[inline(always)]
    pub const fn froctrl(&self) -> &Froctrl {
        &self.froctrl
    }
    #[doc = "0x508 - Watchdog oscillator control"]
    #[inline(always)]
    pub const fn wdtoscctrl(&self) -> &Wdtoscctrl {
        &self.wdtoscctrl
    }
    #[doc = "0x50c - RTC oscillator 32 kHz output control"]
    #[inline(always)]
    pub const fn rtcoscctrl(&self) -> &Rtcoscctrl {
        &self.rtcoscctrl
    }
    #[doc = "0x580 - PLL control"]
    #[inline(always)]
    pub const fn syspllctrl(&self) -> &Syspllctrl {
        &self.syspllctrl
    }
    #[doc = "0x584 - PLL status"]
    #[inline(always)]
    pub const fn syspllstat(&self) -> &Syspllstat {
        &self.syspllstat
    }
    #[doc = "0x588 - PLL N decoder"]
    #[inline(always)]
    pub const fn syspllndec(&self) -> &Syspllndec {
        &self.syspllndec
    }
    #[doc = "0x58c - PLL P decoder"]
    #[inline(always)]
    pub const fn syspllpdec(&self) -> &Syspllpdec {
        &self.syspllpdec
    }
    #[doc = "0x590 - PLL spread spectrum control 0"]
    #[inline(always)]
    pub const fn syspllssctrl0(&self) -> &Syspllssctrl0 {
        &self.syspllssctrl0
    }
    #[doc = "0x594 - PLL spread spectrum control 1"]
    #[inline(always)]
    pub const fn syspllssctrl1(&self) -> &Syspllssctrl1 {
        &self.syspllssctrl1
    }
    #[doc = "0x600 - Sleep configuration register n"]
    #[inline(always)]
    pub const fn pdsleepcfg0(&self) -> &Pdsleepcfg0 {
        &self.pdsleepcfg0
    }
    #[doc = "0x604 - Sleep configuration register n"]
    #[inline(always)]
    pub const fn pdsleepcfg1(&self) -> &Pdsleepcfg1 {
        &self.pdsleepcfg1
    }
    #[doc = "0x610 - Power configuration register 0"]
    #[inline(always)]
    pub const fn pdruncfg0(&self) -> &Pdruncfg0 {
        &self.pdruncfg0
    }
    #[doc = "0x620 - Set bits in PDRUNCFGn"]
    #[inline(always)]
    pub const fn pdruncfgset0(&self) -> &Pdruncfgset0 {
        &self.pdruncfgset0
    }
    #[doc = "0x630 - Clear bits in PDRUNCFGn"]
    #[inline(always)]
    pub const fn pdruncfgclr0(&self) -> &Pdruncfgclr0 {
        &self.pdruncfgclr0
    }
    #[doc = "0x680 - Start logic n wake-up enable register"]
    #[inline(always)]
    pub const fn starter0(&self) -> &Starter0 {
        &self.starter0
    }
    #[doc = "0x6a0 - Set bits in STARTERn"]
    #[inline(always)]
    pub const fn starterset0(&self) -> &Starterset0 {
        &self.starterset0
    }
    #[doc = "0x6c0 - Clear bits in STARTERn"]
    #[inline(always)]
    pub const fn starterclr0(&self) -> &Starterclr0 {
        &self.starterclr0
    }
    #[doc = "0x780 - Configures special cases of hardware wake-up"]
    #[inline(always)]
    pub const fn hwwake(&self) -> &Hwwake {
        &self.hwwake
    }
    #[doc = "0xff4 - JTAG ID code register"]
    #[inline(always)]
    pub const fn jtagidcode(&self) -> &Jtagidcode {
        &self.jtagidcode
    }
    #[doc = "0xff8 - Part ID register"]
    #[inline(always)]
    pub const fn device_id0(&self) -> &DeviceId0 {
        &self.device_id0
    }
    #[doc = "0xffc - Boot ROM and die revision register"]
    #[inline(always)]
    pub const fn device_id1(&self) -> &DeviceId1 {
        &self.device_id1
    }
    #[doc = "0x20044 - Brown-Out Detect control"]
    #[inline(always)]
    pub const fn bodctrl(&self) -> &Bodctrl {
        &self.bodctrl
    }
}
#[doc = "AHBMATPRIO (rw) register accessor: AHB multilayer matrix priority control\n\nYou can [`read`](crate::Reg::read) this register and get [`ahbmatprio::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbmatprio::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahbmatprio`] module"]
#[doc(alias = "AHBMATPRIO")]
pub type Ahbmatprio = crate::Reg<ahbmatprio::AhbmatprioSpec>;
#[doc = "AHB multilayer matrix priority control"]
pub mod ahbmatprio;
#[doc = "SYSTCKCAL (rw) register accessor: System tick counter calibration\n\nYou can [`read`](crate::Reg::read) this register and get [`systckcal::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systckcal::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systckcal`] module"]
#[doc(alias = "SYSTCKCAL")]
pub type Systckcal = crate::Reg<systckcal::SystckcalSpec>;
#[doc = "System tick counter calibration"]
pub mod systckcal;
#[doc = "NMISRC (rw) register accessor: NMI Source Select\n\nYou can [`read`](crate::Reg::read) this register and get [`nmisrc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nmisrc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@nmisrc`] module"]
#[doc(alias = "NMISRC")]
pub type Nmisrc = crate::Reg<nmisrc::NmisrcSpec>;
#[doc = "NMI Source Select"]
pub mod nmisrc;
#[doc = "ASYNCAPBCTRL (rw) register accessor: Asynchronous APB Control\n\nYou can [`read`](crate::Reg::read) this register and get [`asyncapbctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@asyncapbctrl`] module"]
#[doc(alias = "ASYNCAPBCTRL")]
pub type Asyncapbctrl = crate::Reg<asyncapbctrl::AsyncapbctrlSpec>;
#[doc = "Asynchronous APB Control"]
pub mod asyncapbctrl;
#[doc = "PIOPORCAP (r) register accessor: POR captured value of port n\n\nYou can [`read`](crate::Reg::read) this register and get [`pioporcap::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pioporcap`] module"]
#[doc(alias = "PIOPORCAP")]
pub type Pioporcap = crate::Reg<pioporcap::PioporcapSpec>;
#[doc = "POR captured value of port n"]
pub mod pioporcap;
#[doc = "PIORESCAP (r) register accessor: Reset captured value of port n\n\nYou can [`read`](crate::Reg::read) this register and get [`piorescap::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@piorescap`] module"]
#[doc(alias = "PIORESCAP")]
pub type Piorescap = crate::Reg<piorescap::PiorescapSpec>;
#[doc = "Reset captured value of port n"]
pub mod piorescap;
#[doc = "PRESETCTRL0 (rw) register accessor: Peripheral reset control n\n\nYou can [`read`](crate::Reg::read) this register and get [`presetctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`presetctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@presetctrl0`] module"]
#[doc(alias = "PRESETCTRL0")]
pub type Presetctrl0 = crate::Reg<presetctrl0::Presetctrl0Spec>;
#[doc = "Peripheral reset control n"]
pub mod presetctrl0;
#[doc = "PRESETCTRL1 (rw) register accessor: Peripheral reset control n\n\nYou can [`read`](crate::Reg::read) this register and get [`presetctrl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`presetctrl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@presetctrl1`] module"]
#[doc(alias = "PRESETCTRL1")]
pub type Presetctrl1 = crate::Reg<presetctrl1::Presetctrl1Spec>;
#[doc = "Peripheral reset control n"]
pub mod presetctrl1;
#[doc = "PRESETCTRLSET (w) register accessor: Set bits in PRESETCTRLn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`presetctrlset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@presetctrlset`] module"]
#[doc(alias = "PRESETCTRLSET")]
pub type Presetctrlset = crate::Reg<presetctrlset::PresetctrlsetSpec>;
#[doc = "Set bits in PRESETCTRLn"]
pub mod presetctrlset;
#[doc = "PRESETCTRLCLR (w) register accessor: Clear bits in PRESETCTRLn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`presetctrlclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@presetctrlclr`] module"]
#[doc(alias = "PRESETCTRLCLR")]
pub type Presetctrlclr = crate::Reg<presetctrlclr::PresetctrlclrSpec>;
#[doc = "Clear bits in PRESETCTRLn"]
pub mod presetctrlclr;
#[doc = "SYSRSTSTAT (rw) register accessor: System reset status register\n\nYou can [`read`](crate::Reg::read) this register and get [`sysrststat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sysrststat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sysrststat`] module"]
#[doc(alias = "SYSRSTSTAT")]
pub type Sysrststat = crate::Reg<sysrststat::SysrststatSpec>;
#[doc = "System reset status register"]
pub mod sysrststat;
#[doc = "AHBCLKCTRL0 (rw) register accessor: AHB Clock control n\n\nYou can [`read`](crate::Reg::read) this register and get [`ahbclkctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahbclkctrl0`] module"]
#[doc(alias = "AHBCLKCTRL0")]
pub type Ahbclkctrl0 = crate::Reg<ahbclkctrl0::Ahbclkctrl0Spec>;
#[doc = "AHB Clock control n"]
pub mod ahbclkctrl0;
#[doc = "AHBCLKCTRL1 (rw) register accessor: AHB Clock control n\n\nYou can [`read`](crate::Reg::read) this register and get [`ahbclkctrl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkctrl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahbclkctrl1`] module"]
#[doc(alias = "AHBCLKCTRL1")]
pub type Ahbclkctrl1 = crate::Reg<ahbclkctrl1::Ahbclkctrl1Spec>;
#[doc = "AHB Clock control n"]
pub mod ahbclkctrl1;
#[doc = "AHBCLKCTRLSET (w) register accessor: Set bits in AHBCLKCTRLn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkctrlset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahbclkctrlset`] module"]
#[doc(alias = "AHBCLKCTRLSET")]
pub type Ahbclkctrlset = crate::Reg<ahbclkctrlset::AhbclkctrlsetSpec>;
#[doc = "Set bits in AHBCLKCTRLn"]
pub mod ahbclkctrlset;
#[doc = "AHBCLKCTRLCLR (w) register accessor: Clear bits in AHBCLKCTRLn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkctrlclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahbclkctrlclr`] module"]
#[doc(alias = "AHBCLKCTRLCLR")]
pub type Ahbclkctrlclr = crate::Reg<ahbclkctrlclr::AhbclkctrlclrSpec>;
#[doc = "Clear bits in AHBCLKCTRLn"]
pub mod ahbclkctrlclr;
#[doc = "MAINCLKSELA (rw) register accessor: Main clock source select A\n\nYou can [`read`](crate::Reg::read) this register and get [`mainclksela::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mainclksela::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mainclksela`] module"]
#[doc(alias = "MAINCLKSELA")]
pub type Mainclksela = crate::Reg<mainclksela::MainclkselaSpec>;
#[doc = "Main clock source select A"]
pub mod mainclksela;
#[doc = "MAINCLKSELB (rw) register accessor: Main clock source select B\n\nYou can [`read`](crate::Reg::read) this register and get [`mainclkselb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mainclkselb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mainclkselb`] module"]
#[doc(alias = "MAINCLKSELB")]
pub type Mainclkselb = crate::Reg<mainclkselb::MainclkselbSpec>;
#[doc = "Main clock source select B"]
pub mod mainclkselb;
#[doc = "CLKOUTSELA (rw) register accessor: CLKOUT clock source select A\n\nYou can [`read`](crate::Reg::read) this register and get [`clkoutsela::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkoutsela::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clkoutsela`] module"]
#[doc(alias = "CLKOUTSELA")]
pub type Clkoutsela = crate::Reg<clkoutsela::ClkoutselaSpec>;
#[doc = "CLKOUT clock source select A"]
pub mod clkoutsela;
#[doc = "SYSPLLCLKSEL (rw) register accessor: PLL clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllclksel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllclksel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syspllclksel`] module"]
#[doc(alias = "SYSPLLCLKSEL")]
pub type Syspllclksel = crate::Reg<syspllclksel::SyspllclkselSpec>;
#[doc = "PLL clock source select"]
pub mod syspllclksel;
#[doc = "ADCCLKSEL (rw) register accessor: ADC clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`adcclksel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adcclksel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adcclksel`] module"]
#[doc(alias = "ADCCLKSEL")]
pub type Adcclksel = crate::Reg<adcclksel::AdcclkselSpec>;
#[doc = "ADC clock source select"]
pub mod adcclksel;
#[doc = "USBCLKSEL (rw) register accessor: USB clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`usbclksel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usbclksel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usbclksel`] module"]
#[doc(alias = "USBCLKSEL")]
pub type Usbclksel = crate::Reg<usbclksel::UsbclkselSpec>;
#[doc = "USB clock source select"]
pub mod usbclksel;
#[doc = "FXCOMCLKSEL (rw) register accessor: Flexcomm0 clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`fxcomclksel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fxcomclksel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fxcomclksel`] module"]
#[doc(alias = "FXCOMCLKSEL")]
pub type Fxcomclksel = crate::Reg<fxcomclksel::FxcomclkselSpec>;
#[doc = "Flexcomm0 clock source select"]
pub mod fxcomclksel;
#[doc = "MCLKCLKSEL (rw) register accessor: MCLK clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`mclkclksel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mclkclksel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mclkclksel`] module"]
#[doc(alias = "MCLKCLKSEL")]
pub type Mclkclksel = crate::Reg<mclkclksel::MclkclkselSpec>;
#[doc = "MCLK clock source select"]
pub mod mclkclksel;
#[doc = "FRGCLKSEL (rw) register accessor: Fractional Rate Generator clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`frgclksel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`frgclksel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@frgclksel`] module"]
#[doc(alias = "FRGCLKSEL")]
pub type Frgclksel = crate::Reg<frgclksel::FrgclkselSpec>;
#[doc = "Fractional Rate Generator clock source select"]
pub mod frgclksel;
#[doc = "SYSTICKCLKDIV (rw) register accessor: SYSTICK clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`systickclkdiv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systickclkdiv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@systickclkdiv`] module"]
#[doc(alias = "SYSTICKCLKDIV")]
pub type Systickclkdiv = crate::Reg<systickclkdiv::SystickclkdivSpec>;
#[doc = "SYSTICK clock divider"]
pub mod systickclkdiv;
#[doc = "AHBCLKDIV (rw) register accessor: AHB clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`ahbclkdiv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkdiv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahbclkdiv`] module"]
#[doc(alias = "AHBCLKDIV")]
pub type Ahbclkdiv = crate::Reg<ahbclkdiv::AhbclkdivSpec>;
#[doc = "AHB clock divider"]
pub mod ahbclkdiv;
#[doc = "CLKOUTDIV (rw) register accessor: CLKOUT clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`clkoutdiv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkoutdiv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clkoutdiv`] module"]
#[doc(alias = "CLKOUTDIV")]
pub type Clkoutdiv = crate::Reg<clkoutdiv::ClkoutdivSpec>;
#[doc = "CLKOUT clock divider"]
pub mod clkoutdiv;
#[doc = "ADCCLKDIV (rw) register accessor: ADC clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`adcclkdiv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adcclkdiv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adcclkdiv`] module"]
#[doc(alias = "ADCCLKDIV")]
pub type Adcclkdiv = crate::Reg<adcclkdiv::AdcclkdivSpec>;
#[doc = "ADC clock divider"]
pub mod adcclkdiv;
#[doc = "USBCLKDIV (rw) register accessor: USB clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`usbclkdiv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usbclkdiv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usbclkdiv`] module"]
#[doc(alias = "USBCLKDIV")]
pub type Usbclkdiv = crate::Reg<usbclkdiv::UsbclkdivSpec>;
#[doc = "USB clock divider"]
pub mod usbclkdiv;
#[doc = "FRGCTRL (rw) register accessor: Fractional rate divider\n\nYou can [`read`](crate::Reg::read) this register and get [`frgctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`frgctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@frgctrl`] module"]
#[doc(alias = "FRGCTRL")]
pub type Frgctrl = crate::Reg<frgctrl::FrgctrlSpec>;
#[doc = "Fractional rate divider"]
pub mod frgctrl;
#[doc = "MCLKDIV (rw) register accessor: I2S MCLK clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`mclkdiv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mclkdiv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mclkdiv`] module"]
#[doc(alias = "MCLKDIV")]
pub type Mclkdiv = crate::Reg<mclkdiv::MclkdivSpec>;
#[doc = "I2S MCLK clock divider"]
pub mod mclkdiv;
#[doc = "FLASHCFG (rw) register accessor: Flash wait states configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`flashcfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flashcfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flashcfg`] module"]
#[doc(alias = "FLASHCFG")]
pub type Flashcfg = crate::Reg<flashcfg::FlashcfgSpec>;
#[doc = "Flash wait states configuration"]
pub mod flashcfg;
#[doc = "USBCLKCTRL (rw) register accessor: USB clock control\n\nYou can [`read`](crate::Reg::read) this register and get [`usbclkctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usbclkctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usbclkctrl`] module"]
#[doc(alias = "USBCLKCTRL")]
pub type Usbclkctrl = crate::Reg<usbclkctrl::UsbclkctrlSpec>;
#[doc = "USB clock control"]
pub mod usbclkctrl;
#[doc = "USBCLKSTAT (rw) register accessor: USB clock status\n\nYou can [`read`](crate::Reg::read) this register and get [`usbclkstat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usbclkstat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usbclkstat`] module"]
#[doc(alias = "USBCLKSTAT")]
pub type Usbclkstat = crate::Reg<usbclkstat::UsbclkstatSpec>;
#[doc = "USB clock status"]
pub mod usbclkstat;
#[doc = "FREQMECTRL (rw) register accessor: Frequency measure register\n\nYou can [`read`](crate::Reg::read) this register and get [`freqmectrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freqmectrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freqmectrl`] module"]
#[doc(alias = "FREQMECTRL")]
pub type Freqmectrl = crate::Reg<freqmectrl::FreqmectrlSpec>;
#[doc = "Frequency measure register"]
pub mod freqmectrl;
#[doc = "MCLKIO (rw) register accessor: MCLK input/output control\n\nYou can [`read`](crate::Reg::read) this register and get [`mclkio::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mclkio::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mclkio`] module"]
#[doc(alias = "MCLKIO")]
pub type Mclkio = crate::Reg<mclkio::MclkioSpec>;
#[doc = "MCLK input/output control"]
pub mod mclkio;
#[doc = "FROCTRL (rw) register accessor: FRO oscillator control\n\nYou can [`read`](crate::Reg::read) this register and get [`froctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`froctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@froctrl`] module"]
#[doc(alias = "FROCTRL")]
pub type Froctrl = crate::Reg<froctrl::FroctrlSpec>;
#[doc = "FRO oscillator control"]
pub mod froctrl;
#[doc = "WDTOSCCTRL (rw) register accessor: Watchdog oscillator control\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtoscctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtoscctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtoscctrl`] module"]
#[doc(alias = "WDTOSCCTRL")]
pub type Wdtoscctrl = crate::Reg<wdtoscctrl::WdtoscctrlSpec>;
#[doc = "Watchdog oscillator control"]
pub mod wdtoscctrl;
#[doc = "RTCOSCCTRL (rw) register accessor: RTC oscillator 32 kHz output control\n\nYou can [`read`](crate::Reg::read) this register and get [`rtcoscctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtcoscctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtcoscctrl`] module"]
#[doc(alias = "RTCOSCCTRL")]
pub type Rtcoscctrl = crate::Reg<rtcoscctrl::RtcoscctrlSpec>;
#[doc = "RTC oscillator 32 kHz output control"]
pub mod rtcoscctrl;
#[doc = "SYSPLLCTRL (rw) register accessor: PLL control\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syspllctrl`] module"]
#[doc(alias = "SYSPLLCTRL")]
pub type Syspllctrl = crate::Reg<syspllctrl::SyspllctrlSpec>;
#[doc = "PLL control"]
pub mod syspllctrl;
#[doc = "SYSPLLSTAT (r) register accessor: PLL status\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllstat::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syspllstat`] module"]
#[doc(alias = "SYSPLLSTAT")]
pub type Syspllstat = crate::Reg<syspllstat::SyspllstatSpec>;
#[doc = "PLL status"]
pub mod syspllstat;
#[doc = "SYSPLLNDEC (rw) register accessor: PLL N decoder\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllndec::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllndec::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syspllndec`] module"]
#[doc(alias = "SYSPLLNDEC")]
pub type Syspllndec = crate::Reg<syspllndec::SyspllndecSpec>;
#[doc = "PLL N decoder"]
pub mod syspllndec;
#[doc = "SYSPLLPDEC (rw) register accessor: PLL P decoder\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllpdec::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllpdec::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syspllpdec`] module"]
#[doc(alias = "SYSPLLPDEC")]
pub type Syspllpdec = crate::Reg<syspllpdec::SyspllpdecSpec>;
#[doc = "PLL P decoder"]
pub mod syspllpdec;
#[doc = "SYSPLLSSCTRL0 (rw) register accessor: PLL spread spectrum control 0\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllssctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllssctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syspllssctrl0`] module"]
#[doc(alias = "SYSPLLSSCTRL0")]
pub type Syspllssctrl0 = crate::Reg<syspllssctrl0::Syspllssctrl0Spec>;
#[doc = "PLL spread spectrum control 0"]
pub mod syspllssctrl0;
#[doc = "SYSPLLSSCTRL1 (rw) register accessor: PLL spread spectrum control 1\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllssctrl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllssctrl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syspllssctrl1`] module"]
#[doc(alias = "SYSPLLSSCTRL1")]
pub type Syspllssctrl1 = crate::Reg<syspllssctrl1::Syspllssctrl1Spec>;
#[doc = "PLL spread spectrum control 1"]
pub mod syspllssctrl1;
#[doc = "PDSLEEPCFG0 (rw) register accessor: Sleep configuration register n\n\nYou can [`read`](crate::Reg::read) this register and get [`pdsleepcfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdsleepcfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdsleepcfg0`] module"]
#[doc(alias = "PDSLEEPCFG0")]
pub type Pdsleepcfg0 = crate::Reg<pdsleepcfg0::Pdsleepcfg0Spec>;
#[doc = "Sleep configuration register n"]
pub mod pdsleepcfg0;
#[doc = "PDSLEEPCFG1 (rw) register accessor: Sleep configuration register n\n\nYou can [`read`](crate::Reg::read) this register and get [`pdsleepcfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdsleepcfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdsleepcfg1`] module"]
#[doc(alias = "PDSLEEPCFG1")]
pub type Pdsleepcfg1 = crate::Reg<pdsleepcfg1::Pdsleepcfg1Spec>;
#[doc = "Sleep configuration register n"]
pub mod pdsleepcfg1;
#[doc = "PDRUNCFG0 (rw) register accessor: Power configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`pdruncfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdruncfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdruncfg0`] module"]
#[doc(alias = "PDRUNCFG0")]
pub type Pdruncfg0 = crate::Reg<pdruncfg0::Pdruncfg0Spec>;
#[doc = "Power configuration register 0"]
pub mod pdruncfg0;
#[doc = "PDRUNCFGSET0 (w) register accessor: Set bits in PDRUNCFGn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdruncfgset0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdruncfgset0`] module"]
#[doc(alias = "PDRUNCFGSET0")]
pub type Pdruncfgset0 = crate::Reg<pdruncfgset0::Pdruncfgset0Spec>;
#[doc = "Set bits in PDRUNCFGn"]
pub mod pdruncfgset0;
#[doc = "PDRUNCFGCLR0 (w) register accessor: Clear bits in PDRUNCFGn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdruncfgclr0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdruncfgclr0`] module"]
#[doc(alias = "PDRUNCFGCLR0")]
pub type Pdruncfgclr0 = crate::Reg<pdruncfgclr0::Pdruncfgclr0Spec>;
#[doc = "Clear bits in PDRUNCFGn"]
pub mod pdruncfgclr0;
#[doc = "STARTER0 (rw) register accessor: Start logic n wake-up enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`starter0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`starter0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@starter0`] module"]
#[doc(alias = "STARTER0")]
pub type Starter0 = crate::Reg<starter0::Starter0Spec>;
#[doc = "Start logic n wake-up enable register"]
pub mod starter0;
#[doc = "STARTERSET0 (w) register accessor: Set bits in STARTERn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`starterset0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@starterset0`] module"]
#[doc(alias = "STARTERSET0")]
pub type Starterset0 = crate::Reg<starterset0::Starterset0Spec>;
#[doc = "Set bits in STARTERn"]
pub mod starterset0;
#[doc = "STARTERCLR0 (w) register accessor: Clear bits in STARTERn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`starterclr0::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@starterclr0`] module"]
#[doc(alias = "STARTERCLR0")]
pub type Starterclr0 = crate::Reg<starterclr0::Starterclr0Spec>;
#[doc = "Clear bits in STARTERn"]
pub mod starterclr0;
#[doc = "HWWAKE (rw) register accessor: Configures special cases of hardware wake-up\n\nYou can [`read`](crate::Reg::read) this register and get [`hwwake::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hwwake::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hwwake`] module"]
#[doc(alias = "HWWAKE")]
pub type Hwwake = crate::Reg<hwwake::HwwakeSpec>;
#[doc = "Configures special cases of hardware wake-up"]
pub mod hwwake;
#[doc = "JTAGIDCODE (r) register accessor: JTAG ID code register\n\nYou can [`read`](crate::Reg::read) this register and get [`jtagidcode::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@jtagidcode`] module"]
#[doc(alias = "JTAGIDCODE")]
pub type Jtagidcode = crate::Reg<jtagidcode::JtagidcodeSpec>;
#[doc = "JTAG ID code register"]
pub mod jtagidcode;
#[doc = "DEVICE_ID0 (r) register accessor: Part ID register\n\nYou can [`read`](crate::Reg::read) this register and get [`device_id0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@device_id0`] module"]
#[doc(alias = "DEVICE_ID0")]
pub type DeviceId0 = crate::Reg<device_id0::DeviceId0Spec>;
#[doc = "Part ID register"]
pub mod device_id0;
#[doc = "DEVICE_ID1 (r) register accessor: Boot ROM and die revision register\n\nYou can [`read`](crate::Reg::read) this register and get [`device_id1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@device_id1`] module"]
#[doc(alias = "DEVICE_ID1")]
pub type DeviceId1 = crate::Reg<device_id1::DeviceId1Spec>;
#[doc = "Boot ROM and die revision register"]
pub mod device_id1;
#[doc = "BODCTRL (rw) register accessor: Brown-Out Detect control\n\nYou can [`read`](crate::Reg::read) this register and get [`bodctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bodctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bodctrl`] module"]
#[doc(alias = "BODCTRL")]
pub type Bodctrl = crate::Reg<bodctrl::BodctrlSpec>;
#[doc = "Brown-Out Detect control"]
pub mod bodctrl;
