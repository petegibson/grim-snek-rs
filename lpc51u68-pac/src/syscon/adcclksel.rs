#[doc = "Register `ADCCLKSEL` reader"]
pub type R = crate::R<AdcclkselSpec>;
#[doc = "Register `ADCCLKSEL` writer"]
pub type W = crate::W<AdcclkselSpec>;
#[doc = "ADC clock source selection\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: Main clock (main_clk)"]
    MainClock = 0,
    #[doc = "1: System PLL output (pll_clk)"]
    SystemPllOutput = 1,
    #[doc = "2: FRO 96 or 48 MHz (fro_hf)"]
    FroHf = 2,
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
#[doc = "Field `SEL` reader - ADC clock source selection"]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            0 => Some(Sel::MainClock),
            1 => Some(Sel::SystemPllOutput),
            2 => Some(Sel::FroHf),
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
#[doc = "Field `SEL` writer - ADC clock source selection"]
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
    #[doc = "Bits 0:2 - ADC clock source selection"]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - ADC clock source selection"]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, AdcclkselSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "ADC clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`adcclksel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adcclksel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AdcclkselSpec;
impl crate::RegisterSpec for AdcclkselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`adcclksel::R`](R) reader structure"]
impl crate::Readable for AdcclkselSpec {}
#[doc = "`write(|w| ..)` method takes [`adcclksel::W`](W) writer structure"]
impl crate::Writable for AdcclkselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ADCCLKSEL to value 0x07"]
impl crate::Resettable for AdcclkselSpec {
    const RESET_VALUE: u32 = 0x07;
}
