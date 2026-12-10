#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    asyncpresetctrl: Asyncpresetctrl,
    asyncpresetctrlset: Asyncpresetctrlset,
    asyncpresetctrlclr: Asyncpresetctrlclr,
    _reserved3: [u8; 0x04],
    asyncapbclkctrl: Asyncapbclkctrl,
    asyncapbclkctrlset: Asyncapbclkctrlset,
    asyncapbclkctrlclr: Asyncapbclkctrlclr,
    _reserved6: [u8; 0x04],
    asyncapbclksela: Asyncapbclksela,
}
impl RegisterBlock {
    #[doc = "0x00 - Async peripheral reset control"]
    #[inline(always)]
    pub const fn asyncpresetctrl(&self) -> &Asyncpresetctrl {
        &self.asyncpresetctrl
    }
    #[doc = "0x04 - Set bits in ASYNCPRESETCTRL"]
    #[inline(always)]
    pub const fn asyncpresetctrlset(&self) -> &Asyncpresetctrlset {
        &self.asyncpresetctrlset
    }
    #[doc = "0x08 - Clear bits in ASYNCPRESETCTRL"]
    #[inline(always)]
    pub const fn asyncpresetctrlclr(&self) -> &Asyncpresetctrlclr {
        &self.asyncpresetctrlclr
    }
    #[doc = "0x10 - Async peripheral clock control"]
    #[inline(always)]
    pub const fn asyncapbclkctrl(&self) -> &Asyncapbclkctrl {
        &self.asyncapbclkctrl
    }
    #[doc = "0x14 - Set bits in ASYNCAPBCLKCTRL"]
    #[inline(always)]
    pub const fn asyncapbclkctrlset(&self) -> &Asyncapbclkctrlset {
        &self.asyncapbclkctrlset
    }
    #[doc = "0x18 - Clear bits in ASYNCAPBCLKCTRL"]
    #[inline(always)]
    pub const fn asyncapbclkctrlclr(&self) -> &Asyncapbclkctrlclr {
        &self.asyncapbclkctrlclr
    }
    #[doc = "0x20 - Async APB clock source select A"]
    #[inline(always)]
    pub const fn asyncapbclksela(&self) -> &Asyncapbclksela {
        &self.asyncapbclksela
    }
}
#[doc = "ASYNCPRESETCTRL (rw) register accessor: Async peripheral reset control\n\nYou can [`read`](crate::Reg::read) this register and get [`asyncpresetctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncpresetctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@asyncpresetctrl`] module"]
#[doc(alias = "ASYNCPRESETCTRL")]
pub type Asyncpresetctrl = crate::Reg<asyncpresetctrl::AsyncpresetctrlSpec>;
#[doc = "Async peripheral reset control"]
pub mod asyncpresetctrl;
#[doc = "ASYNCPRESETCTRLSET (w) register accessor: Set bits in ASYNCPRESETCTRL\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncpresetctrlset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@asyncpresetctrlset`] module"]
#[doc(alias = "ASYNCPRESETCTRLSET")]
pub type Asyncpresetctrlset = crate::Reg<asyncpresetctrlset::AsyncpresetctrlsetSpec>;
#[doc = "Set bits in ASYNCPRESETCTRL"]
pub mod asyncpresetctrlset;
#[doc = "ASYNCPRESETCTRLCLR (w) register accessor: Clear bits in ASYNCPRESETCTRL\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncpresetctrlclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@asyncpresetctrlclr`] module"]
#[doc(alias = "ASYNCPRESETCTRLCLR")]
pub type Asyncpresetctrlclr = crate::Reg<asyncpresetctrlclr::AsyncpresetctrlclrSpec>;
#[doc = "Clear bits in ASYNCPRESETCTRL"]
pub mod asyncpresetctrlclr;
#[doc = "ASYNCAPBCLKCTRL (rw) register accessor: Async peripheral clock control\n\nYou can [`read`](crate::Reg::read) this register and get [`asyncapbclkctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbclkctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@asyncapbclkctrl`] module"]
#[doc(alias = "ASYNCAPBCLKCTRL")]
pub type Asyncapbclkctrl = crate::Reg<asyncapbclkctrl::AsyncapbclkctrlSpec>;
#[doc = "Async peripheral clock control"]
pub mod asyncapbclkctrl;
#[doc = "ASYNCAPBCLKCTRLSET (w) register accessor: Set bits in ASYNCAPBCLKCTRL\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbclkctrlset::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@asyncapbclkctrlset`] module"]
#[doc(alias = "ASYNCAPBCLKCTRLSET")]
pub type Asyncapbclkctrlset = crate::Reg<asyncapbclkctrlset::AsyncapbclkctrlsetSpec>;
#[doc = "Set bits in ASYNCAPBCLKCTRL"]
pub mod asyncapbclkctrlset;
#[doc = "ASYNCAPBCLKCTRLCLR (w) register accessor: Clear bits in ASYNCAPBCLKCTRL\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbclkctrlclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@asyncapbclkctrlclr`] module"]
#[doc(alias = "ASYNCAPBCLKCTRLCLR")]
pub type Asyncapbclkctrlclr = crate::Reg<asyncapbclkctrlclr::AsyncapbclkctrlclrSpec>;
#[doc = "Clear bits in ASYNCAPBCLKCTRL"]
pub mod asyncapbclkctrlclr;
#[doc = "ASYNCAPBCLKSELA (rw) register accessor: Async APB clock source select A\n\nYou can [`read`](crate::Reg::read) this register and get [`asyncapbclksela::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbclksela::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@asyncapbclksela`] module"]
#[doc(alias = "ASYNCAPBCLKSELA")]
pub type Asyncapbclksela = crate::Reg<asyncapbclksela::AsyncapbclkselaSpec>;
#[doc = "Async APB clock source select A"]
pub mod asyncapbclksela;
