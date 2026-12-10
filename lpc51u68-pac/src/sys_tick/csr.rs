#[doc = "Register `CSR` reader"]
pub type R = crate::R<CsrSpec>;
#[doc = "Register `CSR` writer"]
pub type W = crate::W<CsrSpec>;
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enable {
    #[doc = "0: counter disabled"]
    Enable0 = 0,
    #[doc = "1: counter enabled"]
    Enable1 = 1,
}
impl From<Enable> for bool {
    #[inline(always)]
    fn from(variant: Enable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ENABLE` reader - no description available"]
pub type EnableR = crate::BitReader<Enable>;
impl EnableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Enable {
        match self.bits {
            false => Enable::Enable0,
            true => Enable::Enable1,
        }
    }
    #[doc = "counter disabled"]
    #[inline(always)]
    pub fn is_enable_0(&self) -> bool {
        *self == Enable::Enable0
    }
    #[doc = "counter enabled"]
    #[inline(always)]
    pub fn is_enable_1(&self) -> bool {
        *self == Enable::Enable1
    }
}
#[doc = "Field `ENABLE` writer - no description available"]
pub type EnableW<'a, REG> = crate::BitWriter<'a, REG, Enable>;
impl<'a, REG> EnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "counter disabled"]
    #[inline(always)]
    pub fn enable_0(self) -> &'a mut crate::W<REG> {
        self.variant(Enable::Enable0)
    }
    #[doc = "counter enabled"]
    #[inline(always)]
    pub fn enable_1(self) -> &'a mut crate::W<REG> {
        self.variant(Enable::Enable1)
    }
}
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tickint {
    #[doc = "0: counting down to 0 does not assert the SysTick exception request"]
    Tickint0 = 0,
    #[doc = "1: counting down to 0 asserts the SysTick exception request"]
    Tickint1 = 1,
}
impl From<Tickint> for bool {
    #[inline(always)]
    fn from(variant: Tickint) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TICKINT` reader - no description available"]
pub type TickintR = crate::BitReader<Tickint>;
impl TickintR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tickint {
        match self.bits {
            false => Tickint::Tickint0,
            true => Tickint::Tickint1,
        }
    }
    #[doc = "counting down to 0 does not assert the SysTick exception request"]
    #[inline(always)]
    pub fn is_tickint_0(&self) -> bool {
        *self == Tickint::Tickint0
    }
    #[doc = "counting down to 0 asserts the SysTick exception request"]
    #[inline(always)]
    pub fn is_tickint_1(&self) -> bool {
        *self == Tickint::Tickint1
    }
}
#[doc = "Field `TICKINT` writer - no description available"]
pub type TickintW<'a, REG> = crate::BitWriter<'a, REG, Tickint>;
impl<'a, REG> TickintW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "counting down to 0 does not assert the SysTick exception request"]
    #[inline(always)]
    pub fn tickint_0(self) -> &'a mut crate::W<REG> {
        self.variant(Tickint::Tickint0)
    }
    #[doc = "counting down to 0 asserts the SysTick exception request"]
    #[inline(always)]
    pub fn tickint_1(self) -> &'a mut crate::W<REG> {
        self.variant(Tickint::Tickint1)
    }
}
#[doc = "no description available\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clksource {
    #[doc = "0: external clock"]
    Clksource0 = 0,
    #[doc = "1: processor clock"]
    Clksource1 = 1,
}
impl From<Clksource> for bool {
    #[inline(always)]
    fn from(variant: Clksource) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKSOURCE` reader - no description available"]
pub type ClksourceR = crate::BitReader<Clksource>;
impl ClksourceR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clksource {
        match self.bits {
            false => Clksource::Clksource0,
            true => Clksource::Clksource1,
        }
    }
    #[doc = "external clock"]
    #[inline(always)]
    pub fn is_clksource_0(&self) -> bool {
        *self == Clksource::Clksource0
    }
    #[doc = "processor clock"]
    #[inline(always)]
    pub fn is_clksource_1(&self) -> bool {
        *self == Clksource::Clksource1
    }
}
#[doc = "Field `CLKSOURCE` writer - no description available"]
pub type ClksourceW<'a, REG> = crate::BitWriter<'a, REG, Clksource>;
impl<'a, REG> ClksourceW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "external clock"]
    #[inline(always)]
    pub fn clksource_0(self) -> &'a mut crate::W<REG> {
        self.variant(Clksource::Clksource0)
    }
    #[doc = "processor clock"]
    #[inline(always)]
    pub fn clksource_1(self) -> &'a mut crate::W<REG> {
        self.variant(Clksource::Clksource1)
    }
}
#[doc = "Field `COUNTFLAG` reader - no description available"]
pub type CountflagR = crate::BitReader;
#[doc = "Field `COUNTFLAG` writer - no description available"]
pub type CountflagW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - no description available"]
    #[inline(always)]
    pub fn enable(&self) -> EnableR {
        EnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - no description available"]
    #[inline(always)]
    pub fn tickint(&self) -> TickintR {
        TickintR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - no description available"]
    #[inline(always)]
    pub fn clksource(&self) -> ClksourceR {
        ClksourceR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 16 - no description available"]
    #[inline(always)]
    pub fn countflag(&self) -> CountflagR {
        CountflagR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - no description available"]
    #[inline(always)]
    pub fn enable(&mut self) -> EnableW<'_, CsrSpec> {
        EnableW::new(self, 0)
    }
    #[doc = "Bit 1 - no description available"]
    #[inline(always)]
    pub fn tickint(&mut self) -> TickintW<'_, CsrSpec> {
        TickintW::new(self, 1)
    }
    #[doc = "Bit 2 - no description available"]
    #[inline(always)]
    pub fn clksource(&mut self) -> ClksourceW<'_, CsrSpec> {
        ClksourceW::new(self, 2)
    }
    #[doc = "Bit 16 - no description available"]
    #[inline(always)]
    pub fn countflag(&mut self) -> CountflagW<'_, CsrSpec> {
        CountflagW::new(self, 16)
    }
}
#[doc = "SysTick Control and Status Register\n\nYou can [`read`](crate::Reg::read) this register and get [`csr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`csr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CsrSpec;
impl crate::RegisterSpec for CsrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`csr::R`](R) reader structure"]
impl crate::Readable for CsrSpec {}
#[doc = "`write(|w| ..)` method takes [`csr::W`](W) writer structure"]
impl crate::Writable for CsrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CSR to value 0x04"]
impl crate::Resettable for CsrSpec {
    const RESET_VALUE: u32 = 0x04;
}
