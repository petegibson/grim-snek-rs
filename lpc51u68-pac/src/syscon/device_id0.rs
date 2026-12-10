#[doc = "Register `DEVICE_ID0` reader"]
pub type R = crate::R<DeviceId0Spec>;
#[doc = "Field `PARTID` reader - Part ID"]
pub type PartidR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Part ID"]
    #[inline(always)]
    pub fn partid(&self) -> PartidR {
        PartidR::new(self.bits)
    }
}
#[doc = "Part ID register\n\nYou can [`read`](crate::Reg::read) this register and get [`device_id0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DeviceId0Spec;
impl crate::RegisterSpec for DeviceId0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`device_id0::R`](R) reader structure"]
impl crate::Readable for DeviceId0Spec {}
#[doc = "`reset()` method sets DEVICE_ID0 to value 0"]
impl crate::Resettable for DeviceId0Spec {}
