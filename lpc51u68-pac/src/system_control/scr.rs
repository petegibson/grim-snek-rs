#[doc = "Register `SCR` reader"]
pub type R = crate::R<ScrSpec>;
#[doc = "Register `SCR` writer"]
pub type W = crate::W<ScrSpec>;
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sleeponexit {
    #[doc = "0: o not sleep when returning to Thread mode"]
    Sleeponexit0 = 0,
    #[doc = "1: enter sleep, or deep sleep, on return from an ISR"]
    Sleeponexit1 = 1,
}
impl From<Sleeponexit> for bool {
    #[inline(always)]
    fn from(variant: Sleeponexit) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SLEEPONEXIT` reader - no description available"]
pub type SleeponexitR = crate::BitReader<Sleeponexit>;
impl SleeponexitR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sleeponexit {
        match self.bits {
            false => Sleeponexit::Sleeponexit0,
            true => Sleeponexit::Sleeponexit1,
        }
    }
    #[doc = "o not sleep when returning to Thread mode"]
    #[inline(always)]
    pub fn is_sleeponexit_0(&self) -> bool {
        *self == Sleeponexit::Sleeponexit0
    }
    #[doc = "enter sleep, or deep sleep, on return from an ISR"]
    #[inline(always)]
    pub fn is_sleeponexit_1(&self) -> bool {
        *self == Sleeponexit::Sleeponexit1
    }
}
#[doc = "Field `SLEEPONEXIT` writer - no description available"]
pub type SleeponexitW<'a, REG> = crate::BitWriter<'a, REG, Sleeponexit>;
impl<'a, REG> SleeponexitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "o not sleep when returning to Thread mode"]
    #[inline(always)]
    pub fn sleeponexit_0(self) -> &'a mut crate::W<REG> {
        self.variant(Sleeponexit::Sleeponexit0)
    }
    #[doc = "enter sleep, or deep sleep, on return from an ISR"]
    #[inline(always)]
    pub fn sleeponexit_1(self) -> &'a mut crate::W<REG> {
        self.variant(Sleeponexit::Sleeponexit1)
    }
}
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sleepdeep {
    #[doc = "0: sleep"]
    Sleepdeep0 = 0,
    #[doc = "1: deep sleep"]
    Sleepdeep1 = 1,
}
impl From<Sleepdeep> for bool {
    #[inline(always)]
    fn from(variant: Sleepdeep) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SLEEPDEEP` reader - no description available"]
pub type SleepdeepR = crate::BitReader<Sleepdeep>;
impl SleepdeepR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sleepdeep {
        match self.bits {
            false => Sleepdeep::Sleepdeep0,
            true => Sleepdeep::Sleepdeep1,
        }
    }
    #[doc = "sleep"]
    #[inline(always)]
    pub fn is_sleepdeep_0(&self) -> bool {
        *self == Sleepdeep::Sleepdeep0
    }
    #[doc = "deep sleep"]
    #[inline(always)]
    pub fn is_sleepdeep_1(&self) -> bool {
        *self == Sleepdeep::Sleepdeep1
    }
}
#[doc = "Field `SLEEPDEEP` writer - no description available"]
pub type SleepdeepW<'a, REG> = crate::BitWriter<'a, REG, Sleepdeep>;
impl<'a, REG> SleepdeepW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "sleep"]
    #[inline(always)]
    pub fn sleepdeep_0(self) -> &'a mut crate::W<REG> {
        self.variant(Sleepdeep::Sleepdeep0)
    }
    #[doc = "deep sleep"]
    #[inline(always)]
    pub fn sleepdeep_1(self) -> &'a mut crate::W<REG> {
        self.variant(Sleepdeep::Sleepdeep1)
    }
}
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sevonpend {
    #[doc = "0: only enabled interrupts or events can wakeup the processor, disabled interrupts are excluded"]
    Sevonpend0 = 0,
    #[doc = "1: enabled events and all interrupts, including disabled interrupts, can wakeup the processor"]
    Sevonpend1 = 1,
}
impl From<Sevonpend> for bool {
    #[inline(always)]
    fn from(variant: Sevonpend) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEVONPEND` reader - no description available"]
pub type SevonpendR = crate::BitReader<Sevonpend>;
impl SevonpendR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sevonpend {
        match self.bits {
            false => Sevonpend::Sevonpend0,
            true => Sevonpend::Sevonpend1,
        }
    }
    #[doc = "only enabled interrupts or events can wakeup the processor, disabled interrupts are excluded"]
    #[inline(always)]
    pub fn is_sevonpend_0(&self) -> bool {
        *self == Sevonpend::Sevonpend0
    }
    #[doc = "enabled events and all interrupts, including disabled interrupts, can wakeup the processor"]
    #[inline(always)]
    pub fn is_sevonpend_1(&self) -> bool {
        *self == Sevonpend::Sevonpend1
    }
}
#[doc = "Field `SEVONPEND` writer - no description available"]
pub type SevonpendW<'a, REG> = crate::BitWriter<'a, REG, Sevonpend>;
impl<'a, REG> SevonpendW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "only enabled interrupts or events can wakeup the processor, disabled interrupts are excluded"]
    #[inline(always)]
    pub fn sevonpend_0(self) -> &'a mut crate::W<REG> {
        self.variant(Sevonpend::Sevonpend0)
    }
    #[doc = "enabled events and all interrupts, including disabled interrupts, can wakeup the processor"]
    #[inline(always)]
    pub fn sevonpend_1(self) -> &'a mut crate::W<REG> {
        self.variant(Sevonpend::Sevonpend1)
    }
}
impl R {
    #[doc = "Bit 1 - no description available"]
    #[inline(always)]
    pub fn sleeponexit(&self) -> SleeponexitR {
        SleeponexitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - no description available"]
    #[inline(always)]
    pub fn sleepdeep(&self) -> SleepdeepR {
        SleepdeepR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - no description available"]
    #[inline(always)]
    pub fn sevonpend(&self) -> SevonpendR {
        SevonpendR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - no description available"]
    #[inline(always)]
    pub fn sleeponexit(&mut self) -> SleeponexitW<'_, ScrSpec> {
        SleeponexitW::new(self, 1)
    }
    #[doc = "Bit 2 - no description available"]
    #[inline(always)]
    pub fn sleepdeep(&mut self) -> SleepdeepW<'_, ScrSpec> {
        SleepdeepW::new(self, 2)
    }
    #[doc = "Bit 4 - no description available"]
    #[inline(always)]
    pub fn sevonpend(&mut self) -> SevonpendW<'_, ScrSpec> {
        SevonpendW::new(self, 4)
    }
}
#[doc = "System Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`scr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ScrSpec;
impl crate::RegisterSpec for ScrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`scr::R`](R) reader structure"]
impl crate::Readable for ScrSpec {}
#[doc = "`write(|w| ..)` method takes [`scr::W`](W) writer structure"]
impl crate::Writable for ScrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SCR to value 0"]
impl crate::Resettable for ScrSpec {}
