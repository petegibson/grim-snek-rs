#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0xc0],
    pintsel: [Pintsel; 4],
    _reserved1: [u8; 0x10],
    dma_itrig_inmux: [DmaItrigInmux; 22],
    _reserved2: [u8; 0x28],
    dma_otrig_inmux: [DmaOtrigInmux; 4],
    _reserved3: [u8; 0x10],
    freqmeas_ref: FreqmeasRef,
    freqmeas_target: FreqmeasTarget,
}
impl RegisterBlock {
    #[doc = "0xc0..0xd0 - Pin interrupt select register"]
    #[inline(always)]
    pub const fn pintsel(&self, n: usize) -> &Pintsel {
        &self.pintsel[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc0..0xd0 - Pin interrupt select register"]
    #[inline(always)]
    pub fn pintsel_iter(&self) -> impl Iterator<Item = &Pintsel> {
        self.pintsel.iter()
    }
    #[doc = "0xe0..0x138 - Trigger select register for DMA channel"]
    #[inline(always)]
    pub const fn dma_itrig_inmux(&self, n: usize) -> &DmaItrigInmux {
        &self.dma_itrig_inmux[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xe0..0x138 - Trigger select register for DMA channel"]
    #[inline(always)]
    pub fn dma_itrig_inmux_iter(&self) -> impl Iterator<Item = &DmaItrigInmux> {
        self.dma_itrig_inmux.iter()
    }
    #[doc = "0x160..0x170 - DMA output trigger selection to become DMA trigger"]
    #[inline(always)]
    pub const fn dma_otrig_inmux(&self, n: usize) -> &DmaOtrigInmux {
        &self.dma_otrig_inmux[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x160..0x170 - DMA output trigger selection to become DMA trigger"]
    #[inline(always)]
    pub fn dma_otrig_inmux_iter(&self) -> impl Iterator<Item = &DmaOtrigInmux> {
        self.dma_otrig_inmux.iter()
    }
    #[doc = "0x180 - Selection for frequency measurement reference clock"]
    #[inline(always)]
    pub const fn freqmeas_ref(&self) -> &FreqmeasRef {
        &self.freqmeas_ref
    }
    #[doc = "0x184 - Selection for frequency measurement target clock"]
    #[inline(always)]
    pub const fn freqmeas_target(&self) -> &FreqmeasTarget {
        &self.freqmeas_target
    }
}
#[doc = "PINTSEL (rw) register accessor: Pin interrupt select register\n\nYou can [`read`](crate::Reg::read) this register and get [`pintsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pintsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pintsel`] module"]
#[doc(alias = "PINTSEL")]
pub type Pintsel = crate::Reg<pintsel::PintselSpec>;
#[doc = "Pin interrupt select register"]
pub mod pintsel;
#[doc = "DMA_ITRIG_INMUX (rw) register accessor: Trigger select register for DMA channel\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_itrig_inmux::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_itrig_inmux::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_itrig_inmux`] module"]
#[doc(alias = "DMA_ITRIG_INMUX")]
pub type DmaItrigInmux = crate::Reg<dma_itrig_inmux::DmaItrigInmuxSpec>;
#[doc = "Trigger select register for DMA channel"]
pub mod dma_itrig_inmux;
#[doc = "DMA_OTRIG_INMUX (rw) register accessor: DMA output trigger selection to become DMA trigger\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_otrig_inmux::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_otrig_inmux::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_otrig_inmux`] module"]
#[doc(alias = "DMA_OTRIG_INMUX")]
pub type DmaOtrigInmux = crate::Reg<dma_otrig_inmux::DmaOtrigInmuxSpec>;
#[doc = "DMA output trigger selection to become DMA trigger"]
pub mod dma_otrig_inmux;
#[doc = "FREQMEAS_REF (rw) register accessor: Selection for frequency measurement reference clock\n\nYou can [`read`](crate::Reg::read) this register and get [`freqmeas_ref::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freqmeas_ref::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freqmeas_ref`] module"]
#[doc(alias = "FREQMEAS_REF")]
pub type FreqmeasRef = crate::Reg<freqmeas_ref::FreqmeasRefSpec>;
#[doc = "Selection for frequency measurement reference clock"]
pub mod freqmeas_ref;
#[doc = "FREQMEAS_TARGET (rw) register accessor: Selection for frequency measurement target clock\n\nYou can [`read`](crate::Reg::read) this register and get [`freqmeas_target::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freqmeas_target::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freqmeas_target`] module"]
#[doc(alias = "FREQMEAS_TARGET")]
pub type FreqmeasTarget = crate::Reg<freqmeas_target::FreqmeasTargetSpec>;
#[doc = "Selection for frequency measurement target clock"]
pub mod freqmeas_target;
