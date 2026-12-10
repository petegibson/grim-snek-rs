#[doc = "Register `ASYNCAPBCLKSELA` reader"]
pub type R = crate::R<AsyncapbclkselaSpec>;
#[doc = "Register `ASYNCAPBCLKSELA` writer"]
pub type W = crate::W<AsyncapbclkselaSpec>;
#[doc = "Clock source for asynchronous clock source selector A\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "0: Main clock"]
    MainClock = 0,
    #[doc = "1: FRO 12 MHz"]
    Fro12Mhz = 1,
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u8;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - Clock source for asynchronous clock source selector A"]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            0 => Some(Sel::MainClock),
            1 => Some(Sel::Fro12Mhz),
            _ => None,
        }
    }
    #[doc = "Main clock"]
    #[inline(always)]
    pub fn is_main_clock(&self) -> bool {
        *self == Sel::MainClock
    }
    #[doc = "FRO 12 MHz"]
    #[inline(always)]
    pub fn is_fro_12_mhz(&self) -> bool {
        *self == Sel::Fro12Mhz
    }
}
#[doc = "Field `SEL` writer - Clock source for asynchronous clock source selector A"]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 2, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Main clock"]
    #[inline(always)]
    pub fn main_clock(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::MainClock)
    }
    #[doc = "FRO 12 MHz"]
    #[inline(always)]
    pub fn fro_12_mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Fro12Mhz)
    }
}
impl R {
    #[doc = "Bits 0:1 - Clock source for asynchronous clock source selector A"]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Clock source for asynchronous clock source selector A"]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, AsyncapbclkselaSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Async APB clock source select A\n\nYou can [`read`](crate::Reg::read) this register and get [`asyncapbclksela::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbclksela::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AsyncapbclkselaSpec;
impl crate::RegisterSpec for AsyncapbclkselaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`asyncapbclksela::R`](R) reader structure"]
impl crate::Readable for AsyncapbclkselaSpec {}
#[doc = "`write(|w| ..)` method takes [`asyncapbclksela::W`](W) writer structure"]
impl crate::Writable for AsyncapbclkselaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ASYNCAPBCLKSELA to value 0"]
impl crate::Resettable for AsyncapbclkselaSpec {}
