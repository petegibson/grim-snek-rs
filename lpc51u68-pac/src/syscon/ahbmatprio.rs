#[doc = "Register `AHBMATPRIO` reader"]
pub type R = crate::R<AhbmatprioSpec>;
#[doc = "Register `AHBMATPRIO` writer"]
pub type W = crate::W<AhbmatprioSpec>;
#[doc = "Field `PRI_ICODE` reader - Cortex-M4 I-Code bus priority. Should typically be lower than PRI_DCODE for best operation."]
pub type PriIcodeR = crate::FieldReader;
#[doc = "Field `PRI_ICODE` writer - Cortex-M4 I-Code bus priority. Should typically be lower than PRI_DCODE for best operation."]
pub type PriIcodeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `PRI_DCODE` reader - Cortex M4 D-Code bus priority."]
pub type PriDcodeR = crate::FieldReader;
#[doc = "Field `PRI_DCODE` writer - Cortex M4 D-Code bus priority."]
pub type PriDcodeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `PRI_SYS` reader - Cortex M4 System bus priority."]
pub type PriSysR = crate::FieldReader;
#[doc = "Field `PRI_SYS` writer - Cortex M4 System bus priority."]
pub type PriSysW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `PRI_M0` reader - Cortex-M0+ bus priority. Present on selected devices."]
pub type PriM0R = crate::FieldReader;
#[doc = "Field `PRI_M0` writer - Cortex-M0+ bus priority. Present on selected devices."]
pub type PriM0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `PRI_USB` reader - USB interface priority."]
pub type PriUsbR = crate::FieldReader;
#[doc = "Field `PRI_USB` writer - USB interface priority."]
pub type PriUsbW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `PRI_DMA` reader - DMA controller priority."]
pub type PriDmaR = crate::FieldReader;
#[doc = "Field `PRI_DMA` writer - DMA controller priority."]
pub type PriDmaW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - Cortex-M4 I-Code bus priority. Should typically be lower than PRI_DCODE for best operation."]
    #[inline(always)]
    pub fn pri_icode(&self) -> PriIcodeR {
        PriIcodeR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Cortex M4 D-Code bus priority."]
    #[inline(always)]
    pub fn pri_dcode(&self) -> PriDcodeR {
        PriDcodeR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Cortex M4 System bus priority."]
    #[inline(always)]
    pub fn pri_sys(&self) -> PriSysR {
        PriSysR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Cortex-M0+ bus priority. Present on selected devices."]
    #[inline(always)]
    pub fn pri_m0(&self) -> PriM0R {
        PriM0R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - USB interface priority."]
    #[inline(always)]
    pub fn pri_usb(&self) -> PriUsbR {
        PriUsbR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - DMA controller priority."]
    #[inline(always)]
    pub fn pri_dma(&self) -> PriDmaR {
        PriDmaR::new(((self.bits >> 10) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Cortex-M4 I-Code bus priority. Should typically be lower than PRI_DCODE for best operation."]
    #[inline(always)]
    pub fn pri_icode(&mut self) -> PriIcodeW<'_, AhbmatprioSpec> {
        PriIcodeW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Cortex M4 D-Code bus priority."]
    #[inline(always)]
    pub fn pri_dcode(&mut self) -> PriDcodeW<'_, AhbmatprioSpec> {
        PriDcodeW::new(self, 2)
    }
    #[doc = "Bits 4:5 - Cortex M4 System bus priority."]
    #[inline(always)]
    pub fn pri_sys(&mut self) -> PriSysW<'_, AhbmatprioSpec> {
        PriSysW::new(self, 4)
    }
    #[doc = "Bits 6:7 - Cortex-M0+ bus priority. Present on selected devices."]
    #[inline(always)]
    pub fn pri_m0(&mut self) -> PriM0W<'_, AhbmatprioSpec> {
        PriM0W::new(self, 6)
    }
    #[doc = "Bits 8:9 - USB interface priority."]
    #[inline(always)]
    pub fn pri_usb(&mut self) -> PriUsbW<'_, AhbmatprioSpec> {
        PriUsbW::new(self, 8)
    }
    #[doc = "Bits 10:11 - DMA controller priority."]
    #[inline(always)]
    pub fn pri_dma(&mut self) -> PriDmaW<'_, AhbmatprioSpec> {
        PriDmaW::new(self, 10)
    }
}
#[doc = "AHB multilayer matrix priority control\n\nYou can [`read`](crate::Reg::read) this register and get [`ahbmatprio::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbmatprio::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AhbmatprioSpec;
impl crate::RegisterSpec for AhbmatprioSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahbmatprio::R`](R) reader structure"]
impl crate::Readable for AhbmatprioSpec {}
#[doc = "`write(|w| ..)` method takes [`ahbmatprio::W`](W) writer structure"]
impl crate::Writable for AhbmatprioSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AHBMATPRIO to value 0"]
impl crate::Resettable for AhbmatprioSpec {}
