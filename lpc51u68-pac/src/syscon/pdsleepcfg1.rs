#[doc = "Register `PDSLEEPCFG1` reader"]
pub type R = crate::R<Pdsleepcfg1Spec>;
#[doc = "Register `PDSLEEPCFG1` writer"]
pub type W = crate::W<Pdsleepcfg1Spec>;
#[doc = "Field `PD_SLEEP` reader - See bit descriptions in the PDRUNCFGn register."]
pub type PdSleepR = crate::FieldReader<u32>;
#[doc = "Field `PD_SLEEP` writer - See bit descriptions in the PDRUNCFGn register."]
pub type PdSleepW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - See bit descriptions in the PDRUNCFGn register."]
    #[inline(always)]
    pub fn pd_sleep(&self) -> PdSleepR {
        PdSleepR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - See bit descriptions in the PDRUNCFGn register."]
    #[inline(always)]
    pub fn pd_sleep(&mut self) -> PdSleepW<'_, Pdsleepcfg1Spec> {
        PdSleepW::new(self, 0)
    }
}
#[doc = "Sleep configuration register n\n\nYou can [`read`](crate::Reg::read) this register and get [`pdsleepcfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdsleepcfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pdsleepcfg1Spec;
impl crate::RegisterSpec for Pdsleepcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pdsleepcfg1::R`](R) reader structure"]
impl crate::Readable for Pdsleepcfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`pdsleepcfg1::W`](W) writer structure"]
impl crate::Writable for Pdsleepcfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PDSLEEPCFG1 to value 0x1000_0000"]
impl crate::Resettable for Pdsleepcfg1Spec {
    const RESET_VALUE: u32 = 0x1000_0000;
}
