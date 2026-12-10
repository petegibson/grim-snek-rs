#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    fctr: Fctr,
    _reserved1: [u8; 0x0c],
    fbwst: Fbwst,
    _reserved2: [u8; 0x0c],
    fmsstart: Fmsstart,
    fmsstop: Fmsstop,
    _reserved4: [u8; 0x04],
    fmsw: [Fmsw; 4],
    _reserved5: [u8; 0x0fa4],
    fmstat: Fmstat,
    _reserved6: [u8; 0x04],
    fmstatclr: Fmstatclr,
}
impl RegisterBlock {
    #[doc = "0x00 - Control register"]
    #[inline(always)]
    pub const fn fctr(&self) -> &Fctr {
        &self.fctr
    }
    #[doc = "0x10 - Wait state register"]
    #[inline(always)]
    pub const fn fbwst(&self) -> &Fbwst {
        &self.fbwst
    }
    #[doc = "0x20 - Signature start address register"]
    #[inline(always)]
    pub const fn fmsstart(&self) -> &Fmsstart {
        &self.fmsstart
    }
    #[doc = "0x24 - Signature stop-address register"]
    #[inline(always)]
    pub const fn fmsstop(&self) -> &Fmsstop {
        &self.fmsstop
    }
    #[doc = "0x2c..0x3c - Words of 128-bit signature word"]
    #[inline(always)]
    pub const fn fmsw(&self, n: usize) -> &Fmsw {
        &self.fmsw[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c..0x3c - Words of 128-bit signature word"]
    #[inline(always)]
    pub fn fmsw_iter(&self) -> impl Iterator<Item = &Fmsw> {
        self.fmsw.iter()
    }
    #[doc = "0xfe0 - Signature generation status register"]
    #[inline(always)]
    pub const fn fmstat(&self) -> &Fmstat {
        &self.fmstat
    }
    #[doc = "0xfe8 - Signature generation status clear register"]
    #[inline(always)]
    pub const fn fmstatclr(&self) -> &Fmstatclr {
        &self.fmstatclr
    }
}
#[doc = "FCTR (rw) register accessor: Control register\n\nYou can [`read`](crate::Reg::read) this register and get [`fctr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fctr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fctr`] module"]
#[doc(alias = "FCTR")]
pub type Fctr = crate::Reg<fctr::FctrSpec>;
#[doc = "Control register"]
pub mod fctr;
#[doc = "FBWST (rw) register accessor: Wait state register\n\nYou can [`read`](crate::Reg::read) this register and get [`fbwst::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fbwst::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fbwst`] module"]
#[doc(alias = "FBWST")]
pub type Fbwst = crate::Reg<fbwst::FbwstSpec>;
#[doc = "Wait state register"]
pub mod fbwst;
#[doc = "FMSSTART (rw) register accessor: Signature start address register\n\nYou can [`read`](crate::Reg::read) this register and get [`fmsstart::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fmsstart::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fmsstart`] module"]
#[doc(alias = "FMSSTART")]
pub type Fmsstart = crate::Reg<fmsstart::FmsstartSpec>;
#[doc = "Signature start address register"]
pub mod fmsstart;
#[doc = "FMSSTOP (rw) register accessor: Signature stop-address register\n\nYou can [`read`](crate::Reg::read) this register and get [`fmsstop::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fmsstop::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fmsstop`] module"]
#[doc(alias = "FMSSTOP")]
pub type Fmsstop = crate::Reg<fmsstop::FmsstopSpec>;
#[doc = "Signature stop-address register"]
pub mod fmsstop;
#[doc = "FMSW (r) register accessor: Words of 128-bit signature word\n\nYou can [`read`](crate::Reg::read) this register and get [`fmsw::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fmsw`] module"]
#[doc(alias = "FMSW")]
pub type Fmsw = crate::Reg<fmsw::FmswSpec>;
#[doc = "Words of 128-bit signature word"]
pub mod fmsw;
#[doc = "FMSTAT (r) register accessor: Signature generation status register\n\nYou can [`read`](crate::Reg::read) this register and get [`fmstat::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fmstat`] module"]
#[doc(alias = "FMSTAT")]
pub type Fmstat = crate::Reg<fmstat::FmstatSpec>;
#[doc = "Signature generation status register"]
pub mod fmstat;
#[doc = "FMSTATCLR (w) register accessor: Signature generation status clear register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fmstatclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fmstatclr`] module"]
#[doc(alias = "FMSTATCLR")]
pub type Fmstatclr = crate::Reg<fmstatclr::FmstatclrSpec>;
#[doc = "Signature generation status clear register"]
pub mod fmstatclr;
