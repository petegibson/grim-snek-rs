#[doc = "Register `AHBCLKCTRL1` reader"]
pub type R = crate::R<Ahbclkctrl1Spec>;
#[doc = "Register `AHBCLKCTRL1` writer"]
pub type W = crate::W<Ahbclkctrl1Spec>;
#[doc = "Field `MRT0` reader - Enables the clock for the Multi-Rate Timer. 0 = Disable; 1 = Enable."]
pub type Mrt0R = crate::BitReader;
#[doc = "Field `MRT0` writer - Enables the clock for the Multi-Rate Timer. 0 = Disable; 1 = Enable."]
pub type Mrt0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCT0` reader - Enables the clock for SCT0. 0 = Disable; 1 = Enable."]
pub type Sct0R = crate::BitReader;
#[doc = "Field `SCT0` writer - Enables the clock for SCT0. 0 = Disable; 1 = Enable."]
pub type Sct0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UTICK0` reader - Enables the clock for the Micro-tick Timer. 0 = Disable; 1 = Enable."]
pub type Utick0R = crate::BitReader;
#[doc = "Field `UTICK0` writer - Enables the clock for the Micro-tick Timer. 0 = Disable; 1 = Enable."]
pub type Utick0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM0` reader - Enables the clock for Flexcomm 0. 0 = Disable; 1 = Enable."]
pub type Flexcomm0R = crate::BitReader;
#[doc = "Field `FLEXCOMM0` writer - Enables the clock for Flexcomm 0. 0 = Disable; 1 = Enable."]
pub type Flexcomm0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM1` reader - Enables the clock for Flexcomm 1. 0 = Disable; 1 = Enable."]
pub type Flexcomm1R = crate::BitReader;
#[doc = "Field `FLEXCOMM1` writer - Enables the clock for Flexcomm 1. 0 = Disable; 1 = Enable."]
pub type Flexcomm1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM2` reader - Enables the clock for Flexcomm 2. 0 = Disable; 1 = Enable."]
pub type Flexcomm2R = crate::BitReader;
#[doc = "Field `FLEXCOMM2` writer - Enables the clock for Flexcomm 2. 0 = Disable; 1 = Enable."]
pub type Flexcomm2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM3` reader - Enables the clock for Flexcomm 3. 0 = Disable; 1 = Enable."]
pub type Flexcomm3R = crate::BitReader;
#[doc = "Field `FLEXCOMM3` writer - Enables the clock for Flexcomm 3. 0 = Disable; 1 = Enable."]
pub type Flexcomm3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM4` reader - Enables the clock for Flexcomm 4. 0 = Disable; 1 = Enable."]
pub type Flexcomm4R = crate::BitReader;
#[doc = "Field `FLEXCOMM4` writer - Enables the clock for Flexcomm 4. 0 = Disable; 1 = Enable."]
pub type Flexcomm4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM5` reader - Enables the clock for Flexcomm 5. 0 = Disable; 1 = Enable."]
pub type Flexcomm5R = crate::BitReader;
#[doc = "Field `FLEXCOMM5` writer - Enables the clock for Flexcomm 5. 0 = Disable; 1 = Enable."]
pub type Flexcomm5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM6` reader - Enables the clock for Flexcomm 6. 0 = Disable; 1 = Enable."]
pub type Flexcomm6R = crate::BitReader;
#[doc = "Field `FLEXCOMM6` writer - Enables the clock for Flexcomm 6. 0 = Disable; 1 = Enable."]
pub type Flexcomm6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLEXCOMM7` reader - Enables the clock for Flexcomm 7. 0 = Disable; 1 = Enable."]
pub type Flexcomm7R = crate::BitReader;
#[doc = "Field `FLEXCOMM7` writer - Enables the clock for Flexcomm 7. 0 = Disable; 1 = Enable."]
pub type Flexcomm7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `USB0` reader - Enables the clock for the USB0 interface. 0 = Disable; 1 = Enable."]
pub type Usb0R = crate::BitReader;
#[doc = "Field `USB0` writer - Enables the clock for the USB0 interface. 0 = Disable; 1 = Enable."]
pub type Usb0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CTIMER0` reader - Enables the clock for timer CTIMER0. 0 = Disable; 1 = Enable."]
pub type Ctimer0R = crate::BitReader;
#[doc = "Field `CTIMER0` writer - Enables the clock for timer CTIMER0. 0 = Disable; 1 = Enable."]
pub type Ctimer0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CTIMER1` reader - Enables the clock for timer CTIMER1. 0 = Disable; 1 = Enable."]
pub type Ctimer1R = crate::BitReader;
#[doc = "Field `CTIMER1` writer - Enables the clock for timer CTIMER1. 0 = Disable; 1 = Enable."]
pub type Ctimer1W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enables the clock for the Multi-Rate Timer. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn mrt0(&self) -> Mrt0R {
        Mrt0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - Enables the clock for SCT0. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn sct0(&self) -> Sct0R {
        Sct0R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 10 - Enables the clock for the Micro-tick Timer. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn utick0(&self) -> Utick0R {
        Utick0R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Enables the clock for Flexcomm 0. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm0(&self) -> Flexcomm0R {
        Flexcomm0R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Enables the clock for Flexcomm 1. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm1(&self) -> Flexcomm1R {
        Flexcomm1R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Enables the clock for Flexcomm 2. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm2(&self) -> Flexcomm2R {
        Flexcomm2R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Enables the clock for Flexcomm 3. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm3(&self) -> Flexcomm3R {
        Flexcomm3R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Enables the clock for Flexcomm 4. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm4(&self) -> Flexcomm4R {
        Flexcomm4R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Enables the clock for Flexcomm 5. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm5(&self) -> Flexcomm5R {
        Flexcomm5R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Enables the clock for Flexcomm 6. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm6(&self) -> Flexcomm6R {
        Flexcomm6R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Enables the clock for Flexcomm 7. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm7(&self) -> Flexcomm7R {
        Flexcomm7R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 25 - Enables the clock for the USB0 interface. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn usb0(&self) -> Usb0R {
        Usb0R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Enables the clock for timer CTIMER0. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn ctimer0(&self) -> Ctimer0R {
        Ctimer0R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Enables the clock for timer CTIMER1. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn ctimer1(&self) -> Ctimer1R {
        Ctimer1R::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enables the clock for the Multi-Rate Timer. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn mrt0(&mut self) -> Mrt0W<'_, Ahbclkctrl1Spec> {
        Mrt0W::new(self, 0)
    }
    #[doc = "Bit 2 - Enables the clock for SCT0. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn sct0(&mut self) -> Sct0W<'_, Ahbclkctrl1Spec> {
        Sct0W::new(self, 2)
    }
    #[doc = "Bit 10 - Enables the clock for the Micro-tick Timer. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn utick0(&mut self) -> Utick0W<'_, Ahbclkctrl1Spec> {
        Utick0W::new(self, 10)
    }
    #[doc = "Bit 11 - Enables the clock for Flexcomm 0. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm0(&mut self) -> Flexcomm0W<'_, Ahbclkctrl1Spec> {
        Flexcomm0W::new(self, 11)
    }
    #[doc = "Bit 12 - Enables the clock for Flexcomm 1. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm1(&mut self) -> Flexcomm1W<'_, Ahbclkctrl1Spec> {
        Flexcomm1W::new(self, 12)
    }
    #[doc = "Bit 13 - Enables the clock for Flexcomm 2. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm2(&mut self) -> Flexcomm2W<'_, Ahbclkctrl1Spec> {
        Flexcomm2W::new(self, 13)
    }
    #[doc = "Bit 14 - Enables the clock for Flexcomm 3. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm3(&mut self) -> Flexcomm3W<'_, Ahbclkctrl1Spec> {
        Flexcomm3W::new(self, 14)
    }
    #[doc = "Bit 15 - Enables the clock for Flexcomm 4. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm4(&mut self) -> Flexcomm4W<'_, Ahbclkctrl1Spec> {
        Flexcomm4W::new(self, 15)
    }
    #[doc = "Bit 16 - Enables the clock for Flexcomm 5. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm5(&mut self) -> Flexcomm5W<'_, Ahbclkctrl1Spec> {
        Flexcomm5W::new(self, 16)
    }
    #[doc = "Bit 17 - Enables the clock for Flexcomm 6. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm6(&mut self) -> Flexcomm6W<'_, Ahbclkctrl1Spec> {
        Flexcomm6W::new(self, 17)
    }
    #[doc = "Bit 18 - Enables the clock for Flexcomm 7. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn flexcomm7(&mut self) -> Flexcomm7W<'_, Ahbclkctrl1Spec> {
        Flexcomm7W::new(self, 18)
    }
    #[doc = "Bit 25 - Enables the clock for the USB0 interface. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn usb0(&mut self) -> Usb0W<'_, Ahbclkctrl1Spec> {
        Usb0W::new(self, 25)
    }
    #[doc = "Bit 26 - Enables the clock for timer CTIMER0. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn ctimer0(&mut self) -> Ctimer0W<'_, Ahbclkctrl1Spec> {
        Ctimer0W::new(self, 26)
    }
    #[doc = "Bit 27 - Enables the clock for timer CTIMER1. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn ctimer1(&mut self) -> Ctimer1W<'_, Ahbclkctrl1Spec> {
        Ctimer1W::new(self, 27)
    }
}
#[doc = "AHB Clock control n\n\nYou can [`read`](crate::Reg::read) this register and get [`ahbclkctrl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkctrl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ahbclkctrl1Spec;
impl crate::RegisterSpec for Ahbclkctrl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahbclkctrl1::R`](R) reader structure"]
impl crate::Readable for Ahbclkctrl1Spec {}
#[doc = "`write(|w| ..)` method takes [`ahbclkctrl1::W`](W) writer structure"]
impl crate::Writable for Ahbclkctrl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AHBCLKCTRL1 to value 0"]
impl crate::Resettable for Ahbclkctrl1Spec {}
