#[doc = "Register `PIOPORCAP[%s]` reader"]
pub type R = crate::R<PioporcapSpec>;
#[doc = "Field `PIOPORCAP` reader - State of PIOn_31 through PIOn_0 at power-on reset"]
pub type PioporcapR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - State of PIOn_31 through PIOn_0 at power-on reset"]
    #[inline(always)]
    pub fn pioporcap(&self) -> PioporcapR {
        PioporcapR::new(self.bits)
    }
}
#[doc = "POR captured value of port n\n\nYou can [`read`](crate::Reg::read) this register and get [`pioporcap::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PioporcapSpec;
impl crate::RegisterSpec for PioporcapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pioporcap::R`](R) reader structure"]
impl crate::Readable for PioporcapSpec {}
#[doc = "`reset()` method sets PIOPORCAP[%s] to value 0"]
impl crate::Resettable for PioporcapSpec {}
