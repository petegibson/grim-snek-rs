#[doc = "Register `FRGCTRL` reader"]
pub type R = crate::R<FrgctrlSpec>;
#[doc = "Register `FRGCTRL` writer"]
pub type W = crate::W<FrgctrlSpec>;
#[doc = "Field `DIV` reader - Denominator of the fractional divider. DIV is equal to the programmed value +1. Always set to 0xFF to use with the fractional baud rate generator."]
pub type DivR = crate::FieldReader;
#[doc = "Field `DIV` writer - Denominator of the fractional divider. DIV is equal to the programmed value +1. Always set to 0xFF to use with the fractional baud rate generator."]
pub type DivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `MULT` reader - Numerator of the fractional divider. MULT is equal to the programmed value."]
pub type MultR = crate::FieldReader;
#[doc = "Field `MULT` writer - Numerator of the fractional divider. MULT is equal to the programmed value."]
pub type MultW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Denominator of the fractional divider. DIV is equal to the programmed value +1. Always set to 0xFF to use with the fractional baud rate generator."]
    #[inline(always)]
    pub fn div(&self) -> DivR {
        DivR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Numerator of the fractional divider. MULT is equal to the programmed value."]
    #[inline(always)]
    pub fn mult(&self) -> MultR {
        MultR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Denominator of the fractional divider. DIV is equal to the programmed value +1. Always set to 0xFF to use with the fractional baud rate generator."]
    #[inline(always)]
    pub fn div(&mut self) -> DivW<'_, FrgctrlSpec> {
        DivW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Numerator of the fractional divider. MULT is equal to the programmed value."]
    #[inline(always)]
    pub fn mult(&mut self) -> MultW<'_, FrgctrlSpec> {
        MultW::new(self, 8)
    }
}
#[doc = "Fractional rate divider\n\nYou can [`read`](crate::Reg::read) this register and get [`frgctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`frgctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FrgctrlSpec;
impl crate::RegisterSpec for FrgctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`frgctrl::R`](R) reader structure"]
impl crate::Readable for FrgctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`frgctrl::W`](W) writer structure"]
impl crate::Writable for FrgctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FRGCTRL to value 0xff"]
impl crate::Resettable for FrgctrlSpec {
    const RESET_VALUE: u32 = 0xff;
}
