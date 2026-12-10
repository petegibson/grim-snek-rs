#[doc = "Register `PDSLEEPCFG0` reader"]
pub type R = crate::R<Pdsleepcfg0Spec>;
#[doc = "Register `PDSLEEPCFG0` writer"]
pub type W = crate::W<Pdsleepcfg0Spec>;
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
    pub fn pd_sleep(&mut self) -> PdSleepW<'_, Pdsleepcfg0Spec> {
        PdSleepW::new(self, 0)
    }
}
#[doc = "Sleep configuration register n\n\nYou can [`read`](crate::Reg::read) this register and get [`pdsleepcfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdsleepcfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pdsleepcfg0Spec;
impl crate::RegisterSpec for Pdsleepcfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pdsleepcfg0::R`](R) reader structure"]
impl crate::Readable for Pdsleepcfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`pdsleepcfg0::W`](W) writer structure"]
impl crate::Writable for Pdsleepcfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PDSLEEPCFG0 to value 0x00f8_0540"]
impl crate::Resettable for Pdsleepcfg0Spec {
    const RESET_VALUE: u32 = 0x00f8_0540;
}
