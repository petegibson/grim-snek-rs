#[doc = "Register `SYSPLLSSCTRL1` reader"]
pub type R = crate::R<Syspllssctrl1Spec>;
#[doc = "Register `SYSPLLSSCTRL1` writer"]
pub type W = crate::W<Syspllssctrl1Spec>;
#[doc = "Field `MD` reader - M- divider value with fraction. MD\\[18:11\\]: integer portion of the feedback divider value. MD\\[10:0\\]: fractional portion of the feedback divider value. In fractional mode, fcco = (2 - BYPASSCCODIV2) x (MD x 2^-11) x Fref"]
pub type MdR = crate::FieldReader<u32>;
#[doc = "Field `MD` writer - M- divider value with fraction. MD\\[18:11\\]: integer portion of the feedback divider value. MD\\[10:0\\]: fractional portion of the feedback divider value. In fractional mode, fcco = (2 - BYPASSCCODIV2) x (MD x 2^-11) x Fref"]
pub type MdW<'a, REG> = crate::FieldWriter<'a, REG, 19, u32>;
#[doc = "Field `MDREQ` reader - MD reload request. When a 1 is written to this bit, the MD value is loaded into the PLL. This bit is cleared when the load is complete"]
pub type MdreqR = crate::BitReader;
#[doc = "Field `MDREQ` writer - MD reload request. When a 1 is written to this bit, the MD value is loaded into the PLL. This bit is cleared when the load is complete"]
pub type MdreqW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MF` reader - Programmable modulation frequency fm = Fref/Nss with Fref = Fin/N 0b000 => Nss = 512 (fm _ 3.9 - 7.8 kHz) 0b001 => Nss _ 384 (fm _ 5.2 - 10.4 kHz) 0b010 => Nss = 256 (fm _ 7.8 - 15.6 kHz) 0b011 => Nss = 128 (fm _ 15.6 - 31.3 kHz) 0b100 => Nss = 64 (fm _ 32.3 - 64.5 kHz) 0b101 => Nss = 32 (fm _ 62.5- 125 kHz) 0b110 => Nss _ 24 (fm _ 83.3- 166.6 kHz) 0b111 => Nss = 16 (fm _ 125- 250 kHz)"]
pub type MfR = crate::FieldReader;
#[doc = "Field `MF` writer - Programmable modulation frequency fm = Fref/Nss with Fref = Fin/N 0b000 => Nss = 512 (fm _ 3.9 - 7.8 kHz) 0b001 => Nss _ 384 (fm _ 5.2 - 10.4 kHz) 0b010 => Nss = 256 (fm _ 7.8 - 15.6 kHz) 0b011 => Nss = 128 (fm _ 15.6 - 31.3 kHz) 0b100 => Nss = 64 (fm _ 32.3 - 64.5 kHz) 0b101 => Nss = 32 (fm _ 62.5- 125 kHz) 0b110 => Nss _ 24 (fm _ 83.3- 166.6 kHz) 0b111 => Nss = 16 (fm _ 125- 250 kHz)"]
pub type MfW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `MR` reader - Programmable frequency modulation depth. 0 = no spread. _fmodpk-pk = Fref x k/Fcco = k/MDdec 0b000 -> k = 0 (no spread spectrum) 0b001 => k _ 1 0b010 => k _ 1.5 0b011 => k _ 2 0b100 => k _ 3 0b101 => k _ 4 0b110 => k _ 6 0b111 => k _ 8"]
pub type MrR = crate::FieldReader;
#[doc = "Field `MR` writer - Programmable frequency modulation depth. 0 = no spread. _fmodpk-pk = Fref x k/Fcco = k/MDdec 0b000 -> k = 0 (no spread spectrum) 0b001 => k _ 1 0b010 => k _ 1.5 0b011 => k _ 2 0b100 => k _ 3 0b101 => k _ 4 0b110 => k _ 6 0b111 => k _ 8"]
pub type MrW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `MC` reader - Modulation waveform control. 0 = no compensation. Compensation for low pass filtering of the PLL to get a triangular modulation at the output of the PLL, giving a flat frequency spectrum. 0b00 => no compensation 0b10 => recommended setting 0b11 => max. compensation"]
pub type McR = crate::FieldReader;
#[doc = "Field `MC` writer - Modulation waveform control. 0 = no compensation. Compensation for low pass filtering of the PLL to get a triangular modulation at the output of the PLL, giving a flat frequency spectrum. 0b00 => no compensation 0b10 => recommended setting 0b11 => max. compensation"]
pub type McW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Spread spectrum power-down.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pd {
    #[doc = "0: Enabled. Spread spectrum controller is enabled"]
    Enabled = 0,
    #[doc = "1: Disabled. Spread spectrum controller is disabled."]
    Disabled = 1,
}
impl From<Pd> for bool {
    #[inline(always)]
    fn from(variant: Pd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PD` reader - Spread spectrum power-down."]
pub type PdR = crate::BitReader<Pd>;
impl PdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pd {
        match self.bits {
            false => Pd::Enabled,
            true => Pd::Disabled,
        }
    }
    #[doc = "Enabled. Spread spectrum controller is enabled"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Pd::Enabled
    }
    #[doc = "Disabled. Spread spectrum controller is disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Pd::Disabled
    }
}
#[doc = "Field `PD` writer - Spread spectrum power-down."]
pub type PdW<'a, REG> = crate::BitWriter<'a, REG, Pd>;
impl<'a, REG> PdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enabled. Spread spectrum controller is enabled"]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut crate::W<REG> {
        self.variant(Pd::Enabled)
    }
    #[doc = "Disabled. Spread spectrum controller is disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Pd::Disabled)
    }
}
#[doc = "Select modulation frequency.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dither {
    #[doc = "0: Fixed. Fixed modulation frequency."]
    Fixed = 0,
    #[doc = "1: Dither. Randomly dither between two modulation frequencies."]
    Dither = 1,
}
impl From<Dither> for bool {
    #[inline(always)]
    fn from(variant: Dither) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DITHER` reader - Select modulation frequency."]
pub type DitherR = crate::BitReader<Dither>;
impl DitherR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dither {
        match self.bits {
            false => Dither::Fixed,
            true => Dither::Dither,
        }
    }
    #[doc = "Fixed. Fixed modulation frequency."]
    #[inline(always)]
    pub fn is_fixed(&self) -> bool {
        *self == Dither::Fixed
    }
    #[doc = "Dither. Randomly dither between two modulation frequencies."]
    #[inline(always)]
    pub fn is_dither(&self) -> bool {
        *self == Dither::Dither
    }
}
#[doc = "Field `DITHER` writer - Select modulation frequency."]
pub type DitherW<'a, REG> = crate::BitWriter<'a, REG, Dither>;
impl<'a, REG> DitherW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Fixed. Fixed modulation frequency."]
    #[inline(always)]
    pub fn fixed(self) -> &'a mut crate::W<REG> {
        self.variant(Dither::Fixed)
    }
    #[doc = "Dither. Randomly dither between two modulation frequencies."]
    #[inline(always)]
    pub fn dither(self) -> &'a mut crate::W<REG> {
        self.variant(Dither::Dither)
    }
}
impl R {
    #[doc = "Bits 0:18 - M- divider value with fraction. MD\\[18:11\\]: integer portion of the feedback divider value. MD\\[10:0\\]: fractional portion of the feedback divider value. In fractional mode, fcco = (2 - BYPASSCCODIV2) x (MD x 2^-11) x Fref"]
    #[inline(always)]
    pub fn md(&self) -> MdR {
        MdR::new(self.bits & 0x0007_ffff)
    }
    #[doc = "Bit 19 - MD reload request. When a 1 is written to this bit, the MD value is loaded into the PLL. This bit is cleared when the load is complete"]
    #[inline(always)]
    pub fn mdreq(&self) -> MdreqR {
        MdreqR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:22 - Programmable modulation frequency fm = Fref/Nss with Fref = Fin/N 0b000 => Nss = 512 (fm _ 3.9 - 7.8 kHz) 0b001 => Nss _ 384 (fm _ 5.2 - 10.4 kHz) 0b010 => Nss = 256 (fm _ 7.8 - 15.6 kHz) 0b011 => Nss = 128 (fm _ 15.6 - 31.3 kHz) 0b100 => Nss = 64 (fm _ 32.3 - 64.5 kHz) 0b101 => Nss = 32 (fm _ 62.5- 125 kHz) 0b110 => Nss _ 24 (fm _ 83.3- 166.6 kHz) 0b111 => Nss = 16 (fm _ 125- 250 kHz)"]
    #[inline(always)]
    pub fn mf(&self) -> MfR {
        MfR::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 23:25 - Programmable frequency modulation depth. 0 = no spread. _fmodpk-pk = Fref x k/Fcco = k/MDdec 0b000 -> k = 0 (no spread spectrum) 0b001 => k _ 1 0b010 => k _ 1.5 0b011 => k _ 2 0b100 => k _ 3 0b101 => k _ 4 0b110 => k _ 6 0b111 => k _ 8"]
    #[inline(always)]
    pub fn mr(&self) -> MrR {
        MrR::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bits 26:27 - Modulation waveform control. 0 = no compensation. Compensation for low pass filtering of the PLL to get a triangular modulation at the output of the PLL, giving a flat frequency spectrum. 0b00 => no compensation 0b10 => recommended setting 0b11 => max. compensation"]
    #[inline(always)]
    pub fn mc(&self) -> McR {
        McR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28 - Spread spectrum power-down."]
    #[inline(always)]
    pub fn pd(&self) -> PdR {
        PdR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Select modulation frequency."]
    #[inline(always)]
    pub fn dither(&self) -> DitherR {
        DitherR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:18 - M- divider value with fraction. MD\\[18:11\\]: integer portion of the feedback divider value. MD\\[10:0\\]: fractional portion of the feedback divider value. In fractional mode, fcco = (2 - BYPASSCCODIV2) x (MD x 2^-11) x Fref"]
    #[inline(always)]
    pub fn md(&mut self) -> MdW<'_, Syspllssctrl1Spec> {
        MdW::new(self, 0)
    }
    #[doc = "Bit 19 - MD reload request. When a 1 is written to this bit, the MD value is loaded into the PLL. This bit is cleared when the load is complete"]
    #[inline(always)]
    pub fn mdreq(&mut self) -> MdreqW<'_, Syspllssctrl1Spec> {
        MdreqW::new(self, 19)
    }
    #[doc = "Bits 20:22 - Programmable modulation frequency fm = Fref/Nss with Fref = Fin/N 0b000 => Nss = 512 (fm _ 3.9 - 7.8 kHz) 0b001 => Nss _ 384 (fm _ 5.2 - 10.4 kHz) 0b010 => Nss = 256 (fm _ 7.8 - 15.6 kHz) 0b011 => Nss = 128 (fm _ 15.6 - 31.3 kHz) 0b100 => Nss = 64 (fm _ 32.3 - 64.5 kHz) 0b101 => Nss = 32 (fm _ 62.5- 125 kHz) 0b110 => Nss _ 24 (fm _ 83.3- 166.6 kHz) 0b111 => Nss = 16 (fm _ 125- 250 kHz)"]
    #[inline(always)]
    pub fn mf(&mut self) -> MfW<'_, Syspllssctrl1Spec> {
        MfW::new(self, 20)
    }
    #[doc = "Bits 23:25 - Programmable frequency modulation depth. 0 = no spread. _fmodpk-pk = Fref x k/Fcco = k/MDdec 0b000 -> k = 0 (no spread spectrum) 0b001 => k _ 1 0b010 => k _ 1.5 0b011 => k _ 2 0b100 => k _ 3 0b101 => k _ 4 0b110 => k _ 6 0b111 => k _ 8"]
    #[inline(always)]
    pub fn mr(&mut self) -> MrW<'_, Syspllssctrl1Spec> {
        MrW::new(self, 23)
    }
    #[doc = "Bits 26:27 - Modulation waveform control. 0 = no compensation. Compensation for low pass filtering of the PLL to get a triangular modulation at the output of the PLL, giving a flat frequency spectrum. 0b00 => no compensation 0b10 => recommended setting 0b11 => max. compensation"]
    #[inline(always)]
    pub fn mc(&mut self) -> McW<'_, Syspllssctrl1Spec> {
        McW::new(self, 26)
    }
    #[doc = "Bit 28 - Spread spectrum power-down."]
    #[inline(always)]
    pub fn pd(&mut self) -> PdW<'_, Syspllssctrl1Spec> {
        PdW::new(self, 28)
    }
    #[doc = "Bit 29 - Select modulation frequency."]
    #[inline(always)]
    pub fn dither(&mut self) -> DitherW<'_, Syspllssctrl1Spec> {
        DitherW::new(self, 29)
    }
}
#[doc = "PLL spread spectrum control 1\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllssctrl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllssctrl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Syspllssctrl1Spec;
impl crate::RegisterSpec for Syspllssctrl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syspllssctrl1::R`](R) reader structure"]
impl crate::Readable for Syspllssctrl1Spec {}
#[doc = "`write(|w| ..)` method takes [`syspllssctrl1::W`](W) writer structure"]
impl crate::Writable for Syspllssctrl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSPLLSSCTRL1 to value 0x1000_0000"]
impl crate::Resettable for Syspllssctrl1Spec {
    const RESET_VALUE: u32 = 0x1000_0000;
}
