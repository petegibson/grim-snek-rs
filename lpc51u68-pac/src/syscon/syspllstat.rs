#[doc = "Register `SYSPLLSTAT` reader"]
pub type R = crate::R<SyspllstatSpec>;
#[doc = "Field `LOCK` reader - PLL0 lock indicator"]
pub type LockR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - PLL0 lock indicator"]
    #[inline(always)]
    pub fn lock(&self) -> LockR {
        LockR::new((self.bits & 1) != 0)
    }
}
#[doc = "PLL status\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllstat::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SyspllstatSpec;
impl crate::RegisterSpec for SyspllstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syspllstat::R`](R) reader structure"]
impl crate::Readable for SyspllstatSpec {}
#[doc = "`reset()` method sets SYSPLLSTAT to value 0"]
impl crate::Resettable for SyspllstatSpec {}
