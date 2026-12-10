#[doc = "Register `SYSPLLCLKSEL` reader"]
pub type R = crate::R<SyspllclkselSpec>;
#[doc = "Register `SYSPLLCLKSEL` writer"]
pub type W = crate::W<SyspllclkselSpec>;
#[doc = "System PLL clock source selection\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: FRO 12 MHz (fro_12m)"]
    Fro12Mhz = 0,
    #[doc = "1: CLKIN (clk_in)"]
    Clkin = 1,
    #[doc = "3: RTC 32 kHz clock (32k_clk)"]
    Rtc32KhzClock = 3,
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
#[doc = "Field `SEL` reader - System PLL clock source selection"]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            0 => Some(Sel::Fro12Mhz),
            1 => Some(Sel::Clkin),
            3 => Some(Sel::Rtc32KhzClock),
            7 => Some(Sel::None),
            _ => None,
        }
    }
    #[doc = "FRO 12 MHz (fro_12m)"]
    #[inline(always)]
    pub fn is_fro_12_mhz(&self) -> bool {
        *self == Sel::Fro12Mhz
    }
    #[doc = "CLKIN (clk_in)"]
    #[inline(always)]
    pub fn is_clkin(&self) -> bool {
        *self == Sel::Clkin
    }
    #[doc = "RTC 32 kHz clock (32k_clk)"]
    #[inline(always)]
    pub fn is_rtc_32_khz_clock(&self) -> bool {
        *self == Sel::Rtc32KhzClock
    }
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Sel::None
    }
}
#[doc = "Field `SEL` writer - System PLL clock source selection"]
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
    #[doc = "CLKIN (clk_in)"]
    #[inline(always)]
    pub fn clkin(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Clkin)
    }
    #[doc = "RTC 32 kHz clock (32k_clk)"]
    #[inline(always)]
    pub fn rtc_32_khz_clock(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Rtc32KhzClock)
    }
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::None)
    }
}
impl R {
    #[doc = "Bits 0:2 - System PLL clock source selection"]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - System PLL clock source selection"]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, SyspllclkselSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "PLL clock source select\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllclksel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllclksel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SyspllclkselSpec;
impl crate::RegisterSpec for SyspllclkselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syspllclksel::R`](R) reader structure"]
impl crate::Readable for SyspllclkselSpec {}
#[doc = "`write(|w| ..)` method takes [`syspllclksel::W`](W) writer structure"]
impl crate::Writable for SyspllclkselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSPLLCLKSEL to value 0x07"]
impl crate::Resettable for SyspllclkselSpec {
    const RESET_VALUE: u32 = 0x07;
}
