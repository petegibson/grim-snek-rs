#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    pio00: Pio00,
    pio01: Pio01,
    pio02: Pio02,
    pio03: Pio03,
    pio04: Pio04,
    pio05: Pio05,
    pio06: Pio06,
    pio07: Pio07,
    pio08: Pio08,
    pio09: Pio09,
    pio010: Pio010,
    pio011: Pio011,
    pio012: Pio012,
    pio013: Pio013,
    pio014: Pio014,
    pio015: Pio015,
    pio016: Pio016,
    pio017: Pio017,
    pio018: Pio018,
    pio019: Pio019,
    pio020: Pio020,
    pio021: Pio021,
    pio022: Pio022,
    pio023: Pio023,
    pio024: Pio024,
    pio025: Pio025,
    pio026: Pio026,
    pio027: Pio027,
    pio028: Pio028,
    pio029: Pio029,
    pio030: Pio030,
    pio031: Pio031,
    pio10: Pio10,
    pio11: Pio11,
    pio12: Pio12,
    pio13: Pio13,
    pio14: Pio14,
    pio15: Pio15,
    pio16: Pio16,
    pio17: Pio17,
    pio18: Pio18,
    pio19: Pio19,
    pio110: Pio110,
    pio111: Pio111,
    pio112: Pio112,
    pio113: Pio113,
    pio114: Pio114,
    pio115: Pio115,
    pio116: Pio116,
    pio117: Pio117,
    pio118: Pio118,
    pio119: Pio119,
    pio120: Pio120,
    pio121: Pio121,
    pio122: Pio122,
    pio123: Pio123,
    pio124: Pio124,
    pio125: Pio125,
    pio126: Pio126,
    pio127: Pio127,
    pio128: Pio128,
    pio129: Pio129,
    pio130: Pio130,
    pio131: Pio131,
}
impl RegisterBlock {
    #[doc = "0x00 - Digital I/O control for port 0 pins PIO0_0"]
    #[inline(always)]
    pub const fn pio00(&self) -> &Pio00 {
        &self.pio00
    }
    #[doc = "0x04 - Digital I/O control for port 0 pins PIO0_1"]
    #[inline(always)]
    pub const fn pio01(&self) -> &Pio01 {
        &self.pio01
    }
    #[doc = "0x08 - Digital I/O control for port 0 pins PIO0_2"]
    #[inline(always)]
    pub const fn pio02(&self) -> &Pio02 {
        &self.pio02
    }
    #[doc = "0x0c - Digital I/O control for port 0 pins PIO0_3"]
    #[inline(always)]
    pub const fn pio03(&self) -> &Pio03 {
        &self.pio03
    }
    #[doc = "0x10 - Digital I/O control for port 0 pins PIO0_4"]
    #[inline(always)]
    pub const fn pio04(&self) -> &Pio04 {
        &self.pio04
    }
    #[doc = "0x14 - Digital I/O control for port 0 pins PIO0_5"]
    #[inline(always)]
    pub const fn pio05(&self) -> &Pio05 {
        &self.pio05
    }
    #[doc = "0x18 - Digital I/O control for port 0 pins PIO0_6"]
    #[inline(always)]
    pub const fn pio06(&self) -> &Pio06 {
        &self.pio06
    }
    #[doc = "0x1c - Digital I/O control for port 0 pins PIO0_7"]
    #[inline(always)]
    pub const fn pio07(&self) -> &Pio07 {
        &self.pio07
    }
    #[doc = "0x20 - Digital I/O control for port 0 pins PIO0_8"]
    #[inline(always)]
    pub const fn pio08(&self) -> &Pio08 {
        &self.pio08
    }
    #[doc = "0x24 - Digital I/O control for port 0 pins PIO0_9"]
    #[inline(always)]
    pub const fn pio09(&self) -> &Pio09 {
        &self.pio09
    }
    #[doc = "0x28 - Digital I/O control for port 0 pins PIO0_10"]
    #[inline(always)]
    pub const fn pio010(&self) -> &Pio010 {
        &self.pio010
    }
    #[doc = "0x2c - Digital I/O control for port 0 pins PIO0_11"]
    #[inline(always)]
    pub const fn pio011(&self) -> &Pio011 {
        &self.pio011
    }
    #[doc = "0x30 - Digital I/O control for port 0 pins PIO0_12"]
    #[inline(always)]
    pub const fn pio012(&self) -> &Pio012 {
        &self.pio012
    }
    #[doc = "0x34 - Digital I/O control for port 0 pins PIO0_13"]
    #[inline(always)]
    pub const fn pio013(&self) -> &Pio013 {
        &self.pio013
    }
    #[doc = "0x38 - Digital I/O control for port 0 pins PIO0_14"]
    #[inline(always)]
    pub const fn pio014(&self) -> &Pio014 {
        &self.pio014
    }
    #[doc = "0x3c - Digital I/O control for port 0 pins PIO0_15"]
    #[inline(always)]
    pub const fn pio015(&self) -> &Pio015 {
        &self.pio015
    }
    #[doc = "0x40 - Digital I/O control for port 0 pins PIO0_16"]
    #[inline(always)]
    pub const fn pio016(&self) -> &Pio016 {
        &self.pio016
    }
    #[doc = "0x44 - Digital I/O control for port 0 pins PIO0_17"]
    #[inline(always)]
    pub const fn pio017(&self) -> &Pio017 {
        &self.pio017
    }
    #[doc = "0x48 - Digital I/O control for port 0 pins PIO0_18"]
    #[inline(always)]
    pub const fn pio018(&self) -> &Pio018 {
        &self.pio018
    }
    #[doc = "0x4c - Digital I/O control for port 0 pins PIO0_19"]
    #[inline(always)]
    pub const fn pio019(&self) -> &Pio019 {
        &self.pio019
    }
    #[doc = "0x50 - Digital I/O control for port 0 pins PIO0_20"]
    #[inline(always)]
    pub const fn pio020(&self) -> &Pio020 {
        &self.pio020
    }
    #[doc = "0x54 - Digital I/O control for port 0 pins PIO0_21"]
    #[inline(always)]
    pub const fn pio021(&self) -> &Pio021 {
        &self.pio021
    }
    #[doc = "0x58 - Digital I/O control for port 0 pins PIO0_22"]
    #[inline(always)]
    pub const fn pio022(&self) -> &Pio022 {
        &self.pio022
    }
    #[doc = "0x5c - Digital I/O control for port 0 pins PIO0_23"]
    #[inline(always)]
    pub const fn pio023(&self) -> &Pio023 {
        &self.pio023
    }
    #[doc = "0x60 - Digital I/O control for port 0 pins PIO0_24"]
    #[inline(always)]
    pub const fn pio024(&self) -> &Pio024 {
        &self.pio024
    }
    #[doc = "0x64 - Digital I/O control for port 0 pins PIO0_25"]
    #[inline(always)]
    pub const fn pio025(&self) -> &Pio025 {
        &self.pio025
    }
    #[doc = "0x68 - Digital I/O control for port 0 pins PIO0_26"]
    #[inline(always)]
    pub const fn pio026(&self) -> &Pio026 {
        &self.pio026
    }
    #[doc = "0x6c - Digital I/O control for port 0 pins PIO0_27"]
    #[inline(always)]
    pub const fn pio027(&self) -> &Pio027 {
        &self.pio027
    }
    #[doc = "0x70 - Digital I/O control for port 0 pins PIO0_28"]
    #[inline(always)]
    pub const fn pio028(&self) -> &Pio028 {
        &self.pio028
    }
    #[doc = "0x74 - Digital I/O control for port 0 pins PIO0_29"]
    #[inline(always)]
    pub const fn pio029(&self) -> &Pio029 {
        &self.pio029
    }
    #[doc = "0x78 - Digital I/O control for port 0 pins PIO0_30"]
    #[inline(always)]
    pub const fn pio030(&self) -> &Pio030 {
        &self.pio030
    }
    #[doc = "0x7c - Digital I/O control for port 0 pins PIO0_31"]
    #[inline(always)]
    pub const fn pio031(&self) -> &Pio031 {
        &self.pio031
    }
    #[doc = "0x80 - Digital I/O control for port 1 pins PIO1_0"]
    #[inline(always)]
    pub const fn pio10(&self) -> &Pio10 {
        &self.pio10
    }
    #[doc = "0x84 - Digital I/O control for port 1 pins PIO1_1"]
    #[inline(always)]
    pub const fn pio11(&self) -> &Pio11 {
        &self.pio11
    }
    #[doc = "0x88 - Digital I/O control for port 1 pins PIO1_2"]
    #[inline(always)]
    pub const fn pio12(&self) -> &Pio12 {
        &self.pio12
    }
    #[doc = "0x8c - Digital I/O control for port 1 pins PIO1_3"]
    #[inline(always)]
    pub const fn pio13(&self) -> &Pio13 {
        &self.pio13
    }
    #[doc = "0x90 - Digital I/O control for port 1 pins PIO1_4"]
    #[inline(always)]
    pub const fn pio14(&self) -> &Pio14 {
        &self.pio14
    }
    #[doc = "0x94 - Digital I/O control for port 1 pins PIO1_5"]
    #[inline(always)]
    pub const fn pio15(&self) -> &Pio15 {
        &self.pio15
    }
    #[doc = "0x98 - Digital I/O control for port 1 pins PIO1_6"]
    #[inline(always)]
    pub const fn pio16(&self) -> &Pio16 {
        &self.pio16
    }
    #[doc = "0x9c - Digital I/O control for port 1 pins PIO1_7"]
    #[inline(always)]
    pub const fn pio17(&self) -> &Pio17 {
        &self.pio17
    }
    #[doc = "0xa0 - Digital I/O control for port 1 pins PIO1_8"]
    #[inline(always)]
    pub const fn pio18(&self) -> &Pio18 {
        &self.pio18
    }
    #[doc = "0xa4 - Digital I/O control for port 1 pins PIO1_9"]
    #[inline(always)]
    pub const fn pio19(&self) -> &Pio19 {
        &self.pio19
    }
    #[doc = "0xa8 - Digital I/O control for port 1 pins PIO1_10"]
    #[inline(always)]
    pub const fn pio110(&self) -> &Pio110 {
        &self.pio110
    }
    #[doc = "0xac - Digital I/O control for port 1 pins PIO1_11"]
    #[inline(always)]
    pub const fn pio111(&self) -> &Pio111 {
        &self.pio111
    }
    #[doc = "0xb0 - Digital I/O control for port 1 pins PIO1_12"]
    #[inline(always)]
    pub const fn pio112(&self) -> &Pio112 {
        &self.pio112
    }
    #[doc = "0xb4 - Digital I/O control for port 1 pins PIO1_13"]
    #[inline(always)]
    pub const fn pio113(&self) -> &Pio113 {
        &self.pio113
    }
    #[doc = "0xb8 - Digital I/O control for port 1 pins PIO1_14"]
    #[inline(always)]
    pub const fn pio114(&self) -> &Pio114 {
        &self.pio114
    }
    #[doc = "0xbc - Digital I/O control for port 1 pins PIO1_15"]
    #[inline(always)]
    pub const fn pio115(&self) -> &Pio115 {
        &self.pio115
    }
    #[doc = "0xc0 - Digital I/O control for port 1 pins PIO1_16"]
    #[inline(always)]
    pub const fn pio116(&self) -> &Pio116 {
        &self.pio116
    }
    #[doc = "0xc4 - Digital I/O control for port 1 pins PIO1_17"]
    #[inline(always)]
    pub const fn pio117(&self) -> &Pio117 {
        &self.pio117
    }
    #[doc = "0xc8 - Digital I/O control for port 1 pins PIO1_18"]
    #[inline(always)]
    pub const fn pio118(&self) -> &Pio118 {
        &self.pio118
    }
    #[doc = "0xcc - Digital I/O control for port 1 pins PIO1_19"]
    #[inline(always)]
    pub const fn pio119(&self) -> &Pio119 {
        &self.pio119
    }
    #[doc = "0xd0 - Digital I/O control for port 1 pins PIO1_20"]
    #[inline(always)]
    pub const fn pio120(&self) -> &Pio120 {
        &self.pio120
    }
    #[doc = "0xd4 - Digital I/O control for port 1 pins PIO1_21"]
    #[inline(always)]
    pub const fn pio121(&self) -> &Pio121 {
        &self.pio121
    }
    #[doc = "0xd8 - Digital I/O control for port 1 pins PIO1_22"]
    #[inline(always)]
    pub const fn pio122(&self) -> &Pio122 {
        &self.pio122
    }
    #[doc = "0xdc - Digital I/O control for port 1 pins PIO1_23"]
    #[inline(always)]
    pub const fn pio123(&self) -> &Pio123 {
        &self.pio123
    }
    #[doc = "0xe0 - Digital I/O control for port 1 pins PIO1_24"]
    #[inline(always)]
    pub const fn pio124(&self) -> &Pio124 {
        &self.pio124
    }
    #[doc = "0xe4 - Digital I/O control for port 1 pins PIO1_25"]
    #[inline(always)]
    pub const fn pio125(&self) -> &Pio125 {
        &self.pio125
    }
    #[doc = "0xe8 - Digital I/O control for port 1 pins PIO1_26"]
    #[inline(always)]
    pub const fn pio126(&self) -> &Pio126 {
        &self.pio126
    }
    #[doc = "0xec - Digital I/O control for port 1 pins PIO1_27"]
    #[inline(always)]
    pub const fn pio127(&self) -> &Pio127 {
        &self.pio127
    }
    #[doc = "0xf0 - Digital I/O control for port 1 pins PIO1_28"]
    #[inline(always)]
    pub const fn pio128(&self) -> &Pio128 {
        &self.pio128
    }
    #[doc = "0xf4 - Digital I/O control for port 1 pins PIO1_29"]
    #[inline(always)]
    pub const fn pio129(&self) -> &Pio129 {
        &self.pio129
    }
    #[doc = "0xf8 - Digital I/O control for port 1 pins PIO1_30"]
    #[inline(always)]
    pub const fn pio130(&self) -> &Pio130 {
        &self.pio130
    }
    #[doc = "0xfc - Digital I/O control for port 1 pins PIO1_31"]
    #[inline(always)]
    pub const fn pio131(&self) -> &Pio131 {
        &self.pio131
    }
}
#[doc = "PIO00 (rw) register accessor: Digital I/O control for port 0 pins PIO0_0\n\nYou can [`read`](crate::Reg::read) this register and get [`pio00::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio00::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio00`] module"]
#[doc(alias = "PIO00")]
pub type Pio00 = crate::Reg<pio00::Pio00Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_0"]
pub mod pio00;
#[doc = "PIO01 (rw) register accessor: Digital I/O control for port 0 pins PIO0_1\n\nYou can [`read`](crate::Reg::read) this register and get [`pio01::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio01::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio01`] module"]
#[doc(alias = "PIO01")]
pub type Pio01 = crate::Reg<pio01::Pio01Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_1"]
pub mod pio01;
#[doc = "PIO02 (rw) register accessor: Digital I/O control for port 0 pins PIO0_2\n\nYou can [`read`](crate::Reg::read) this register and get [`pio02::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio02::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio02`] module"]
#[doc(alias = "PIO02")]
pub type Pio02 = crate::Reg<pio02::Pio02Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_2"]
pub mod pio02;
#[doc = "PIO03 (rw) register accessor: Digital I/O control for port 0 pins PIO0_3\n\nYou can [`read`](crate::Reg::read) this register and get [`pio03::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio03::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio03`] module"]
#[doc(alias = "PIO03")]
pub type Pio03 = crate::Reg<pio03::Pio03Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_3"]
pub mod pio03;
#[doc = "PIO04 (rw) register accessor: Digital I/O control for port 0 pins PIO0_4\n\nYou can [`read`](crate::Reg::read) this register and get [`pio04::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio04::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio04`] module"]
#[doc(alias = "PIO04")]
pub type Pio04 = crate::Reg<pio04::Pio04Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_4"]
pub mod pio04;
#[doc = "PIO05 (rw) register accessor: Digital I/O control for port 0 pins PIO0_5\n\nYou can [`read`](crate::Reg::read) this register and get [`pio05::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio05::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio05`] module"]
#[doc(alias = "PIO05")]
pub type Pio05 = crate::Reg<pio05::Pio05Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_5"]
pub mod pio05;
#[doc = "PIO06 (rw) register accessor: Digital I/O control for port 0 pins PIO0_6\n\nYou can [`read`](crate::Reg::read) this register and get [`pio06::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio06::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio06`] module"]
#[doc(alias = "PIO06")]
pub type Pio06 = crate::Reg<pio06::Pio06Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_6"]
pub mod pio06;
#[doc = "PIO07 (rw) register accessor: Digital I/O control for port 0 pins PIO0_7\n\nYou can [`read`](crate::Reg::read) this register and get [`pio07::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio07::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio07`] module"]
#[doc(alias = "PIO07")]
pub type Pio07 = crate::Reg<pio07::Pio07Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_7"]
pub mod pio07;
#[doc = "PIO08 (rw) register accessor: Digital I/O control for port 0 pins PIO0_8\n\nYou can [`read`](crate::Reg::read) this register and get [`pio08::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio08::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio08`] module"]
#[doc(alias = "PIO08")]
pub type Pio08 = crate::Reg<pio08::Pio08Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_8"]
pub mod pio08;
#[doc = "PIO09 (rw) register accessor: Digital I/O control for port 0 pins PIO0_9\n\nYou can [`read`](crate::Reg::read) this register and get [`pio09::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio09::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio09`] module"]
#[doc(alias = "PIO09")]
pub type Pio09 = crate::Reg<pio09::Pio09Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_9"]
pub mod pio09;
#[doc = "PIO010 (rw) register accessor: Digital I/O control for port 0 pins PIO0_10\n\nYou can [`read`](crate::Reg::read) this register and get [`pio010::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio010::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio010`] module"]
#[doc(alias = "PIO010")]
pub type Pio010 = crate::Reg<pio010::Pio010Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_10"]
pub mod pio010;
#[doc = "PIO011 (rw) register accessor: Digital I/O control for port 0 pins PIO0_11\n\nYou can [`read`](crate::Reg::read) this register and get [`pio011::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio011::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio011`] module"]
#[doc(alias = "PIO011")]
pub type Pio011 = crate::Reg<pio011::Pio011Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_11"]
pub mod pio011;
#[doc = "PIO012 (rw) register accessor: Digital I/O control for port 0 pins PIO0_12\n\nYou can [`read`](crate::Reg::read) this register and get [`pio012::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio012::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio012`] module"]
#[doc(alias = "PIO012")]
pub type Pio012 = crate::Reg<pio012::Pio012Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_12"]
pub mod pio012;
#[doc = "PIO013 (rw) register accessor: Digital I/O control for port 0 pins PIO0_13\n\nYou can [`read`](crate::Reg::read) this register and get [`pio013::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio013::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio013`] module"]
#[doc(alias = "PIO013")]
pub type Pio013 = crate::Reg<pio013::Pio013Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_13"]
pub mod pio013;
#[doc = "PIO014 (rw) register accessor: Digital I/O control for port 0 pins PIO0_14\n\nYou can [`read`](crate::Reg::read) this register and get [`pio014::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio014::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio014`] module"]
#[doc(alias = "PIO014")]
pub type Pio014 = crate::Reg<pio014::Pio014Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_14"]
pub mod pio014;
#[doc = "PIO015 (rw) register accessor: Digital I/O control for port 0 pins PIO0_15\n\nYou can [`read`](crate::Reg::read) this register and get [`pio015::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio015::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio015`] module"]
#[doc(alias = "PIO015")]
pub type Pio015 = crate::Reg<pio015::Pio015Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_15"]
pub mod pio015;
#[doc = "PIO016 (rw) register accessor: Digital I/O control for port 0 pins PIO0_16\n\nYou can [`read`](crate::Reg::read) this register and get [`pio016::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio016::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio016`] module"]
#[doc(alias = "PIO016")]
pub type Pio016 = crate::Reg<pio016::Pio016Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_16"]
pub mod pio016;
#[doc = "PIO017 (rw) register accessor: Digital I/O control for port 0 pins PIO0_17\n\nYou can [`read`](crate::Reg::read) this register and get [`pio017::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio017::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio017`] module"]
#[doc(alias = "PIO017")]
pub type Pio017 = crate::Reg<pio017::Pio017Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_17"]
pub mod pio017;
#[doc = "PIO018 (rw) register accessor: Digital I/O control for port 0 pins PIO0_18\n\nYou can [`read`](crate::Reg::read) this register and get [`pio018::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio018::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio018`] module"]
#[doc(alias = "PIO018")]
pub type Pio018 = crate::Reg<pio018::Pio018Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_18"]
pub mod pio018;
#[doc = "PIO019 (rw) register accessor: Digital I/O control for port 0 pins PIO0_19\n\nYou can [`read`](crate::Reg::read) this register and get [`pio019::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio019::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio019`] module"]
#[doc(alias = "PIO019")]
pub type Pio019 = crate::Reg<pio019::Pio019Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_19"]
pub mod pio019;
#[doc = "PIO020 (rw) register accessor: Digital I/O control for port 0 pins PIO0_20\n\nYou can [`read`](crate::Reg::read) this register and get [`pio020::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio020::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio020`] module"]
#[doc(alias = "PIO020")]
pub type Pio020 = crate::Reg<pio020::Pio020Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_20"]
pub mod pio020;
#[doc = "PIO021 (rw) register accessor: Digital I/O control for port 0 pins PIO0_21\n\nYou can [`read`](crate::Reg::read) this register and get [`pio021::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio021::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio021`] module"]
#[doc(alias = "PIO021")]
pub type Pio021 = crate::Reg<pio021::Pio021Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_21"]
pub mod pio021;
#[doc = "PIO022 (rw) register accessor: Digital I/O control for port 0 pins PIO0_22\n\nYou can [`read`](crate::Reg::read) this register and get [`pio022::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio022::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio022`] module"]
#[doc(alias = "PIO022")]
pub type Pio022 = crate::Reg<pio022::Pio022Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_22"]
pub mod pio022;
#[doc = "PIO023 (rw) register accessor: Digital I/O control for port 0 pins PIO0_23\n\nYou can [`read`](crate::Reg::read) this register and get [`pio023::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio023::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio023`] module"]
#[doc(alias = "PIO023")]
pub type Pio023 = crate::Reg<pio023::Pio023Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_23"]
pub mod pio023;
#[doc = "PIO024 (rw) register accessor: Digital I/O control for port 0 pins PIO0_24\n\nYou can [`read`](crate::Reg::read) this register and get [`pio024::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio024::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio024`] module"]
#[doc(alias = "PIO024")]
pub type Pio024 = crate::Reg<pio024::Pio024Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_24"]
pub mod pio024;
#[doc = "PIO025 (rw) register accessor: Digital I/O control for port 0 pins PIO0_25\n\nYou can [`read`](crate::Reg::read) this register and get [`pio025::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio025::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio025`] module"]
#[doc(alias = "PIO025")]
pub type Pio025 = crate::Reg<pio025::Pio025Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_25"]
pub mod pio025;
#[doc = "PIO026 (rw) register accessor: Digital I/O control for port 0 pins PIO0_26\n\nYou can [`read`](crate::Reg::read) this register and get [`pio026::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio026::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio026`] module"]
#[doc(alias = "PIO026")]
pub type Pio026 = crate::Reg<pio026::Pio026Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_26"]
pub mod pio026;
#[doc = "PIO027 (rw) register accessor: Digital I/O control for port 0 pins PIO0_27\n\nYou can [`read`](crate::Reg::read) this register and get [`pio027::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio027::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio027`] module"]
#[doc(alias = "PIO027")]
pub type Pio027 = crate::Reg<pio027::Pio027Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_27"]
pub mod pio027;
#[doc = "PIO028 (rw) register accessor: Digital I/O control for port 0 pins PIO0_28\n\nYou can [`read`](crate::Reg::read) this register and get [`pio028::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio028::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio028`] module"]
#[doc(alias = "PIO028")]
pub type Pio028 = crate::Reg<pio028::Pio028Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_28"]
pub mod pio028;
#[doc = "PIO029 (rw) register accessor: Digital I/O control for port 0 pins PIO0_29\n\nYou can [`read`](crate::Reg::read) this register and get [`pio029::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio029::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio029`] module"]
#[doc(alias = "PIO029")]
pub type Pio029 = crate::Reg<pio029::Pio029Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_29"]
pub mod pio029;
#[doc = "PIO030 (rw) register accessor: Digital I/O control for port 0 pins PIO0_30\n\nYou can [`read`](crate::Reg::read) this register and get [`pio030::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio030::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio030`] module"]
#[doc(alias = "PIO030")]
pub type Pio030 = crate::Reg<pio030::Pio030Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_30"]
pub mod pio030;
#[doc = "PIO031 (rw) register accessor: Digital I/O control for port 0 pins PIO0_31\n\nYou can [`read`](crate::Reg::read) this register and get [`pio031::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio031::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio031`] module"]
#[doc(alias = "PIO031")]
pub type Pio031 = crate::Reg<pio031::Pio031Spec>;
#[doc = "Digital I/O control for port 0 pins PIO0_31"]
pub mod pio031;
#[doc = "PIO10 (rw) register accessor: Digital I/O control for port 1 pins PIO1_0\n\nYou can [`read`](crate::Reg::read) this register and get [`pio10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio10`] module"]
#[doc(alias = "PIO10")]
pub type Pio10 = crate::Reg<pio10::Pio10Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_0"]
pub mod pio10;
#[doc = "PIO11 (rw) register accessor: Digital I/O control for port 1 pins PIO1_1\n\nYou can [`read`](crate::Reg::read) this register and get [`pio11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio11`] module"]
#[doc(alias = "PIO11")]
pub type Pio11 = crate::Reg<pio11::Pio11Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_1"]
pub mod pio11;
#[doc = "PIO12 (rw) register accessor: Digital I/O control for port 1 pins PIO1_2\n\nYou can [`read`](crate::Reg::read) this register and get [`pio12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio12`] module"]
#[doc(alias = "PIO12")]
pub type Pio12 = crate::Reg<pio12::Pio12Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_2"]
pub mod pio12;
#[doc = "PIO13 (rw) register accessor: Digital I/O control for port 1 pins PIO1_3\n\nYou can [`read`](crate::Reg::read) this register and get [`pio13::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio13::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio13`] module"]
#[doc(alias = "PIO13")]
pub type Pio13 = crate::Reg<pio13::Pio13Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_3"]
pub mod pio13;
#[doc = "PIO14 (rw) register accessor: Digital I/O control for port 1 pins PIO1_4\n\nYou can [`read`](crate::Reg::read) this register and get [`pio14::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio14::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio14`] module"]
#[doc(alias = "PIO14")]
pub type Pio14 = crate::Reg<pio14::Pio14Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_4"]
pub mod pio14;
#[doc = "PIO15 (rw) register accessor: Digital I/O control for port 1 pins PIO1_5\n\nYou can [`read`](crate::Reg::read) this register and get [`pio15::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio15::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio15`] module"]
#[doc(alias = "PIO15")]
pub type Pio15 = crate::Reg<pio15::Pio15Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_5"]
pub mod pio15;
#[doc = "PIO16 (rw) register accessor: Digital I/O control for port 1 pins PIO1_6\n\nYou can [`read`](crate::Reg::read) this register and get [`pio16::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio16::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio16`] module"]
#[doc(alias = "PIO16")]
pub type Pio16 = crate::Reg<pio16::Pio16Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_6"]
pub mod pio16;
#[doc = "PIO17 (rw) register accessor: Digital I/O control for port 1 pins PIO1_7\n\nYou can [`read`](crate::Reg::read) this register and get [`pio17::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio17::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio17`] module"]
#[doc(alias = "PIO17")]
pub type Pio17 = crate::Reg<pio17::Pio17Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_7"]
pub mod pio17;
#[doc = "PIO18 (rw) register accessor: Digital I/O control for port 1 pins PIO1_8\n\nYou can [`read`](crate::Reg::read) this register and get [`pio18::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio18::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio18`] module"]
#[doc(alias = "PIO18")]
pub type Pio18 = crate::Reg<pio18::Pio18Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_8"]
pub mod pio18;
#[doc = "PIO19 (rw) register accessor: Digital I/O control for port 1 pins PIO1_9\n\nYou can [`read`](crate::Reg::read) this register and get [`pio19::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio19::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio19`] module"]
#[doc(alias = "PIO19")]
pub type Pio19 = crate::Reg<pio19::Pio19Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_9"]
pub mod pio19;
#[doc = "PIO110 (rw) register accessor: Digital I/O control for port 1 pins PIO1_10\n\nYou can [`read`](crate::Reg::read) this register and get [`pio110::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio110::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio110`] module"]
#[doc(alias = "PIO110")]
pub type Pio110 = crate::Reg<pio110::Pio110Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_10"]
pub mod pio110;
#[doc = "PIO111 (rw) register accessor: Digital I/O control for port 1 pins PIO1_11\n\nYou can [`read`](crate::Reg::read) this register and get [`pio111::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio111::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio111`] module"]
#[doc(alias = "PIO111")]
pub type Pio111 = crate::Reg<pio111::Pio111Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_11"]
pub mod pio111;
#[doc = "PIO112 (rw) register accessor: Digital I/O control for port 1 pins PIO1_12\n\nYou can [`read`](crate::Reg::read) this register and get [`pio112::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio112::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio112`] module"]
#[doc(alias = "PIO112")]
pub type Pio112 = crate::Reg<pio112::Pio112Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_12"]
pub mod pio112;
#[doc = "PIO113 (rw) register accessor: Digital I/O control for port 1 pins PIO1_13\n\nYou can [`read`](crate::Reg::read) this register and get [`pio113::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio113::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio113`] module"]
#[doc(alias = "PIO113")]
pub type Pio113 = crate::Reg<pio113::Pio113Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_13"]
pub mod pio113;
#[doc = "PIO114 (rw) register accessor: Digital I/O control for port 1 pins PIO1_14\n\nYou can [`read`](crate::Reg::read) this register and get [`pio114::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio114::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio114`] module"]
#[doc(alias = "PIO114")]
pub type Pio114 = crate::Reg<pio114::Pio114Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_14"]
pub mod pio114;
#[doc = "PIO115 (rw) register accessor: Digital I/O control for port 1 pins PIO1_15\n\nYou can [`read`](crate::Reg::read) this register and get [`pio115::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio115::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio115`] module"]
#[doc(alias = "PIO115")]
pub type Pio115 = crate::Reg<pio115::Pio115Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_15"]
pub mod pio115;
#[doc = "PIO116 (rw) register accessor: Digital I/O control for port 1 pins PIO1_16\n\nYou can [`read`](crate::Reg::read) this register and get [`pio116::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio116::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio116`] module"]
#[doc(alias = "PIO116")]
pub type Pio116 = crate::Reg<pio116::Pio116Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_16"]
pub mod pio116;
#[doc = "PIO117 (rw) register accessor: Digital I/O control for port 1 pins PIO1_17\n\nYou can [`read`](crate::Reg::read) this register and get [`pio117::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio117::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio117`] module"]
#[doc(alias = "PIO117")]
pub type Pio117 = crate::Reg<pio117::Pio117Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_17"]
pub mod pio117;
#[doc = "PIO118 (rw) register accessor: Digital I/O control for port 1 pins PIO1_18\n\nYou can [`read`](crate::Reg::read) this register and get [`pio118::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio118::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio118`] module"]
#[doc(alias = "PIO118")]
pub type Pio118 = crate::Reg<pio118::Pio118Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_18"]
pub mod pio118;
#[doc = "PIO119 (rw) register accessor: Digital I/O control for port 1 pins PIO1_19\n\nYou can [`read`](crate::Reg::read) this register and get [`pio119::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio119::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio119`] module"]
#[doc(alias = "PIO119")]
pub type Pio119 = crate::Reg<pio119::Pio119Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_19"]
pub mod pio119;
#[doc = "PIO120 (rw) register accessor: Digital I/O control for port 1 pins PIO1_20\n\nYou can [`read`](crate::Reg::read) this register and get [`pio120::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio120::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio120`] module"]
#[doc(alias = "PIO120")]
pub type Pio120 = crate::Reg<pio120::Pio120Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_20"]
pub mod pio120;
#[doc = "PIO121 (rw) register accessor: Digital I/O control for port 1 pins PIO1_21\n\nYou can [`read`](crate::Reg::read) this register and get [`pio121::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio121::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio121`] module"]
#[doc(alias = "PIO121")]
pub type Pio121 = crate::Reg<pio121::Pio121Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_21"]
pub mod pio121;
#[doc = "PIO122 (rw) register accessor: Digital I/O control for port 1 pins PIO1_22\n\nYou can [`read`](crate::Reg::read) this register and get [`pio122::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio122::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio122`] module"]
#[doc(alias = "PIO122")]
pub type Pio122 = crate::Reg<pio122::Pio122Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_22"]
pub mod pio122;
#[doc = "PIO123 (rw) register accessor: Digital I/O control for port 1 pins PIO1_23\n\nYou can [`read`](crate::Reg::read) this register and get [`pio123::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio123::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio123`] module"]
#[doc(alias = "PIO123")]
pub type Pio123 = crate::Reg<pio123::Pio123Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_23"]
pub mod pio123;
#[doc = "PIO124 (rw) register accessor: Digital I/O control for port 1 pins PIO1_24\n\nYou can [`read`](crate::Reg::read) this register and get [`pio124::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio124::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio124`] module"]
#[doc(alias = "PIO124")]
pub type Pio124 = crate::Reg<pio124::Pio124Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_24"]
pub mod pio124;
#[doc = "PIO125 (rw) register accessor: Digital I/O control for port 1 pins PIO1_25\n\nYou can [`read`](crate::Reg::read) this register and get [`pio125::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio125::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio125`] module"]
#[doc(alias = "PIO125")]
pub type Pio125 = crate::Reg<pio125::Pio125Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_25"]
pub mod pio125;
#[doc = "PIO126 (rw) register accessor: Digital I/O control for port 1 pins PIO1_26\n\nYou can [`read`](crate::Reg::read) this register and get [`pio126::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio126::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio126`] module"]
#[doc(alias = "PIO126")]
pub type Pio126 = crate::Reg<pio126::Pio126Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_26"]
pub mod pio126;
#[doc = "PIO127 (rw) register accessor: Digital I/O control for port 1 pins PIO1_27\n\nYou can [`read`](crate::Reg::read) this register and get [`pio127::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio127::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio127`] module"]
#[doc(alias = "PIO127")]
pub type Pio127 = crate::Reg<pio127::Pio127Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_27"]
pub mod pio127;
#[doc = "PIO128 (rw) register accessor: Digital I/O control for port 1 pins PIO1_28\n\nYou can [`read`](crate::Reg::read) this register and get [`pio128::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio128::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio128`] module"]
#[doc(alias = "PIO128")]
pub type Pio128 = crate::Reg<pio128::Pio128Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_28"]
pub mod pio128;
#[doc = "PIO129 (rw) register accessor: Digital I/O control for port 1 pins PIO1_29\n\nYou can [`read`](crate::Reg::read) this register and get [`pio129::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio129::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio129`] module"]
#[doc(alias = "PIO129")]
pub type Pio129 = crate::Reg<pio129::Pio129Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_29"]
pub mod pio129;
#[doc = "PIO130 (rw) register accessor: Digital I/O control for port 1 pins PIO1_30\n\nYou can [`read`](crate::Reg::read) this register and get [`pio130::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio130::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio130`] module"]
#[doc(alias = "PIO130")]
pub type Pio130 = crate::Reg<pio130::Pio130Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_30"]
pub mod pio130;
#[doc = "PIO131 (rw) register accessor: Digital I/O control for port 1 pins PIO1_31\n\nYou can [`read`](crate::Reg::read) this register and get [`pio131::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pio131::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pio131`] module"]
#[doc(alias = "PIO131")]
pub type Pio131 = crate::Reg<pio131::Pio131Spec>;
#[doc = "Digital I/O control for port 1 pins PIO1_31"]
pub mod pio131;
