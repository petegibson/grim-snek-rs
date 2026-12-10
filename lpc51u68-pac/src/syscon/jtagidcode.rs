#[doc = "Register `JTAGIDCODE` reader"]
pub type R = crate::R<JtagidcodeSpec>;
#[doc = "Field `JTAGID` reader - JTAG ID code."]
pub type JtagidR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - JTAG ID code."]
    #[inline(always)]
    pub fn jtagid(&self) -> JtagidR {
        JtagidR::new(self.bits)
    }
}
#[doc = "JTAG ID code register\n\nYou can [`read`](crate::Reg::read) this register and get [`jtagidcode::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct JtagidcodeSpec;
impl crate::RegisterSpec for JtagidcodeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`jtagidcode::R`](R) reader structure"]
impl crate::Readable for JtagidcodeSpec {}
#[doc = "`reset()` method sets JTAGIDCODE to value 0"]
impl crate::Resettable for JtagidcodeSpec {}
