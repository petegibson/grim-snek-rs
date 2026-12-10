#[doc = "Register `FMSSTOP` reader"]
pub type R = crate::R<FmsstopSpec>;
#[doc = "Register `FMSSTOP` writer"]
pub type W = crate::W<FmsstopSpec>;
#[doc = "Field `STOP` reader - Stop address for signature generation (the word specified by STOP is included in the address range)."]
pub type StopR = crate::FieldReader<u32>;
#[doc = "Field `STOP` writer - Stop address for signature generation (the word specified by STOP is included in the address range)."]
pub type StopW<'a, REG> = crate::FieldWriter<'a, REG, 17, u32>;
#[doc = "Field `SIG_START` reader - When this bit is written to 1, signature generation starts."]
pub type SigStartR = crate::BitReader;
#[doc = "Field `SIG_START` writer - When this bit is written to 1, signature generation starts."]
pub type SigStartW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:16 - Stop address for signature generation (the word specified by STOP is included in the address range)."]
    #[inline(always)]
    pub fn stop(&self) -> StopR {
        StopR::new(self.bits & 0x0001_ffff)
    }
    #[doc = "Bit 17 - When this bit is written to 1, signature generation starts."]
    #[inline(always)]
    pub fn sig_start(&self) -> SigStartR {
        SigStartR::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:16 - Stop address for signature generation (the word specified by STOP is included in the address range)."]
    #[inline(always)]
    pub fn stop(&mut self) -> StopW<'_, FmsstopSpec> {
        StopW::new(self, 0)
    }
    #[doc = "Bit 17 - When this bit is written to 1, signature generation starts."]
    #[inline(always)]
    pub fn sig_start(&mut self) -> SigStartW<'_, FmsstopSpec> {
        SigStartW::new(self, 17)
    }
}
#[doc = "Signature stop-address register\n\nYou can [`read`](crate::Reg::read) this register and get [`fmsstop::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fmsstop::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FmsstopSpec;
impl crate::RegisterSpec for FmsstopSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fmsstop::R`](R) reader structure"]
impl crate::Readable for FmsstopSpec {}
#[doc = "`write(|w| ..)` method takes [`fmsstop::W`](W) writer structure"]
impl crate::Writable for FmsstopSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FMSSTOP to value 0"]
impl crate::Resettable for FmsstopSpec {}
