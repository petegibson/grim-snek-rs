#[doc = "Register `FXCOMCLKSEL[%s]` reader"]
pub type R = crate::R<FxcomclkselSpec>;
#[doc = "Register `FXCOMCLKSEL[%s]` writer"]
pub type W = crate::W<FxcomclkselSpec>;
#[doc = "Flexcomm clock source selection. One per Flexcomm.\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: FRO 12 MHz (fro_12m)"]
    Fro12Mhz = 0,
    #[doc = "1: FRO 96 or 48 MHz (fro_hf)"]
    FroHf = 1,
    #[doc = "2: System PLL output (pll_clk)"]
    SystemPllOutput = 2,
    #[doc = "3: MCLK pin input, when selected in IOCON (mclk_in)"]
    MclkInput = 3,
    #[doc = "4: FRG clock, the output of the fractional rate generator (frg_clk)"]
    FrgClockOutput = 4,
    #[doc = "7: None, this may be selected in order to reduce power when no output is needed."]
    None = 7,
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u8;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - Flexcomm clock source selection. One per Flexcomm."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            0 => Some(Sel::Fro12Mhz),
            1 => Some(Sel::FroHf),
            2 => Some(Sel::SystemPllOutput),
            3 => Some(Sel::MclkInput),
            4 => Some(Sel::FrgClockOutput),
            7 => Some(Sel::None),
            _ => None,
        }
    }
    #[doc = "FRO 12 MHz (fro_12m)"]
    #[inline(always)]
    pub fn is_fro_12_mhz(&self) -> bool {
        *self == Sel::Fro12Mhz
    }
    #[doc = "FRO 96 or 48 MHz (fro_hf)"]
    #[inline(always)]
    pub fn is_fro_hf(&self) -> bool {
        *self == Sel::FroHf
    }
    #[doc = "System PLL output (pll_clk)"]
    #[inline(always)]
    pub fn is_system_pll_output(&self) -> bool {
        *self == Sel::SystemPllOutput
    }
    #[doc = "MCLK pin input, when selected in IOCON (mclk_in)"]
    #[inline(always)]
    pub fn is_mclk_input(&self) -> bool {
        *self == Sel::MclkInput
    }
    #[doc = "FRG clock, the output of the fractional rate generator (frg_clk)"]
    #[inline(always)]
    pub fn is_frg_clock_output(&self) -> bool {
        *self == Sel::FrgClockOutput
    }
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Sel::None
    }
}
#[doc = "Field `SEL` writer - Flexcomm clock source selection. One per Flexcomm."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 3, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "FRO 12 MHz (fro_12m)"]
    #[inline(always)]
    pub fn fro_12_mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Fro12Mhz)
    }
    #[doc = "FRO 96 or 48 MHz (fro_hf)"]
    #[inline(always)]
    pub fn fro_hf(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::FroHf)
    }
    #[doc = "System PLL output (pll_clk)"]
    #[inline(always)]
    pub fn system_pll_output(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::SystemPllOutput)
    }
    #[doc = "MCLK pin input, when selected in IOCON (mclk_in)"]
    #[inline(always)]
    pub fn mclk_input(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::MclkInput)
    }
    #[doc = "FRG clock, the output of the fractional rate generator (frg_clk)"]
    #[inline(always)]
    pub fn frg_clock_output(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::FrgClockOutput)
    }
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::None)
    }
}
impl R {
    #[doc = "Bits 0:2 - Flexcomm clock source selection. One per Flexcomm."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Flexcomm clock source selection. One per Flexcomm."]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, FxcomclkselSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Flexcomm0 clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`fxcomclksel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fxcomclksel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FxcomclkselSpec;
impl crate::RegisterSpec for FxcomclkselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fxcomclksel::R`](R) reader structure"]
impl crate::Readable for FxcomclkselSpec {}
#[doc = "`write(|w| ..)` method takes [`fxcomclksel::W`](W) writer structure"]
impl crate::Writable for FxcomclkselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FXCOMCLKSEL[%s] to value 0x07"]
impl crate::Resettable for FxcomclkselSpec {
    const RESET_VALUE: u32 = 0x07;
}
