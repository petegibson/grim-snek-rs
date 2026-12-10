#[doc = "Register `USBCLKSTAT` reader"]
pub type R = crate::R<UsbclkstatSpec>;
#[doc = "Register `USBCLKSTAT` writer"]
pub type W = crate::W<UsbclkstatSpec>;
#[doc = "USB_NEED_CLK signal status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeedClkst {
    #[doc = "0: Low"]
    Low = 0,
    #[doc = "1: High"]
    High = 1,
}
impl From<NeedClkst> for bool {
    #[inline(always)]
    fn from(variant: NeedClkst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `NEED_CLKST` reader - USB_NEED_CLK signal status"]
pub type NeedClkstR = crate::BitReader<NeedClkst>;
impl NeedClkstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> NeedClkst {
        match self.bits {
            false => NeedClkst::Low,
            true => NeedClkst::High,
        }
    }
    #[doc = "Low"]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == NeedClkst::Low
    }
    #[doc = "High"]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == NeedClkst::High
    }
}
#[doc = "Field `NEED_CLKST` writer - USB_NEED_CLK signal status"]
pub type NeedClkstW<'a, REG> = crate::BitWriter<'a, REG, NeedClkst>;
impl<'a, REG> NeedClkstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Low"]
    #[inline(always)]
    pub fn low(self) -> &'a mut crate::W<REG> {
        self.variant(NeedClkst::Low)
    }
    #[doc = "High"]
    #[inline(always)]
    pub fn high(self) -> &'a mut crate::W<REG> {
        self.variant(NeedClkst::High)
    }
}
impl R {
    #[doc = "Bit 0 - USB_NEED_CLK signal status"]
    #[inline(always)]
    pub fn need_clkst(&self) -> NeedClkstR {
        NeedClkstR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - USB_NEED_CLK signal status"]
    #[inline(always)]
    pub fn need_clkst(&mut self) -> NeedClkstW<'_, UsbclkstatSpec> {
        NeedClkstW::new(self, 0)
    }
}
#[doc = "USB clock status\n\nYou can [`read`](crate::Reg::read) this register and get [`usbclkstat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usbclkstat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UsbclkstatSpec;
impl crate::RegisterSpec for UsbclkstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`usbclkstat::R`](R) reader structure"]
impl crate::Readable for UsbclkstatSpec {}
#[doc = "`write(|w| ..)` method takes [`usbclkstat::W`](W) writer structure"]
impl crate::Writable for UsbclkstatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets USBCLKSTAT to value 0"]
impl crate::Resettable for UsbclkstatSpec {}
