#[doc = "Register `ASYNCPRESETCTRL` reader"]
pub type R = crate::R<AsyncpresetctrlSpec>;
#[doc = "Register `ASYNCPRESETCTRL` writer"]
pub type W = crate::W<AsyncpresetctrlSpec>;
#[doc = "Field `CTIMER3` reader - Standard counter/timer CTIMER3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Ctimer3R = crate::BitReader;
#[doc = "Field `CTIMER3` writer - Standard counter/timer CTIMER3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Ctimer3W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 13 - Standard counter/timer CTIMER3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn ctimer3(&self) -> Ctimer3R {
        Ctimer3R::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 13 - Standard counter/timer CTIMER3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn ctimer3(&mut self) -> Ctimer3W<'_, AsyncpresetctrlSpec> {
        Ctimer3W::new(self, 13)
    }
}
#[doc = "Async peripheral reset control\n\nYou can [`read`](crate::Reg::read) this register and get [`asyncpresetctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncpresetctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AsyncpresetctrlSpec;
impl crate::RegisterSpec for AsyncpresetctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`asyncpresetctrl::R`](R) reader structure"]
impl crate::Readable for AsyncpresetctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`asyncpresetctrl::W`](W) writer structure"]
impl crate::Writable for AsyncpresetctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ASYNCPRESETCTRL to value 0"]
impl crate::Resettable for AsyncpresetctrlSpec {}
