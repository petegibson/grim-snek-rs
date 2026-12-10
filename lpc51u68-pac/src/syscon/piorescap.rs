#[doc = "Register `PIORESCAP[%s]` reader"]
pub type R = crate::R<PiorescapSpec>;
#[doc = "Field `PIORESCAP` reader - State of PIOn_31 through PIOn_0 for resets other than POR."]
pub type PiorescapR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - State of PIOn_31 through PIOn_0 for resets other than POR."]
    #[inline(always)]
    pub fn piorescap(&self) -> PiorescapR {
        PiorescapR::new(self.bits)
    }
}
#[doc = "Reset captured value of port n\n\nYou can [`read`](crate::Reg::read) this register and get [`piorescap::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PiorescapSpec;
impl crate::RegisterSpec for PiorescapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`piorescap::R`](R) reader structure"]
impl crate::Readable for PiorescapSpec {}
#[doc = "`reset()` method sets PIORESCAP[%s] to value 0"]
impl crate::Resettable for PiorescapSpec {}
