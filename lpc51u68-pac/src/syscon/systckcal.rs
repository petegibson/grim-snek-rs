#[doc = "Register `SYSTCKCAL` reader"]
pub type R = crate::R<SystckcalSpec>;
#[doc = "Register `SYSTCKCAL` writer"]
pub type W = crate::W<SystckcalSpec>;
#[doc = "Field `CAL` reader - System tick timer calibration value."]
pub type CalR = crate::FieldReader<u32>;
#[doc = "Field `CAL` writer - System tick timer calibration value."]
pub type CalW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
#[doc = "Field `SKEW` reader - Initial value for the Systick timer."]
pub type SkewR = crate::BitReader;
#[doc = "Field `SKEW` writer - Initial value for the Systick timer."]
pub type SkewW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `NOREF` reader - Initial value for the Systick timer."]
pub type NorefR = crate::BitReader;
#[doc = "Field `NOREF` writer - Initial value for the Systick timer."]
pub type NorefW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:23 - System tick timer calibration value."]
    #[inline(always)]
    pub fn cal(&self) -> CalR {
        CalR::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bit 24 - Initial value for the Systick timer."]
    #[inline(always)]
    pub fn skew(&self) -> SkewR {
        SkewR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Initial value for the Systick timer."]
    #[inline(always)]
    pub fn noref(&self) -> NorefR {
        NorefR::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:23 - System tick timer calibration value."]
    #[inline(always)]
    pub fn cal(&mut self) -> CalW<'_, SystckcalSpec> {
        CalW::new(self, 0)
    }
    #[doc = "Bit 24 - Initial value for the Systick timer."]
    #[inline(always)]
    pub fn skew(&mut self) -> SkewW<'_, SystckcalSpec> {
        SkewW::new(self, 24)
    }
    #[doc = "Bit 25 - Initial value for the Systick timer."]
    #[inline(always)]
    pub fn noref(&mut self) -> NorefW<'_, SystckcalSpec> {
        NorefW::new(self, 25)
    }
}
#[doc = "System tick counter calibration\n\nYou can [`read`](crate::Reg::read) this register and get [`systckcal::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`systckcal::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystckcalSpec;
impl crate::RegisterSpec for SystckcalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systckcal::R`](R) reader structure"]
impl crate::Readable for SystckcalSpec {}
#[doc = "`write(|w| ..)` method takes [`systckcal::W`](W) writer structure"]
impl crate::Writable for SystckcalSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSTCKCAL to value 0"]
impl crate::Resettable for SystckcalSpec {}
