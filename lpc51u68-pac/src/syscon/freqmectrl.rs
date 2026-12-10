#[doc = "Register `FREQMECTRL` reader"]
pub type R = crate::R<FreqmectrlSpec>;
#[doc = "Register `FREQMECTRL` writer"]
pub type W = crate::W<FreqmectrlSpec>;
#[doc = "Field `CAPVAL` reader - Stores the capture result which is used to calculate the frequency of the target clock. This field is read-only."]
pub type CapvalR = crate::FieldReader<u16>;
#[doc = "Field `CAPVAL` writer - Stores the capture result which is used to calculate the frequency of the target clock. This field is read-only."]
pub type CapvalW<'a, REG> = crate::FieldWriter<'a, REG, 14, u16>;
#[doc = "Field `PROG` reader - Set this bit to one to initiate a frequency measurement cycle. Hardware clears this bit when the measurement cycle has completed and there is valid capture data in the CAPVAL field (bits 13:0)."]
pub type ProgR = crate::BitReader;
#[doc = "Field `PROG` writer - Set this bit to one to initiate a frequency measurement cycle. Hardware clears this bit when the measurement cycle has completed and there is valid capture data in the CAPVAL field (bits 13:0)."]
pub type ProgW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:13 - Stores the capture result which is used to calculate the frequency of the target clock. This field is read-only."]
    #[inline(always)]
    pub fn capval(&self) -> CapvalR {
        CapvalR::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bit 31 - Set this bit to one to initiate a frequency measurement cycle. Hardware clears this bit when the measurement cycle has completed and there is valid capture data in the CAPVAL field (bits 13:0)."]
    #[inline(always)]
    pub fn prog(&self) -> ProgR {
        ProgR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:13 - Stores the capture result which is used to calculate the frequency of the target clock. This field is read-only."]
    #[inline(always)]
    pub fn capval(&mut self) -> CapvalW<'_, FreqmectrlSpec> {
        CapvalW::new(self, 0)
    }
    #[doc = "Bit 31 - Set this bit to one to initiate a frequency measurement cycle. Hardware clears this bit when the measurement cycle has completed and there is valid capture data in the CAPVAL field (bits 13:0)."]
    #[inline(always)]
    pub fn prog(&mut self) -> ProgW<'_, FreqmectrlSpec> {
        ProgW::new(self, 31)
    }
}
#[doc = "Frequency measure register\n\nYou can [`read`](crate::Reg::read) this register and get [`freqmectrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freqmectrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FreqmectrlSpec;
impl crate::RegisterSpec for FreqmectrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freqmectrl::R`](R) reader structure"]
impl crate::Readable for FreqmectrlSpec {}
#[doc = "`write(|w| ..)` method takes [`freqmectrl::W`](W) writer structure"]
impl crate::Writable for FreqmectrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FREQMECTRL to value 0"]
impl crate::Resettable for FreqmectrlSpec {}
