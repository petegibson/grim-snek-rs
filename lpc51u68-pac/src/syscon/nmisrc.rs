#[doc = "Register `NMISRC` reader"]
pub type R = crate::R<NmisrcSpec>;
#[doc = "Register `NMISRC` writer"]
pub type W = crate::W<NmisrcSpec>;
#[doc = "Field `IRQM4` reader - The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M4, if enabled by NMIENM4."]
pub type Irqm4R = crate::FieldReader;
#[doc = "Field `IRQM4` writer - The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M4, if enabled by NMIENM4."]
pub type Irqm4W<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `IRQM0` reader - The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M0+, if enabled by NMIENM0. Present on selected devices."]
pub type Irqm0R = crate::FieldReader;
#[doc = "Field `IRQM0` writer - The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M0+, if enabled by NMIENM0. Present on selected devices."]
pub type Irqm0W<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `NMIENM0` reader - Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM0. Present on selected devices."]
pub type Nmienm0R = crate::BitReader;
#[doc = "Field `NMIENM0` writer - Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM0. Present on selected devices."]
pub type Nmienm0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `NMIENM4` reader - Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM4."]
pub type Nmienm4R = crate::BitReader;
#[doc = "Field `NMIENM4` writer - Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM4."]
pub type Nmienm4W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:5 - The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M4, if enabled by NMIENM4."]
    #[inline(always)]
    pub fn irqm4(&self) -> Irqm4R {
        Irqm4R::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 8:13 - The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M0+, if enabled by NMIENM0. Present on selected devices."]
    #[inline(always)]
    pub fn irqm0(&self) -> Irqm0R {
        Irqm0R::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bit 30 - Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM0. Present on selected devices."]
    #[inline(always)]
    pub fn nmienm0(&self) -> Nmienm0R {
        Nmienm0R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM4."]
    #[inline(always)]
    pub fn nmienm4(&self) -> Nmienm4R {
        Nmienm4R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M4, if enabled by NMIENM4."]
    #[inline(always)]
    pub fn irqm4(&mut self) -> Irqm4W<'_, NmisrcSpec> {
        Irqm4W::new(self, 0)
    }
    #[doc = "Bits 8:13 - The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M0+, if enabled by NMIENM0. Present on selected devices."]
    #[inline(always)]
    pub fn irqm0(&mut self) -> Irqm0W<'_, NmisrcSpec> {
        Irqm0W::new(self, 8)
    }
    #[doc = "Bit 30 - Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM0. Present on selected devices."]
    #[inline(always)]
    pub fn nmienm0(&mut self) -> Nmienm0W<'_, NmisrcSpec> {
        Nmienm0W::new(self, 30)
    }
    #[doc = "Bit 31 - Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM4."]
    #[inline(always)]
    pub fn nmienm4(&mut self) -> Nmienm4W<'_, NmisrcSpec> {
        Nmienm4W::new(self, 31)
    }
}
#[doc = "NMI Source Select\n\nYou can [`read`](crate::Reg::read) this register and get [`nmisrc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nmisrc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NmisrcSpec;
impl crate::RegisterSpec for NmisrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`nmisrc::R`](R) reader structure"]
impl crate::Readable for NmisrcSpec {}
#[doc = "`write(|w| ..)` method takes [`nmisrc::W`](W) writer structure"]
impl crate::Writable for NmisrcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NMISRC to value 0"]
impl crate::Resettable for NmisrcSpec {}
