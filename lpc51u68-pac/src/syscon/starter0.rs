#[doc = "Register `STARTER0` reader"]
pub type R = crate::R<Starter0Spec>;
#[doc = "Register `STARTER0` writer"]
pub type W = crate::W<Starter0Spec>;
#[doc = "Field `WDT_BOD` reader - WWDT and BOD interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type WdtBodR = crate::BitReader;
#[doc = "Field `WDT_BOD` writer - WWDT and BOD interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type WdtBodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DMA0` reader - DMA0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Dma0R = crate::BitReader;
#[doc = "Field `DMA0` writer - DMA0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Dma0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GINT0` reader - Group interrupt 0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Gint0R = crate::BitReader;
#[doc = "Field `GINT0` writer - Group interrupt 0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Gint0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GINT1` reader - Group interrupt 1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Gint1R = crate::BitReader;
#[doc = "Field `GINT1` writer - Group interrupt 1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Gint1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PIN_INT0` reader - GPIO pin interrupt 0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
pub type PinInt0R = crate::BitReader;
#[doc = "Field `PIN_INT0` writer - GPIO pin interrupt 0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
pub type PinInt0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PIN_INT1` reader - GPIO pin interrupt 1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
pub type PinInt1R = crate::BitReader;
#[doc = "Field `PIN_INT1` writer - GPIO pin interrupt 1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
pub type PinInt1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PIN_INT2` reader - GPIO pin interrupt 2 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
pub type PinInt2R = crate::BitReader;
#[doc = "Field `PIN_INT2` writer - GPIO pin interrupt 2 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
pub type PinInt2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PIN_INT3` reader - GPIO pin interrupt 3 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
pub type PinInt3R = crate::BitReader;
#[doc = "Field `PIN_INT3` writer - GPIO pin interrupt 3 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
pub type PinInt3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UTICK0` reader - Micro-tick Timer wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Utick0R = crate::BitReader;
#[doc = "Field `UTICK0` writer - Micro-tick Timer wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Utick0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MRT0` reader - Multi-Rate Timer wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Mrt0R = crate::BitReader;
#[doc = "Field `MRT0` writer - Multi-Rate Timer wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Mrt0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CTIMER0` reader - Standard counter/timer CTIMER0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Ctimer0R = crate::BitReader;
#[doc = "Field `CTIMER0` writer - Standard counter/timer CTIMER0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Ctimer0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CTIMER1` reader - Standard counter/timer CTIMER1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Ctimer1R = crate::BitReader;
#[doc = "Field `CTIMER1` writer - Standard counter/timer CTIMER1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Ctimer1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCT0` reader - SCT0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Sct0R = crate::BitReader;
#[doc = "Field `SCT0` writer - SCT0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Sct0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CTIMER3` reader - Standard counter/timer CTIMER3 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Ctimer3R = crate::BitReader;
#[doc = "Field `CTIMER3` writer - Standard counter/timer CTIMER3 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
pub type Ctimer3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM0` reader - Flexcomm0 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm0R = crate::BitReader;
#[doc = "Field `FLEXCOMM0` writer - Flexcomm0 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM1` reader - Flexcomm1 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm1R = crate::BitReader;
#[doc = "Field `FLEXCOMM1` writer - Flexcomm1 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM2` reader - Flexcomm2 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm2R = crate::BitReader;
#[doc = "Field `FLEXCOMM2` writer - Flexcomm2 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM3` reader - Flexcomm3 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm3R = crate::BitReader;
#[doc = "Field `FLEXCOMM3` writer - Flexcomm3 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM4` reader - Flexcomm4 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm4R = crate::BitReader;
#[doc = "Field `FLEXCOMM4` writer - Flexcomm4 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM5` reader - Flexcomm5 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm5R = crate::BitReader;
#[doc = "Field `FLEXCOMM5` writer - Flexcomm5 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM6` reader - Flexcomm6 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm6R = crate::BitReader;
#[doc = "Field `FLEXCOMM6` writer - Flexcomm6 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM7` reader - Flexcomm7 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm7R = crate::BitReader;
#[doc = "Field `FLEXCOMM7` writer - Flexcomm7 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Flexcomm7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `USB0_NEEDCLK` reader - USB0 activity interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Usb0NeedclkR = crate::BitReader;
#[doc = "Field `USB0_NEEDCLK` writer - USB0 activity interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Usb0NeedclkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `USB0` reader - USB0 function interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Usb0R = crate::BitReader;
#[doc = "Field `USB0` writer - USB0 function interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type Usb0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RTC` reader - RTC interrupt alarm and wake-up timer. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type RtcR = crate::BitReader;
#[doc = "Field `RTC` writer - RTC interrupt alarm and wake-up timer. 0 = Wake-up disabled. 1 = Wake-up enabled."]
pub type RtcW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - WWDT and BOD interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn wdt_bod(&self) -> WdtBodR {
        WdtBodR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - DMA0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn dma0(&self) -> Dma0R {
        Dma0R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Group interrupt 0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn gint0(&self) -> Gint0R {
        Gint0R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Group interrupt 1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn gint1(&self) -> Gint1R {
        Gint1R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - GPIO pin interrupt 0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
    #[inline(always)]
    pub fn pin_int0(&self) -> PinInt0R {
        PinInt0R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - GPIO pin interrupt 1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
    #[inline(always)]
    pub fn pin_int1(&self) -> PinInt1R {
        PinInt1R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - GPIO pin interrupt 2 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
    #[inline(always)]
    pub fn pin_int2(&self) -> PinInt2R {
        PinInt2R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - GPIO pin interrupt 3 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
    #[inline(always)]
    pub fn pin_int3(&self) -> PinInt3R {
        PinInt3R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Micro-tick Timer wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn utick0(&self) -> Utick0R {
        Utick0R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Multi-Rate Timer wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn mrt0(&self) -> Mrt0R {
        Mrt0R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Standard counter/timer CTIMER0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn ctimer0(&self) -> Ctimer0R {
        Ctimer0R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Standard counter/timer CTIMER1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn ctimer1(&self) -> Ctimer1R {
        Ctimer1R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - SCT0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn sct0(&self) -> Sct0R {
        Sct0R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Standard counter/timer CTIMER3 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn ctimer3(&self) -> Ctimer3R {
        Ctimer3R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Flexcomm0 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm0(&self) -> Flexcomm0R {
        Flexcomm0R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Flexcomm1 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm1(&self) -> Flexcomm1R {
        Flexcomm1R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Flexcomm2 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm2(&self) -> Flexcomm2R {
        Flexcomm2R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Flexcomm3 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm3(&self) -> Flexcomm3R {
        Flexcomm3R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Flexcomm4 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm4(&self) -> Flexcomm4R {
        Flexcomm4R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Flexcomm5 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm5(&self) -> Flexcomm5R {
        Flexcomm5R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Flexcomm6 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm6(&self) -> Flexcomm6R {
        Flexcomm6R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Flexcomm7 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm7(&self) -> Flexcomm7R {
        Flexcomm7R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 27 - USB0 activity interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn usb0_needclk(&self) -> Usb0NeedclkR {
        Usb0NeedclkR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - USB0 function interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn usb0(&self) -> Usb0R {
        Usb0R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - RTC interrupt alarm and wake-up timer. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn rtc(&self) -> RtcR {
        RtcR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - WWDT and BOD interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn wdt_bod(&mut self) -> WdtBodW<'_, Starter0Spec> {
        WdtBodW::new(self, 0)
    }
    #[doc = "Bit 1 - DMA0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn dma0(&mut self) -> Dma0W<'_, Starter0Spec> {
        Dma0W::new(self, 1)
    }
    #[doc = "Bit 2 - Group interrupt 0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn gint0(&mut self) -> Gint0W<'_, Starter0Spec> {
        Gint0W::new(self, 2)
    }
    #[doc = "Bit 3 - Group interrupt 1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn gint1(&mut self) -> Gint1W<'_, Starter0Spec> {
        Gint1W::new(self, 3)
    }
    #[doc = "Bit 4 - GPIO pin interrupt 0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
    #[inline(always)]
    pub fn pin_int0(&mut self) -> PinInt0W<'_, Starter0Spec> {
        PinInt0W::new(self, 4)
    }
    #[doc = "Bit 5 - GPIO pin interrupt 1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
    #[inline(always)]
    pub fn pin_int1(&mut self) -> PinInt1W<'_, Starter0Spec> {
        PinInt1W::new(self, 5)
    }
    #[doc = "Bit 6 - GPIO pin interrupt 2 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
    #[inline(always)]
    pub fn pin_int2(&mut self) -> PinInt2W<'_, Starter0Spec> {
        PinInt2W::new(self, 6)
    }
    #[doc = "Bit 7 - GPIO pin interrupt 3 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Not for pattern match."]
    #[inline(always)]
    pub fn pin_int3(&mut self) -> PinInt3W<'_, Starter0Spec> {
        PinInt3W::new(self, 7)
    }
    #[doc = "Bit 8 - Micro-tick Timer wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn utick0(&mut self) -> Utick0W<'_, Starter0Spec> {
        Utick0W::new(self, 8)
    }
    #[doc = "Bit 9 - Multi-Rate Timer wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled. Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn mrt0(&mut self) -> Mrt0W<'_, Starter0Spec> {
        Mrt0W::new(self, 9)
    }
    #[doc = "Bit 10 - Standard counter/timer CTIMER0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn ctimer0(&mut self) -> Ctimer0W<'_, Starter0Spec> {
        Ctimer0W::new(self, 10)
    }
    #[doc = "Bit 11 - Standard counter/timer CTIMER1 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn ctimer1(&mut self) -> Ctimer1W<'_, Starter0Spec> {
        Ctimer1W::new(self, 11)
    }
    #[doc = "Bit 12 - SCT0 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn sct0(&mut self) -> Sct0W<'_, Starter0Spec> {
        Sct0W::new(self, 12)
    }
    #[doc = "Bit 13 - Standard counter/timer CTIMER3 wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled.Typically used in sleep mode only since the peripheral clock must be running for it to function."]
    #[inline(always)]
    pub fn ctimer3(&mut self) -> Ctimer3W<'_, Starter0Spec> {
        Ctimer3W::new(self, 13)
    }
    #[doc = "Bit 14 - Flexcomm0 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm0(&mut self) -> Flexcomm0W<'_, Starter0Spec> {
        Flexcomm0W::new(self, 14)
    }
    #[doc = "Bit 15 - Flexcomm1 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm1(&mut self) -> Flexcomm1W<'_, Starter0Spec> {
        Flexcomm1W::new(self, 15)
    }
    #[doc = "Bit 16 - Flexcomm2 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm2(&mut self) -> Flexcomm2W<'_, Starter0Spec> {
        Flexcomm2W::new(self, 16)
    }
    #[doc = "Bit 17 - Flexcomm3 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm3(&mut self) -> Flexcomm3W<'_, Starter0Spec> {
        Flexcomm3W::new(self, 17)
    }
    #[doc = "Bit 18 - Flexcomm4 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm4(&mut self) -> Flexcomm4W<'_, Starter0Spec> {
        Flexcomm4W::new(self, 18)
    }
    #[doc = "Bit 19 - Flexcomm5 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm5(&mut self) -> Flexcomm5W<'_, Starter0Spec> {
        Flexcomm5W::new(self, 19)
    }
    #[doc = "Bit 20 - Flexcomm6 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm6(&mut self) -> Flexcomm6W<'_, Starter0Spec> {
        Flexcomm6W::new(self, 20)
    }
    #[doc = "Bit 21 - Flexcomm7 peripheral interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn flexcomm7(&mut self) -> Flexcomm7W<'_, Starter0Spec> {
        Flexcomm7W::new(self, 21)
    }
    #[doc = "Bit 27 - USB0 activity interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn usb0_needclk(&mut self) -> Usb0NeedclkW<'_, Starter0Spec> {
        Usb0NeedclkW::new(self, 27)
    }
    #[doc = "Bit 28 - USB0 function interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn usb0(&mut self) -> Usb0W<'_, Starter0Spec> {
        Usb0W::new(self, 28)
    }
    #[doc = "Bit 29 - RTC interrupt alarm and wake-up timer. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub fn rtc(&mut self) -> RtcW<'_, Starter0Spec> {
        RtcW::new(self, 29)
    }
}
#[doc = "Start logic n wake-up enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`starter0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`starter0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Starter0Spec;
impl crate::RegisterSpec for Starter0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`starter0::R`](R) reader structure"]
impl crate::Readable for Starter0Spec {}
#[doc = "`write(|w| ..)` method takes [`starter0::W`](W) writer structure"]
impl crate::Writable for Starter0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STARTER0 to value 0"]
impl crate::Resettable for Starter0Spec {}
