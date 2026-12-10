#[doc = "Register `PRESETCTRL1` reader"]
pub type R = crate::R<Presetctrl1Spec>;
#[doc = "Register `PRESETCTRL1` writer"]
pub type W = crate::W<Presetctrl1Spec>;
#[doc = "Field `MRT0_RST` reader - Multi-rate timer (MRT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Mrt0RstR = crate::BitReader;
#[doc = "Field `MRT0_RST` writer - Multi-rate timer (MRT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Mrt0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCT0_RST` reader - State configurable timer 0 (SCT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Sct0RstR = crate::BitReader;
#[doc = "Field `SCT0_RST` writer - State configurable timer 0 (SCT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Sct0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UTICK0_RST` reader - Micro-tick Timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Utick0RstR = crate::BitReader;
#[doc = "Field `UTICK0_RST` writer - Micro-tick Timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Utick0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FC0_RST` reader - Flexcomm 0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc0RstR = crate::BitReader;
#[doc = "Field `FC0_RST` writer - Flexcomm 0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FC1_RST` reader - Flexcomm 1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc1RstR = crate::BitReader;
#[doc = "Field `FC1_RST` writer - Flexcomm 1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc1RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FC2_RST` reader - Flexcomm 2 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc2RstR = crate::BitReader;
#[doc = "Field `FC2_RST` writer - Flexcomm 2 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc2RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FC3_RST` reader - Flexcomm 3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc3RstR = crate::BitReader;
#[doc = "Field `FC3_RST` writer - Flexcomm 3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc3RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FC4_RST` reader - Flexcomm 4 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc4RstR = crate::BitReader;
#[doc = "Field `FC4_RST` writer - Flexcomm 4 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc4RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FC5_RST` reader - Flexcomm 5 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc5RstR = crate::BitReader;
#[doc = "Field `FC5_RST` writer - Flexcomm 5 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc5RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FC6_RST` reader - Flexcomm 6 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc6RstR = crate::BitReader;
#[doc = "Field `FC6_RST` writer - Flexcomm 6 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc6RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FC7_RST` reader - Flexcomm 7 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc7RstR = crate::BitReader;
#[doc = "Field `FC7_RST` writer - Flexcomm 7 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Fc7RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `USB0_RST` reader - USB0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Usb0RstR = crate::BitReader;
#[doc = "Field `USB0_RST` writer - USB0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Usb0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CTIMER0_RST` reader - CTIMER0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Ctimer0RstR = crate::BitReader;
#[doc = "Field `CTIMER0_RST` writer - CTIMER0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Ctimer0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CTIMER1_RST` reader - CTIMER1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Ctimer1RstR = crate::BitReader;
#[doc = "Field `CTIMER1_RST` writer - CTIMER1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Ctimer1RstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Multi-rate timer (MRT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn mrt0_rst(&self) -> Mrt0RstR {
        Mrt0RstR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - State configurable timer 0 (SCT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn sct0_rst(&self) -> Sct0RstR {
        Sct0RstR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 10 - Micro-tick Timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn utick0_rst(&self) -> Utick0RstR {
        Utick0RstR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Flexcomm 0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc0_rst(&self) -> Fc0RstR {
        Fc0RstR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Flexcomm 1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc1_rst(&self) -> Fc1RstR {
        Fc1RstR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Flexcomm 2 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc2_rst(&self) -> Fc2RstR {
        Fc2RstR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Flexcomm 3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc3_rst(&self) -> Fc3RstR {
        Fc3RstR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Flexcomm 4 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc4_rst(&self) -> Fc4RstR {
        Fc4RstR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Flexcomm 5 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc5_rst(&self) -> Fc5RstR {
        Fc5RstR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Flexcomm 6 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc6_rst(&self) -> Fc6RstR {
        Fc6RstR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Flexcomm 7 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc7_rst(&self) -> Fc7RstR {
        Fc7RstR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 25 - USB0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn usb0_rst(&self) -> Usb0RstR {
        Usb0RstR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - CTIMER0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn ctimer0_rst(&self) -> Ctimer0RstR {
        Ctimer0RstR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - CTIMER1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn ctimer1_rst(&self) -> Ctimer1RstR {
        Ctimer1RstR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Multi-rate timer (MRT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn mrt0_rst(&mut self) -> Mrt0RstW<'_, Presetctrl1Spec> {
        Mrt0RstW::new(self, 0)
    }
    #[doc = "Bit 2 - State configurable timer 0 (SCT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn sct0_rst(&mut self) -> Sct0RstW<'_, Presetctrl1Spec> {
        Sct0RstW::new(self, 2)
    }
    #[doc = "Bit 10 - Micro-tick Timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn utick0_rst(&mut self) -> Utick0RstW<'_, Presetctrl1Spec> {
        Utick0RstW::new(self, 10)
    }
    #[doc = "Bit 11 - Flexcomm 0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc0_rst(&mut self) -> Fc0RstW<'_, Presetctrl1Spec> {
        Fc0RstW::new(self, 11)
    }
    #[doc = "Bit 12 - Flexcomm 1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc1_rst(&mut self) -> Fc1RstW<'_, Presetctrl1Spec> {
        Fc1RstW::new(self, 12)
    }
    #[doc = "Bit 13 - Flexcomm 2 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc2_rst(&mut self) -> Fc2RstW<'_, Presetctrl1Spec> {
        Fc2RstW::new(self, 13)
    }
    #[doc = "Bit 14 - Flexcomm 3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc3_rst(&mut self) -> Fc3RstW<'_, Presetctrl1Spec> {
        Fc3RstW::new(self, 14)
    }
    #[doc = "Bit 15 - Flexcomm 4 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc4_rst(&mut self) -> Fc4RstW<'_, Presetctrl1Spec> {
        Fc4RstW::new(self, 15)
    }
    #[doc = "Bit 16 - Flexcomm 5 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc5_rst(&mut self) -> Fc5RstW<'_, Presetctrl1Spec> {
        Fc5RstW::new(self, 16)
    }
    #[doc = "Bit 17 - Flexcomm 6 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc6_rst(&mut self) -> Fc6RstW<'_, Presetctrl1Spec> {
        Fc6RstW::new(self, 17)
    }
    #[doc = "Bit 18 - Flexcomm 7 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fc7_rst(&mut self) -> Fc7RstW<'_, Presetctrl1Spec> {
        Fc7RstW::new(self, 18)
    }
    #[doc = "Bit 25 - USB0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn usb0_rst(&mut self) -> Usb0RstW<'_, Presetctrl1Spec> {
        Usb0RstW::new(self, 25)
    }
    #[doc = "Bit 26 - CTIMER0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn ctimer0_rst(&mut self) -> Ctimer0RstW<'_, Presetctrl1Spec> {
        Ctimer0RstW::new(self, 26)
    }
    #[doc = "Bit 27 - CTIMER1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn ctimer1_rst(&mut self) -> Ctimer1RstW<'_, Presetctrl1Spec> {
        Ctimer1RstW::new(self, 27)
    }
}
#[doc = "Peripheral reset control n\n\nYou can [`read`](crate::Reg::read) this register and get [`presetctrl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`presetctrl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Presetctrl1Spec;
impl crate::RegisterSpec for Presetctrl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`presetctrl1::R`](R) reader structure"]
impl crate::Readable for Presetctrl1Spec {}
#[doc = "`write(|w| ..)` method takes [`presetctrl1::W`](W) writer structure"]
impl crate::Writable for Presetctrl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PRESETCTRL1 to value 0"]
impl crate::Resettable for Presetctrl1Spec {}
