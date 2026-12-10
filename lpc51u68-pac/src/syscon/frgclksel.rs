#[doc = "Register `FRGCLKSEL` reader"]
pub type R = crate::R<FrgclkselSpec>;
#[doc = "Register `FRGCLKSEL` writer"]
pub type W = crate::W<FrgclkselSpec>;
#[doc = "Fractional Rate Generator clock source select.\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: Main clock (main_clk)"]
    MainClock = 0,
    #[doc = "1: System PLL output (pll_clk)"]
    SystemPllOutput = 1,
    #[doc = "2: FRO 12 MHz (fro_12m)"]
    Fro12Mhz = 2,
    #[doc = "3: FRO 96 or 48 MHz (fro_hf)"]
    FroHf = 3,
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
#[doc = "Field `SEL` reader - Fractional Rate Generator clock source select."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            0 => Some(Sel::MainClock),
            1 => Some(Sel::SystemPllOutput),
            2 => Some(Sel::Fro12Mhz),
            3 => Some(Sel::FroHf),
            7 => Some(Sel::None),
            _ => None,
        }
    }
    #[doc = "Main clock (main_clk)"]
    #[inline(always)]
    pub fn is_main_clock(&self) -> bool {
        *self == Sel::MainClock
    }
    #[doc = "System PLL output (pll_clk)"]
    #[inline(always)]
    pub fn is_system_pll_output(&self) -> bool {
        *self == Sel::SystemPllOutput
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
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Sel::None
    }
}
#[doc = "Field `SEL` writer - Fractional Rate Generator clock source select."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 3, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Main clock (main_clk)"]
    #[inline(always)]
    pub fn main_clock(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::MainClock)
    }
    #[doc = "System PLL output (pll_clk)"]
    #[inline(always)]
    pub fn system_pll_output(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::SystemPllOutput)
    }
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
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::None)
    }
}
impl R {
    #[doc = "Bits 0:2 - Fractional Rate Generator clock source select."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Fractional Rate Generator clock source select."]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, FrgclkselSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Fractional Rate Generator clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`frgclksel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`frgclksel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FrgclkselSpec;
impl crate::RegisterSpec for FrgclkselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`frgclksel::R`](R) reader structure"]
impl crate::Readable for FrgclkselSpec {}
#[doc = "`write(|w| ..)` method takes [`frgclksel::W`](W) writer structure"]
impl crate::Writable for FrgclkselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FRGCLKSEL to value 0x07"]
impl crate::Resettable for FrgclkselSpec {
    const RESET_VALUE: u32 = 0x07;
}
