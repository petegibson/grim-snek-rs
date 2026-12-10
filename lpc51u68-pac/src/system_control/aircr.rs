#[doc = "Register `AIRCR` reader"]
pub type R = crate::R<AircrSpec>;
#[doc = "Register `AIRCR` writer"]
pub type W = crate::W<AircrSpec>;
#[doc = "Field `VECTRESET` writer - no description available"]
pub type VectresetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VECTCLRACTIVE` writer - no description available"]
pub type VectclractiveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sysresetreq {
    #[doc = "0: no system reset request"]
    Sysresetreq0 = 0,
    #[doc = "1: asserts a signal to the outer system that requests a reset"]
    Sysresetreq1 = 1,
}
impl From<Sysresetreq> for bool {
    #[inline(always)]
    fn from(variant: Sysresetreq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSRESETREQ` writer - no description available"]
pub type SysresetreqW<'a, REG> = crate::BitWriter<'a, REG, Sysresetreq>;
impl<'a, REG> SysresetreqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "no system reset request"]
    #[inline(always)]
    pub fn sysresetreq_0(self) -> &'a mut crate::W<REG> {
        self.variant(Sysresetreq::Sysresetreq0)
    }
    #[doc = "asserts a signal to the outer system that requests a reset"]
    #[inline(always)]
    pub fn sysresetreq_1(self) -> &'a mut crate::W<REG> {
        self.variant(Sysresetreq::Sysresetreq1)
    }
}
#[doc = "Field `PRIGROUP` reader - Interrupt priority grouping field. This field determines the split of group priority from subpriority."]
pub type PrigroupR = crate::FieldReader;
#[doc = "Field `PRIGROUP` writer - Interrupt priority grouping field. This field determines the split of group priority from subpriority."]
pub type PrigroupW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "no description available\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endianness {
    #[doc = "0: Little-endian"]
    Endianness0 = 0,
    #[doc = "1: Big-endian"]
    Endianness1 = 1,
}
impl From<Endianness> for bool {
    #[inline(always)]
    fn from(variant: Endianness) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ENDIANNESS` reader - no description available"]
pub type EndiannessR = crate::BitReader<Endianness>;
impl EndiannessR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Endianness {
        match self.bits {
            false => Endianness::Endianness0,
            true => Endianness::Endianness1,
        }
    }
    #[doc = "Little-endian"]
    #[inline(always)]
    pub fn is_endianness_0(&self) -> bool {
        *self == Endianness::Endianness0
    }
    #[doc = "Big-endian"]
    #[inline(always)]
    pub fn is_endianness_1(&self) -> bool {
        *self == Endianness::Endianness1
    }
}
#[doc = "Field `VECTKEY` reader - Register key"]
pub type VectkeyR = crate::FieldReader<u16>;
#[doc = "Field `VECTKEY` writer - Register key"]
pub type VectkeyW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 8:10 - Interrupt priority grouping field. This field determines the split of group priority from subpriority."]
    #[inline(always)]
    pub fn prigroup(&self) -> PrigroupR {
        PrigroupR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bit 15 - no description available"]
    #[inline(always)]
    pub fn endianness(&self) -> EndiannessR {
        EndiannessR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:31 - Register key"]
    #[inline(always)]
    pub fn vectkey(&self) -> VectkeyR {
        VectkeyR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0 - no description available"]
    #[inline(always)]
    pub fn vectreset(&mut self) -> VectresetW<'_, AircrSpec> {
        VectresetW::new(self, 0)
    }
    #[doc = "Bit 1 - no description available"]
    #[inline(always)]
    pub fn vectclractive(&mut self) -> VectclractiveW<'_, AircrSpec> {
        VectclractiveW::new(self, 1)
    }
    #[doc = "Bit 2 - no description available"]
    #[inline(always)]
    pub fn sysresetreq(&mut self) -> SysresetreqW<'_, AircrSpec> {
        SysresetreqW::new(self, 2)
    }
    #[doc = "Bits 8:10 - Interrupt priority grouping field. This field determines the split of group priority from subpriority."]
    #[inline(always)]
    pub fn prigroup(&mut self) -> PrigroupW<'_, AircrSpec> {
        PrigroupW::new(self, 8)
    }
    #[doc = "Bits 16:31 - Register key"]
    #[inline(always)]
    pub fn vectkey(&mut self) -> VectkeyW<'_, AircrSpec> {
        VectkeyW::new(self, 16)
    }
}
#[doc = "Application Interrupt and Reset Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`aircr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aircr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AircrSpec;
impl crate::RegisterSpec for AircrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aircr::R`](R) reader structure"]
impl crate::Readable for AircrSpec {}
#[doc = "`write(|w| ..)` method takes [`aircr::W`](W) writer structure"]
impl crate::Writable for AircrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AIRCR to value 0xfa05_0000"]
impl crate::Resettable for AircrSpec {
    const RESET_VALUE: u32 = 0xfa05_0000;
}
