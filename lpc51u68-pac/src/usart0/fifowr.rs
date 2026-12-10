#[doc = "Register `FIFOWR` reader"]
pub type R = crate::R<FifowrSpec>;
#[doc = "Register `FIFOWR` writer"]
pub type W = crate::W<FifowrSpec>;
#[doc = "Field `TXDATA` writer - Transmit data to the FIFO."]
pub type TxdataW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
impl W {
    #[doc = "Bits 0:8 - Transmit data to the FIFO."]
    #[inline(always)]
    pub fn txdata(&mut self) -> TxdataW<'_, FifowrSpec> {
        TxdataW::new(self, 0)
    }
}
#[doc = "FIFO write data.\n\nYou can [`read`](crate::Reg::read) this register and get [`fifowr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifowr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifowrSpec;
impl crate::RegisterSpec for FifowrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifowr::R`](R) reader structure"]
impl crate::Readable for FifowrSpec {}
#[doc = "`write(|w| ..)` method takes [`fifowr::W`](W) writer structure"]
impl crate::Writable for FifowrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FIFOWR to value 0"]
impl crate::Resettable for FifowrSpec {}
