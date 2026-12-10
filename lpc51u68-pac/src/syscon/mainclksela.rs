#[doc = "Register `MAINCLKSELA` reader"]
pub type R = crate::R<MainclkselaSpec>;
#[doc = "Register `MAINCLKSELA` writer"]
pub type W = crate::W<MainclkselaSpec>;
#[doc = "Clock source for main clock source selector A\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: FRO 12 MHz (fro_12m)"]
    Fro12Mhz = 0,
    #[doc = "1: CLKIN (clk_in)"]
    Clkin = 1,
    #[doc = "2: Watchdog oscillator (wdt_clk)"]
    WatchdogOscillator = 2,
    #[doc = "3: FRO 96 or 48 MHz (fro_hf)"]
    FroHf = 3,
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
#[doc = "Field `SEL` reader - Clock source for main clock source selector A"]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel {
        match self.bits {
            0 => Sel::Fro12Mhz,
            1 => Sel::Clkin,
            2 => Sel::WatchdogOscillator,
            3 => Sel::FroHf,
            _ => unreachable!(),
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
    #[doc = "Watchdog oscillator (wdt_clk)"]
    #[inline(always)]
    pub fn is_watchdog_oscillator(&self) -> bool {
        *self == Sel::WatchdogOscillator
    }
    #[doc = "FRO 96 or 48 MHz (fro_hf)"]
    #[inline(always)]
    pub fn is_fro_hf(&self) -> bool {
        *self == Sel::FroHf
    }
}
#[doc = "Field `SEL` writer - Clock source for main clock source selector A"]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 2, Sel, crate::Safe>;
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
    #[doc = "Watchdog oscillator (wdt_clk)"]
    #[inline(always)]
    pub fn watchdog_oscillator(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::WatchdogOscillator)
    }
    #[doc = "FRO 96 or 48 MHz (fro_hf)"]
    #[inline(always)]
    pub fn fro_hf(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::FroHf)
    }
}
impl R {
    #[doc = "Bits 0:1 - Clock source for main clock source selector A"]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Clock source for main clock source selector A"]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, MainclkselaSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Main clock source select A\n\nYou can [`read`](crate::Reg::read) this register and get [`mainclksela::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mainclksela::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MainclkselaSpec;
impl crate::RegisterSpec for MainclkselaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mainclksela::R`](R) reader structure"]
impl crate::Readable for MainclkselaSpec {}
#[doc = "`write(|w| ..)` method takes [`mainclksela::W`](W) writer structure"]
impl crate::Writable for MainclkselaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAINCLKSELA to value 0"]
impl crate::Resettable for MainclkselaSpec {}
