#[doc = "Register `MAINCLKSELB` reader"]
pub type R = crate::R<MainclkselbSpec>;
#[doc = "Register `MAINCLKSELB` writer"]
pub type W = crate::W<MainclkselbSpec>;
#[doc = "Clock source for main clock source selector B. Selects the clock source for the main clock.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: MAINCLKSELA. Use the clock source selected in MAINCLKSELA register."]
    Mainclksela = 0,
    #[doc = "2: System PLL output (pll_clk)"]
    SystemPllOutput = 2,
    #[doc = "3: RTC oscillator 32 kHz output (32k_clk)"]
    RtcOscOutput = 3,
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
#[doc = "Field `SEL` reader - Clock source for main clock source selector B. Selects the clock source for the main clock."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            0 => Some(Sel::Mainclksela),
            2 => Some(Sel::SystemPllOutput),
            3 => Some(Sel::RtcOscOutput),
            _ => None,
        }
    }
    #[doc = "MAINCLKSELA. Use the clock source selected in MAINCLKSELA register."]
    #[inline(always)]
    pub fn is_mainclksela(&self) -> bool {
        *self == Sel::Mainclksela
    }
    #[doc = "System PLL output (pll_clk)"]
    #[inline(always)]
    pub fn is_system_pll_output(&self) -> bool {
        *self == Sel::SystemPllOutput
    }
    #[doc = "RTC oscillator 32 kHz output (32k_clk)"]
    #[inline(always)]
    pub fn is_rtc_osc_output(&self) -> bool {
        *self == Sel::RtcOscOutput
    }
}
#[doc = "Field `SEL` writer - Clock source for main clock source selector B. Selects the clock source for the main clock."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 2, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "MAINCLKSELA. Use the clock source selected in MAINCLKSELA register."]
    #[inline(always)]
    pub fn mainclksela(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Mainclksela)
    }
    #[doc = "System PLL output (pll_clk)"]
    #[inline(always)]
    pub fn system_pll_output(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::SystemPllOutput)
    }
    #[doc = "RTC oscillator 32 kHz output (32k_clk)"]
    #[inline(always)]
    pub fn rtc_osc_output(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::RtcOscOutput)
    }
}
impl R {
    #[doc = "Bits 0:1 - Clock source for main clock source selector B. Selects the clock source for the main clock."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Clock source for main clock source selector B. Selects the clock source for the main clock."]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, MainclkselbSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Main clock source select B\n\nYou can [`read`](crate::Reg::read) this register and get [`mainclkselb::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mainclkselb::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MainclkselbSpec;
impl crate::RegisterSpec for MainclkselbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mainclkselb::R`](R) reader structure"]
impl crate::Readable for MainclkselbSpec {}
#[doc = "`write(|w| ..)` method takes [`mainclkselb::W`](W) writer structure"]
impl crate::Writable for MainclkselbSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAINCLKSELB to value 0"]
impl crate::Resettable for MainclkselbSpec {}
