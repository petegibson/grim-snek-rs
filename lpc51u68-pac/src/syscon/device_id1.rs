#[doc = "Register `DEVICE_ID1` reader"]
pub type R = crate::R<DeviceId1Spec>;
#[doc = "Field `REVID` reader - Revision."]
pub type RevidR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Revision."]
    #[inline(always)]
    pub fn revid(&self) -> RevidR {
        RevidR::new(self.bits)
    }
}
#[doc = "Boot ROM and die revision register\n\nYou can [`read`](crate::Reg::read) this register and get [`device_id1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DeviceId1Spec;
impl crate::RegisterSpec for DeviceId1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`device_id1::R`](R) reader structure"]
impl crate::Readable for DeviceId1Spec {}
#[doc = "`reset()` method sets DEVICE_ID1 to value 0"]
impl crate::Resettable for DeviceId1Spec {}
