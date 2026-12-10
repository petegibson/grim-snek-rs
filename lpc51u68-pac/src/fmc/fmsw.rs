#[doc = "Register `FMSW[%s]` reader"]
pub type R = crate::R<FmswSpec>;
#[doc = "Field `SW` reader - Words of 128-bit signature (bits)."]
pub type SwR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Words of 128-bit signature (bits)."]
    #[inline(always)]
    pub fn sw(&self) -> SwR {
        SwR::new(self.bits)
    }
}
#[doc = "Words of 128-bit signature word\n\nYou can [`read`](crate::Reg::read) this register and get [`fmsw::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FmswSpec;
impl crate::RegisterSpec for FmswSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fmsw::R`](R) reader structure"]
impl crate::Readable for FmswSpec {}
#[doc = "`reset()` method sets FMSW[%s] to value 0"]
impl crate::Resettable for FmswSpec {}
