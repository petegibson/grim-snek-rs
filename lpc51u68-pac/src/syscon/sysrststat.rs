#[doc = "Register `SYSRSTSTAT` reader"]
pub type R = crate::R<SysrststatSpec>;
#[doc = "Register `SYSRSTSTAT` writer"]
pub type W = crate::W<SysrststatSpec>;
#[doc = "POR reset status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Por {
    #[doc = "0: No POR detected"]
    NoPorDetected = 0,
    #[doc = "1: POR detected. Writing a one clears this reset."]
    PorDetected = 1,
}
impl From<Por> for bool {
    #[inline(always)]
    fn from(variant: Por) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `POR` reader - POR reset status"]
pub type PorR = crate::BitReader<Por>;
impl PorR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Por {
        match self.bits {
            false => Por::NoPorDetected,
            true => Por::PorDetected,
        }
    }
    #[doc = "No POR detected"]
    #[inline(always)]
    pub fn is_no_por_detected(&self) -> bool {
        *self == Por::NoPorDetected
    }
    #[doc = "POR detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn is_por_detected(&self) -> bool {
        *self == Por::PorDetected
    }
}
#[doc = "Field `POR` writer - POR reset status"]
pub type PorW<'a, REG> = crate::BitWriter<'a, REG, Por>;
impl<'a, REG> PorW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "No POR detected"]
    #[inline(always)]
    pub fn no_por_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Por::NoPorDetected)
    }
    #[doc = "POR detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn por_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Por::PorDetected)
    }
}
#[doc = "Status of the external RESET pin. External reset status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extrst {
    #[doc = "0: No reset event detected."]
    NoResetDetected = 0,
    #[doc = "1: Reset detected. Writing a one clears this reset."]
    ResetDetected = 1,
}
impl From<Extrst> for bool {
    #[inline(always)]
    fn from(variant: Extrst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EXTRST` reader - Status of the external RESET pin. External reset status"]
pub type ExtrstR = crate::BitReader<Extrst>;
impl ExtrstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Extrst {
        match self.bits {
            false => Extrst::NoResetDetected,
            true => Extrst::ResetDetected,
        }
    }
    #[doc = "No reset event detected."]
    #[inline(always)]
    pub fn is_no_reset_detected(&self) -> bool {
        *self == Extrst::NoResetDetected
    }
    #[doc = "Reset detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn is_reset_detected(&self) -> bool {
        *self == Extrst::ResetDetected
    }
}
#[doc = "Field `EXTRST` writer - Status of the external RESET pin. External reset status"]
pub type ExtrstW<'a, REG> = crate::BitWriter<'a, REG, Extrst>;
impl<'a, REG> ExtrstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "No reset event detected."]
    #[inline(always)]
    pub fn no_reset_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Extrst::NoResetDetected)
    }
    #[doc = "Reset detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn reset_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Extrst::ResetDetected)
    }
}
#[doc = "Status of the Watchdog reset\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wdt {
    #[doc = "0: No WDT reset detected"]
    NoWdtResetDetected = 0,
    #[doc = "1: WDT reset detected. Writing a one clears this reset."]
    WdtResetDetected = 1,
}
impl From<Wdt> for bool {
    #[inline(always)]
    fn from(variant: Wdt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WDT` reader - Status of the Watchdog reset"]
pub type WdtR = crate::BitReader<Wdt>;
impl WdtR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wdt {
        match self.bits {
            false => Wdt::NoWdtResetDetected,
            true => Wdt::WdtResetDetected,
        }
    }
    #[doc = "No WDT reset detected"]
    #[inline(always)]
    pub fn is_no_wdt_reset_detected(&self) -> bool {
        *self == Wdt::NoWdtResetDetected
    }
    #[doc = "WDT reset detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn is_wdt_reset_detected(&self) -> bool {
        *self == Wdt::WdtResetDetected
    }
}
#[doc = "Field `WDT` writer - Status of the Watchdog reset"]
pub type WdtW<'a, REG> = crate::BitWriter<'a, REG, Wdt>;
impl<'a, REG> WdtW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "No WDT reset detected"]
    #[inline(always)]
    pub fn no_wdt_reset_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Wdt::NoWdtResetDetected)
    }
    #[doc = "WDT reset detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn wdt_reset_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Wdt::WdtResetDetected)
    }
}
#[doc = "Status of the Brown-out detect reset\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bod {
    #[doc = "0: No BOD reset detected"]
    NoBodResetDetected = 0,
    #[doc = "1: BOD reset detected. Writing a one clears this reset."]
    BodResetDetected = 1,
}
impl From<Bod> for bool {
    #[inline(always)]
    fn from(variant: Bod) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BOD` reader - Status of the Brown-out detect reset"]
pub type BodR = crate::BitReader<Bod>;
impl BodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bod {
        match self.bits {
            false => Bod::NoBodResetDetected,
            true => Bod::BodResetDetected,
        }
    }
    #[doc = "No BOD reset detected"]
    #[inline(always)]
    pub fn is_no_bod_reset_detected(&self) -> bool {
        *self == Bod::NoBodResetDetected
    }
    #[doc = "BOD reset detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn is_bod_reset_detected(&self) -> bool {
        *self == Bod::BodResetDetected
    }
}
#[doc = "Field `BOD` writer - Status of the Brown-out detect reset"]
pub type BodW<'a, REG> = crate::BitWriter<'a, REG, Bod>;
impl<'a, REG> BodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "No BOD reset detected"]
    #[inline(always)]
    pub fn no_bod_reset_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Bod::NoBodResetDetected)
    }
    #[doc = "BOD reset detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn bod_reset_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Bod::BodResetDetected)
    }
}
#[doc = "Status of the software system reset\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sysrst {
    #[doc = "0: No System reset detected"]
    NoSystemResetDetected = 0,
    #[doc = "1: System reset detected. Writing a one clears this reset."]
    SystemResetDetected = 1,
}
impl From<Sysrst> for bool {
    #[inline(always)]
    fn from(variant: Sysrst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSRST` reader - Status of the software system reset"]
pub type SysrstR = crate::BitReader<Sysrst>;
impl SysrstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sysrst {
        match self.bits {
            false => Sysrst::NoSystemResetDetected,
            true => Sysrst::SystemResetDetected,
        }
    }
    #[doc = "No System reset detected"]
    #[inline(always)]
    pub fn is_no_system_reset_detected(&self) -> bool {
        *self == Sysrst::NoSystemResetDetected
    }
    #[doc = "System reset detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn is_system_reset_detected(&self) -> bool {
        *self == Sysrst::SystemResetDetected
    }
}
#[doc = "Field `SYSRST` writer - Status of the software system reset"]
pub type SysrstW<'a, REG> = crate::BitWriter<'a, REG, Sysrst>;
impl<'a, REG> SysrstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "No System reset detected"]
    #[inline(always)]
    pub fn no_system_reset_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Sysrst::NoSystemResetDetected)
    }
    #[doc = "System reset detected. Writing a one clears this reset."]
    #[inline(always)]
    pub fn system_reset_detected(self) -> &'a mut crate::W<REG> {
        self.variant(Sysrst::SystemResetDetected)
    }
}
impl R {
    #[doc = "Bit 0 - POR reset status"]
    #[inline(always)]
    pub fn por(&self) -> PorR {
        PorR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Status of the external RESET pin. External reset status"]
    #[inline(always)]
    pub fn extrst(&self) -> ExtrstR {
        ExtrstR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Status of the Watchdog reset"]
    #[inline(always)]
    pub fn wdt(&self) -> WdtR {
        WdtR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Status of the Brown-out detect reset"]
    #[inline(always)]
    pub fn bod(&self) -> BodR {
        BodR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Status of the software system reset"]
    #[inline(always)]
    pub fn sysrst(&self) -> SysrstR {
        SysrstR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - POR reset status"]
    #[inline(always)]
    pub fn por(&mut self) -> PorW<'_, SysrststatSpec> {
        PorW::new(self, 0)
    }
    #[doc = "Bit 1 - Status of the external RESET pin. External reset status"]
    #[inline(always)]
    pub fn extrst(&mut self) -> ExtrstW<'_, SysrststatSpec> {
        ExtrstW::new(self, 1)
    }
    #[doc = "Bit 2 - Status of the Watchdog reset"]
    #[inline(always)]
    pub fn wdt(&mut self) -> WdtW<'_, SysrststatSpec> {
        WdtW::new(self, 2)
    }
    #[doc = "Bit 3 - Status of the Brown-out detect reset"]
    #[inline(always)]
    pub fn bod(&mut self) -> BodW<'_, SysrststatSpec> {
        BodW::new(self, 3)
    }
    #[doc = "Bit 4 - Status of the software system reset"]
    #[inline(always)]
    pub fn sysrst(&mut self) -> SysrstW<'_, SysrststatSpec> {
        SysrstW::new(self, 4)
    }
}
#[doc = "System reset status register\n\nYou can [`read`](crate::Reg::read) this register and get [`sysrststat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sysrststat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SysrststatSpec;
impl crate::RegisterSpec for SysrststatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sysrststat::R`](R) reader structure"]
impl crate::Readable for SysrststatSpec {}
#[doc = "`write(|w| ..)` method takes [`sysrststat::W`](W) writer structure"]
impl crate::Writable for SysrststatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSRSTSTAT to value 0"]
impl crate::Resettable for SysrststatSpec {}
