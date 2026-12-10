#[doc = "Register `ASYNCAPBCLKCTRL` reader"]
pub type R = crate::R<AsyncapbclkctrlSpec>;
#[doc = "Register `ASYNCAPBCLKCTRL` writer"]
pub type W = crate::W<AsyncapbclkctrlSpec>;
#[doc = "Field `CTIMER3` reader - Controls the clock for CTIMER3. 0 = Disable; 1 = Enable."]
pub type Ctimer3R = crate::BitReader;
#[doc = "Field `CTIMER3` writer - Controls the clock for CTIMER3. 0 = Disable; 1 = Enable."]
pub type Ctimer3W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 13 - Controls the clock for CTIMER3. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn ctimer3(&self) -> Ctimer3R {
        Ctimer3R::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 13 - Controls the clock for CTIMER3. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn ctimer3(&mut self) -> Ctimer3W<'_, AsyncapbclkctrlSpec> {
        Ctimer3W::new(self, 13)
    }
}
#[doc = "Async peripheral clock control\n\nYou can [`read`](crate::Reg::read) this register and get [`asyncapbclkctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbclkctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AsyncapbclkctrlSpec;
impl crate::RegisterSpec for AsyncapbclkctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`asyncapbclkctrl::R`](R) reader structure"]
impl crate::Readable for AsyncapbclkctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`asyncapbclkctrl::W`](W) writer structure"]
impl crate::Writable for AsyncapbclkctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ASYNCAPBCLKCTRL to value 0"]
impl crate::Resettable for AsyncapbclkctrlSpec {}
