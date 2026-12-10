#[doc = "Register `USBCLKCTRL` reader"]
pub type R = crate::R<UsbclkctrlSpec>;
#[doc = "Register `USBCLKCTRL` writer"]
pub type W = crate::W<UsbclkctrlSpec>;
#[doc = "USB_NEED_CLK polarity for triggering the USB wake-up interrupt\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolClk {
    #[doc = "0: Falling edge of the USB_NEED_CLK triggers the USB wake-up (default)."]
    FallingEdge = 0,
    #[doc = "1: Rising edge of the USB_NEED_CLK triggers the USB wake-up."]
    RisingEdge = 1,
}
impl From<PolClk> for bool {
    #[inline(always)]
    fn from(variant: PolClk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `POL_CLK` reader - USB_NEED_CLK polarity for triggering the USB wake-up interrupt"]
pub type PolClkR = crate::BitReader<PolClk>;
impl PolClkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PolClk {
        match self.bits {
            false => PolClk::FallingEdge,
            true => PolClk::RisingEdge,
        }
    }
    #[doc = "Falling edge of the USB_NEED_CLK triggers the USB wake-up (default)."]
    #[inline(always)]
    pub fn is_falling_edge(&self) -> bool {
        *self == PolClk::FallingEdge
    }
    #[doc = "Rising edge of the USB_NEED_CLK triggers the USB wake-up."]
    #[inline(always)]
    pub fn is_rising_edge(&self) -> bool {
        *self == PolClk::RisingEdge
    }
}
#[doc = "Field `POL_CLK` writer - USB_NEED_CLK polarity for triggering the USB wake-up interrupt"]
pub type PolClkW<'a, REG> = crate::BitWriter<'a, REG, PolClk>;
impl<'a, REG> PolClkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Falling edge of the USB_NEED_CLK triggers the USB wake-up (default)."]
    #[inline(always)]
    pub fn falling_edge(self) -> &'a mut crate::W<REG> {
        self.variant(PolClk::FallingEdge)
    }
    #[doc = "Rising edge of the USB_NEED_CLK triggers the USB wake-up."]
    #[inline(always)]
    pub fn rising_edge(self) -> &'a mut crate::W<REG> {
        self.variant(PolClk::RisingEdge)
    }
}
impl R {
    #[doc = "Bit 1 - USB_NEED_CLK polarity for triggering the USB wake-up interrupt"]
    #[inline(always)]
    pub fn pol_clk(&self) -> PolClkR {
        PolClkR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - USB_NEED_CLK polarity for triggering the USB wake-up interrupt"]
    #[inline(always)]
    pub fn pol_clk(&mut self) -> PolClkW<'_, UsbclkctrlSpec> {
        PolClkW::new(self, 1)
    }
}
#[doc = "USB clock control\n\nYou can [`read`](crate::Reg::read) this register and get [`usbclkctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usbclkctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UsbclkctrlSpec;
impl crate::RegisterSpec for UsbclkctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`usbclkctrl::R`](R) reader structure"]
impl crate::Readable for UsbclkctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`usbclkctrl::W`](W) writer structure"]
impl crate::Writable for UsbclkctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets USBCLKCTRL to value 0"]
impl crate::Resettable for UsbclkctrlSpec {}
