#[doc = "Register `MCLKCLKSEL` reader"]
pub type R = crate::R<MclkclkselSpec>;
#[doc = "Register `MCLKCLKSEL` writer"]
pub type W = crate::W<MclkclkselSpec>;
#[doc = "MCLK source select. This may be used by Flexcomms that support I2S, and/or by the digital microphone subsystem.\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: FRO 96 or 48 MHz (fro_hf)"]
    FroHf = 0,
    #[doc = "1: System PLL output (pll_clk)"]
    SystemPllOutput = 1,
    #[doc = "2: Main clock (main_clk)"]
    MainClock = 2,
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
#[doc = "Field `SEL` reader - MCLK source select. This may be used by Flexcomms that support I2S, and/or by the digital microphone subsystem."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            0 => Some(Sel::FroHf),
            1 => Some(Sel::SystemPllOutput),
            2 => Some(Sel::MainClock),
            7 => Some(Sel::None),
            _ => None,
        }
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
    #[doc = "Main clock (main_clk)"]
    #[inline(always)]
    pub fn is_main_clock(&self) -> bool {
        *self == Sel::MainClock
    }
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Sel::None
    }
}
#[doc = "Field `SEL` writer - MCLK source select. This may be used by Flexcomms that support I2S, and/or by the digital microphone subsystem."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 3, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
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
    #[doc = "Main clock (main_clk)"]
    #[inline(always)]
    pub fn main_clock(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::MainClock)
    }
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::None)
    }
}
impl R {
    #[doc = "Bits 0:2 - MCLK source select. This may be used by Flexcomms that support I2S, and/or by the digital microphone subsystem."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - MCLK source select. This may be used by Flexcomms that support I2S, and/or by the digital microphone subsystem."]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, MclkclkselSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "MCLK clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`mclkclksel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mclkclksel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MclkclkselSpec;
impl crate::RegisterSpec for MclkclkselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mclkclksel::R`](R) reader structure"]
impl crate::Readable for MclkclkselSpec {}
#[doc = "`write(|w| ..)` method takes [`mclkclksel::W`](W) writer structure"]
impl crate::Writable for MclkclkselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCLKCLKSEL to value 0x07"]
impl crate::Resettable for MclkclkselSpec {
    const RESET_VALUE: u32 = 0x07;
}
