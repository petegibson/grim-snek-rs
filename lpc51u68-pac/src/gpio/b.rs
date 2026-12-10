#[doc = "Register `B[%s]` reader"]
pub type R = crate::R<BSpec>;
#[doc = "Register `B[%s]` writer"]
pub type W = crate::W<BSpec>;
#[doc = "Field `PBYTE` reader - Read: state of the pin PIOm_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. One register for each port pin. Supported pins depends on the specific device and package. Write: loads the pin's output bit. One register for each port pin. Supported pins depends on the specific device and package."]
pub type PbyteR = crate::BitReader;
#[doc = "Field `PBYTE` writer - Read: state of the pin PIOm_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. One register for each port pin. Supported pins depends on the specific device and package. Write: loads the pin's output bit. One register for each port pin. Supported pins depends on the specific device and package."]
pub type PbyteW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Read: state of the pin PIOm_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. One register for each port pin. Supported pins depends on the specific device and package. Write: loads the pin's output bit. One register for each port pin. Supported pins depends on the specific device and package."]
    #[inline(always)]
    pub fn pbyte(&self) -> PbyteR {
        PbyteR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Read: state of the pin PIOm_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. One register for each port pin. Supported pins depends on the specific device and package. Write: loads the pin's output bit. One register for each port pin. Supported pins depends on the specific device and package."]
    #[inline(always)]
    pub fn pbyte(&mut self) -> PbyteW<'_, BSpec> {
        PbyteW::new(self, 0)
    }
}
#[doc = "Byte pin registers for all port 0 and 1 GPIO pins\n\nYou can [`read`](crate::Reg::read) this register and get [`b::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`b::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BSpec;
impl crate::RegisterSpec for BSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`b::R`](R) reader structure"]
impl crate::Readable for BSpec {}
#[doc = "`write(|w| ..)` method takes [`b::W`](W) writer structure"]
impl crate::Writable for BSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets B[%s] to value 0"]
impl crate::Resettable for BSpec {}
